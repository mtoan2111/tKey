import AppKit
import Carbon.HIToolbox
import ServiceManagement
// SPDX-License-Identifier: GPL-2.0-or-later
import SwiftUI
import UniformTypeIdentifiers

let methodNames = ["Telex", "VNI", "Simple Telex", "VIQR", "VIQR*", "Tự định nghĩa"]
let encodingNames = ["Unicode", "Unicode tổ hợp", "TCVN3", "VNI Windows", "VIQR"]
// One app's own setting; a nil mode follows tKey.
struct AppPreset: Codable, Equatable {
  var name: String
  var vietnamese: Bool?
  // Optional for compatibility with profiles saved before Game Mode.
  var game: UInt8? = nil
}
final class Settings: ObservableObject {
  let input = Input()
  let updater: Updater
  private let prefs: UserDefaults
  private var loading = true
  private var restoring = false
  private var fallback = true
  private var currentID: String?
  private var inPanel = false
  static let ownID = Bundle.main.bundleIdentifier ?? "vn.tkey.mac"
  private var states: [String: Bool] = [:]
  private var sounds: [NSSound?] = [false, true].map { vi in
    var n = 0
    guard let data = tk_sound(vi, &n) else { return nil }
    return NSSound(data: Data(bytes: data, count: n))
  }
  @Published var enabled = true {
    didSet {
      guard !loading else { return }
      if !restoring {
        if let id = currentID, apps[id]?.vietnamese != nil {
          // In an app with its own mode, a switch lasts for this visit.
        } else if remember, let id = currentID {
          states[id] = enabled
          prefs.set(states, forKey: "appModes")
          // A choice made in tKey's own window is also the new default.
          if inPanel { fallback = enabled }
        } else {
          fallback = enabled
        }
      }
      if oldValue != enabled && sound {
        let mode = enabled
        DispatchQueue.main.async { [weak self] in
          guard let self, self.enabled == mode else { return }
          self.sounds.forEach { $0?.stop() }
          self.sounds[mode ? 1 : 0]?.play()
        }
      }
      // A foreground change can arrive inside the event tap. Keep route
      // ownership synchronous, without writing preferences on every switch.
      if restoring {
        configureRoute()
        tk_language_mode(!enabled, updateLanguage())
      } else {
        apply()
      }
    }
  }
  @Published var compatibility = false { didSet { apply() } }
  @Published var method = 0 { didSet { apply() } }
  @Published var encoding = 0 { didSet { apply() } }
  @Published var keymap = "" { didSet { apply() } }
  @Published var capitalize = false { didSet { apply() } }
  @Published var autocorrect = false { didSet { apply() } }
  static let dictionary: [String: String] = Dictionary(
    uniqueKeysWithValues:
      String(cString: tk_dictionary()).split(separator: "\n").compactMap { line in
        let pair = line.split(separator: "\t", maxSplits: 1)
        guard pair.count == 2 else { return nil }
        return (String(pair[0]), String(pair[1]))
      })
  @Published var rules: [String: String] = [:] { didSet { apply() } }
  @Published var restore = false { didSet { apply() } }
  @Published var spelling = true { didSet { apply() } }
  @Published var englishMacros = true { didSet { apply() } }
  @Published var exact = false { didSet { apply() } }
  @Published var macroKey = 0 { didSet { apply() } }
  @Published var macroCopy = false { didSet { apply() } }
  @Published var punctuation = false { didSet { apply() } }
  @Published var extended = false { didSet { apply() } }
  @Published var sound = true { didSet { apply() } }
  @Published var remember = false {
    didSet {
      guard !loading else { return }
      activate(NSWorkspace.shared.frontmostApplication?.bundleIdentifier)
      apply()
    }
  }
  @Published var modern = false { didSet { apply() } }
  @Published var literal = false { didSet { apply() } }
  @Published var free = true { didSet { apply() } }
  @Published var expand = false { didSet { apply() } }
  @Published private(set) var pausedPairs: Set<String> = []
  @Published var pairs: [String: String] = [:] { didSet { apply() } }
  @Published var apps: [String: AppPreset] = [:] {
    didSet {
      guard !loading else { return }
      // The app returned to takes its setting afresh.
      currentID = nil
      restoring = true
      enabled = fallback
      restoring = false
      apply()
    }
  }
  @Published var hot = 0 { didSet { apply() } }
  @Published var login = false
  @Published var loginText = "Tự mở tKey khi đăng nhập"
  @Published var searchRequest = 0
  @Published var page = SectionID.home
  // The tab of the page for typing shortcuts and corrections, and the convert box.
  @Published var textTab = 0
  @Published var convertOpen = false
  @Published var theme = 0 {
    didSet {
      prefs.set(theme, forKey: "theme")
      refresh()
    }
  }
  @Published var status: InputStatus = .accessibility
  var ready: Bool { status == .ready }
  var refresh: () -> Void = {}
  init(prefs: UserDefaults = .standard) {
    self.prefs = prefs
    updater = Updater(prefs)
    prefs.register(defaults: [
      "enabled": true, "free": true, "sound": true, "spelling": true, "englishShortcuts": true,
    ])
    enabled = prefs.bool(forKey: "enabled")
    fallback = enabled
    compatibility = prefs.bool(forKey: "compatibilityInput")
    keymap = prefs.string(forKey: "keymap") ?? ""
    let saved = prefs.object(forKey: "method") as? Int ?? (prefs.bool(forKey: "vni") ? 1 : 0)
    method = methodNames.indices.contains(saved) && (saved != 5 || !keymap.isEmpty) ? saved : 0
    let charset = prefs.integer(forKey: "encoding")
    encoding = encodingNames.indices.contains(charset) ? charset : 0
    sound = prefs.bool(forKey: "sound")
    remember = prefs.bool(forKey: "remember")
    states = prefs.dictionary(forKey: "appModes") as? [String: Bool] ?? [:]
    spelling = prefs.bool(forKey: "spelling")
    capitalize = prefs.bool(forKey: "capitalize")
    autocorrect = prefs.bool(forKey: "autocorrect")
    rules = prefs.dictionary(forKey: "rules") as? [String: String] ?? [:]
    restore = prefs.bool(forKey: "restore")
    exact = prefs.bool(forKey: "exact")
    englishMacros = prefs.bool(forKey: "englishShortcuts")
    let trigger = prefs.integer(forKey: "macroKey")
    macroKey = (0...2).contains(trigger) ? trigger : 0
    macroCopy = prefs.bool(forKey: "macroCopy")
    punctuation = prefs.bool(forKey: "punctuation")
    extended = prefs.bool(forKey: "extended")
    modern = prefs.bool(forKey: "modern")
    literal = prefs.bool(forKey: "literal")
    free = prefs.bool(forKey: "free")
    expand = prefs.bool(forKey: "expand")
    pairs = prefs.dictionary(forKey: "pairs") as? [String: String] ?? [:]
    loadApps()
    theme = prefs.integer(forKey: "theme")
    let index = prefs.integer(forKey: "hot")
    hot = hotkeys.indices.contains(index) ? index : 0
    updateLogin()
    input.toggle = { [weak self] in self?.enabled.toggle() }
    input.routeChanged = { [weak self] in self?.configureRoute() }
    input.frontChanged = { [weak self] id in self?.activate(id) }
    input.command = { [weak self] index in
      guard let self else { return }
      switch index {
      case 0: self.method = (self.method + 1) % (self.keymap.isEmpty ? 5 : 6)
      case 1: self.encoding = (self.encoding + 1) % encodingNames.count
      default:
        self.page = .method
        self.convertOpen = true
        (NSApp.delegate as? App)?.showPanel()
      }
    }
    loading = false
    apply()
  }
  private func loadApps() {
    if let data = prefs.data(forKey: "appPresets"),
      let saved = try? JSONDecoder().decode([String: AppPreset].self, from: data)
    {
      apps = saved
      return
    }
    // A list from before each app had its own mode: it was either the only
    // place Vietnamese worked, or the places it did not.
    let allowOnly = prefs.bool(forKey: "allowOnly")
    let old = prefs.dictionary(forKey: "excludedApps") as? [String: String] ?? [:]
    apps = old.mapValues { AppPreset(name: $0, vietnamese: allowOnly) }
    if allowOnly && !old.isEmpty {
      enabled = false
      fallback = false
    }
  }
  // An app is usually added to differ from the rest.
  func preset(_ name: String) -> AppPreset { AppPreset(name: name, vietnamese: !fallback) }
  func activate(_ id: String?) {
    // tKey's own window shows and changes the mode of the app just left.
    // Falling back to the default here showed Vietnamese for an app that
    // remembered English, and choosing it again did not reach that app.
    input.selectGame(id.flatMap { apps[$0]?.game } ?? 0)
    inPanel = id == Self.ownID
    if inPanel && remember, let last = currentID, apps[last]?.vietnamese == nil {
      refresh()
      return
    }
    let target = inPanel ? nil : id
    if currentID != target {
      currentID = target
      let next =
        target.flatMap { apps[$0]?.vietnamese ?? (remember ? states[$0] : nil) } ?? fallback
      if next != enabled {
        restoring = true
        enabled = next
        restoring = false
      }
    }
    DispatchQueue.main.async { [weak self] in self?.refresh() }
  }
  func forgetModes() {
    states.removeAll()
    prefs.removeObject(forKey: "appModes")
    currentID = nil
    restoring = true
    enabled = fallback
    restoring = false
    activate(NSWorkspace.shared.frontmostApplication?.bundleIdentifier)
  }
  func updateLogin() {
    let status = SMAppService.mainApp.status
    login = status == .enabled || status == .requiresApproval
    loginText =
      status == .requiresApproval ? "Cần duyệt trong Mục đăng nhập" : "Tự mở tKey khi đăng nhập"
  }
  func setLogin(_ on: Bool) {
    do {
      if on { try SMAppService.mainApp.register() } else { try SMAppService.mainApp.unregister() }
      updateLogin()
      if SMAppService.mainApp.status == .requiresApproval {
        SMAppService.openSystemSettingsLoginItems()
      }
    } catch {
      updateLogin()
      loginText = "Hãy đặt tKey trong Applications và thử lại"
    }
  }
  func apply() {
    guard !loading else { return }
    for (key, value) in [
      "capitalize": capitalize, "autocorrect": autocorrect,
      "enabled": fallback, "sound": sound, "remember": remember, "restore": restore,
      "spelling": spelling, "englishShortcuts": englishMacros, "exact": exact,
      "punctuation": punctuation, "extended": extended, "modern": modern, "literal": literal,
      "free": free, "compatibilityInput": compatibility,
      "expand": expand, "macroCopy": macroCopy,
    ] {
      prefs.set(value, forKey: key)
    }
    prefs.set(macroKey, forKey: "macroKey")
    prefs.set(method, forKey: "method")
    prefs.set(keymap, forKey: "keymap")
    prefs.set(encoding, forKey: "encoding")
    prefs.set(hot, forKey: "hot")
    prefs.set(rules, forKey: "rules")
    prefs.set(pairs, forKey: "pairs")
    prefs.set(try? JSONEncoder().encode(apps), forKey: "appPresets")
    // Older versions read a plain list of apps to leave alone.
    prefs.set(
      apps.filter { $0.value.vietnamese == false || $0.value.game != nil }.mapValues(\.name), forKey: "excludedApps")
    prefs.set(false, forKey: "allowOnly")
    configureInput()
  }
  private func configureInput() {
    input.hasGames = apps.values.contains { $0.game != nil }
    let active = NSWorkspace.shared.frontmostApplication?.bundleIdentifier
    input.selectGame(active.flatMap { apps[$0]?.game } ?? 0)
    configureRoute()
    input.hot = hot
    configureEngine()
  }
  private func updateLanguage() -> Bool {
    input.enabled =
      enabled || capitalize || autocorrect || (englishMacros && expand && !pairs.isEmpty)
    input.vietnamese = enabled
    let allowMacros = expand && (enabled || englishMacros)
    input.macroKey = allowMacros ? macroKey : 0
    return allowMacros
  }
  private func configureEngine() {
    input.extended = extended
    tk_configure(false, modern, literal)
    tk_options(free, updateLanguage())
    var flags: UInt32 =
      (restore ? 1 : 0) | (spelling ? 0 : 2) | (enabled ? 0 : 4) | (exact ? 8 : 0)
      | (punctuation ? 16 : 0)
    if capitalize { flags |= 32 }
    if autocorrect { flags |= 64 }
    flags |= UInt32(macroKey) << 7
    _ = tk_features(method, encoding, flags, keymap)
    for (key, value) in rules {
      if value.isEmpty { _ = tk_disable_rule(key) } else { _ = tk_rule(key, value, true) }
    }
    var paused = Set<String>()
    for k in pairs.keys.sorted() {
      if !tk_add(k, pairs[k]!) { paused.insert(k) }
    }
    if paused != pausedPairs { pausedPairs = paused }
    refresh()
  }
  private func configureRoute() {
    let compatible = (input.gameMode == 0 || input.chatting) && !compatibility && enabled && encoding == 0 && spelling && free
      && !(restore || capitalize || autocorrect || modern || literal || extended)
      && !(expand && !pairs.isEmpty)
    // Release both vetoes when the event tap has no permission to run.
    tk_route_configure(method, compatible, ready)
  }
  func check() {
    let current = input.start()
    guard current != status else {
      // A nonblocking handover can race a source starting or exiting.
      // Retry configuration off the event tap using the existing timer.
      if ready { configureRoute() }
      return
    }
    status = current
    configureRoute()
    DispatchQueue.main.async { self.refresh() }
  }
  func permission() {
    check()
    let pane: String
    switch status {
    case .accessibility:
      let options =
        [kAXTrustedCheckOptionPrompt.takeUnretainedValue() as String: true] as CFDictionary
      if AXIsProcessTrustedWithOptions(options) {
        check()
        return
      }
      pane = "Privacy_Accessibility"
    case .monitoring:
      if CGRequestListenEventAccess() {
        check()
        return
      }
      pane = "Privacy_ListenEvent"
    default: return
    }
    if let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?" + pane) {
      NSWorkspace.shared.open(url)
    }
  }
}

// Local editor works without a system-wide event tap.
final class Editor: NSTextView {
  var enabled = true
  var onReturn: (() -> Void)?
  var onTab: ((Bool) -> Void)?
  var emptyChanged: (Bool) -> Void = { _ in }
  private var correctionAt: Int?
  // A client of this local editor can replace text without a mouse or
  // key event. Remember only the suffix produced by our own keystrokes.
  private var typed: [UInt16] = []
  private var typedEnd = 0

  private func matchesTyped(_ position: Int) -> Bool {
    guard !typed.isEmpty else { return true }
    guard position == typedEnd, position >= typed.count,
      let text = textStorage?.mutableString, position <= text.length
    else { return false }
    let start = position - typed.count
    return typed.indices.allSatisfy { text.character(at: start + $0) == typed[$0] }
  }

  private func remember(_ units: ArraySlice<UInt16>, replacing range: NSRange) {
    if range.location > typedEnd || range.location < typedEnd - typed.count {
      typed.removeAll(keepingCapacity: true)
    } else {
      typed.removeLast(typedEnd - range.location)
    }
    let limit = Int(TK_CARET_BUFFER) - 2
    let suffix = units.suffix(limit)
    typed.removeFirst(max(0, typed.count + suffix.count - limit))
    typed.append(contentsOf: suffix)
    typedEnd = range.location + units.count
  }

  // This editor owns its storage. Use an explicit range, never a temporary
  // selection or a pair of synthetic delete/insert events.
  private func correctLocalTone(_ code: UInt32, at position: Int) -> Bool {
    guard isEditable, position > 0, position != NSNotFound, tk_caret_tone(code),
      let text = textStorage?.mutableString, position <= text.length
    else { return false }
    let capacity = Int(TK_CARET_BUFFER)
    let left = min(position, capacity - 2)
    let right = position < text.length ? text.character(at: position) : 0
    guard right != 0 || position == text.length else { return false }
    var output = [UInt16](repeating: 0, count: capacity)
    let count = withUnsafeTemporaryAllocation(of: UInt16.self, capacity: capacity) { buffer in
      guard let base = buffer.baseAddress else { return 0 }
      text.getCharacters(base, range: NSRange(location: position - left, length: left))
      return Int(tk_reaccent(code, buffer.baseAddress, left, right, &output))
    }
    guard count > 0, count <= left,
      selectedRange() == NSRange(location: position, length: 0)
    else { return false }
    insertText(
      String(decoding: output.prefix(count), as: UTF16.self),
      replacementRange: NSRange(location: position - count, length: count))
    return true
  }

  override func didChangeText() {
    correctionAt = nil
    super.didChangeText()
    emptyChanged(string.isEmpty)
  }
  override func mouseDown(with event: NSEvent) {
    typed.removeAll(keepingCapacity: true)
    tk_reset()
    super.mouseDown(with: event)
    let range = selectedRange()
    correctionAt = enabled && range.length == 0 && window?.firstResponder === self
      ? range.location : nil
  }
  override func resignFirstResponder() -> Bool {
    typed.removeAll(keepingCapacity: true)
    correctionAt = nil
    tk_reset()
    return super.resignFirstResponder()
  }
  override func keyDown(with event: NSEvent) {
    let previous = correctionAt
    correctionAt = nil
    if [kVK_LeftArrow, kVK_RightArrow, kVK_UpArrow, kVK_DownArrow,
        kVK_Home, kVK_End, kVK_PageUp, kVK_PageDown].contains(Int(event.keyCode)) {
      typed.removeAll(keepingCapacity: true)
      tk_reset()
      super.keyDown(with: event)
      let range = selectedRange()
      if enabled && tk_local_owns_input() && range.length == 0 && !event.modifierFlags.contains(.shift) {
        correctionAt = range.location
      }
      return
    }
    if let onTab, event.keyCode == 48 {
      onTab(event.modifierFlags.contains(.shift))
      return
    }
    if let onReturn, event.keyCode == 36 || event.keyCode == 76 {
      onReturn()
      return
    }
    guard enabled, tk_local_owns_input(), event.modifierFlags.intersection([.command, .control, .option]).isEmpty,
      let str = event.characters, str.utf16.count == 1, let unit = str.utf16.first
    else {
      typed.removeAll(keepingCapacity: true)
      tk_reset()
      super.keyDown(with: event)
      return
    }
    let range = selectedRange()
    if range.length != 0 || !matchesTyped(range.location) {
      typed.removeAll(keepingCapacity: true)
      tk_reset()
    }
    if previous == range.location, range.length == 0, !event.modifierFlags.contains(.shift),
      correctLocalTone(UInt32(unit), at: range.location)
    {
      tk_reset()
      return
    }
    var buf = [UInt16](repeating: 0, count: Int(TK_CAPACITY))
    var erase: Int32 = 0
    if onReturn != nil { tk_suppress_expansion() }
    let n = tk_key(event.keyCode == 51 ? 8 : UInt32(unit), false, false, &erase, &buf)
    if n == TK_CONSUMED { return }
    if (n > 0 || n == TK_DELETE) && range.location >= Int(erase) && range.location != NSNotFound {
      let ns = string as NSString
      var start = range.location
      for _ in 0..<Int(erase) {
        if start == 0 {
          tk_reset()
          return
        }
        start = ns.rangeOfComposedCharacterSequence(at: start - 1).location
      }
      let target = NSRange(location: start, length: range.location - start + range.length)
      let replacement = buf.prefix(max(0, Int(n)))
      remember(replacement, replacing: target)
      insertText(String(decoding: replacement, as: UTF16.self), replacementRange: target)
    } else {
      if n == 0 && range.location != NSNotFound && event.keyCode != 51 && unit >= 32 && unit != 127 {
        remember([unit], replacing: range)
      } else if n == 0 && event.keyCode == 51 && range.length == 0 && !typed.isEmpty {
        typed.removeLast()
        typedEnd -= 1
      } else {
        typed.removeAll(keepingCapacity: true)
        if n != 0 { tk_reset() }
      }
      super.keyDown(with: event)
    }
  }
}
extension Color {
  init(rgb: Int) {
    self.init(
      .sRGB, red: Double(rgb >> 16) / 255, green: Double((rgb >> 8) & 255) / 255,
      blue: Double(rgb & 255) / 255)
  }
}
// A local text editor can compose Vietnamese even before Accessibility is enabled.
struct ExpansionEditor: NSViewRepresentable {
  @Binding var text: String
  var enabled: Bool
  var label = "Nội dung thay thế"
  var register: ((Editor) -> Void)?
  var tab: ((Bool) -> Void)?
  var save: () -> Void
  func makeNSView(context: Context) -> Editor {
    let v = Editor()
    v.font = .systemFont(ofSize: 13)
    v.isRichText = false
    v.isAutomaticSpellingCorrectionEnabled = false
    v.isContinuousSpellCheckingEnabled = false
    v.drawsBackground = false
    v.textColor = .labelColor
    v.isHorizontallyResizable = true
    v.textContainer?.widthTracksTextView = false
    v.textContainer?.containerSize = NSSize(width: 2000, height: 24)
    v.setAccessibilityLabel(label)
    v.emptyChanged = { [weak v] _ in text = v?.string ?? "" }
    return v
  }
  func updateNSView(_ v: Editor, context: Context) {
    v.enabled = enabled
    register?(v)
    v.onTab = tab
    v.onReturn = save
    if v.string != text {
      v.string = text
      tk_reset()
    }
  }
}

struct AccessHelp: View {
  @ObservedObject var s: Settings
  @State private var checked = false
  private var message: String {
    switch s.status {
    case .accessibility:
      return
        "macOS chưa cấp Trợ năng cho bản đang chạy. Nếu đã bật tKey, hãy xoá mục cũ bằng dấu − rồi thêm lại đúng ứng dụng này."
    case .monitoring:
      return
        "Trợ năng đã bật. macOS chưa cho tKey nhận phím. Kiểm tra mục Giám sát đầu vào rồi mở lại tKey."
    case .unavailable:
      return
        "Trợ năng đã bật nhưng tKey chưa nhận được phím. Hãy thử lại hoặc thoát và mở lại tKey."
    case .ready: return ""
    }
  }
  var body: some View {
    VStack(alignment: .leading, spacing: 8) {
      Text(message).font(.system(size: 13)).fixedSize(horizontal: false, vertical: true)
      Button {
        NSWorkspace.shared.activateFileViewerSelecting([Bundle.main.bundleURL])
      } label: {
        HStack(spacing: 5) {
          Image(systemName: "folder")
          Text((Bundle.main.bundleURL.path as NSString).abbreviatingWithTildeInPath)
            .lineLimit(1).truncationMode(.middle)
          Image(systemName: "arrow.up.right")
        }.font(.system(size: 12, weight: .medium)).foregroundColor(Color(rgb: 0x8a1c40))
      }.buttonStyle(.plain).help("Hiện đúng tKey đang chạy trong Finder")
      HStack(spacing: 14) {
        if s.status == .accessibility || s.status == .monitoring {
          Button(action: s.permission) {
            Text(s.status == .accessibility ? "Mở Trợ năng" : "Giám sát đầu vào")
              .fontWeight(.semibold).padding(.horizontal, 12).padding(.vertical, 6)
              .background(.white.opacity(0.85), in: Capsule())
          }
        }
        Button(checked ? "Vẫn chưa kết nối · Thử lại" : "Kiểm tra lại") {
          s.check()
          checked = !s.ready
        }
      }.font(.system(size: 12, weight: .medium)).buttonStyle(.plain).foregroundColor(
        Color(rgb: 0x72441a))
    }.frame(maxWidth: .infinity, alignment: .leading).padding(13)
      .background(Color(rgb: 0xffeace), in: RoundedRectangle(cornerRadius: 14))
  }
}

final class App: NSObject, NSApplicationDelegate {
  let settings = Settings()
  var window: NSWindow!
  var item: NSStatusItem!
  var timer: Timer?
  func applicationDidFinishLaunching(_ notification: Notification) {
    if let id = Bundle.main.bundleIdentifier,
      let other = NSRunningApplication.runningApplications(withBundleIdentifier: id)
        .first(where: { $0.processIdentifier != getpid() && !$0.isTerminated })
    {
      let alert = NSAlert()
      alert.messageText = "tKey đang chạy"
      alert.informativeText =
        "Hãy thoát bản đang chạy trước khi mở bản khác.\n" + (other.bundleURL?.path ?? "")
      alert.addButton(withTitle: "Đóng")
      alert.runModal()
      NSApp.terminate(nil)
      return
    }
    // Accessory apps have no default Edit menu. Forward explicit editing commands
    // to the active local text view, exactly as a regular macOS app would.
    NSEvent.addLocalMonitorForEvents(matching: .keyDown) { [weak self] event in
      if let self, NSApp.keyWindow === self.window,
        event.modifierFlags.intersection([.command, .option, .control, .shift]) == .command
      {
        if event.charactersIgnoringModifiers == "f" {
          self.settings.searchRequest += 1
          return nil
        }
        if event.charactersIgnoringModifiers == "m" {
          self.window.miniaturize(nil)
          return nil
        }
      }
      guard event.modifierFlags.intersection([.command, .option, .control, .shift]) == .command,
        let editor = NSApp.keyWindow?.firstResponder as? NSTextView
      else { return event }
      switch event.charactersIgnoringModifiers {
      case "a": editor.selectAll(nil)
      case "c": editor.copy(nil)
      case "v": editor.paste(nil)
      case "x": editor.cut(nil)
      default: return event
      }
      tk_reset()
      return nil
    }
    let host = NSHostingController(rootView: Panel(s: settings))
    window = NSWindow(contentViewController: host)
    window.title = "tKey — Bộ gõ Việt / Anh"
    window.titlebarAppearsTransparent = true
    window.titleVisibility = .hidden
    window.styleMask = [.titled, .closable, .miniaturizable, .resizable, .fullSizeContentView]
    host.sizingOptions = []
    window.contentMinSize = NSSize(width: 900, height: 540)
    let area = NSScreen.main?.visibleFrame.size ?? NSSize(width: 1200, height: 850)
    window.setContentSize(
      NSSize(width: min(1120, area.width - 32), height: min(780, area.height - 24)))
    window.isReleasedWhenClosed = false
    window.center()
    item = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
    let menu = NSMenu()
    for (title, action) in [
      ("Mở tKey", #selector(showPanel)), ("Đổi chế độ", #selector(toggle)),
      ("Luôn dùng bộ gõ tương thích", #selector(toggleCompatibility)),
      ("Thoát tKey", #selector(quit)),
    ] {
      let entry = menu.addItem(withTitle: title, action: action, keyEquivalent: "")
      entry.target = self
    }
    item.menu = menu
    settings.refresh = { [weak self] in self?.refresh() }
    settings.check()
    settings.activate(NSWorkspace.shared.frontmostApplication?.bundleIdentifier)
    if CommandLine.arguments.contains("--input-status") {
      // For launch diagnostics only. Do not log keys, focused apps or window titles.
      FileHandle.standardOutput.write(Data("input=\(settings.status)\n".utf8))
    }
    refresh()
    showPanel()
    settings.updater.check()
    Timer.scheduledTimer(withTimeInterval: 1800, repeats: true) { [weak self] _ in
      self?.settings.updater.check()
    }
    timer = Timer.scheduledTimer(withTimeInterval: 2, repeats: true) { [weak self] _ in
      self?.settings.check()
    }
  }
  func applicationDidBecomeActive(_ notification: Notification) {
    if item != nil { settings.check() }
  }
  func refresh() {
    window.appearance =
      settings.theme == 0 ? nil : NSAppearance(named: settings.theme == 2 ? .darkAqua : .aqua)
    window.backgroundColor = NSColor(name: nil) { appearance in
      NSColor(
        Color(
          rgb: appearance.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua ? 0x1f1018 : 0xf5dae3))
    }
    item.button?.title = settings.ready ? (settings.enabled ? "V" : "E") : "tKey !"
    item.button?.toolTip = "tKey • " + hotkeys[settings.hot].name
    item.menu?.items[2].state = settings.compatibility ? .on : .off
    item.menu?.items[1].title = settings.enabled ? "Tắt tiếng Việt" : "Bật tiếng Việt"
  }
  @objc func showPanel() {
    settings.updateLogin()
    NSApp.activate(ignoringOtherApps: true)
    window.makeKeyAndOrderFront(nil)
  }
  @objc func toggleCompatibility() { settings.compatibility.toggle() }
  @objc func toggle() { settings.enabled.toggle() }
  @objc func quit() { NSApp.terminate(nil) }
  func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows flag: Bool) -> Bool
  {
    showPanel()
    return true
  }
}
let application = NSApplication.shared
#if PREVIEW
  preview()
#else
  let delegate = App()
  application.delegate = delegate
  application.setActivationPolicy(.accessory)
  application.run()
#endif
