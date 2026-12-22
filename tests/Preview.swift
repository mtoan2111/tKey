// Headless rendering of the settings panel and local event test. No tap.
import AppKit
import Carbon.HIToolbox
import SwiftUI

func preview() {
  precondition(InputStatus.assess(trusted: false, keyboard: false, listen: false) == .accessibility)
  precondition(InputStatus.assess(trusted: true, keyboard: false, listen: false) == .monitoring)
  precondition(InputStatus.assess(trusted: true, keyboard: false, listen: true) == .unavailable)
  precondition(InputStatus.assess(trusted: true, keyboard: true, listen: false) == .ready)
  print("Permission state tests passed")
  precondition(!Input.canCompose(role: nil, subrole: nil, protectedInput: false))
  precondition(
    !Input.canCompose(role: "AXTextField", subrole: "AXSecureTextField", protectedInput: false))
  precondition(!Input.canCompose(role: "AXTextArea", subrole: nil, protectedInput: true))
  precondition(Input.canCompose(role: "AXTextArea", subrole: nil, protectedInput: false))
  precondition(!Input.canCompose(role: "AXWebArea", subrole: nil, protectedInput: false))
  for role in ["AXWebArea", "AXGroup", "AXLayoutArea"] {
    precondition(Input.canCompose(role: role, subrole: nil, protectedInput: false, editable: true))
    precondition(
      !Input.canCompose(
        role: role, subrole: "AXSecureTextField",
        protectedInput: false, editable: true))
    precondition(!Input.canCompose(role: role, subrole: nil, protectedInput: true, editable: true))
  }
  precondition(
    !Input.canCompose(role: "AXButton", subrole: nil, protectedInput: false, editable: true))
  // A canvas with an editor over it that nobody describes. With a picture or
  // several objects selected the canvas itself has the focus: never edit there.
  precondition(Input.hidesEditor(role: "AXScrollArea", focused: true, contents: ["AXLayoutArea"]))
  precondition(Input.hidesEditor(
    role: "AXScrollArea", focused: true, contents: ["AXLayoutArea", "AXMenuButton"]))
  precondition(!Input.hidesEditor(role: "AXLayoutArea", focused: true, contents: []))
  precondition(!Input.hidesEditor(role: "AXLayoutArea", focused: true, contents: ["AXLayoutArea"]))
  precondition(!Input.hidesEditor(role: "AXScrollArea", focused: false, contents: ["AXLayoutArea"]))
  for contents in [[], [nil], ["AXList"], ["AXOutline"], ["AXWebArea"], ["AXMenuButton"], ["AXLayoutArea", "AXList"],
    ["AXLayoutArea", nil]] {
    precondition(!Input.hidesEditor(role: "AXScrollArea", focused: true, contents: contents))
  }
  traitsTest()
  // An application that ignores range edits is learned while typing, so no list
  // entry is needed for the next one.
  var trust = RangeTrust()
  precondition(trust.trusts("org.example.new-app"))
  let key = RangeTrust.key(bundle: "org.example.new-app", pid: 42)
  trust.distrust(key)
  precondition(!trust.trusts(key))
  precondition(trust.trusts("org.example.other-app"))
  precondition(trust.trusts(RangeTrust.key(bundle: nil, pid: 7)))
  trust.distrust(RangeTrust.key(bundle: nil, pid: 7))
  precondition(!trust.trusts(RangeTrust.key(bundle: "", pid: 7)))
  precondition(trust.trusts(RangeTrust.key(bundle: nil, pid: 8)))
  precondition(RangeTrust.key(bundle: "a.b", pid: 1) == "a.b")
  // Setter acknowledged but selection never moved.
  precondition(Input.rangeSetterIgnored(status: .success, observed: false))
  precondition(!Input.rangeSetterIgnored(status: .success, observed: true))
  precondition(!Input.rangeSetterIgnored(status: .cannotComplete, observed: false))
  precondition(!Input.rangeSetterIgnored(status: .failure, observed: false))
  // Text write acknowledged but nothing changed, even on a second look.
  precondition(Input.textWriteIgnored(selectionIntact: true, textUnchanged: true, laterUnchanged: true))
  precondition(!Input.textWriteIgnored(selectionIntact: true, textUnchanged: true, laterUnchanged: false))
  precondition(!Input.textWriteIgnored(selectionIntact: false, textUnchanged: true, laterUnchanged: true))
  precondition(!Input.textWriteIgnored(selectionIntact: true, textUnchanged: false, laterUnchanged: false))
  precondition(Input.canCompose(role: "AXTextArea", subrole: nil, protectedInput: false))
  let element = AXUIElementCreateApplication(getpid())
  var attempts = 0
  precondition(
    AXBudget().query(element) {
      attempts += 1
      return attempts == 1 ? .cannotComplete : .success
    })
  precondition(attempts == 2)
  attempts = 0
  precondition(
    !AXBudget().query(element) {
      attempts += 1
      return .invalidUIElement
    })
  precondition(attempts == 1)
  attempts = 0
  precondition(
    AXBudget().query(element, retryMissingFocus: true) {
      attempts += 1
      return attempts == 1 ? .noValue : .success
    })
  precondition(attempts == 2)
  attempts = 0
  precondition(
    !AXBudget().query(element, retryMissingFocus: true) {
      attempts += 1
      return .noValue
    })
  precondition(attempts == 2)
  attempts = 0
  precondition(
    !AXBudget().query(element, retryMissingFocus: true) {
      attempts += 1
      return .apiDisabled
    })
  precondition(attempts == 1)
  caretTest()
  print("Field protection, caret and AX retry checks passed")
  let suite = "vn.tkey.preview." + UUID().uuidString
  let prefs = UserDefaults(suiteName: suite)!
  defer { prefs.removePersistentDomain(forName: suite) }
  let settings = Settings(prefs: prefs)
  precondition(settings.hot == 0 && hotkeys[0].code == kVK_Space)
  settings.hot = hotkeys.count - 1
  let input = settings.input
  let both: CGEventFlags = [.maskControl, .maskShift]
  for (ctrl, shift) in [(kVK_Control, kVK_Shift), (kVK_RightControl, kVK_RightShift)] {
    for extra in [false, true] {
      precondition(!input.modifierShortcut(.flagsChanged, code: ctrl, flags: .maskControl))
      precondition(!input.modifierShortcut(.flagsChanged, code: shift, flags: both))
      if extra {
        precondition(!input.modifierShortcut(.keyDown, code: kVK_Space, flags: both))
      }
      precondition(!input.modifierShortcut(.flagsChanged, code: ctrl, flags: .maskShift))
      precondition(input.modifierShortcut(.flagsChanged, code: shift, flags: []) == !extra)
    }
  }
  // Each listed app has its own mode; the others follow tKey.
  precondition(settings.enabled)
  settings.apps["com.apple.TextEdit"] = AppPreset(name: "TextEdit", vietnamese: false)
  settings.activate("com.apple.TextEdit")
  precondition(!settings.enabled && !input.vietnamese)
  settings.activate("com.apple.TextEdit.extra")
  precondition(settings.enabled)
  // A switch inside a listed app lasts until it is left.
  settings.activate("com.apple.TextEdit")
  settings.enabled = true
  settings.activate("test.other")
  precondition(settings.enabled)
  settings.activate("com.apple.TextEdit")
  precondition(!settings.enabled)
  let restored = Settings(prefs: prefs)
  precondition(hotkeys[restored.hot].code == nil && restored.apps == settings.apps)
  precondition(restored.enabled)
  // Lists saved before each app had a mode keep their meaning.
  prefs.removeObject(forKey: "appPresets")
  prefs.set(["com.apple.TextEdit": "TextEdit"], forKey: "excludedApps")
  prefs.set(true, forKey: "allowOnly")
  let allowed = Settings(prefs: prefs)
  precondition(allowed.apps["com.apple.TextEdit"]?.vietnamese == true && !allowed.enabled)
  allowed.activate("com.apple.TextEdit")
  precondition(allowed.enabled)
  allowed.activate("test.other")
  precondition(!allowed.enabled)
  // An empty "only here" list no longer turns Vietnamese off everywhere.
  prefs.removeObject(forKey: "appPresets")
  prefs.set([String: String](), forKey: "excludedApps")
  prefs.set(true, forKey: "allowOnly")
  prefs.set(true, forKey: "enabled")
  precondition(Settings(prefs: prefs).enabled)
  settings.apps = ["com.apple.TextEdit": AppPreset(name: "TextEdit", vietnamese: false)]
  print("Ctrl + Shift and per-app preset tests passed")
  precondition(SectionID.text.matches("go tat"))
  precondition(settings.sound)
  settings.sound = false
  var length = 0
  let wave1 = Data(bytes: tk_sound(true, &length), count: length)
  let wave2 = Data(bytes: tk_sound(false, &length), count: length)
  precondition(wave1 != wave2 && NSSound(data: wave1) != nil && NSSound(data: wave2) != nil)
  settings.remember = true
  settings.activate("test.editor")
  settings.enabled = false
  settings.activate("test.browser")
  precondition(settings.enabled)
  settings.activate("test.editor")
  precondition(!settings.enabled)
  let reread = Settings(prefs: prefs)
  reread.activate("test.editor")
  precondition(!reread.enabled && !reread.sound)
  reread.activate("test.browser")
  precondition(reread.enabled)
  reread.activate("com.apple.TextEdit")
  precondition(!reread.enabled)
  // tKey's window keeps the mode of the app just left and changes it there.
  settings.activate("test.editor")
  settings.activate(Settings.ownID)
  precondition(!settings.enabled)
  settings.enabled = true
  settings.activate("test.editor")
  precondition(settings.enabled)
  settings.activate("test.new")
  precondition(settings.enabled)
  // tKey's window does not carry a listed app's mode to the others.
  settings.activate("com.apple.TextEdit")
  precondition(!settings.enabled)
  settings.activate(Settings.ownID)
  precondition(settings.enabled)
  settings.forgetModes()
  settings.remember = false
  settings.apps = [:]
  print("Per-app mode, persistence and two sound samples passed")
  precondition(!settings.autocorrect && !settings.capitalize)
  settings.capitalize = true
  settings.autocorrect = true
  settings.rules = ["ko": "không", "chỉnh sữa": "chỉnh sửa"]
  let writing = Settings(prefs: prefs)
  precondition(writing.autocorrect && writing.capitalize && writing.rules == settings.rules)
  precondition(SectionID.text.matches("viet hoa"))
  var output = [UInt16](repeating: 0, count: 64)
  let count = tk_preview("ok. ko ", &output, output.count)
  precondition(String(decoding: output.prefix(count), as: UTF16.self) == "ok. Không ")
  precondition(Settings.dictionary["teh"] == "the")
  settings.rules["teh"] = ""
  let muted = Settings(prefs: prefs)
  precondition(muted.rules["teh"] == "")
  func corrected(_ input: String) -> String {
    let n = tk_preview(input, &output, output.count)
    return String(decoding: output.prefix(n), as: UTF16.self)
  }
  precondition(corrected("teh ") == "teh ")
  settings.rules["teh"] = "test"
  precondition(corrected("teh ") == "test ")
  settings.rules.removeValue(forKey: "teh")
  precondition(corrected("teh ") == "the ")
  // Erasing while the real Backspace is still held starts with a release of that
  // key, so the window server does not take the erase for a repeat.
  do {
    let physical = CGEvent(keyboardEventSource: nil, virtualKey: 1, keyDown: true)!
    physical.flags = []
    let units: [UInt16] = [8, 0x103, 0x73]
    for held in [false, true] {
      var events: [CGEvent] = []
      var keys = Input.HeldKeys()
      if held { keys.note(51, down: true) }
      precondition(
        Input.replace(
          physical, units: units[...], count: 2, direct: true, split: false,
          held: keys, post: { events.append($0) }) == false)
      let sent = events.map { (Int($0.getIntegerValueField(.keyboardEventKeycode)), $0.type) }
      precondition(sent.allSatisfy { $0.0 == 51 })
      precondition(sent.count == (held ? 3 : 2))
      precondition(sent.first?.1 == (held ? .keyUp : .keyDown))
      precondition(events.dropFirst(held ? 1 : 0).map { $0.type } == [.keyDown, .keyUp])
    }
  }
  // New text never travels on a letter that is still down, such as the "a" of
  // "haf" when the tone key arrives before that letter is released.
  do {
    let letters = [0, 1, 2, 3, 38, 40]
    for current in letters + [15, 33] {
      for mask in 0..<(1 << letters.count) {
        var keys = Input.HeldKeys()
        for (i, code) in letters.enumerated() where mask & (1 << i) != 0 {
          keys.note(code, down: true)
        }
        let free = letters.filter { $0 != current && !keys.contains($0) }
        precondition(keys.carrier(besides: current) == free.first)
        let physical = CGEvent(
          keyboardEventSource: nil, virtualKey: CGKeyCode(current), keyDown: true)!
        physical.flags = []
        let units: [UInt16] = [8, 0xe0]
        var events: [CGEvent] = []
        let result = Input.replace(
          physical, units: units[...], count: 1, direct: false, split: true, held: keys,
          post: { events.append($0) })
        precondition(result == (free.isEmpty ? nil : true))
        precondition(events.count == (free.isEmpty ? 0 : 4))
        precondition(
          events.dropFirst(2).allSatisfy {
            Int($0.getIntegerValueField(.keyboardEventKeycode)) == free[0]
          })
      }
    }
    var keys = Input.HeldKeys()
    for code in [0, 63, 64, 127] {
      keys.note(code, down: true)
      precondition(keys.contains(code))
      keys.note(code, down: false)
      precondition(!keys.contains(code))
    }
    keys.note(128, down: true)
    precondition(!keys.contains(128) && !keys.contains(-1))
  }
  precondition(Input.chatWithoutField(gameMode: 2, chatting: true))
  precondition(Input.chatWithoutField(gameMode: 3, chatting: true))
  precondition(!Input.chatWithoutField(gameMode: 1, chatting: true))
  precondition(!Input.chatWithoutField(gameMode: 2, chatting: false))
  precondition(!Input.chatWithoutField(gameMode: 0, chatting: true))
  precondition(!Input.chatWithoutField(gameMode: 4, chatting: true))
  settings.status = .ready
  settings.apps = [
    "com.apple.TextEdit": AppPreset(name: "TextEdit", vietnamese: false),
    "com.apple.Safari": AppPreset(name: "Safari", vietnamese: true),
    "com.apple.Terminal": AppPreset(name: "Terminal", vietnamese: nil),
  ]
  let screens = SectionID.allCases.map { ($0, true, "page-\($0.rawValue)", 1) }
  for (page, enabled, file, theme) in screens + [
    (.home, false, "settings-off", 1), (.home, true, "settings", 1), (.home, true, "dark", 2),
    (.general, true, "general-dark", 2), (.text, true, "fix", 1), (.method, true, "convert", 1),
    (.text, true, "fix-dark", 2),
  ] {
    settings.page = page
    settings.textTab = file.hasPrefix("fix") || file == "page-2" && false ? 1 : 0
    settings.convertOpen = file == "convert"
    settings.theme = theme
    settings.enabled = enabled
    settings.hot = 0
    let host = NSHostingView(
      rootView: Panel(s: settings, version: "0.3.7").frame(width: 1120, height: 780))
    let size = host.fittingSize
    let window = NSWindow(
      contentRect: NSRect(origin: .zero, size: size), styleMask: [.titled], backing: .buffered,
      defer: false)
    window.contentView = host
    host.frame.size = size
    host.layoutSubtreeIfNeeded()
    if file == "fix" { consecutiveRules(window, settings) }
    let rep = host.bitmapImageRepForCachingDisplay(in: host.bounds)!
    host.cacheDisplay(in: host.bounds, to: rep)
    try! rep.representation(using: .png, properties: [:])!.write(
      to: URL(fileURLWithPath: "build/\(file).png"))
  }
  let editor = Editor(frame: NSRect(x: 0, y: 0, width: 360, height: 60))
  let box = NSWindow(
    contentRect: editor.frame, styleMask: [.titled], backing: .buffered, defer: false)
  box.contentView = editor
  box.makeFirstResponder(editor)
  let clipboardCount = NSPasteboard.general.changeCount
  panelTest()
  replacementTest(split: false)
  replacementTest(split: true)
  tk_configure(false, true, false)
  tk_options(true, true)
  precondition(tk_add("tp", "Thành phố"))
  for char
    in "oo\u{7f}w ww uw [[ ]] ][ thw tieengs Vieetj ] [ ]s [f tp zoo zooo nooij nhaanj nôij nawng ee xin chafo cacs\u{7f}\u{7f}\u{7f}cacs xoas\u{7f}as khuyeens \u{7f}s ddang \u{7f}s khachs f\u{7f}\u{7f}f khachsf khafch ddang a boor\u{7f}\u{7f}\u{7f}\u{7f}\u{7f}s"
  {
    let key = NSEvent.keyEvent(
      with: .keyDown, location: .zero, modifierFlags: [], timestamp: 0,
      windowNumber: box.windowNumber, context: nil, characters: String(char),
      charactersIgnoringModifiers: String(char), isARepeat: false,
      keyCode: char == "\u{7f}" ? 51 : 0)!
    editor.keyDown(with: key)
  }
  print(editor.string)
  precondition(
    editor.string
      == "ư w ư [ ] ươ thư tiếng Việt ư ơ ứ ờ Thành phố zô zoo nội nhận nội năng ê xin chào các xoá khuyến đáng khàch khàch khàch đáng"
  )
  precondition(clipboardCount == NSPasteboard.general.changeCount)
  print("Clipboard change count unchanged")
  settings.pairs = ["tp": "Thành phố"]
  settings.free = false
  settings.hot = 2
  settings.expand = true
  let check = Settings(prefs: prefs)
  precondition(check.pairs["tp"] == "Thành phố" && check.hot == 2 && !check.free && check.expand)
  print("Settings round-trip passed")
}

// Exercise actual CGEvent → NSEvent conversion in an isolated AppKit view.
// No events are posted to another app or a terminal.
private func replacementTest(split: Bool) {
  tk_configure(false, true, false)
  let text = NSTextView(frame: NSRect(x: 0, y: 0, width: 560, height: 120))
  text.isAutomaticSpellingCorrectionEnabled = false
  let box = NSWindow(
    contentRect: text.frame, styleMask: [.titled], backing: .buffered, defer: false)
  box.contentView = text
  box.makeFirstResponder(text)
  let sample =
    "nhaamf nawng nhaanj nooij nhamaf tieengs tooi thif sao mooxi cacs xoas teex kieemr tra [[ ]] w ww ][ ws"

  var buf = [UInt16](repeating: 0, count: Int(TK_CAPACITY))
  var seq = [UInt16](repeating: 0, count: 2 * Int(TK_CAPACITY) + 2)
  for (index, c) in sample.utf16.enumerated() {
    var erase: Int32 = 0
    let n = tk_key(UInt32(c), false, false, &erase, &buf)
    if n == TK_CONSUMED { continue }
    if n == 0 {
      text.insertText(String(decoding: [c], as: UTF16.self), replacementRange: text.selectedRange())
      continue
    }
    let total = tk_sequence(false, erase, buf, n, &seq)
    let payload = seq.prefix(Int(total))
    var events: [CGEvent] = []
    let physical = CGEvent(keyboardEventSource: nil, virtualKey: 1, keyDown: true)!
    physical.flags = []
    let consume = Input.replace(
      physical, units: payload, count: Int(n),
      direct: true, split: split, post: { events.append($0) })
    precondition(consume == false)
    precondition(events.count == 2 * (Int(erase) + (split ? Int(n) - 1 : 0)))
    precondition(physical.getIntegerValueField(.keyboardEventKeycode) == 1)
    if index == 5 {
      precondition(text.string == "nhâm")
      precondition(erase == 2 && n == 2)
      precondition(NSEvent(cgEvent: physical)?.characters == (split ? "m" : "ầm"))
      var macro: [CGEvent] = []
      precondition(
        Input.replace(
          physical, units: payload, count: Int(n), direct: false,
          split: false, post: { macro.append($0) }) == true)
      precondition(macro.count == 8)
    }
    events.append(physical)
    for event in events {
      let key = NSEvent(cgEvent: event)!
      if key.type == .keyDown {
        // The window server assigns a target window when dispatching a CGEvent.
        // Recreate that binding locally rather than posting a global event.
        let local = NSEvent.keyEvent(
          with: .keyDown, location: .zero, modifierFlags: [],
          timestamp: key.timestamp, windowNumber: box.windowNumber, context: nil,
          characters: key.characters!,
          charactersIgnoringModifiers: key.charactersIgnoringModifiers!,
          isARepeat: false, keyCode: key.keyCode)!
        text.keyDown(with: local)
      }
    }
  }
  print("Physical key, split =", split, text.string)
  precondition(
    text.string == "nhầm năng nhận nội nhầm tiếng tôi thì sao mỗi các xoá tễ kiểm tra [ ] ư w ươ ứ")
  tk_reset()
}

// Deterministic tests for a slow accessibility provider. A later read must
// positively confirm the caret and the original target before any deletion.
// Decisions follow what the application and the field publish. No names.
private func traitsTest() {
  func field(_ role: String = "AXTextArea", web: Bool = false, chromium: Bool = false,
    rich: Bool = false, suggestions: Bool = false) -> Input.EditorTraits {
    Input.EditorTraits(
      role: role, suggestions: suggestions, contentEditable: rich, web: web, chromium: chromium)
  }
  // Every engine takes key events. Chromium acknowledges an AXSelectedText write
  // without applying it ("dowwww" gave "doưưư"), and Gecko 162.0.2 inserts the
  // text without replacing the range ("haf" gave "hàa").
  for chromium in [true, false] {
    for rich in [true, false] {
      let page = field(web: true, chromium: chromium, rich: rich)
      precondition(!page.toneRange && page.split && page.codePointErase == chromium)
    }
  }
  // Its own controls, the address bar among them, remove a whole letter.
  let bar = field("AXTextField", chromium: true)
  precondition(!bar.codePointErase && !bar.toneRange && bar.split)
  let native = field()
  precondition(native.toneRange && !native.split && !native.codePointErase)
  precondition(field(suggestions: true).split)
  precondition(!Input.EditorTraits(role: "AXScrollArea", hidden: true).toneRange)
  precondition(field("AXTextField").singleLine && field("AXComboBox").singleLine)
  precondition(!field().singleLine)

  let disk = FileManager.default
  let root = disk.temporaryDirectory.appendingPathComponent("tkey-" + UUID().uuidString)
  defer { try? disk.removeItem(at: root) }
  func bundle(_ name: String, _ files: [String] = [], schemes: [String] = []) -> URL {
    let app = root.appendingPathComponent(name)
    for file in files + ["Contents/PkgInfo"] {
      let url = app.appendingPathComponent(file)
      try! disk.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
      precondition(disk.createFile(atPath: url.path, contents: Data()))
    }
    let info: [String: Any] = [
      "CFBundleIdentifier": "org.example." + name, "CFBundlePackageType": "APPL",
      "CFBundleURLTypes": [["CFBundleURLSchemes": schemes]],
    ]
    try! PropertyListSerialization.data(fromPropertyList: info, format: .xml, options: 0)
      .write(to: app.appendingPathComponent("Contents/Info.plist"))
    return app
  }
  let engine = "Contents/Frameworks/Renamed Engine.framework/Resources/icudtl.dat"
  precondition(AppTraits(bundle: bundle("Shell.app", [engine])) == AppTraits(chromium: true))
  precondition(
    AppTraits(bundle: bundle("New Browser.app", [engine], schemes: ["HTTP", "https"]))
      == AppTraits(chromium: true, browser: true))
  precondition(
    AppTraits(bundle: bundle("Reader.app", schemes: ["http", "https"])) == AppTraits(browser: true))
  precondition(AppTraits(bundle: bundle("Mail.app", schemes: ["mailto", "https"])) == AppTraits())
  let hosted = bundle("Chat.app", ["Contents/Helpers/View.app/" + engine])
  precondition(AppTraits(bundle: hosted) == AppTraits(embeds: true))
  precondition(
    AppTraits(bundle: bundle("Plain.app", ["Contents/Helpers/Agent.app/Contents/PkgInfo"]))
      == AppTraits())
  precondition(AppTraits(bundle: nil) == AppTraits())
  precondition(
    AppTraits(bundle: URL(fileURLWithPath: "/System/Applications/TextEdit.app")) == AppTraits())
  precondition(AppTraits.contains(hosted, hosted.appendingPathComponent("Contents/Helpers/View.app")))
  precondition(!AppTraits.contains(hosted, hosted))
  precondition(!AppTraits.contains(hosted, URL(fileURLWithPath: hosted.path + ".other/Contents/A")))
  precondition(
    !AppTraits.contains(hosted, hosted.appendingPathComponent("Contents/../../Other.app")))
  precondition(!AppTraits.contains(hosted, nil))

  func next(_ chromium: Bool, _ manual: Bool?, failed: Bool = false, shared: Bool = false) -> String? {
    WebAccessibility.next(chromium: chromium, manual: manual, manualFailed: failed, shared: shared)
  }
  // Electron says it has a switch, whatever framework name it ships with.
  precondition(next(false, false) == WebAccessibility.manual)
  precondition(next(true, true) == nil)
  // An old Electron accepts the switch without publishing it.
  precondition(next(true, nil) == WebAccessibility.manual)
  precondition(next(true, nil, failed: true) == WebAccessibility.shared)
  precondition(next(true, nil, failed: true, shared: true) == nil)
  precondition(next(true, false, failed: true) == WebAccessibility.shared)
  // Never disturb an application that has no Chromium in it.
  precondition(next(false, nil) == nil)
  precondition(next(false, false, failed: true) == nil)

  typealias Window = KeyboardPanel.Window
  func above(_ windows: [Window]) -> [pid_t] { KeyboardPanel.candidates(windows, front: 1, own: 9) }
  precondition(above([Window(pid: 1, layer: 0, height: 700), Window(pid: 2, layer: 0, height: 700)]).isEmpty)
  precondition(above([
    Window(pid: 3, layer: 25, height: 24), Window(pid: 9, layer: 3, height: 90),
    Window(pid: 1, layer: 3, height: 90), Window(pid: 2, layer: 23, height: 60),
    Window(pid: 2, layer: 23, height: 60), Window(pid: 4, layer: 0, height: 60),
    Window(pid: 1, layer: 0, height: 700), Window(pid: 5, layer: 0, height: 700),
  ]) == [2, 4])
  precondition(above((10..<30).map { Window(pid: $0, layer: 8, height: 60) }).count == 8)
  func look(_ now: Double, watch: Double = 0, asked: Double = 0) -> Bool {
    KeyboardPanel.shouldSearch(now: now, watchUntil: watch, asked: asked)
  }
  precondition(look(10) && look(10, watch: 11, asked: 9.9) && !look(10, asked: 9.9))
  // Notification Center claims the keyboard and has no element to receive it.
  let field = AXUIElementCreateSystemWide()
  var missing = AXError.noValue
  let none = AXValueCreate(.axError, &missing)!
  precondition(KeyboardPanel.answer(.success, [true, field]) == .yes)
  precondition(KeyboardPanel.answer(.success, [true, none]) == .unfocused)
  precondition(KeyboardPanel.answer(.success, [false, field]) == .no)
  precondition(KeyboardPanel.answer(.success, []) == .no)
  precondition(KeyboardPanel.answer(.apiDisabled, []) == .no)
  precondition(KeyboardPanel.answer(.cannotComplete, []) == .silent)
  print("Application and field trait tests passed")
}

private func caretTest() {
  func permits(_ samples: [Input.Caret], same: Bool = true, bar: Bool = false) -> Bool {
    var index = 0
    return Input.allowErase(
      2, inBar: bar,
      read: {
        defer { index += 1 }
        return samples[min(index, samples.count - 1)]
      }, retry: { _ in same })
  }
  precondition(permits([.position(0, 0), .position(1, 0), .position(2, 0)]))
  precondition(!permits([.position(1, 0)]))
  precondition(!permits([.position(1, 0), .position(2, 0)], same: false))
  precondition(!permits([.position(0, 0), .unavailable]))
  precondition(!permits([.position(0, 0), .invalid]))
  precondition(!permits([.position(3, 1), .position(3, 0)]))
  precondition(!permits([.position(NSNotFound, 0)]))
  precondition(!permits([.invalid]))
  precondition(permits([.unavailable]))
  precondition(permits([.position(3, 1)], bar: true))
  // The text before the caret must still end with the last delivered unit.
  func confirmed(_ answers: [Bool?], carets: Int = 5) -> Bool {
    var index = 0
    return Input.allowErase(
      2, inBar: false,
      read: { .position(carets, 0) }, retry: { _ in true },
      confirm: { _ in
        defer { index += 1 }
        return answers[min(index, answers.count - 1)]
      })
  }
  precondition(confirmed([true]))
  precondition(confirmed([nil]))
  precondition(!confirmed([false]))
  precondition(confirmed([false, true]))
  precondition(!confirmed([false, false, false, false]))
  // A field that still shows an earlier state of the word is given more time.
  // One that shows another text is refused as soon as before.
  func arrives(after misses: Int, late: Bool, settling: Bool = true) -> (Bool, Int) {
    var reads = 0
    let safe = Input.allowErase(
      1, inBar: false, settling: settling, lagging: { late },
      read: { reads += 1; return .position(5, 0) }, retry: { _ in true },
      confirm: { _ in reads > misses })
    return (safe, reads)
  }
  precondition(arrives(after: 5, late: false) == (true, 6))
  precondition(arrives(after: 12, late: false) == (false, 6))
  precondition(arrives(after: 40, late: true) == (true, 41))
  precondition(arrives(after: 99, late: true) == (false, 65))
  precondition(arrives(after: 12, late: true, settling: false) == (false, 4))
  var typed = Input.DeliveredSuffix()
  for unit in Array("a h".utf16) { typed.record(unit) }
  // A rich editor stores a space as a no-break space. No other text matches.
  precondition(typed.matches(erase: 3) { _ in Array("a\u{a0}h".utf16) } == true)
  precondition(typed.matches(erase: 3) { _ in Array("a\u{2009}h".utf16) } == false)
  precondition(Input.comparable(0x61) == 0x61)
  precondition(Input.comparable(0x301) == nil)
  precondition(Input.comparable(0xd83d) == nil)
  precondition(Input.comparable(nil) == nil)
}

// Search providers select an inline completion and can rewrite the field
// after our events, so the erase is lost. The repair must only recognise an
// under-erased copy of the intended result.
private func panelTest() {
  func units(_ text: String) -> [UInt16] { Array(text.utf16) }
  // Each step is a plain letter, or a number of letters replaced by a text.
  func word(_ steps: [(Int, String)], from start: Int = 0) -> Input.SearchWord {
    var word = Input.SearchWord()
    word.begin(at: start)
    for (erase, text) in steps {
      if erase == 0 { units(text).forEach { word.record($0) } }
      else { word.replace(erase: erase, with: units(text)[...]) }
    }
    return word
  }
  func fixed(_ word: Input.SearchWord, _ field: String, selected: Int = 0, after: Int = 0) -> String? {
    let value = units(field)
    let caret = value.count - selected - after
    guard case .wrong(let text, let position) = word.check(value, caret: caret, selected: selected)
    else { return nil }
    precondition(position == text.count - after)
    return String(decoding: text, as: UTF16.self)
  }
  // "vie" + e: the old e stayed.
  let vie = word([(0, "vie"), (1, "ê")])
  precondition(vie.suspect && fixed(vie, "vieê") == "viê")
  precondition(vie.check(units("viê"), caret: 3, selected: 0) == .right)
  // One or both of two Backspaces were lost.
  let cac = word([(0, "cac"), (2, "ác")])
  precondition(fixed(cac, "caác") == "các" && fixed(cac, "cacác") == "các")
  precondition(cac.check(units("các"), caret: 3, selected: 0) == .right)
  // The panel answers only after the next letters. The damage is still there.
  let late = word([(0, "d"), (1, "đ"), (0, "u"), (1, "ư"), (0, "o")])
  precondition(fixed(late, "dđưo") == "đưo" && fixed(late, "đuưo") == "đưo")
  precondition(late.check(units("đưo"), caret: 3, selected: 0) == .right)
  // Keys that the panel has not handled yet, or another text.
  for field in ["", "d", "đ", "dđ", "đu", "đuư", "safari"] {
    precondition(late.check(units(field), caret: units(field).count, selected: 0) == .unknown)
  }
  // Only the typed word is changed. A completion is not part of the text.
  let second = word([(0, "ha"), (1, "à")], from: 4)
  precondition(fixed(second, "xin haà") == "xin hà")
  precondition(fixed(second, "xin haà!", after: 1) == "xin hà!")
  precondition(fixed(second, "xin haà noi", selected: 4) == "xin hà")
  precondition(second.check(units("xin haà noi"), caret: 7, selected: 2) == .unknown)
  precondition(second.check(units("à"), caret: 1, selected: 0) == .unknown)
  // Combining marks can be erased by grapheme, so they are never repaired.
  precondition(!word([(0, "e"), (1, "e\u{302}")]).suspect)
  precondition(!word([(0, "e\u{302}"), (1, "e")]).suspect)
  // An edit of older text, or a word whose start could not be read.
  precondition(!word([(0, "a"), (2, "á")]).suspect)
  var unread = Input.SearchWord()
  unread.record(100)
  unread.replace(erase: 1, with: units("đ")[...])
  precondition(!unread.suspect && unread.check(units("dđ"), caret: 2, selected: 0) == .unknown)
  var done = vie
  done.settle()
  precondition(!done.suspect && done.check(units("vieê"), caret: 4, selected: 0) == .unknown)
  for (prefix, erase, insert, expected) in [
    ("te", 1, "ê", "tê"), ("tê", 1, "ễ", "tễ"), ("cac", 2, "ác", "các"),
  ] {
    for suggested in [false, true] {
      var actual = prefix
      var selection = suggested
      if selection { actual += " suggestion" }
      var seq = [UInt16](repeating: 0, count: 2 * Int(TK_CAPACITY) + 2)
      let units = Array(insert.utf16)
      let count = tk_sequence(true, Int32(erase), units, Int32(units.count), &seq)
      let physical = CGEvent(keyboardEventSource: nil, virtualKey: 1, keyDown: true)!
      physical.flags = []
      var events: [CGEvent] = []
      precondition(
        Input.replace(
          physical, units: seq.prefix(Int(count)), count: units.count,
          direct: true, split: false, post: { events.append($0) }) == false)
      events.append(physical)
      for event in events where event.type == .keyDown {
        let key = NSEvent(cgEvent: event)!
        if selection {
          actual = prefix
          selection = false
          if key.keyCode == 51 { continue }
        }
        if key.keyCode == 51 { actual.removeLast() } else { actual.append(key.characters!) }
      }
      precondition(actual == expected)
    }
  }
  print("Search completion tests passed")
}
private func consecutiveRules(_ window: NSWindow, _ s: Settings) {
  func editors(_ view: NSView) -> [Editor] {
    if let editor = view as? Editor { return [editor] }
    return view.subviews.flatMap(editors)
  }
  func tick() {
    RunLoop.main.run(until: Date(timeIntervalSinceNow: 0.035))
    window.contentView?.layoutSubtreeIfNeeded()
  }
  func type(_ raw: String) {
    for char in raw {
      let code: UInt16 = char == "\r" ? 36 : (char == "\t" ? 48 : 0)
      let event = NSEvent.keyEvent(
        with: .keyDown, location: .zero, modifierFlags: [], timestamp: 0,
        windowNumber: window.windowNumber, context: nil, characters: String(char),
        charactersIgnoringModifiers: String(char), isARepeat: false, keyCode: code)!
      (window.firstResponder as? Editor)?.keyDown(with: event)
      tick()
    }
  }
  tick()
  let fields = editors(window.contentView!)
  precondition(fields.count == 2)
  let first = fields[0]
  let second = fields[1]
  window.makeFirstResponder(first)
  let old = s.rules
  type("bt\tbieets\r")
  precondition(s.rules["bt"] == "biết" && window.firstResponder === first)
  type("dc\rddwowcj\r")
  precondition(s.rules["dc"] == "được" && window.firstResponder === first)
  precondition(s.rules["bt"] == "biết" && first.string.isEmpty && second.string.isEmpty)
  type("ko\tkhoong\r")
  precondition(s.rules["ko"] == "không")
  s.rules = old
  tick()
  print("Repeated rule entry and keyboard focus passed")
}
