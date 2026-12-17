// SPDX-License-Identifier: GPL-2.0-or-later
// Interactive macOS test for an already running copy of tKey. Only fixed
// lowercase sample letters and spaces. Never send commands, Return or Delete.
// Requires an idle desktop and permission to post events.
import AppKit
import Carbon.HIToolbox
import WebKit

private let keys: [Character: Int] = [
  "r": kVK_ANSI_R, "k": kVK_ANSI_K, "a": kVK_ANSI_A, "f": kVK_ANSI_F, "h": kVK_ANSI_H,
  "i": kVK_ANSI_I,
  "j": kVK_ANSI_J, "m": kVK_ANSI_M, "n": kVK_ANSI_N, "o": kVK_ANSI_O,
  "s": kVK_ANSI_S, "t": kVK_ANSI_T, "x": kVK_ANSI_X, " ": kVK_Space,
  "w": kVK_ANSI_W, "g": kVK_ANSI_G, "e": kVK_ANSI_E, "c": kVK_ANSI_C,
]
private let typed = "cacs xoas teex kieemr tra tooi thif sao mooxi nhaamf nawng nooij "
private let expected = "các xoá tễ kiểm tra tôi thì sao mỗi nhầm năng nội "

private func pause(_ ms: Int) async {
  try? await Task.sleep(nanoseconds: UInt64(ms) * 1_000_000)
}

@MainActor
private func requireTarget(_ win: NSWindow) async {
  // Pause the generator during secure input. Never change the OS setting.
  if IsSecureEventInputEnabled() {
    print("Paused for secure input")
    for _ in 0..<50 {
      if !IsSecureEventInputEnabled() || !win.isKeyWindow { break }
      await pause(20)
    }
  }
  guard NSApp.isActive, win.isKeyWindow,
    NSWorkspace.shared.frontmostApplication?.processIdentifier == getpid(),
    !IsSecureEventInputEnabled(),
    CGEventSource.flagsState(.combinedSessionState).intersection(
      [.maskCommand, .maskControl, .maskAlternate, .maskShift, .maskAlphaShift]).isEmpty
  else {
    print(
      "Stopped. Active:", NSApp.isActive, "key window:", win.isKeyWindow,
      "front:", NSWorkspace.shared.frontmostApplication?.processIdentifier == getpid(),
      "secure:", IsSecureEventInputEnabled())
    exit(3)
  }
}

@MainActor
private func send(_ char: Character, down: Bool) {
  let code = CGKeyCode(keys[char]!)
  let key = CGEvent(keyboardEventSource: nil, virtualKey: code, keyDown: down)!
  key.flags = []
  var unit = String(char).utf16.first!
  key.keyboardSetUnicodeString(stringLength: 1, unicodeString: &unit)
  key.post(tap: .cgSessionEventTap)
}

@MainActor
private func test() async {
  let installed = NSRunningApplication.runningApplications(withBundleIdentifier: "vn.tkey.input")
  let prefs = UserDefaults(suiteName: "vn.tkey.input")
  let phrase =
    prefs?.bool(forKey: "modern") == true
    ? expected : expected.replacingOccurrences(of: "xoá", with: "xóa")
  guard CGPreflightPostEventAccess(), installed.count == 1,
    prefs?.bool(forKey: "expand") != true, prefs?.bool(forKey: "vni") != true,
    prefs?.object(forKey: "enabled") as? Bool != false
  else {
    print("Requires enabled tKey, Telex, no macros and previously authorized test host")
    exit(3)
  }
  let rect = NSRect(x: 0, y: 0, width: 660, height: 220)
  let win = NSWindow(contentRect: rect, styleMask: .titled, backing: .buffered, defer: false)
  let field = NSTextView(frame: rect)
  field.isAutomaticSpellingCorrectionEnabled = false
  field.isAutomaticTextReplacementEnabled = false
  field.isContinuousSpellCheckingEnabled = false
  field.font = .systemFont(ofSize: 18)
  win.contentView = field
  win.title = "tKey • Kiểm thử gõ nhanh • Chuyển cửa sổ để dừng"
  win.center()
  win.makeKeyAndOrderFront(nil)
  win.makeFirstResponder(field)
  NSApp.activate(ignoringOtherApps: true)
  await pause(600)
  await requireTarget(win)
  let config = WKWebViewConfiguration()
  config.websiteDataStore = .nonPersistent()
  let web = WKWebView(frame: rect, configuration: config)
  web.loadHTMLString(
    """
    <meta charset="utf-8"><style>body,textarea,div{font:18px sans-serif;white-space:pre-wrap}textarea,div{width:95%;min-height:70px;border:1px solid}</style>
    <div id="chat" role="textbox" contenteditable="true" spellcheck="false"></div>
    <textarea id="area" spellcheck="false"></textarea><input id="line" spellcheck="false">
    """, baseURL: nil)
  let single = NSTextField(frame: NSRect(x: 12, y: 150, width: 636, height: 34))
  let search = NSSearchField(frame: NSRect(x: 12, y: 150, width: 636, height: 34))
  let holder = NSView(frame: rect)
  holder.addSubview(single)
  holder.addSubview(search)
  var failures = 0
  var trials = 0
  var spaces = 0
  var matched = 0
  let modes = ["native", "single", "search", "chat", "area", "line"]
  for mode in modes {
    let box: NSTextField? = mode == "search" ? search : mode == "single" ? single : nil
    if let box {
      win.contentView = holder
      single.isHidden = box !== single
      search.isHidden = box !== search
      win.makeFirstResponder(box)
      await pause(120)
    }
    if mode == "chat" {
      win.contentView = web
      win.makeFirstResponder(web)
      await pause(400)
    }
    for (gap, burst, count) in [(12, 12, 1), (12, 0, 1), (5, 1, 2), (2, 0, 3)] {
      await requireTarget(win)
      if mode == "native" {
        field.string = ""
      } else if let box {
        guard let view = box.currentEditor() as? NSTextView else { exit(3) }
        view.isAutomaticSpellingCorrectionEnabled = false
        view.isAutomaticTextReplacementEnabled = false
        view.string = ""
      } else {
        _ = try! await web.evaluateJavaScript(
          """
          (()=>{let f=document.getElementById('\(mode)');f.textContent='';if('value' in f) f.value=''; f.focus();return f.id})()
          """)
      }
      await pause(65)
      var prev: Character = " "
      let sample = String(repeating: typed, count: count)
      var held: Character?
      for char in sample {
        let delay = char == " " || prev == " " ? burst : gap
        if delay > 0 { await pause(delay) }
        await requireTarget(win)
        if held == char {
          send(char, down: false)
          held = nil
        }
        send(char, down: true)
        if let previous = held { send(previous, down: false) }
        if gap <= 5 {
          held = char
        } else {
          send(char, down: false)
        }
        prev = char
      }
      if let previous = held { send(previous, down: false) }
      await pause(210)
      await requireTarget(win)
      var output = field.string
      if let box {
        output = box.currentEditor()?.string ?? ""
      } else if mode != "native" {
        output =
          (try! await web.evaluateJavaScript(
            "document.activeElement.value ?? document.activeElement.textContent")) as? String ?? ""
        output = output.replacingOccurrences(of: "\u{a0}", with: " ")
      }
      let want = String(repeating: phrase, count: count)
      trials += 1
      spaces += want.filter { $0 == " " }.count
      matched += output.filter { $0 == " " }.count
      let ok = output == want
      if !ok { failures += 1 }
      print(
        mode, "gap", gap, "space", burst, "ms", ok ? "OK" : "FAIL",
        "spaces", output.filter { $0 == " " }.count, "/", want.filter { $0 == " " }.count,
        ok
          ? ""
          : "first difference at \(zip(want,output).prefix(while: { $0.0 == $0.1 }).count), raw words \(typed.split(separator: " ").filter{ $0 != "sao" && output.contains($0) }), joined=\(output.contains("thíao"))"
      )
      fflush(stdout)
    }
  }
  print("Rapid trials", trials, "failures", failures, "spaces", matched, "/", spaces)
  exit(failures == 0 ? 0 : 1)
}

@main
struct RapidInput {
  @MainActor static func main() {
    let app = NSApplication.shared
    app.setActivationPolicy(.regular)
    Task { await test() }
    app.run()
  }
}
