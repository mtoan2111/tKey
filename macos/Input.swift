// SPDX-License-Identifier: GPL-2.0-or-later
import AppKit
import Carbon.HIToolbox

// One shared budget per key. An app may transiently report no focused
// element while redrawing. Never reuse the previous element on failure.
struct AXBudget {
  private let end: TimeInterval

  init(limit: TimeInterval = 0.045) {
    end = ProcessInfo.processInfo.systemUptime + limit
  }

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

// Applications whose Accessibility range edit does not work (the setter says
// "done" but the selection or the text never changes: ChatGPT, Chromium...).
// Learned while typing, so a new application needs no entry in any list: its
// edits use the verified key-event path from then on.
struct RangeTrust {
  private var distrusted = Set<String>()
  func trusts(_ key: String) -> Bool { !distrusted.contains(key) }
  mutating func distrust(_ key: String) { distrusted.insert(key) }
  // A bundle identifier when there is one; an application without one is
  // told apart by process so that one such application never taints the rest.
  static func key(bundle: String?, pid: pid_t) -> String {
    if let bundle, !bundle.isEmpty { return bundle }
    return "pid:\(pid)"
  }
}

final class Input {
  var hot = 0
  var routeChanged: () -> Void = {}
  var hasGames = false
  private(set) var gameMode: UInt8 = 0
  private(set) var chatting = false
  private var blockGameRepeat = false
  private var autoRecheck: TimeInterval = 0
  private var gamePID: pid_t = -1

  func selectGame(_ mode: UInt8) {
    let next: UInt8 = (1...3).contains(mode) ? mode : 0
    guard next != gameMode else { return }
    gameMode = next
    clearGame()
  }

  private func clearGame() {
    tk_game_reset()
    autoRecheck = 0
    chatting = false
    reset()
    routeChanged()
  }

  private func gameAllows(_ code: Int, _ flags: CGEventFlags, _ repeated: Bool) -> Bool {
    blockGameRepeat = false
    // macOS explicitly marks repeats. A new non-repeat down can repair
    // a release lost while the event tap was inactive.
    if !repeated {
      _ = tk_game_event(gameMode, UInt8(clamping: code), 0, true, false, false)
    }
    let enter = code == kVK_Return || code == kVK_ANSI_KeypadEnter
    let action: UInt8
    if enter && flags.subtracting(.maskShift).isEmpty { action = 1 }
    else if code == kVK_ANSI_T && flags.isEmpty { action = 2 }
    else if code == kVK_Escape && flags.subtracting(.maskShift).isEmpty { action = 3 }
    else { action = 0 }
    if action == 0 && (enter || code == kVK_Escape) {
      reset()
      return false
    }
    var editable = false
    if gameMode == 1 {
      // The application has not yet received this Escape.
      let now = ProcessInfo.processInfo.systemUptime
      if action == 3 { autoRecheck = now + 0.024 }
      if (repeated && !chatting) || now < autoRecheck {
        let result = tk_game_event(gameMode, UInt8(clamping: code), action, false, repeated, false)
        if result & 2 != 0 { chatting = false; reset(); routeChanged() }
        blockGameRepeat = result & 8 != 0
        return false
      }
      let budget = AXBudget(limit: 0.006)
      if gamePID > 0, let raw = asElement(budget.attribute(
        AXUIElementCreateApplication(gamePID), "AXFocusedUIElement")),
        let field = editor(raw, budget),
        let role = budget.attribute(field, "AXRole") as? String,
        role == "AXTextArea" || role == "AXTextField" {
        var writable = DarwinBoolean(false)
        editable = budget.query(field) {
          AXUIElementIsAttributeSettable(field, "AXValue" as CFString, &writable)
        } && writable.boolValue
      }
    }
    let result = tk_game_event(gameMode, UInt8(clamping: code), action, false, repeated, editable)
    blockGameRepeat = result & 8 != 0
    if result & 2 != 0 {
      chatting = result & 4 != 0
      reset()
      routeChanged()
    }
    return result & 1 != 0
  }

  var frontChanged: (String?) -> Void = { _ in }
  var command: (Int) -> Void = { _ in }
  var extended = false
  var macroKey = 0 { didSet { shiftGesture = ShiftGesture() } }
  private var shiftGesture = ShiftGesture()
  private var expandedEnter: Int?
  private var deferredToSource = false
  var vietnamese = true

  private var tap: CFMachPort?
  private var source: CFRunLoopSource?
  private var mouseMonitor: Any?
  private var activationMonitor: NSObjectProtocol?
  private var wakeMonitor: NSObjectProtocol?
  private var prepared: pid_t = -1
  private var teamsRefresh: TimeInterval = 0
  private var pid: pid_t = -1
  private var spotlight: NSRunningApplication?
  private var searchPanel = false
  private var browser = false
  private var traits = EditorTraits()
  private var locationShortcut = false
  private var address = false
  private var focus: AXUIElement?
  // One key after explicit navigation. Never retain text across events.
  private var caretMoved = false
  private var caretSource: AXUIElement?
  // Keep only the comparable suffix of our own recent output. Never cache
  // text read from the application, or carry it across a focus change.
  private var delivered = DeliveredSuffix()
  private var keyGeneration = 0
  private var rangeTrust = RangeTrust()
  private var providerID = ""
  private var appID = ""
  // True between the real Backspace press and its release.
  private var backspaceDown = false
  private var codePointErase = false
  private var needsVerifiedRange = false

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

  // The embedded editor can accept Backspace but interpret the rewritten
  // physical event as its original key. Never start that two-step edit there.
  // The ChatGPT desktop app is "com.openai.codex": it ignores an AXSelectedText
  // write, so a tone key would be dropped ("chaof" gave "chao"). It keeps the
  // split-key event path that worked in 0.3.8.
  static func requiresRangeEdit(_ identifier: String?) -> Bool {
    guard let id = identifier?.lowercased() else { return false }
    return ["com.openai.chat", "com.openai.chatgpt", "com.openai.atlas"]
      .contains { id == $0 || id.hasPrefix($0 + ".") }
  }

  static func isBrowser(_ id: String) -> Bool { browserIDs.contains(id) }

  // Replace text through the Accessibility range setter only where it is
  // known to work. Chromium browsers (Chrome, Edge, ...) acknowledge a write
  // to AXSelectedText without changing the text, so an edit there would
  // drop the key and reset the word: "dow" then "w" would give "do" + "ư".
  // They keep the verified event path. Apps that require a range edit
  // (ChatGPT, Atlas, Codex) are unchanged.
  static func rangeEdit(strict: Bool, browser: Bool, codePointErase: Bool) -> Bool {
    strict || (browser && !codePointErase)
  }

  // The setter answered "done" but the selection never moved: the application
  // does not honour range edits.
  static func rangeSetterIgnored(status: AXError, observed: Bool) -> Bool {
    status == .success && !observed
  }

  // The text write answered "done" but the text and the selection are still
  // the original ones, and stayed so on a second look.
  static func textWriteIgnored(selectionIntact: Bool, textUnchanged: Bool, laterUnchanged: Bool)
    -> Bool
  {
    selectionIntact && textUnchanged && laterUnchanged
  }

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

  // Preparation never holds an editor or its text. A cold provider may
  // appear after activation, or be replaced while the app stays in front.
  private var retryAfter: TimeInterval = 0
  private var retryDelay: TimeInterval = 0.5

  private func recoverProvider() {
    let now = ProcessInfo.processInfo.systemUptime
    guard now >= retryAfter, !IsSecureEventInputEnabled() else { return }
    retryAfter = now + retryDelay
    retryDelay = min(4, retryDelay * 2)
    let owner = pid
    DispatchQueue.main.async { [weak self] in
      guard let self, self.pid == owner,
        NSWorkspace.shared.frontmostApplication?.processIdentifier == owner else { return }
      self.prepareFrontApp(retry: true)
    }
  }

  private func prepareFrontApp(retry: Bool = false) {
    guard tap != nil, enabled, let app = NSWorkspace.shared.frontmostApplication,
      app.processIdentifier != getpid()
    else { return }
    let pid = app.processIdentifier
    let id = app.bundleIdentifier ?? ""
    let now = ProcessInfo.processInfo.systemUptime
    // The helper has a different process from the editor's owner.
    let refreshHelper = id == TeamsAccessibility.host && (prepared != pid || now >= teamsRefresh)
    guard retry || prepared != pid || refreshHelper else { return }
    if refreshHelper { teamsRefresh = now + 5 }
    if prepared != pid {
      retryDelay = 0.5
      retryAfter = now + retryDelay
    }
    prepared = pid
    let bundle = app.bundleURL
    DispatchQueue.global(qos: .userInitiated).async {
      if refreshHelper { TeamsAccessibility.prepare(app) }
      let target = AXUIElementCreateApplication(pid)
      guard AXUIElementSetMessagingTimeout(target, 0.15) == .success else { return }
      var role: CFTypeRef?
      _ = AXUIElementCopyAttributeValue(target, "AXRole" as CFString, &role)
      if let flag = Self.webFlag(id, electron: Self.isElectron(bundle)) {
        var enabled: CFTypeRef?
        if AXUIElementCopyAttributeValue(target, flag as CFString, &enabled) != .success
          || (enabled as? Bool) != true
        {
          let result = AXUIElementSetAttributeValue(target, flag as CFString, kCFBooleanTrue)
          if flag == "AXManualAccessibility" && result == .attributeUnsupported {
            _ = AXUIElementSetAttributeValue(
              target, "AXEnhancedUserInterface" as CFString, kCFBooleanTrue)
          }
        }
      }
      // Do not use the 15/30 ms per-key timeouts for cold initialization.
      // Prime only focus and role, including providers without a web flag.
      for delay in [0.0, 0.06, 0.18] {
        if delay > 0 { Thread.sleep(forTimeInterval: delay) }
        guard app.isActive, !app.isTerminated, !IsSecureEventInputEnabled() else { return }
        var raw: CFTypeRef?
        guard AXUIElementCopyAttributeValue(target, "AXFocusedUIElement" as CFString, &raw)
          == .success, let field = asElement(raw) else { continue }
        let budget = AXBudget(limit: 0.050)
        if let role = budget.attribute(field, "AXRole") as? String,
          Self.canCompose(role: role, subrole: nil, protectedInput: false)
        { return }
      }
    }
  }

  private func forget() {
    tk_reset()
    delivered.clear()
  }

  private func navigate(_ allowed: Bool) {
    pendingRange = nil
    let source = focus ?? caretSource
    reset()
    guard allowed, enabled, vietnamese, tk_hook_owns_input(), !IsSecureEventInputEnabled() else { return }
    caretMoved = true
    if let source {
      caretSource = source
      return
    }
    // After a reset there may be no known editor. Resolve its identity now,
    // never infer it from the contents of a later focused field.
    let generation = keyGeneration
    let budget = AXBudget(limit: 0.008)
    guard pid > 0, pid != getpid(), target(budget)?.processIdentifier == pid,
      let raw = readFocus(budget), let current = editor(raw, budget),
      generation == keyGeneration, budget.canWait(0), !IsSecureEventInputEnabled()
    else { return }
    caretSource = current
  }

  func reset() {
    keyGeneration &+= 1
    caretSource = nil
    caretMoved = false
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
    if let wakeMonitor { NSWorkspace.shared.notificationCenter.removeObserver(wakeMonitor) }
    wakeMonitor = nil
    activationMonitor = nil
    if gameMode != 0 { clearGame() }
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
          let swallowed = input.handle(proxy, type, event)
          return swallowed ? nil : Unmanaged.passUnretained(event)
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
    wakeMonitor = NSWorkspace.shared.notificationCenter.addObserver(
      forName: NSWorkspace.didWakeNotification, object: nil, queue: .main
    ) { [weak self] _ in
      guard let self else { return }
      self.gamePID = -1
      self.clearGame()
    }
    activationMonitor = NSWorkspace.shared.notificationCenter.addObserver(
      forName: NSWorkspace.didActivateApplicationNotification, object: nil, queue: .main
    ) { [weak self] notification in
      // A key may have already switched to this process before AppKit
      // delivers its activation notification. Keep that first syllable.
      let active =
        notification.userInfo?[NSWorkspace.applicationUserInfoKey] as? NSRunningApplication
      if active?.processIdentifier != self?.pid { self?.reset() }
      // A previous activation may have ended before the provider was ready.
      self?.prepared = -1
      self?.teamsRefresh = 0
      self?.prepareFrontApp()
      if self?.gamePID != active?.processIdentifier {
        self?.gamePID = active?.processIdentifier ?? -1
        if self?.gameMode != 0 { self?.clearGame() }
      }
      self?.frontChanged(active?.bundleIdentifier)
    }
    prepareFrontApp()
    mouseMonitor = NSEvent.addGlobalMonitorForEvents(matching: [
      .leftMouseDown, .rightMouseDown, .otherMouseDown,
    ]) { [weak self] event in
      guard let self else { return }
      if self.gameMode != 0 && !self.chatting && self.pendingRange == nil { return }
      self.navigate(event.type == .leftMouseDown && event.clickCount == 1)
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

  struct EditorTraits {
    var role = ""
    var suggestions = false
    var contentEditable = false

    func trustKey(_ provider: String) -> String {
      provider + "/" + role + (contentEditable ? "/rich" : "/plain")
    }

    // A popup is not an address bar. Do not insert a temporary space, which
    // can accept a completion, close a picker or commit a chat mention.
    func batchTone(_ tone: Bool, correction: Bool) -> Bool {
      suggestions && tone && !correction
    }
  }

  private static let editorKeys = [
    "AXRole", "AXSubrole", "AXEditable", "AXContentEditable",
    "AXEditableAncestor", "AXHighestEditableAncestor", "AXProtectedContent",
  ]
  private static let typingKeys = editorKeys + ["AXAutocompleteValue", "AXHasPopup"]

  private enum FocusGap { case picker, protectedField }

  // Rich editors can focus a transient child. Use its verified editable
  // ancestor for both composition and the final target check.
  private func editor(
    _ field: AXUIElement, _ budget: AXBudget, follow: Bool = true,
    describe: ((EditorTraits) -> Void)? = nil, gap: ((FocusGap) -> Void)? = nil
  ) -> AXUIElement? {
    let keys = describe == nil ? Self.editorKeys : Self.typingKeys
    var raw: CFArray?
    guard
      budget.query(
        field,
        {
          AXUIElementCopyMultipleAttributeValues(field, keys as CFArray, [], &raw)
        }), let values = raw as? [Any], values.count == keys.count,
      let role = values[0] as? String,
      !IsSecureEventInputEnabled()
    else { return nil }
    let subrole = values[1] as? String
    if (values[6] as? Bool) == true || subrole == "AXSecureTextField" || subrole == "AXPasswordField" {
      gap?(.protectedField)
      return nil
    }
    // A popup may receive focus before the editor ever advertises it.
    if gap != nil, ["AXRow", "AXList", "AXListBox", "AXMenu", "AXMenuItem", "AXOption"]
      .contains(role) {
      gap?(.picker)
    }
    let parent = asElement(values[4]) ?? asElement(values[5])
    let editable =
      (values[2] as? Bool) == true || (values[3] as? Bool) == true
      || parent.map({ CFEqual(field, $0) }) == true
    func accepted() -> AXUIElement {
      if let describe {
        describe(EditorTraits(
          role: role, suggestions: Self.hasSuggestions(
            role: role, autocomplete: values[7] as? String, popup: (values[8] as? Bool) == true),
          contentEditable: (values[3] as? Bool) == true))
      }
      return field
    }
    if Self.canCompose(role: role, subrole: subrole, protectedInput: false, editable: editable) {
      return accepted()
    }
    if follow, let parent, !CFEqual(field, parent) {
      return editor(parent, budget, follow: false, describe: describe, gap: gap)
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
    return accepted()
  }

  static func hasSuggestions(role: String?, autocomplete: String?, popup: Bool) -> Bool {
    role == "AXComboBox" || popup || ["inline", "list", "both"].contains(autocomplete ?? "")
  }

  private func updateFocus(_ budget: AXBudget) -> Bool {
    let generation = keyGeneration
    var current = EditorTraits()
    var gap: FocusGap?
    func resolve(_ raw: AXUIElement?) -> AXUIElement? {
      guard let raw else { return nil }
      return editor(raw, budget, describe: { current = $0 }, gap: { gap = $0 })
    }
    let raw = readFocus(budget)
    var resolved = resolve(raw)
    // Any editor can temporarily report no focus while showing suggestions.
    // Never infer the target from the old field or from matching text.
    if resolved == nil, gap != .protectedField,
      raw == nil || focus == nil || traits.suggestions || gap == .picker,
      !IsSecureEventInputEnabled(), budget.canWait(0.002)
    {
      Thread.sleep(forTimeInterval: 0.002)
      guard generation == keyGeneration, target(budget)?.processIdentifier == pid,
        !IsSecureEventInputEnabled()
      else { return false }
      resolved = resolve(readFocus(budget))
    }
    guard let field = resolved, generation == keyGeneration else { return false }
    if searchPanel && (budget.attribute(field, "AXFocused") as? Bool) != true { return false }
    // The row can be the only popup hint. Apply it to this event only,
    // and never transfer its suggestion state to an unrelated editor.
    if gap == .picker, let focus, CFEqual(field, focus) { current.suggestions = true }
    // A picker can open after the first key with no change of AX identity.
    if current.role != traits.role || current.contentEditable != traits.contentEditable
      || focus == nil
    {
      appID = current.trustKey(providerID)
    }
    traits = current
    if let focus, CFEqual(field, focus) { return true }
    if focus != nil {
      pendingRange = nil
      forget()
      locationShortcut = false
    }
    address = false
    if !searchPanel {
      let keys = ["AXIdentifier", "AXDescription", "AXPlaceholderValue", "AXTitle"]
      var values: CFArray?
      if budget.query(
        field,
        {
          AXUIElementCopyMultipleAttributeValues(field, keys as CFArray, [], &values)
        }), let metadata = values as? [Any], metadata.count == keys.count
      {
        address = metadata.compactMap { $0 as? String }.contains {
          tk_address_label($0)
            || (locationShortcut && ["url", "address", "địa chỉ"].contains($0.lowercased()))
        }
      }
    }
    guard generation == keyGeneration, !IsSecureEventInputEnabled() else { return false }
    locationShortcut = false
    focus = field
    return true
  }

  // Never use a previous caret position. After a burst, AX may still
  // describe the empty field from before the first event was delivered.
  enum Caret {
    case unavailable, invalid
    case position(Int, Int)
  }

  // Probe fast completions earlier. The five waits still total 12 ms.
  static func settleDelay(_ attempt: Int) -> TimeInterval {
    switch attempt {
    case 0: return 0.0005
    case 1: return 0.0015
    case 2: return 0.002
    case 3: return 0.003
    default: return 0.005
    }
  }

  // confirm(start) says whether the text before the caret still ends with
  // what tKey last delivered: nil when that cannot be read. A mismatch is
  // retried like a short caret, because a slow provider may lag behind.
  static func allowErase(
    _ erase: Int, inBar: Bool, requireMatch: Bool = false,
    settling: Bool = false, read: () -> Caret, retry: (Int) -> Bool,
    confirm: (Int) -> Bool? = { _ in nil }
  ) -> Bool {
    guard erase > 0 else { return true }
    var mismatched = false
    let retries = settling ? 5 : 3
    var selectionStart: Int?
    for attempt in 0...retries {
      switch read() {
      case .unavailable:
        // Some editors never expose a range. A missing retry must not
        // override an earlier observation that deletion was unsafe.
        return attempt == 0 && !requireMatch
      case .invalid:
        return false
      case .position(let start, let length):
        guard start >= 0, start != NSNotFound, length >= 0,
          selectionStart == nil || selectionStart == start
        else { return false }
        if !inBar && length > 0 {
          // Never delete a selection. A transient suggestion may disappear
          // by itself. Require positive suffix evidence on both sides.
          guard settling, start >= erase, confirm(start) == true else { return false }
          selectionStart = start
        } else if start >= erase {
          if let matches = confirm(start) {
            if matches { return true }
            mismatched = true
          } else if !mismatched && !requireMatch && selectionStart == nil {
            return true
          }
        }
        guard attempt < retries, retry(attempt) else { return false }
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

    // A Backspace with no observable selection is a prediction, never
    // permission for a later destructive edit in an unreadable control.
    private(set) var uncertain = false

    mutating func clear() {
      uncertain = false
      plain.removeAll(keepingCapacity: true)
    }

    mutating func record(_ unit: UInt16) {
      if unit <= 32 { uncertain = false }
      guard Input.comparable(unit) != nil else {
        clear()
        return
      }
      if plain.count == Int(TK_CAPACITY) { plain.removeFirst() }
      plain.append(unit)
    }

    // Preserve evidence of the surviving word after an ordinary ASCII
    // deletion. The next replacement still has to match the actual field.
    mutating func backspace(singleLetter: Bool, missingRange: Bool) {
      guard singleLetter, let last = plain.last,
        (65...90).contains(last) || (97...122).contains(last)
      else { clear(); return }
      plain.removeLast()
      uncertain = !plain.isEmpty && (uncertain || missingRange)
    }

    mutating func replace(erase: Int, with text: ArraySlice<UInt16>) {
      if erase > 0 { uncertain = false }
      plain.removeLast(min(erase, plain.count))
      for unit in text { record(unit) }
    }

    func matches(erase: Int, full: Bool = false, read: (Int) -> [UInt16]?) -> Bool? {
      if full && plain.count < erase { return nil }
      let expected = plain.suffix(erase)
      guard !expected.isEmpty, let actual = read(expected.count) else { return nil }
      return expected.elementsEqual(actual)
    }
  }

  // AXStringForRange is deliberately bounded. A failed read, a selected
  // range or an unverified end of document must leave the key untouched.
  private func correctTone(
    _ code: UInt32, _ field: AXUIElement, _ budget: AXBudget,
    _ out: inout [UInt16], verify: inout (() -> Bool)?
  ) -> Int32 {
    let generation = keyGeneration
    guard case .position(let pos, 0) = caret(field, budget),
      pos > 0, pos != NSNotFound
    else { return 0 }
    let capacity = Int(TK_CARET_BUFFER)
    let left = min(pos, capacity - 2)
    func read(_ buffer: UnsafeMutableBufferPointer<UInt16>) -> Bool {
      guard !IsSecureEventInputEnabled(),
        let total = (budget.attribute(field, "AXNumberOfCharacters") as? NSNumber)?.intValue,
        total >= pos, total != NSNotFound
      else { return false }
      let count = left + (total > pos ? 1 : 0)
      var range = CFRange(location: pos - left, length: count)
      guard let parameter = AXValueCreate(.cfRange, &range) else { return false }
      var value: CFTypeRef?
      guard budget.query(field, {
        value = nil
        return AXUIElementCopyParameterizedAttributeValue(
          field, "AXStringForRange" as CFString, parameter, &value)
      }), let text = value as? NSString, text.length == count,
        let base = buffer.baseAddress
      else { return false }
      buffer[left] = 0
      text.getCharacters(base, range: NSRange(location: 0, length: count))
      return (count == left || buffer[left] != 0)
    }
    return withUnsafeTemporaryAllocation(of: UInt16.self, capacity: capacity) { context in
      guard read(context) else { return 0 }
      let n = tk_reaccent(code, context.baseAddress, left, context[left], &out)
      guard n > 0, stillFocused(budget, erase: 0, inBar: false) else { return 0 }
      return withUnsafeTemporaryAllocation(of: UInt16.self, capacity: capacity) { check in
        guard read(check), context.prefix(left + 1).elementsEqual(check.prefix(left + 1)),
          case .position(pos, 0) = caret(field, budget),
          stillFocused(budget, erase: 0, inBar: false), budget.canWait(0)
        else { return 0 }
        // The app can change the selection while CGEvents are being built.
        // Keep only this key's bounded context until the batch is ready.
        let expected = Array(context.prefix(left + 1))
        verify = { [self] in
          guard generation == keyGeneration, budget.canWait(0),
            stillFocused(budget, erase: 0, inBar: false),
            let current = editor(field, budget), CFEqual(field, current),
            case .position(pos, 0) = caret(field, budget)
          else { return false }
          return withUnsafeTemporaryAllocation(of: UInt16.self, capacity: capacity) { final in
            guard read(final), expected.elementsEqual(final.prefix(left + 1)),
              case .position(pos, 0) = caret(field, budget),
              stillFocused(budget, erase: 0, inBar: false)
            else { return false }
            return generation == keyGeneration && budget.canWait(0)
          }
        }
        return n
      }
    }
  }

  // An editor can reject a caret change while it is losing focus.
  // Keep only this edit’s short original suffix and any keys waiting for it.
  private struct PendingRange {
    let field: AXUIElement
    let start: Int
    let count: Int
    let expires: TimeInterval
    var lateUntil: TimeInterval = 0
    // Text before the caret when the delayed selection was requested.
    var original: [UInt16] = []
    var cancellationSent = false
    // Only for a timed-out selection, before any text write or fallback.
    var unsent: [UInt16] = []
    var editUntil: TimeInterval = 0
    // Printable keys typed while the delayed selection may still arrive.
    // Inserted once, in order, after the field is verified again.
    var lateUnits: [UInt16] = []
  }
  private var pendingRange: PendingRange?

  private enum LateKey {
    case printable(UInt16)
    case delete
    case other
  }

  private func restoreRange(
    _ range: PendingRange, generation: Int, onMatch: () -> Void
  ) -> Bool {
    let budget = AXBudget(limit: 0.008)
    let field = range.field
    guard generation == keyGeneration, !IsSecureEventInputEnabled(),
      let original = editor(field, budget), CFEqual(field, original),
      case .position(let start, let length) = caret(field, budget)
    else { return false }
    // An unrelated selection belongs to the application or the user.
    guard start == range.start, length == range.count else { return true }
    onMatch()
    var insertion = CFRange(location: start + length, length: 0)
    guard let collapsed = AXValueCreate(.cfRange, &insertion),
      generation == keyGeneration, !IsSecureEventInputEnabled(), budget.canWait(0)
    else { return false }
    let result = AXUIElementSetAttributeValue(field, "AXSelectedTextRange" as CFString, collapsed)
    guard result == .success, case .position(let pos, let count) = caret(field, budget)
    else { return false }
    return pos != start || count != length
  }

  private func holdKey(
    _ range: PendingRange, _ key: LateKey, _ now: TimeInterval, _ budget: AXBudget, selected: Bool
  ) -> Bool {
    let field = range.field
    var held = range
    switch key {
    case .printable(let unit):
      // Lifetime is bounded by the pending edit, not a character count.
      held.lateUnits.append(unit)
      // Keep accepting while keys are still held, so a check that has
      // not finished cannot drop them. Never past the guard itself.
      held.lateUntil = min(range.expires, max(held.lateUntil, now + 0.15))
    case .delete:
      if held.lateUnits.isEmpty {
        // With a one-unit range, Backspace removes the same vowel
        // whether or not the selection lands. Wider ranges stay guarded.
        if range.count == 1 {
          pendingRange = held
          return false
        }
      } else {
        held.lateUnits.removeLast()
      }
    case .other:
      // Enter or another command with nothing held belongs to the app,
      // but only in a single-line field where it cannot replace text.
      if held.lateUnits.isEmpty,
        budget.attribute(field, "AXRole") as? String == "AXTextField" {
        pendingRange = held
        return false
      }
      // Never let a command overtake characters that are still held.
    }
    pendingRange = held
    reset()
    if selected && held.lateUnits.isEmpty {
      // Backspace removed the last held key. Also retire our selection.
      if restoreRange(held, generation: keyGeneration, onMatch: {}) { pendingRange = nil }
    } else if !held.lateUnits.isEmpty {
      let generation = keyGeneration
      if selected {
        finishLateKey(generation: generation)
        return true
      }
      DispatchQueue.main.asyncAfter(deadline: .now() + 0.008) { [weak self] in
        self?.finishLateKey(generation: generation)
      }
    }
    return true
  }

  // Run before forwarding the next ordinary key, including Space. No
  // additional AX queries on the normal path. Never focus the old field.
  private func protectSelection(onLate: () -> LateKey = { .other }) -> Bool {
    guard let range = pendingRange else { return false }
    let now = ProcessInfo.processInfo.systemUptime
    // Make a final verified recovery attempt on the first key after expiry.
    // Never touch an old selection long after the field was left.
    guard now < range.expires + 1 else { pendingRange = nil; return false }
    let budget = AXBudget(limit: 0.008)
    guard !IsSecureEventInputEnabled(), target(budget)?.processIdentifier == pid,
      let raw = readFocus(budget), let field = editor(raw, budget)
    else { return false }
    guard CFEqual(field, range.field) else {
      // A different editor cannot claim keys or selection requests from the old one.
      pendingRange = nil
      reset()
      return false
    }
    pendingRange = nil
    // A new key may beat the timer after the selection lands. Keep the
    // complete batch together and let only finishLateKey collapse and write.
    if !range.lateUnits.isEmpty && now < range.expires {
      guard enabled, tk_hook_owns_input(),
        case .position(let at, let length) = caret(field, budget)
      else { return false }
      let selected = at == range.start && length == range.count
      guard selected || (at == range.start + range.count && length == 0) else { return false }
      return holdKey(range, onLate(), now, budget, selected: selected)
    }
    if !range.unsent.isEmpty, now < range.editUntil,
      case .position(range.start, range.count) = caret(field, budget),
      case .printable(let unit) = onLate() {
      return holdKey(range, .printable(unit), now, budget, selected: true)
    }
    var matched = false
    if restoreRange(range, generation: keyGeneration, onMatch: { matched = true }) {
      if !matched && now < range.lateUntil {
        // An unchanged insertion point is not an acknowledgement. An
        // application can still apply the old selection before this key.
        if case .position(let position, let length) = caret(field, budget) {
          if position == range.start && length == range.count {
            if restoreRange(range, generation: keyGeneration, onMatch: {}) { return false }
          } else if position != range.start + range.count || length != 0 {
            return false
          }
        }
        return holdKey(range, onLate(), now, budget, selected: false)
      }
      return false
    }
    guard now < range.expires, !IsSecureEventInputEnabled(),
      let current = readFocus(budget), let owner = editor(current, budget),
      CFEqual(owner, range.field)
    else { return false }
    if case .position(let start, let length) = caret(field, budget),
      start != range.start || length != range.count { return false }
    pendingRange = range
    reset()
    return true
  }

  // Never replay an attempted text write or a command.
  // Allow a key accepted near the 150 ms cutoff to finish its three checks.
  // Do not replay input into another app, another selection or a later edit.
  private func finishLateKey(generation: Int, attempt: Int = 0) {
    guard let range = pendingRange, range.lateUntil > 0, !range.lateUnits.isEmpty,
      generation == keyGeneration, enabled, !IsSecureEventInputEnabled(),
      tk_hook_owns_input(), ProcessInfo.processInfo.systemUptime < range.lateUntil + 0.080
    else { return }
    let budget = AXBudget(limit: 0.012)
    let field = range.field
    func current() -> Bool {
      guard generation == keyGeneration, !IsSecureEventInputEnabled(),
        target(budget)?.processIdentifier == pid, let raw = readFocus(budget),
        let focused = editor(raw, budget), CFEqual(focused, field)
      else { return false }
      return generation == keyGeneration && budget.canWait(0)
    }
    guard current(), case .position(let start, let length) = caret(field, budget) else { return }
    let end = range.start + range.count
    if start == end && length == 0 {
      // No positive evidence that the delayed selection arrived.
      if attempt < 2 {
        DispatchQueue.main.asyncAfter(deadline: .now() + (attempt == 0 ? 0.016 : 0.040)) { [weak self] in
          self?.finishLateKey(generation: generation, attempt: attempt + 1)
        }
        return
      }
      // The caret-only cancellation can land behind the selection, which
      // leaves the original caret. On the last check, insert the held keys
      // only if the text before the caret is still exactly the original.
      guard range.cancellationSent, !range.original.isEmpty, current(),
        units(before: end, count: range.count, in: field, budget) == range.original,
        current(), case .position(end, 0) = caret(field, budget), budget.canWait(0),
        generation == keyGeneration, tk_hook_owns_input(), !IsSecureEventInputEnabled()
      else { return }
      // Keep guarding the vowel: the delayed selection may still land.
      // The insertion is after the range, so its offsets stay valid.
      var kept = range
      kept.lateUnits = []
      kept.unsent = []
      kept.lateUntil = 0
      pendingRange = kept
      _ = AXUIElementSetAttributeValue(field, "AXSelectedText" as CFString,
        String(decoding: range.lateUnits, as: UTF16.self) as CFString)
      return
    }
    guard start == range.start && length == range.count && current(),
      !range.original.isEmpty,
      units(before: end, count: range.count, in: field, budget) == range.original,
      current(), case .position(start, length) = caret(field, budget)
    else { return }
    // Only the selection timed out. The replacement was never dispatched.
    // Commit it and the following keys in one edit of the verified range.
    if !range.unsent.isEmpty, ProcessInfo.processInfo.systemUptime < range.editUntil {
      let text = String(decoding: range.unsent + range.lateUnits, as: UTF16.self)
      guard current(), case .position(start, length) = caret(field, budget),
        units(before: end, count: range.count, in: field, budget) == range.original,
        current(), case .position(start, length) = caret(field, budget),
        generation == keyGeneration, tk_hook_owns_input(), !IsSecureEventInputEnabled()
      else { return }
      pendingRange = nil
      _ = AXUIElementSetAttributeValue(field, "AXSelectedText" as CFString, text as CFString)
      return
    }
    var matched = false
    guard restoreRange(range, generation: generation, onMatch: { matched = true }), matched,
      current(), case .position(end, 0) = caret(field, budget),
      current(), case .position(end, 0) = caret(field, budget), budget.canWait(0),
      generation == keyGeneration, tk_hook_owns_input(), !IsSecureEventInputEnabled()
    else { return }
    pendingRange = nil
    _ = AXUIElementSetAttributeValue(field, "AXSelectedText" as CFString,
      String(decoding: range.lateUnits, as: UTF16.self) as CFString)
  }

  // Setting the selected text is one edit addressed to one accessible
  // element. A write that timed out may still have taken effect. Unlike
  // the read-only AX queries above it must never be retried.
  private func replaceRange(
    in field: AXUIElement, budget: AXBudget, text: ArraySlice<UInt16>,
    replacing: Int? = nil, web: Bool = false, requireSuffix: Bool = false,
    verify: () -> Bool
  ) -> Bool? {
    // A repeated Telex shape key can restore multiple plain letters.
    // The selected source and the committed output need not be the same size.
    let count = replacing ?? text.count
    guard !text.isEmpty, text.count <= 12, (web || (!browser && !codePointErase)), !searchPanel,
      count > 0, count <= 12, rangeTrust.trusts(appID), budget.canWait(0.006),
      let role = budget.attribute(field, "AXRole") as? String,
      role == "AXTextArea" || role == "AXTextField"
    else { return nil }
    let rangeKey = "AXSelectedTextRange" as CFString
    let textKey = "AXSelectedText" as CFString
    for key in [rangeKey, textKey] {
      var writable = DarwinBoolean(false)
      guard budget.query(field, {
        AXUIElementIsAttributeSettable(field, key, &writable)
      }), writable.boolValue else { return nil }
    }
    let generation = keyGeneration
    func sameEditor() -> Bool {
      guard generation == keyGeneration, budget.canWait(0),
        !IsSecureEventInputEnabled(), let focus, CFEqual(focus, field),
        let current = editor(field, budget), CFEqual(field, current),
        stillFocused(budget, erase: 0, inBar: false)
      else { return false }
      return generation == keyGeneration && budget.canWait(0)
    }
    guard sameEditor(), case .position(let pos, 0) = caret(field, budget),
      pos >= count, pos != NSNotFound, !IsSecureEventInputEnabled()
    else { return false }
    // An otherwise writable editor may not offer AXStringForRange. No
    // selection was made yet, so the verified event path remains available.
    guard let original = units(before: pos, count: count, in: field, budget)
    else { return nil }
    let matches = delivered.matches(erase: count, full: requireSuffix, read: { Array(original.suffix($0)) })
    if matches == false || (requireSuffix && matches != true) {
      return false
    }
    let start = pos - count
    guard start < Int.max - text.count else { return false }
    let end = start + text.count
    var selection = CFRange(location: start, length: count)
    guard let selected = AXValueCreate(.cfRange, &selection)
    else { return false }
    func selectedHere() -> Bool {
      guard case .position(start, count) = caret(field, budget) else { return false }
      return true
    }
    func collapseOurs(mayArriveLate: Bool = false, unsent: Bool = false) -> Bool {
      var range = PendingRange(field: field, start: start, count: count,
        expires: ProcessInfo.processInfo.systemUptime + 2)
      var matched = false
      let restored = restoreRange(range, generation: generation, onMatch: { matched = true })
      if mayArriveLate && !matched {
        range.original = original
        // Order a single caret-only cancellation behind the delayed request.
        // A different caret, changed text or focus belongs to the user.
        // Retain a short guard even on success: some providers queue both.
        if sameEditor(), case .position(pos, 0) = caret(field, budget),
          units(before: pos, count: count, in: field, budget) == original,
          sameEditor(), case .position(pos, 0) = caret(field, budget), budget.canWait(0) {
          var insertion = CFRange(location: pos, length: 0)
          if let point = AXValueCreate(.cfRange, &insertion) {
            _ = AXUIElementSetAttributeValue(field, rangeKey, point)
            // Only a sent cancellation explains an unchanged caret later.
            range.cancellationSent = true
          }
        }
        range.lateUntil = ProcessInfo.processInfo.systemUptime + 0.15
        if unsent, count == text.count,
          delivered.matches(erase: count, full: true, read: { Array(original.suffix($0)) }) == true {
          range.unsent = Array(text)
          range.editUntil = range.lateUntil
        }
        pendingRange = range
      } else if !restored { pendingRange = range }
      return restored
    }
    let replacement = String(decoding: text, as: UTF16.self) as CFString
    guard verify(), budget.canWait(0.004),
      case .position(pos, 0) = caret(field, budget), sameEditor()
    else { return false }
    let status = AXUIElementSetAttributeValue(field, rangeKey, selected)
    // A provider can acknowledge the setter while still reporting the
    // previous insertion point. Poll only reads, only at that exact point.
    var observed = false
    if status == .success {
      for delay in [0.0, 0.0005, 0.001, 0.002] {
        guard budget.canWait(delay + 0.001) else { break }
        if delay > 0 { Thread.sleep(forTimeInterval: delay) }
        guard sameEditor(), case .position(let at, let size) = caret(field, budget) else { break }
        if at == start && size == count { observed = true; break }
        if at != pos || size != 0 { break }
      }
    }
    // No text write has been attempted. Do not treat a different field
    // as a failed setter, even if both fields contain the same text.
    func changedEditor() -> Bool {
      guard generation == keyGeneration, target(budget)?.processIdentifier == pid,
        let raw = readFocus(budget), let other = editor(raw, budget)
      else { return false }
      return !CFEqual(other, field)
    }
    if !observed && changedEditor() {
      pendingRange = nil
      reset()
      return false
    }
    if Self.rangeSetterIgnored(status: status, observed: observed) {
      // Acknowledged but the selection never appeared: this application does
      // not honour the setter. Cancel any late selection, remember it, and let
      // the key-event path make this edit instead of dropping the key.
      _ = collapseOurs(mayArriveLate: true)
      rangeTrust.distrust(appID)
      return nil
    }
    if !observed && status == .cannotComplete {
      _ = collapseOurs(mayArriveLate: true, unsent: true)
      reset()
      return true
    }
    if observed, sameEditor(), selectedHere(),
      units(before: pos, count: count, in: field, budget) == original,
      selectedHere(), sameEditor(), selectedHere(), budget.canWait(0)
    {
      let write = AXUIElementSetAttributeValue(field, textKey, replacement)
      if write == .success {
        // A host may have changed the selection inside its setter.
        // Never replay the write or carry a stale suffix to the next key.
        guard sameEditor(), case .position(end, 0) = caret(field, budget),
          let actual = units(before: end, count: text.count, in: field, budget),
          actual.elementsEqual(text)
        else {
          // A provider can report success but leave our old selection
          // intact. Collapse only that exact range before the next key.
          // Never write text a second time after a successful dispatch,
          // unless a second look still shows the original text: then the
          // write was ignored and the key-event path makes this edit.
          let intact = sameEditor() && selectedHere()
          let unchanged = intact && units(before: pos, count: count, in: field, budget) == original
          Thread.sleep(forTimeInterval: 0.002)
          let later = unchanged && sameEditor() && selectedHere()
            && units(before: pos, count: count, in: field, budget) == original
          _ = collapseOurs()
          if Self.textWriteIgnored(selectionIntact: intact, textUnchanged: unchanged, laterUnchanged: later) {
            rangeTrust.distrust(appID)
            return nil
          }
          reset()
          return true
        }
        return true
      }
      // A provider can commit the replacement and still return failure.
      // Only forward the original key on positive evidence of refusal:
      // same selected range and unchanged source, including after cleanup.
      let refused = write != .cannotComplete && sameEditor() && selectedHere()
        && units(before: pos, count: count, in: field, budget) == original
        && sameEditor() && selectedHere()
      let restored = collapseOurs()
      if refused, restored, sameEditor(), case .position(pos, 0) = caret(field, budget),
        units(before: pos, count: count, in: field, budget) == original, sameEditor() {
        return false
      }
      reset()
      return true
    }
    if changedEditor() {
      pendingRange = nil
      reset()
      return false
    }
    // Never forward into a selection left by this request or by a
    // completion. Rollback changes only the caret, not the field's text.
    let restored = collapseOurs()
    if !restored && (status == .success || status == .cannotComplete) {
      reset()
      return true
    }
    guard status != .cannotComplete, case .position(pos, 0) = caret(field, budget),
      sameEditor()
    else { reset(); return true }
    return false
  }

  private func stillFocused(
    _ budget: AXBudget, erase: Int32, inBar: Bool, verifyEnd: Bool = false
  ) -> Bool {
    guard let focus else { return false }
    func sameTarget(afterWait: Bool = false) -> Bool {
      guard !IsSecureEventInputEnabled(),
        target(budget)?.processIdentifier == pid,
        let raw = readFocus(budget)
      else { return false }
      if !afterWait && CFEqual(focus, raw) { return true }
      return editor(raw, budget).map { CFEqual(focus, $0) } == true
    }
    guard sameTarget() else { return false }
    let settling = !inBar
    var selected = false
    var observed: Caret = .unavailable
    let safe = Self.allowErase(
      Int(erase), inBar: inBar, requireMatch: delivered.uncertain && !inBar,
      settling: settling, read: {
        let range = caret(focus, budget)
        observed = range
        if case .position(_, let length) = range, length > 0 { selected = true }
        return range
      },
      retry: { attempt in
        // Share the original key deadline, including the final preflight.
        let delay = Self.settleDelay(attempt)
        guard budget.canWait(delay) else { return false }
        Thread.sleep(forTimeInterval: delay)
        return sameTarget(afterWait: true)
      },
      confirm: { start in
        let match = delivered.matches(erase: Int(erase), full: selected) { count in
          units(before: start, count: count, in: focus, budget)
        }
        // A selected tail is only a completion if our prefix still matches.
        return selected && inBar ? match == true : match
      })
    guard safe, !IsSecureEventInputEnabled() else { return false }
    if verifyEnd {
      // A provider can move the caret or focus during a suffix read.
      if case .position(let start, let length) = observed {
        guard case .position(start, length) = caret(focus, budget) else { return false }
      }
      guard sameTarget(afterWait: true) else { return false }
    }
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
  // True when a game chat is open but the game offers no text field to read.
  // Only Game Enter and Game T: their chat state comes from the keys. Game Auto
  // opens a chat only when it has found a text field, so it never edits blind.
  static func chatWithoutField(gameMode: UInt8, chatting: Bool) -> Bool {
    (2...3).contains(gameMode) && chatting
  }

  // The window server drops a key press for a key it still sees as held. When
  // the user presses the next key before releasing Backspace, the Backspace
  // tKey sends to erase the old letter is lost and the letter stays beside the
  // new text. Releasing the key first, in tKey's own event, avoids that.
  static func replace(
    _ event: CGEvent, units: ArraySlice<UInt16>, count: Int,
    direct: Bool, split: Bool, backspaceHeld: Bool = false, verify: () -> Bool = { true },
    post: (CGEvent) -> Void
  ) -> Bool? {
    guard count >= 0, !units.isEmpty, units.count >= count else { return nil }
    let tail = direct ? (split ? 1 : count) : 0
    var batch: [CGEvent] = []
    var released = false
    var textKey: Int?
    var remaining = units.dropLast(tail)[...]
    while let unit = remaining.popFirst() {
      var cluster = [unit]
      if (0xd800...0xdbff).contains(unit), let low = remaining.first,
        (0xdc00...0xdfff).contains(low)
      {
        cluster.append(remaining.removeFirst())
      }
      let deleting = unit == 8
      // Do not synthesize a second press of the physical key, or a
      // letter still held from the previous syllable, while splitting text.
      if !deleting && textKey == nil {
        let current = Int(event.getIntegerValueField(.keyboardEventKeycode))
        textKey = [kVK_ANSI_A, kVK_ANSI_S, kVK_ANSI_D, kVK_ANSI_F, kVK_ANSI_J, kVK_ANSI_K]
          .first { $0 != current && !CGEventSource.keyState(.combinedSessionState, key: CGKeyCode($0)) }
        guard textKey != nil else { return nil }
      }
      let code = deleting ? kVK_Delete : (textKey ?? kVK_ANSI_A)
      if deleting && backspaceHeld && !released {
        released = true
        guard
          let up = CGEvent(
            keyboardEventSource: nil, virtualKey: CGKeyCode(kVK_Delete), keyDown: false)
        else { return nil }
        up.flags = []
        up.setIntegerValueField(.eventSourceUserData, value: tag)
        batch.append(up)
      }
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
    // Leave the physical event intact if the editor changed during preparation.
    guard verify() else { return nil }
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
    if (type == .keyDown || type == .keyUp)
      && event.getIntegerValueField(.eventSourceUserData) != Self.tag
      && event.getIntegerValueField(.keyboardEventKeycode) == Int64(kVK_Delete)
    {
      backspaceDown = type == .keyDown
    }
    if type == .tapDisabledByTimeout || type == .tapDisabledByUserInput {
      backspaceDown = false
      if gameMode != 0 { clearGame() } else { reset() }
      if let tap { CGEvent.tapEnable(tap: tap, enable: true) }
      return false
    }
    if type == .keyUp && expandedEnter == nil && gameMode == 0 { return false }
    let shortcut = hotkeys[hot]
    if type == .flagsChanged && shortcut.code != nil && macroKey != 2 { return false }
    if event.getIntegerValueField(.eventSourceUserData) == Self.tag { return false }
    let code = Int(event.getIntegerValueField(.keyboardEventKeycode))
    let modifiers = event.flags.intersection([
      .maskCommand, .maskControl, .maskAlternate, .maskShift,
    ])
    if IsSecureEventInputEnabled() {
      if gameMode != 0 { clearGame() } else { reset() }
      return false
    }
    if type == .keyUp {
      if gameMode != 0 {
        _ = tk_game_event(gameMode, UInt8(clamping: code), 0, true, false, false)
      }
      guard expandedEnter == code else { return false }
      expandedEnter = nil
      return true
    }
    if hasGames && type == .keyDown {
      // A first key can precede the AppKit activation notification.
      guard let front = NSWorkspace.shared.frontmostApplication else { return false }
      if gamePID != front.processIdentifier {
        gamePID = front.processIdentifier
        if gameMode != 0 { clearGame() }
        frontChanged(front.bundleIdentifier)
      }
      if gameMode != 0 && !gameAllows(code, modifiers,
        event.getIntegerValueField(.keyboardEventAutorepeat) != 0) { return blockGameRepeat }
    }
    if gameMode != 0 && !chatting && type == .flagsChanged { return false }
    if modifierShortcut(type, code: code, flags: event.flags) { toggle() }
    let shiftSide = type == .flagsChanged && [kVK_Shift, kVK_RightShift].contains(code)
    let tapped = macroKey == 2 && shiftGesture.tap(
      side: shiftSide ? code : nil, down: modifiers.contains(.maskShift),
      solo: modifiers.subtracting(.maskShift).isEmpty && !event.flags.contains(.maskSecondaryFn))
    guard type == .keyDown || tapped else { return false }
    let deferInput = !tk_hook_owns_input()
    if deferInput != deferredToSource {
      deferredToSource = deferInput
      reset()
    }
    if [kVK_LeftArrow, kVK_RightArrow, kVK_UpArrow, kVK_DownArrow, kVK_Home,
        kVK_End, kVK_PageUp, kVK_PageDown].contains(code) {
      if !deferInput { navigate(!modifiers.contains(.maskShift) && !modifiers.contains(.maskControl)) }
      return false
    }
    if type == .keyDown && pendingRange != nil {
      if code == kVK_Escape || (modifiers.contains(.maskCommand) && code == kVK_ANSI_A) {
        pendingRange = nil
      } else if enabled && code != kVK_Tab
        && modifiers.subtracting(.maskShift).isEmpty && protectSelection(onLate: {
          if code == kVK_Delete { return .delete }
          guard !deferInput, !event.flags.contains(.maskSecondaryFn),
            event.getIntegerValueField(.keyboardEventAutorepeat) == 0 else { return .other }
          var unit: UniChar = 0
          var length = 0
          event.keyboardGetUnicodeString(
            maxStringLength: 1, actualStringLength: &length, unicodeString: &unit)
          guard length == 1, (32...126).contains(unit) else { return .other }
          return .printable(unit)
        }) {
        return true
      }
    }
    let moved = caretMoved
    let source = caretSource
    caretMoved = false
    caretSource = nil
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

    if deferInput { return false }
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
    let sameApp = pid == app.processIdentifier
    if !sameApp {
      reset()
      pid = app.processIdentifier
      providerID = RangeTrust.key(bundle: app.bundleIdentifier, pid: pid)
      searchPanel = app.bundleIdentifier == "com.apple.Spotlight"
      // Legacy host hints cover behavior that AX metadata cannot describe,
      // such as how a combining mark is removed. Field traits are read live.
      browser = Self.isBrowser(app.bundleIdentifier ?? "")
      needsVerifiedRange = Self.requiresRangeEdit(app.bundleIdentifier)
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
    // A game draws its own chat box. Accessibility shows no text field there,
    // so the edit cannot be checked against the text: the engine's own word is
    // the only state, rebuilt from the key that opened the chat.
    var blind = false
    if !updateFocus(budget) {
      guard Self.chatWithoutField(gameMode: gameMode, chatting: chatting) else {
        if gameMode == 0 && !searchPanel { recoverProvider() }
        reset()
        return false
      }
      blind = true
      traits = EditorTraits()
      focus = nil
      address = false
    }
    var singleLetter = false
    var missingRange = false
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
      case .unavailable:
        missingRange = true
        // The range may become readable again on the next key. Keep
        // only an expected suffix for comparison: a mismatch can veto
        // a later erase, never supply a selection or caret position.
        singleLetter = modifiers.isEmpty && !address && !searchPanel
      case .position(let start, 0):
        singleLetter = start != NSNotFound && modifiers.isEmpty
          && !address && !searchPanel
      default: break
      }
    }
    let inBar = address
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
    let result: Int32
    let correction = moved && !blind && sameApp && vietnamese && !inBar && !searchPanel
      && command == nil && modifiers.isEmpty && tk_caret_tone(UInt32(c))
    var verify: (() -> Bool)?
    if correction {
      guard let source, let field = focus, CFEqual(source, field) else {
        reset()
        return false
      }
      result = correctTone(UInt32(c), field, budget, &out, verify: &verify)
      forget()
      guard result > 0 else { return false }
      erase = result
    } else {
      result = tk_key(command ?? UInt32(c), inBar, false, &erase, &out)
    }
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
      if c == 8 {
        delivered.backspace(singleLetter: singleLetter, missingRange: missingRange)
      } else {
        delivered.record(c)
      }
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
    let generation = keyGeneration
    let fieldAtKey = focus
    let tone = command == nil && !completion && erase > 0 && n == erase
      && modifiers.isEmpty && tk_caret_tone(UInt32(c))
    // A shape key (ee, dd, ...) can replace text too. A verified range
    // avoids interpreting a physical key as the new Unicode string.
    let strict = needsVerifiedRange && rangeTrust.trusts(appID)
    let web = Self.rangeEdit(
      strict: strict, browser: browser || traits.contentEditable, codePointErase: codePointErase)
    let rewrite = command == nil && !completion && erase > 0 && erase <= 12 && n > 0
      && c != 8 && c != 32 && n <= 12 && modifiers.isEmpty
      && out.prefix(Int(n)).allSatisfy { Self.comparable($0) != nil && $0 > 32 }
    // Preflight range setters before they change the selection. Event-only
    // edits wait until the batch is ready, including shapes and expansions.
    let tryRange = (web ? rewrite : tone) && (web || (!browser && !codePointErase))
      && (strict || !traits.suggestions)
    let finalCheck = erase > 0 && !tryRange && !correction && !blind
    guard total > 0,
      correction || blind || finalCheck || stillFocused(budget, erase: erase, inBar: completion)
    else {
      reset()
      return enter
    }
    func current() -> Bool {
      if blind {
        return generation == keyGeneration && tk_hook_owns_input()
          && !IsSecureEventInputEnabled() && chatting
      }
      guard generation == keyGeneration, tk_hook_owns_input(), !IsSecureEventInputEnabled(),
        let fieldAtKey, let focus, CFEqual(fieldAtKey, focus)
      else { return false }
      if let verify { return verify() }
      guard !correction else { return false }
      if erase == 0 { return true }
      return stillFocused(budget, erase: erase, inBar: completion, verifyEnd: true)
        && generation == keyGeneration && budget.canWait(0)
    }
    if tryRange, let field = fieldAtKey,
      let applied = replaceRange(
        in: field, budget: budget, text: out.prefix(Int(n)), replacing: Int(erase), web: web,
        requireSuffix: web && !correction, verify: current)
    {
      if applied && generation == keyGeneration {
        delivered.replace(erase: Int(erase), with: out.prefix(Int(n)))
      } else {
        reset()
      }
      return applied
    }
    if strict && command == nil && !completion && erase > 0 && c != 8 && c != 32 {
      // AX cannot perform the edit. Keep existing text and pass through
      // the physical key. Do not retain the engine's speculative result.
      reset()
      return false
    }
    // Some web suggestions interpret the physical tone key even when its
    // Unicode payload has changed. Use a single tagged batch for these edits.
    let batchTone = traits.batchTone(tone, correction: correction)
    let split = browser || codePointErase || traits.contentEditable || traits.suggestions
    guard
      let consumed = Self.replace(
        event, units: seq.prefix(Int(total)), count: Int(n),
        direct: !batchTone && command == nil && c != 8 && c != 32 && !inBar && n <= 12
          && !out.prefix(Int(n)).contains(where: { (0xd800...0xdfff).contains($0) })
          && !event.flags.contains(.maskShift), split: split,
        backspaceHeld: backspaceDown, verify: current, post: { $0.tapPostEvent(proxy) })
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
