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
  precondition(Input.webFlag("com.openai.codex", electron: false) == "AXEnhancedUserInterface")
  precondition(Input.webFlag("com.microsoft.edgemac", electron: false) == "AXEnhancedUserInterface")
  precondition(Input.webFlag("com.apple.Safari", electron: false) == nil)
  precondition(Input.eraseByCodePoint("com.google.Chrome", electron: false))
  precondition(Input.eraseByCodePoint("com.anthropic.claudefordesktop", electron: true))
  precondition(Input.eraseByCodePoint("com.microsoft.teams2", electron: false))
  precondition(!Input.eraseByCodePoint("com.apple.TextEdit", electron: false))
  precondition(!Input.eraseByCodePoint("com.apple.Safari", electron: false))
  precondition(Input.eraseByCodePoint(inBar: false, target: true))
  precondition(!Input.eraseByCodePoint(inBar: true, target: true))
  precondition(!Input.eraseByCodePoint(inBar: false, target: false))
  precondition(!Input.isElectron(URL(fileURLWithPath: "/System/Applications/TextEdit.app")))
  // Chromium acknowledges an AXSelectedText write without applying it, so a
  // browser edit there must keep the event path (regression: "dowwww" gave "doưưư").
  func rangeEdit(_ id: String, electron: Bool = false) -> Bool {
    Input.rangeEdit(
      strict: Input.requiresRangeEdit(id), browser: Input.isBrowser(id),
      codePointErase: Input.eraseByCodePoint(id, electron: electron))
  }
  for id in ["com.google.Chrome", "com.microsoft.edgemac", "com.brave.Browser",
    "company.thebrowser.Browser", "com.vivaldi.Vivaldi", "com.operasoftware.Opera",
    "com.coccoc.Coccoc", "org.chromium.Chromium", "com.google.Chrome.canary"] {
    precondition(!rangeEdit(id), id)
  }
  for id in ["com.apple.Safari", "org.mozilla.firefox", "app.zen-browser.zen"] {
    precondition(rangeEdit(id), id)
  }
  for id in ["com.openai.atlas", "com.openai.chatgpt"] {
    precondition(rangeEdit(id, electron: true), id)
  }
  // The ChatGPT desktop app ignores an AXSelectedText write (regression: a tone
  // key was dropped, "chaof" gave "chao"), so it keeps the event path.
  precondition(!rangeEdit("com.openai.codex", electron: true))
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
  // Setter acknowledged but selection never moved (ChatGPT).
  precondition(Input.rangeSetterIgnored(status: .success, observed: false))
  precondition(!Input.rangeSetterIgnored(status: .success, observed: true))
  precondition(!Input.rangeSetterIgnored(status: .cannotComplete, observed: false))
  precondition(!Input.rangeSetterIgnored(status: .failure, observed: false))
  // Text write acknowledged but nothing changed, even on a second look.
  precondition(Input.textWriteIgnored(selectionIntact: true, textUnchanged: true, laterUnchanged: true))
  precondition(!Input.textWriteIgnored(selectionIntact: true, textUnchanged: true, laterUnchanged: false))
  precondition(!Input.textWriteIgnored(selectionIntact: false, textUnchanged: true, laterUnchanged: true))
  precondition(!Input.textWriteIgnored(selectionIntact: true, textUnchanged: false, laterUnchanged: false))
  precondition(!rangeEdit("com.apple.TextEdit"))
  precondition(Input.webFlag("org.example.chat", electron: true) == "AXManualAccessibility")
  let teams = URL(fileURLWithPath: "/Applications/Microsoft Teams.app")
  let view = teams.appendingPathComponent("Contents/Helpers/Microsoft Teams WebView.app")
  precondition(TeamsAccessibility.isWebView(view, in: teams))
  precondition(
    TeamsAccessibility.isWebView(
      view.appendingPathComponent(
        "Contents/Frameworks/Edge.framework/Helpers/Helper.app"), in: teams))
  precondition(!TeamsAccessibility.isWebView(teams, in: teams))
  precondition(!TeamsAccessibility.isWebView(URL(fileURLWithPath: view.path + ".other"), in: teams))
  precondition(
    !TeamsAccessibility.isWebView(
      view.appendingPathComponent(
        "../Unrelated.app"), in: teams))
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
  print("Field protection, caret, WebView2 and AX retry checks passed")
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
      precondition(
        Input.replace(
          physical, units: units[...], count: 2, direct: true, split: false,
          backspaceHeld: held, post: { events.append($0) }) == false)
      let keys = events.map { (Int($0.getIntegerValueField(.keyboardEventKeycode)), $0.type) }
      precondition(keys.allSatisfy { $0.0 == 51 })
      precondition(keys.count == (held ? 3 : 2))
      precondition(keys.first?.1 == (held ? .keyUp : .keyDown))
      precondition(events.dropFirst(held ? 1 : 0).map { $0.type } == [.keyDown, .keyUp])
    }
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
  func repair(_ actual: String, _ before: String, _ erase: Int, _ text: String) -> String? {
    let old = units(before)
    return Input.panelRepair(
      actual: units(actual), before: old, start: old.count, length: 0, erase: erase,
      text: units(text)
    ).map { String(decoding: $0, as: UTF16.self) }
  }
  // "vie" + e: the old e stayed.
  precondition(repair("vieê", "vie", 1, "ê") == "viê")
  precondition(repair("viê", "vie", 1, "ê") == nil)
  precondition(repair("vieêt", "viêt", 2, "êt") == nil)
  // One of two Backspaces was lost.
  precondition(repair("viêêt", "viet", 2, "êt") == nil)
  precondition(repair("vieêt", "vieet", 2, "êt") == nil)
  precondition(repair("vieêt", "viet", 2, "êt") == "viêt")
  precondition(repair("caác", "cac", 2, "ác") == "các")
  precondition(repair("cacác", "cac", 2, "ác") == "các")
  precondition(repair("các", "cac", 2, "ác") == nil)
  // Text typed after the edit, or a different result, is left alone.
  precondition(repair("viêt", "vie", 1, "ê") == nil)
  precondition(repair("tê suggestion", "te", 1, "ê") == nil)
  // Selection (inline completion) after the caret is dropped by the edit.
  let before = units("vie suggestion")
  precondition(
    Input.panelRepair(
      actual: units("vieê"), before: before, start: 3, length: 11, erase: 1, text: units("ê"))
      .map { String(decoding: $0, as: UTF16.self) } == "viê")
  // Combining marks can be erased by grapheme, so they are never repaired.
  precondition(
    Input.panelRepair(
      actual: units("e\u{302}\u{323}e\u{302}"), before: units("e\u{302}\u{323}"), start: 3,
      length: 0, erase: 1, text: units("e\u{302}")) == nil)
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
