// SPDX-License-Identifier: GPL-2.0-or-later
import AppKit
import Carbon.HIToolbox

// One shared budget per key. An app may transiently report no focused
// element while redrawing. Never reuse the previous element on failure.
struct AXBudget {
  private let end = ProcessInfo.processInfo.systemUptime + 0.045

  func canWait(_ duration: TimeInterval) -> Bool {
    ProcessInfo.processInfo.systemUptime + duration + 0.001 < end
  }

  func query(
    _ element: AXUIElement, retryMissingFocus: Bool = false,
    _ read: () -> AXError
  ) -> Bool {
    for limit in [0.015, 0.030] {
      let remaining = end - ProcessInfo.processInfo.systemUptime
      guard remaining > 0.001,
        AXUIElementSetMessagingTimeout(element, Float(min(limit, remaining))) == .success
      else { return false }
      let result = read()
      if result == .cannotComplete || (retryMissingFocus && result == .noValue) { continue }
      return result == .success
    }
    return false
  }
  func attribute(_ element: AXUIElement, _ key: String) -> CFTypeRef? {
    var value: CFTypeRef?
    guard
      query(
        element, retryMissingFocus: key == "AXFocusedUIElement",
        {
          value = nil
          return AXUIElementCopyAttributeValue(element, key as CFString, &value)
        })
    else { return nil }
    return value
  }
}

private func asElement(_ value: Any?) -> AXUIElement? {
  guard let value = value as CFTypeRef?, CFGetTypeID(value) == AXUIElementGetTypeID()
  else { return nil }
  return (value as! AXUIElement)
}

// Chromium text boxes remove one code point per Backspace, so a letter with
// combining marks takes several. Cocoa ones remove the whole letter.
private let chromiumIDs: Set<String> = [
  "com.google.Chrome", "com.google.Chrome.canary", "com.google.Chrome.beta",
  "com.microsoft.edgemac", "com.brave.Browser", "company.thebrowser.Browser",
  "com.vivaldi.Vivaldi", "com.operasoftware.Opera", "org.chromium.Chromium",
  "com.coccoc.Coccoc", "com.coccoc.CocCoc", TeamsAccessibility.host,
]

private let browserIDs: Set<String> = [
  "com.apple.Safari", "com.apple.SafariTechnologyPreview", "com.google.Chrome",
  "com.google.Chrome.canary", "com.google.Chrome.beta", "org.mozilla.firefox",
  "com.microsoft.edgemac", "com.brave.Browser", "company.thebrowser.Browser",
  "com.vivaldi.Vivaldi", "com.operasoftware.Opera", "org.chromium.Chromium",
  "com.coccoc.Coccoc", "com.coccoc.CocCoc", "app.zen-browser.zen",
]

// New Teams hosts its editor in a separate WebView2 app. The host may
// have no AXFocusedUIElement until the renderer has accessibility enabled.
enum TeamsAccessibility {
  static let host = "com.microsoft.teams2"
  static let helper = host + ".helper"

  static func isWebView(_ url: URL?, in bundle: URL) -> Bool {
    let root = bundle.appendingPathComponent("Contents/Helpers/Microsoft Teams WebView.app").path
    guard let path = url?.standardizedFileURL.path else { return false }
    return path == root || path.hasPrefix(root + "/Contents/Frameworks/")
  }

  static func prepare(_ app: NSRunningApplication) {
    guard app.bundleIdentifier == host, !app.isTerminated, let bundle = app.bundleURL else {
      return
    }
    let children = NSRunningApplication.runningApplications(withBundleIdentifier: helper)
      .filter { isWebView($0.bundleURL, in: bundle) }
    for process in [app] + children where !process.isTerminated {
      let target = AXUIElementCreateApplication(process.processIdentifier)
      guard AXUIElementSetMessagingTimeout(target, 0.15) == .success else { continue }
      let key = "AXEnhancedUserInterface" as CFString
      var value: CFTypeRef?
      if AXUIElementCopyAttributeValue(target, key, &value) == .success,
        (value as? Bool) == true
      {
        continue
      }
      // WebView2 can apply the flag even when the setter reports notImplemented.
      _ = AXUIElementSetAttributeValue(target, key, kCFBooleanTrue)
    }
  }
}

struct Hotkey {
  let flags: CGEventFlags
  let code: Int?
  let keys: [String]
  var name: String { keys.joined(separator: "  ") }
}
let hotkeys = [
  Hotkey(flags: [.maskControl, .maskShift], code: kVK_Space, keys: ["⌃", "⇧", "Space"]),
  Hotkey(flags: .maskControl, code: kVK_Space, keys: ["⌃", "Space"]),
  Hotkey(flags: .maskAlternate, code: kVK_ANSI_Z, keys: ["⌥", "Z"]),
  Hotkey(flags: [.maskControl, .maskAlternate], code: kVK_Space, keys: ["⌃", "⌥", "Space"]),
  Hotkey(flags: [.maskControl, .maskShift], code: kVK_ANSI_K, keys: ["⌃", "⇧", "K"]),
  Hotkey(flags: [.maskAlternate, .maskShift], code: kVK_ANSI_Z, keys: ["⌥", "⇧", "Z"]),
  Hotkey(flags: [.maskControl, .maskShift], code: nil, keys: ["⌃", "⇧"]),
]

enum InputStatus: Equatable {
  case accessibility, monitoring, unavailable, ready

  static func assess(trusted: Bool, keyboard: Bool, listen: Bool) -> Self {
    guard trusted else { return .accessibility }
    if keyboard { return .ready }
    return listen ? .unavailable : .monitoring
  }
}

// Track both Shift keys as a single gesture. A chord stays cancelled
// until all Shift keys have been released.
struct ShiftGesture {
  private var held = false
  private var candidate: Int?

  mutating func tap(side: Int?, down: Bool, solo: Bool) -> Bool {
    defer { held = down }
    guard let side, solo else {
      candidate = nil
      return false
    }
    if down {
      candidate = held ? nil : side
      return false
    }
    defer { candidate = nil }
    return candidate == side
  }
}

final class Input {
  var hot = 0
  var frontChanged: (String?) -> Void = { _ in }
  var command: (Int) -> Void = { _ in }
  var extended = false
  var macroKey = 0 { didSet { shiftGesture = ShiftGesture() } }
  private var shiftGesture = ShiftGesture()
  private var expandedEnter: Int?
  var vietnamese = true

  private var tap: CFMachPort?
  private var source: CFRunLoopSource?
  private var mouseMonitor: Any?
  private var activationMonitor: NSObjectProtocol?
  private var prepared: pid_t = -1
  private var teamsRefresh: TimeInterval = 0
  private var pid: pid_t = -1
  private var spotlight: NSRunningApplication?
  private var searchPanel = false
  private var browser = false
  private var locationShortcut = false
  private var address = false
  private var focus: AXUIElement?
  // Keep only the comparable suffix of our own recent output. Never cache
  // text read from the application, or carry it across a focus change.
  private var delivered = DeliveredSuffix()
  private var keyGeneration = 0
  private var codePointErase = false

  private static let tag: Int64 = 0x744b_6579
  var toggle: () -> Void = {}
  var enabled = true {
    didSet {
      reset()
      if enabled { prepareFrontApp() }
    }
  }

  static func eraseByCodePoint(_ id: String, electron: Bool) -> Bool {
    electron || chromiumIDs.contains(id)
  }

  static func eraseByCodePoint(inBar: Bool, target: Bool) -> Bool { target && !inBar }

  static func isElectron(_ bundle: URL?) -> Bool {
    bundle.map {
      FileManager.default.fileExists(
        atPath: $0.appendingPathComponent("Contents/Frameworks/Electron Framework.framework").path)
    } ?? false
  }

  static func webFlag(_ id: String, electron: Bool) -> String? {
    if id == "com.openai.codex" { return "AXEnhancedUserInterface" }
    if electron { return "AXManualAccessibility" }
    if browserIDs.contains(id)
      && ![
        "com.apple.Safari", "com.apple.SafariTechnologyPreview",
        "org.mozilla.firefox", "app.zen-browser.zen",
      ].contains(id)
    {
      return "AXEnhancedUserInterface"
    }
    return nil
  }

  // Chromium and Electron can expose only a window or a web area until an
  // accessibility client asks for the renderer tree. Do this off the tap.
  private func prepareFrontApp() {
    guard tap != nil, enabled, let app = NSWorkspace.shared.frontmostApplication,
      app.processIdentifier != getpid()
    else { return }
    let pid = app.processIdentifier
    let id = app.bundleIdentifier ?? ""
    if id == TeamsAccessibility.host {
      // WebView processes can restart without changing the frontmost app.
      let now = ProcessInfo.processInfo.systemUptime
      guard prepared != pid || now >= teamsRefresh else { return }
      prepared = pid
      teamsRefresh = now + 5
      DispatchQueue.global(qos: .userInitiated).async {
        TeamsAccessibility.prepare(app)
      }
      return
    }
    guard prepared != pid else { return }
    prepared = pid
    let bundle = app.bundleURL
    DispatchQueue.global(qos: .userInitiated).async {
      // Warm up the target outside the keyboard callback. Some apps
      // initialize their AX provider only on the first request.
      let target = AXUIElementCreateApplication(pid)
      guard AXUIElementSetMessagingTimeout(target, 0.15) == .success else { return }
      var role: CFTypeRef?
      _ = AXUIElementCopyAttributeValue(target, "AXRole" as CFString, &role)
      let electron =
        bundle.map {
          FileManager.default.fileExists(
            atPath: $0.appendingPathComponent(
              "Contents/Frameworks/Electron Framework.framework"
            ).path)
        } ?? false
      guard let flag = Self.webFlag(id, electron: electron) else { return }
      var enabled: CFTypeRef?
      if AXUIElementCopyAttributeValue(target, flag as CFString, &enabled) == .success,
        (enabled as? Bool) == true
      {
        return
      }
      let result = AXUIElementSetAttributeValue(target, flag as CFString, kCFBooleanTrue)
      if flag == "AXManualAccessibility" && result == .attributeUnsupported {
        _ = AXUIElementSetAttributeValue(
          target, "AXEnhancedUserInterface" as CFString, kCFBooleanTrue)
      }
    }
  }

  private func forget() {
    tk_reset()
    delivered.clear()
  }

  func reset() {
    shiftGesture = ShiftGesture()
    tk_ctrl_shift(false, false, true)
    forget()
    locationShortcut = false
    address = false
    focus = nil
  }

  private func stop() {
    if let source { CFRunLoopRemoveSource(CFRunLoopGetMain(), source, .commonModes) }
    if let tap { CFMachPortInvalidate(tap) }
    if let mouseMonitor { NSEvent.removeMonitor(mouseMonitor) }
    if let activationMonitor {
      NSWorkspace.shared.notificationCenter.removeObserver(activationMonitor)
    }
    activationMonitor = nil
    prepared = -1
    source = nil
    tap = nil
    mouseMonitor = nil
    reset()
  }

  private func preparePanel() {
    guard spotlight?.isTerminated != false else { return }
    spotlight = NSRunningApplication.runningApplications(
      withBundleIdentifier: "com.apple.Spotlight"
    )
    .first { $0.bundleURL?.path == "/System/Library/CoreServices/Spotlight.app" }
  }

  func start() -> InputStatus {
    guard AXIsProcessTrusted() else {
      if tap != nil { stop() }
      return .accessibility
    }
    preparePanel()
    if let tap, CFMachPortIsValid(tap) {
      if !CGEvent.tapIsEnabled(tap: tap) { CGEvent.tapEnable(tap: tap, enable: true) }
      if CGEvent.tapIsEnabled(tap: tap) {
        if NSWorkspace.shared.frontmostApplication?.bundleIdentifier == TeamsAccessibility.host {
          prepareFrontApp()
        }
        return .ready
      }
    }
    stop()
    // A mixed mouse + keyboard mask could create a mouse-only tap even if
    // macOS rejects key events. Confirm the keyboard tap independently.
    guard
      let port = CGEvent.tapCreate(
        tap: .cgSessionEventTap, place: .headInsertEventTap, options: .defaultTap,
        eventsOfInterest: (CGEventMask(1) << CGEventType.keyDown.rawValue)
          | (CGEventMask(1) << CGEventType.keyUp.rawValue)
          | (CGEventMask(1) << CGEventType.flagsChanged.rawValue),
        callback: { proxy, type, event, info in
          guard let info else { return Unmanaged.passUnretained(event) }
          let input = Unmanaged<Input>.fromOpaque(info).takeUnretainedValue()
          return input.handle(proxy, type, event) ? nil : Unmanaged.passUnretained(event)
        }, userInfo: Unmanaged.passUnretained(self).toOpaque())
    else {
      return InputStatus.assess(
        trusted: AXIsProcessTrusted(), keyboard: false, listen: CGPreflightListenEventAccess())
    }
    guard let runSource = CFMachPortCreateRunLoopSource(nil, port, 0) else {
      CFMachPortInvalidate(port)
      return .unavailable
    }
    tap = port
    source = runSource
    CFRunLoopAddSource(CFRunLoopGetMain(), runSource, .commonModes)
    CGEvent.tapEnable(tap: port, enable: true)
    guard CGEvent.tapIsEnabled(tap: port) else {
      stop()
      return .unavailable
    }
    activationMonitor = NSWorkspace.shared.notificationCenter.addObserver(
      forName: NSWorkspace.didActivateApplicationNotification, object: nil, queue: .main
    ) { [weak self] notification in
      // A key may have already switched to this process before AppKit
      // delivers its activation notification. Keep that first syllable.
      let active =
        notification.userInfo?[NSWorkspace.applicationUserInfoKey] as? NSRunningApplication
      if active?.processIdentifier != self?.pid { self?.reset() }
      self?.teamsRefresh = 0
      self?.prepareFrontApp()
      self?.frontChanged(active?.bundleIdentifier)
    }
    prepareFrontApp()
    mouseMonitor = NSEvent.addGlobalMonitorForEvents(matching: [
      .leftMouseDown, .rightMouseDown, .otherMouseDown,
    ]) { [weak self] _ in
      self?.reset()
    }
    return .ready
  }

  // A field can change without a mouse click or an application switch.
  // Never request its value or selected text. Uncertain targets get the raw key.
  static func canCompose(
    role: String?, subrole: String?, protectedInput: Bool,
    editable: Bool = false
  ) -> Bool {
    guard !protectedInput, let role, subrole != "AXSecureTextField",
      subrole != "AXPasswordField"
    else { return false }
    if [
      "AXTextField", "AXTextArea", "AXComboBox", "AXSearchField", "AXTextView",
      "AXTextInput", "AXTextBox",
    ].contains(role) {
      return true
    }
    return editable
      && [
        "AXGroup", "AXWebArea", "AXScrollArea", "AXLayoutArea",
        "AXGenericElement", "AXDocument", "AXUnknown",
      ].contains(role)
  }

  // Spotlight is a non-activating panel. The frontmost application
  // and even the system-wide AX focus can still belong to the window behind it.
  private func target(_ budget: AXBudget) -> NSRunningApplication? {
    guard let front = NSWorkspace.shared.frontmostApplication else { return nil }
    guard let panel = spotlight, front.processIdentifier != panel.processIdentifier
    else { return front }
    let app = AXUIElementCreateApplication(panel.processIdentifier)
    var window: CFTypeRef?
    var result = AXError.failure
    let found = budget.query(app) {
      result = AXUIElementCopyAttributeValue(app, "AXFocusedWindow" as CFString, &window)
      return result
    }
    if found, asElement(window) != nil { return panel }
    if result == .noValue || result == .attributeUnsupported { return front }
    // Do not send deletions to an unconfirmed window behind a panel.
    return nil
  }

  private func readFocus(_ budget: AXBudget) -> AXUIElement? {
    asElement(budget.attribute(AXUIElementCreateApplication(pid), "AXFocusedUIElement"))
  }

  // Rich editors can focus a transient child. Use its verified editable
  // ancestor for both composition and the final target check.
  private func editor(_ field: AXUIElement, _ budget: AXBudget, follow: Bool = true)
    -> AXUIElement?
  {
    let keys = [
      "AXRole", "AXSubrole", "AXEditable", "AXContentEditable",
      "AXEditableAncestor", "AXHighestEditableAncestor", "AXProtectedContent",
    ]
    var raw: CFArray?
    guard
      budget.query(
        field,
        {
          AXUIElementCopyMultipleAttributeValues(field, keys as CFArray, [], &raw)
        }), let values = raw as? [Any], values.count == keys.count,
      let role = values[0] as? String,
      !IsSecureEventInputEnabled(), (values[6] as? Bool) != true
    else { return nil }
    let subrole = values[1] as? String
    guard subrole != "AXSecureTextField", subrole != "AXPasswordField" else { return nil }
    let parent = asElement(values[4]) ?? asElement(values[5])
    let editable =
      (values[2] as? Bool) == true || (values[3] as? Bool) == true
      || parent.map({ CFEqual(field, $0) }) == true
    if Self.canCompose(role: role, subrole: subrole, protectedInput: false, editable: editable) {
      return field
    }
    if follow, let parent, !CFEqual(field, parent) {
      return editor(parent, budget, follow: false)
    }
    // Some native editors have a generic role but publish writable text
    // and selection attributes. Test capabilities without reading any text.
    guard Self.canCompose(role: role, subrole: subrole, protectedInput: false, editable: true)
    else { return nil }
    for name in ["AXSelectedTextRange", "AXValue"] {
      var writable = DarwinBoolean(false)
      guard
        budget.query(
          field,
          {
            AXUIElementIsAttributeSettable(field, name as CFString, &writable)
          }), writable.boolValue
      else { return nil }
    }
    return field
  }

  private func updateFocus(_ budget: AXBudget) -> Bool {
    guard let raw = readFocus(budget), let field = editor(raw, budget) else { return false }
    if searchPanel && (budget.attribute(field, "AXFocused") as? Bool) != true { return false }
    if let focus, CFEqual(field, focus) { return true }
    if focus != nil {
      forget()
      locationShortcut = false
    }
    address = false
    if browser && !locationShortcut {
      let keys = ["AXIdentifier", "AXDescription", "AXPlaceholderValue", "AXTitle"]
      var values: CFArray?
      if budget.query(
        field,
        {
          AXUIElementCopyMultipleAttributeValues(field, keys as CFArray, [], &values)
        }), let metadata = values as? [Any]
      {
        address = metadata.compactMap { $0 as? String }.contains { tk_address_label($0) }
      }
    }
    focus = field
    return true
  }

  // Never use a previous caret position. After a burst, AX may still
  // describe the empty field from before the first event was delivered.
  enum Caret {
    case unavailable, invalid
    case position(Int, Int)
  }

  // confirm(start) says whether the text before the caret still ends with
  // what tKey last delivered: nil when that cannot be read. A mismatch is
  // retried like a short caret, because a slow provider may lag behind.
  static func allowErase(
    _ erase: Int, inBar: Bool,
    read: () -> Caret, retry: (Int) -> Bool,
    confirm: (Int) -> Bool? = { _ in nil }
  ) -> Bool {
    guard erase > 0 else { return true }
    var mismatched = false
    for attempt in 0...3 {
      switch read() {
      case .unavailable:
        // Some editors never expose a range. A missing retry must not
        // override an earlier observation that deletion was unsafe.
        return attempt == 0
      case .invalid:
        return false
      case .position(let start, let length):
        guard start >= 0, start != NSNotFound, length >= 0,
          inBar || length == 0
        else { return false }
        if start >= erase {
          if let matches = confirm(start) {
            if matches { return true }
            mismatched = true
          } else if !mismatched {
            return true
          }
        }
        guard attempt < 3, retry(attempt) else { return false }
      }
    }
    return false
  }

  private func caret(_ field: AXUIElement, _ budget: AXBudget) -> Caret {
    var value: CFTypeRef?
    var result: AXError = .failure
    let success = budget.query(field) {
      result = AXUIElementCopyAttributeValue(field, "AXSelectedTextRange" as CFString, &value)
      return result
    }
    guard success else {
      return result == .attributeUnsupported || result == .noValue ? .unavailable : .invalid
    }
    guard let value, CFGetTypeID(value) == AXValueGetTypeID() else { return .invalid }
    var range = CFRange()
    guard AXValueGetValue(value as! AXValue, .cfRange, &range) else { return .invalid }
    return .position(range.location, range.length)
  }

  private func units(
    before start: Int, count: Int, in field: AXUIElement, _ budget: AXBudget
  ) -> [UInt16]? {
    guard count > 0, start >= count else { return nil }
    var range = CFRange(location: start - count, length: count)
    guard let parameter = AXValueCreate(.cfRange, &range) else { return nil }
    var value: CFTypeRef?
    let success = budget.query(field) {
      value = nil
      return AXUIElementCopyParameterizedAttributeValue(
        field, "AXStringForRange" as CFString, parameter, &value)
    }
    guard success, let text = value as? String else { return nil }
    let units = Array(text.utf16)
    return units.count == count ? units : nil
  }

  // Composed or surrogate units can be normalized by the target, so only
  // plain units are compared.
  static func comparable(_ unit: UInt16?) -> UInt16? {
    guard let unit, !(0x300...0x36f).contains(unit), !(0xd800...0xdfff).contains(unit)
    else { return nil }
    return unit
  }

  struct DeliveredSuffix {
    private var plain: [UInt16] = []

    mutating func clear() { plain.removeAll(keepingCapacity: true) }

    mutating func record(_ unit: UInt16) {
      guard Input.comparable(unit) != nil else {
        clear()
        return
      }
      if plain.count == Int(TK_CAPACITY) { plain.removeFirst() }
      plain.append(unit)
    }

    mutating func replace(erase: Int, with text: ArraySlice<UInt16>) {
      plain.removeLast(min(erase, plain.count))
      for unit in text { record(unit) }
    }

    func matches(erase: Int, read: (Int) -> [UInt16]?) -> Bool? {
      let expected = plain.suffix(erase)
      guard !expected.isEmpty, let actual = read(expected.count) else { return nil }
      return expected.elementsEqual(actual)
    }
  }

  private func stillFocused(_ budget: AXBudget, erase: Int32, inBar: Bool) -> Bool {
    guard let focus else { return false }
    func sameTarget() -> Bool {
      guard !IsSecureEventInputEnabled(),
        target(budget)?.processIdentifier == pid,
        let raw = readFocus(budget)
      else { return false }
      return CFEqual(focus, raw) || editor(raw, budget).map({ CFEqual(focus, $0) }) == true
    }
    guard sameTarget() else { return false }
    let safe = Self.allowErase(
      Int(erase), inBar: inBar,
      read: {
        caret(focus, budget)
      },
      retry: { attempt in
        // Only wait for a short caret, never a selection or changed field.
        let delay = Double(attempt + 1) * 0.001
        guard budget.canWait(delay) else { return false }
        Thread.sleep(forTimeInterval: delay)
        return sameTarget()
      },
      confirm: { start in
        delivered.matches(erase: Int(erase)) { count in
          units(before: start, count: count, in: focus, budget)
        }
      })
    guard safe, !IsSecureEventInputEnabled() else { return false }
    if searchPanel {
      return (budget.attribute(focus, "AXFocused") as? Bool) == true
    }
    return NSWorkspace.shared.frontmostApplication?.processIdentifier == pid
  }

  // A search panel can rewrite its field after our events were posted, for
  // example when results for the previous letters arrive late and select a
  // completion. The Backspaces are then lost and the old letter stays. Given
  // the field before the edit and what it holds afterwards, return the text
  // the edit should have produced when the field shows an under-erased copy.
  static func panelRepair(
    actual: [UInt16], before: [UInt16], start: Int, length: Int, erase: Int, text: [UInt16]
  ) -> [UInt16]? {
    func combining(_ units: ArraySlice<UInt16>) -> Bool {
      units.contains { (0x300...0x36f).contains($0) }
    }
    guard erase > 0, start >= erase, length >= 0, start + length <= before.count,
      !combining(before[(start - erase)..<start]), !combining(text[...])
    else { return nil }
    let tail = Array(before[(start + length)...])
    for kept in 0..<erase
    where actual == Array(before[..<(start - kept)]) + text + tail {
      return Array(before[..<(start - erase)]) + text + tail
    }
    return nil
  }

  // Deliver the last text through the original physical key. This keeps
  // its matching key-up and avoids a second, unrelated A press while
  // the physical A is still held. Address bars and macros keep their
  // original key sequence. Chromium hosts can truncate multi-unit keys.
  static func replace(
    _ event: CGEvent, units: ArraySlice<UInt16>, count: Int,
    direct: Bool, split: Bool, post: (CGEvent) -> Void
  ) -> Bool? {
    guard count >= 0, !units.isEmpty, units.count >= count else { return nil }
    let tail = direct ? (split ? 1 : count) : 0
    var batch: [CGEvent] = []
    var remaining = units.dropLast(tail)[...]
    while let unit = remaining.popFirst() {
      var cluster = [unit]
      if (0xd800...0xdbff).contains(unit), let low = remaining.first,
        (0xdc00...0xdfff).contains(low)
      {
        cluster.append(remaining.removeFirst())
      }
      let deleting = unit == 8
      let code =
        deleting
        ? kVK_Delete
        : (direct && split ? Int(event.getIntegerValueField(.keyboardEventKeycode)) : 0)
      for down in [true, false] {
        guard
          let key = CGEvent(
            keyboardEventSource: nil,
            virtualKey: CGKeyCode(clamping: code), keyDown: down)
        else { return nil }
        key.flags = []
        key.setIntegerValueField(.eventSourceUserData, value: tag)
        if !deleting {
          key.keyboardSetUnicodeString(stringLength: cluster.count, unicodeString: cluster)
        }
        batch.append(key)
      }
    }
    if direct {
      let text = Array(units.suffix(tail))
      event.keyboardSetUnicodeString(stringLength: text.count, unicodeString: text)
    }
    for key in batch { post(key) }
    return !direct
  }

  func modifierShortcut(_ type: CGEventType, code: Int, flags: CGEventFlags) -> Bool {
    guard hotkeys[hot].code == nil else { return false }
    let other =
      type != .flagsChanged
      || ![kVK_Control, kVK_RightControl, kVK_Shift, kVK_RightShift].contains(code)
      || !flags.intersection([.maskAlternate, .maskCommand, .maskSecondaryFn]).isEmpty
    return tk_ctrl_shift(flags.contains(.maskControl), flags.contains(.maskShift), other)
  }

  private func handle(_ proxy: CGEventTapProxy, _ type: CGEventType, _ event: CGEvent) -> Bool {
    if type == .tapDisabledByTimeout || type == .tapDisabledByUserInput {
      reset()
      if let tap { CGEvent.tapEnable(tap: tap, enable: true) }
      return false
    }
    if type == .keyUp && expandedEnter == nil { return false }
    let shortcut = hotkeys[hot]
    if type == .flagsChanged && shortcut.code != nil && macroKey != 2 { return false }
    if event.getIntegerValueField(.eventSourceUserData) == Self.tag { return false }
    let code = Int(event.getIntegerValueField(.keyboardEventKeycode))
    let modifiers = event.flags.intersection([
      .maskCommand, .maskControl, .maskAlternate, .maskShift,
    ])
    if IsSecureEventInputEnabled() {
      reset()
      return false
    }
    if type == .keyUp {
      guard expandedEnter == code else { return false }
      expandedEnter = nil
      return true
    }
    if modifierShortcut(type, code: code, flags: event.flags) { toggle() }
    let shiftSide = type == .flagsChanged && [kVK_Shift, kVK_RightShift].contains(code)
    let tapped = macroKey == 2 && shiftGesture.tap(
      side: shiftSide ? code : nil, down: modifiers.contains(.maskShift),
      solo: modifiers.subtracting(.maskShift).isEmpty && !event.flags.contains(.maskSecondaryFn))
    guard type == .keyDown || tapped else { return false }
    let isEnter = code == kVK_Return || code == kVK_ANSI_KeypadEnter
    let repeated = type == .keyDown && event.getIntegerValueField(.keyboardEventAutorepeat) != 0
    if isEnter {
      if repeated && expandedEnter == code { return true }
      expandedEnter = nil
    }
    let enter = isEnter && macroKey == 1 && modifiers.isEmpty && !event.flags.contains(.maskSecondaryFn)
    keyGeneration &+= 1
    if code == shortcut.code && modifiers == shortcut.flags {
      if event.getIntegerValueField(.keyboardEventAutorepeat) == 0 { toggle() }
      return true
    }

    if repeated && code != kVK_Delete {
      forget()
      return false
    }
    var special: UInt32?
    if extended && modifiers == .maskShift,
      let index = [kVK_F5, kVK_F6, kVK_F7, kVK_F8, kVK_F9, kVK_F10].firstIndex(of: code)
    {
      if index < 3 {
        reset()
        DispatchQueue.main.async { self.command(index) }
        return true
      }
      if vietnamese { special = UInt32(TK_RESTORE) + UInt32(index - 3) }
    }
    if !enabled {
      reset()
      return false
    }
    // A plain space must also terminate the word when an AX provider is slow.
    // Our local editor handles Space itself on this same thread.
    if code == kVK_Space && pid != getpid() && modifiers.subtracting(.maskShift).isEmpty
      && tk_plain_space()
    {
      delivered.record(32)
      return false
    }
    // Do not disturb the local test editor, which shares the thread-local
    // engine. Check Spotlight first because it may be above tKey itself.
    let budget = AXBudget()
    guard let app = target(budget) else {
      reset()
      return false
    }
    if pid != app.processIdentifier {
      reset()
      pid = app.processIdentifier
      searchPanel = app.bundleIdentifier == "com.apple.Spotlight"
      browser = browserIDs.contains(app.bundleIdentifier ?? "")
      codePointErase = Self.eraseByCodePoint(
        app.bundleIdentifier ?? "", electron: Self.isElectron(app.bundleURL))
    }
    if pid == getpid() { return false }
    if !modifiers.subtracting(.maskShift).isEmpty {
      reset()
      locationShortcut =
        browser && modifiers == .maskCommand && [kVK_ANSI_L, kVK_ANSI_T].contains(code)
      return false
    }
    var c: UniChar = 0
    var length = 0
    var command = special
    if enter { command = UInt32(TK_MACRO_ENTER) }
    if tapped { command = UInt32(TK_MACRO_SHIFT) }
    if command != nil {
      c = 0
    } else if code == kVK_Delete {
      c = 8
    } else if code == kVK_Space {
      c = 32
    } else {
      event.keyboardGetUnicodeString(
        maxStringLength: 1, actualStringLength: &length, unicodeString: &c)
      if length != 1 || c < 32 || c == 127 || event.flags.contains(.maskSecondaryFn)
        || (0xf700...0xf8ff).contains(c)
      {
        reset()
        return false
      }
    }
    // Finish the word before the next key, without blocking on the target
    // app. A matching expansion still goes through all focus checks below.
    if c == 32 && searchPanel {
      forget()
      return false
    }
    if code != kVK_Space && c == 32 && tk_plain_space() {
      delivered.record(32)
      return false
    }
    // Let the engine track visible separators after checking focus, so
    // deleting punctuation can reopen the word before it.
    guard updateFocus(budget) else {
      reset()
      return false
    }
    if code == kVK_Delete, let focus {
      // A selection or the last visible character can remove more than
      // one logical letter. Never let a stale prefix survive that edit.
      switch caret(focus, budget) {
      case .invalid:
        reset()
        return false
      case .position(let start, let length) where start <= 1 || length > 0:
        forget()
        return false
      default: break
      }
    }
    let inBar = address || locationShortcut
    // The address bar is a native text box, not web content: it removes a
    // whole letter even in a Chromium browser.
    tk_code_point_erase(Self.eraseByCodePoint(inBar: inBar, target: codePointErase))
    var out = [UInt16](repeating: 0, count: Int(TK_CAPACITY))
    var erase: Int32 = 0
    if special != nil && (inBar || searchPanel) {
      reset()
      return false
    }
    if searchPanel { tk_suppress_expansion() }
    let result = tk_key(command ?? UInt32(c), inBar, false, &erase, &out)
    if result == 0 && (enter || tapped) {
      if enter { reset() }
      return false
    }
    if enter { expandedEnter = code }
    if result == 0 && special != nil { return true }
    let n = result == TK_DELETE ? 0 : result
    if n == TK_CONSUMED {
      delivered.clear()
      return true
    }
    guard n > 0 || result == TK_DELETE else {
      if c == 8 { delivered.clear() } else { delivered.record(c) }
      return false
    }
    var seq = [UInt16](repeating: 0, count: 2 * Int(TK_CAPACITY) + 2)
    // A selected completion absorbs the first Backspace. Use the same
    // protection as an address bar, without changing browser preferences.
    let completion = inBar || searchPanel
    let total = tk_sequence(completion, erase, out, n, &seq)
    var repair: ([UInt16], Int, Int)?
    if searchPanel, erase > 0, let field = focus,
      let value = budget.attribute(field, "AXValue") as? String,
      case .position(let start, let length) = caret(field, budget)
    {
      repair = (Array(value.utf16), start, length)
    }
    guard total > 0, stillFocused(budget, erase: erase, inBar: completion) else {
      reset()
      return enter
    }
    let split =
      browser || app.bundleIdentifier == TeamsAccessibility.host
      || app.bundleIdentifier == "com.openai.codex"
    guard
      let consumed = Self.replace(
        event, units: seq.prefix(Int(total)), count: Int(n),
        direct: command == nil && c != 8 && c != 32 && !inBar && n <= 12
          && !out.prefix(Int(n)).contains(where: { (0xd800...0xdfff).contains($0) })
          && !event.flags.contains(.maskShift), split: split, post: { $0.tapPostEvent(proxy) })
    else {
      reset()
      return enter
    }
    delivered.replace(erase: Int(erase), with: out.prefix(Int(n)))
    if let field = focus, let (before, start, length) = repair {
      verifyPanel(
        field, generation: keyGeneration, before: before, start: start, length: length,
        erase: Int(erase), text: Array(out.prefix(Int(n))))
    }
    return consumed && !tapped
  }

  // An under-erased edit leaves the same tail to the right of the caret.
  // Skip delayed repairs if the user has since moved or selected text.
  static func repairCaret(
    _ caret: Caret, actualCount: Int, fixedCount: Int, tail: Int
  ) -> Int? {
    guard case .position(let start, 0) = caret, tail >= 0, tail <= fixedCount,
      start == actualCount - tail
    else { return nil }
    return fixedCount - tail
  }

  // Check shortly after the events were delivered, and again later, that the
  // panel did not undo the erase. Give up as soon as another key arrives.
  private func verifyPanel(
    _ field: AXUIElement, generation: Int, before: [UInt16], start: Int, length: Int,
    erase: Int, text: [UInt16]
  ) {
    for milliseconds in [40, 110] {
      DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(milliseconds)) {
        [weak self] in
        guard let self, self.keyGeneration == generation, self.focus.map({ CFEqual($0, field) }) == true
        else { return }
        let budget = AXBudget()
        guard !IsSecureEventInputEnabled(), self.searchPanel,
          self.target(budget)?.processIdentifier == self.pid,
          (budget.attribute(field, "AXFocused") as? Bool) == true,
          let value = budget.attribute(field, "AXValue") as? String,
          let fixed = Self.panelRepair(
            actual: Array(value.utf16), before: before, start: start, length: length,
            erase: erase, text: text),
          let location = Self.repairCaret(
            self.caret(field, budget), actualCount: value.utf16.count,
            fixedCount: fixed.count, tail: before.count - start - length)
        else { return }
        var range = CFRange(location: location, length: 0)
        guard
          AXUIElementSetAttributeValue(
            field, "AXValue" as CFString, String(decoding: fixed, as: UTF16.self) as CFString)
            == .success
        else { return }
        if let position = AXValueCreate(.cfRange, &range) {
          _ = AXUIElementSetAttributeValue(field, "AXSelectedTextRange" as CFString, position)
        }
      }
    }
  }
}
