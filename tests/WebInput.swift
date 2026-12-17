// SPDX-License-Identifier: GPL-2.0-or-later
// Local-only WebKit test. No CGEvent posting, global tap or real chat.
import AppKit
import WebKit

@MainActor
func webInputTest() async {
  let frame = NSRect(x: 0, y: 0, width: 460, height: 240)
  let window = NSWindow(contentRect: frame, styleMask: .titled, backing: .buffered, defer: false)
  let config = WKWebViewConfiguration()
  config.websiteDataStore = .nonPersistent()
  let web = WKWebView(frame: frame, configuration: config)
  window.title = "tKey • Kiểm thử ô nhập web"
  window.contentView = web
  window.makeKeyAndOrderFront(nil)
  window.makeFirstResponder(web)
  web.loadHTMLString("""
    <meta charset="utf-8"><style>body{font:18px sans-serif}div{border:1px solid;padding:6px}</style>
    <div contenteditable="true" role="textbox" aria-label="Tin nhắn" id="chat"></div>
    <div contenteditable="true" id="rich"></div>
    <textarea id="box"></textarea><input id="line">
    """, baseURL: nil)
  for _ in 0..<200 {
    try? await Task.sleep(nanoseconds: 20_000_000)
    if !web.isLoading { break }
  }
  tk_configure(false, false, false)
  precondition(tk_features(0, 0, 96, ""))
  precondition(tk_rule("ko", "không", true))
  for id in ["chat", "rich", "box", "line"] {
    tk_reset()
    _ = try! await web.evaluateJavaScript("document.getElementById('\(id)').focus(); document.activeElement.id")
    try? await Task.sleep(nanoseconds: 80_000_000)
    let raw = "nooij dung HaF Nooij nhaanj nhinf ddepj zoo nôij nawng ee xin chafo tooi thif sao mooxi cacs xoas kieemr tra khuyeens \u{8}s ddang \u{8}s khachs f\u{8}\u{8}f khachsf khafch ddang a boor\u{8}\u{8}\u{8}\u{8}\u{8}s hoanf\u{8} [[ ]] w ww ][ ws. ko chinhr suwax teh \u{8} teh. dduowngf"
    var out = [UInt16](repeating: 0, count: Int(TK_CAPACITY))
    var batch = [UInt16](repeating: 0, count: 2 * Int(TK_CAPACITY) + 2)
    for c in raw.utf16 {
      var erase: Int32 = 0
      let n = c == 32 && tk_plain_space() ? 0 : tk_key(UInt32(c), false, false, &erase, &out)
      if n == TK_CONSUMED { continue }
      let total = tk_sequence(false, erase, out, n, &batch)
      for u in total == 0 ? [c] : Array(batch.prefix(Int(total))) {
        let str = String(decoding: [u == 8 ? 127 : u], as: UTF16.self)
        let e = NSEvent.keyEvent(with: .keyDown, location: .zero, modifierFlags: [],
          timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: window.windowNumber,
          context: nil, characters: str, charactersIgnoringModifiers: str, isARepeat: false,
          keyCode: u == 8 ? 51 : 0)!
        web.keyDown(with: e)
      }
    }
    let expected = "nội dung Hà Nội nhận nhìn đẹp zô nội năng ê xin chào tôi thì sao mỗi các xóa kiểm tra khuyến đáng khàch khàch khàch đáng hòa [ ] ư w ươ ứ. Không chỉnh sửa teh the. Đường"
    var text = ""
    for _ in 0..<60 {
      try? await Task.sleep(nanoseconds: 25_000_000)
      text = try! await web.evaluateJavaScript(
        "document.activeElement.value ?? document.activeElement.innerText") as! String
      if text == expected { break }
    }
    print(id, text)
    if text != expected { exit(2) }
  }
  exit(0)
}

@main
struct WebInputTest {
  @MainActor static func main() {
    let app = NSApplication.shared
    app.setActivationPolicy(.accessory)
    app.activate(ignoringOtherApps: true)
    Task { await webInputTest() }
    app.run()
  }
}
