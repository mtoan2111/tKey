// SPDX-License-Identifier: GPL-2.0-or-later
import AppKit
import Foundation

final class Updater: ObservableObject {
  private let prefs: UserDefaults
  @Published var automatic: Bool { didSet { prefs.set(automatic, forKey: "updateCheck") } }
  @Published var preload: Bool { didSet { prefs.set(preload, forKey: "updateDownload") } }
  @Published private(set) var busy = false
  @Published private(set) var message = "Nguồn cập nhật · GitHub Releases"
  private var ready: (String, Data)?
  var title: String { ready == nil ? "Kiểm tra ngay" : "Cài bản mới" }
  init(_ prefs: UserDefaults) {
    self.prefs = prefs
    prefs.register(defaults: ["updateCheck": true, "updateDownload": true])
    automatic = prefs.bool(forKey: "updateCheck")
    preload = prefs.bool(forKey: "updateDownload")
  }
  private static func error(_ code: Int32) -> String {
    switch code {
    case -5: return "Chưa có bản phát hành trên GitHub."
    case -4: return "Chữ ký không hợp lệ. Đã huỷ cập nhật."
    case -3: return "Thiếu bộ cài macOS hoặc tệp chữ ký."
    case -2: return "Thông tin bản phát hành không hợp lệ."
    default: return "Không kết nối được GitHub. Hãy thử lại sau."
    }
  }

  func check(manual: Bool = false) {
    guard !busy else { return }
    let now = Date().timeIntervalSince1970
    let last = prefs.double(forKey: "lastUpdateCheck")
    if !manual && (!automatic || (now >= last && now - last < 86400)) { return }
    if manual, let (version, data) = ready {
      ask(version, data)
      return
    }
    busy = true
    message = "Đang kiểm tra GitHub…"
    Task { @MainActor in
      let (status, next) = await Task.detached(priority: .utility) {
        var buffer = [CChar](repeating: 0, count: 32)
        let code = tk_update_check(&buffer)
        return (code, String(cString: buffer))
      }.value
      busy = false
      // A check that never reached GitHub is not today's check: the next
      // timer tick tries again. Every other result waits a day.
      if status != -1 { prefs.set(now, forKey: "lastUpdateCheck") }
      if status < 0 {
        message = Self.error(status)
        return
      }
      if status == 0 {
        ready = nil
        message = "Bạn đang dùng phiên bản mới nhất."
        return
      }
      guard manual || automatic else { return }
      if let (version, data) = ready, version == next {
        ask(next, data)
        return
      }
      ready = nil
      if preload { download(next, confirmed: false) } else { ask(next, nil) }
    }
  }
  private func ask(_ version: String, _ data: Data?) {
    let current =
      Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "tKey"
    message = data == nil ? "Có phiên bản \(version)." : "Đã xác minh bản \(version). Sẵn sàng cài."
    let alert = NSAlert()
    alert.messageText = "Đã có tKey \(version)"
    alert.informativeText =
      "Bạn đang dùng \(current). tKey sẽ mở lại sau khi cập nhật và giữ các cài đặt hiện tại."
    alert.addButton(withTitle: "Để sau")
    alert.addButton(withTitle: data == nil ? "Tải và cài đặt" : "Cập nhật ngay")
    alert.addButton(withTitle: "Xem thay đổi")
    busy = true
    let answer = alert.runModal()
    busy = false
    if answer == .alertThirdButtonReturn {
      if let url = URL(string: "https://github.com/mtoan2111/tKey/releases/tag/v\(version)") {
        NSWorkspace.shared.open(url)
      }
    } else if answer == .alertSecondButtonReturn {
      if let data { install(data, version) } else { download(version, confirmed: true) }
    }
  }
  private func download(_ version: String, confirmed: Bool) {
    busy = true
    message = "Đang tải và xác minh bản \(version)…"
    Task { @MainActor in
      let (code, data) = await Task.detached(priority: .utility) {
        var package = Data()
        let result = withUnsafeMutablePointer(to: &package) { pointer in
          tk_update_download(version, pointer) { ctx, bytes, length in
            if let ctx, let bytes {
              ctx.assumingMemoryBound(to: Data.self).pointee = Data(bytes: bytes, count: length)
            }
          }
        }
        return (result, package)
      }.value
      busy = false
      guard code == 0, !data.isEmpty else {
        // The release is known but was not fetched: look again at the next tick.
        if code == -1 { prefs.removeObject(forKey: "lastUpdateCheck") }
        message = Self.error(code)
        return
      }
      ready = (version, data)
      if confirmed { install(data, version) } else { ask(version, data) }
    }
  }

  private static func run(_ path: String, _ args: [String]) throws -> Bool {
    let p = Process()
    p.executableURL = URL(fileURLWithPath: path)
    p.arguments = args
    p.standardOutput = FileHandle.nullDevice
    try p.run()
    p.waitUntilExit()
    return p.terminationStatus == 0
  }

  private func install(_ data: Data, _ version: String) {
    let destination = FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent(
      "Applications/tKey.app")
    guard destination.standardizedFileURL.path == Bundle.main.bundleURL.standardizedFileURL.path
    else {
      message = "Hãy dùng bộ cài trong GitHub Releases để cập nhật bản nằm ngoài ~/Applications."
      NSWorkspace.shared.open(URL(string: "https://github.com/mtoan2111/tKey/releases/latest")!)
      return
    }
    busy = true
    message = "Đang cài tKey \(version)…"
    Task { @MainActor in
      let installed = await Task.detached(priority: .utility) {
        let fm = FileManager.default
        let dir = fm.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        do {
          try fm.createDirectory(
            at: dir, withIntermediateDirectories: false, attributes: [.posixPermissions: 0o700])
          defer { try? fm.removeItem(at: dir) }
          let file = dir.appendingPathComponent("tKey.pkg")
          try data.write(to: file, options: .withoutOverwriting)
          guard try Self.run("/usr/sbin/spctl", ["--assess", "--type", "install", file.path]),
            try Self.run(
              "/usr/sbin/installer", ["-pkg", file.path, "-target", "CurrentUserHomeDirectory"]),
            try Self.run(
              "/usr/bin/codesign", ["--verify", "--strict", "--deep", destination.path]),
            let info = NSDictionary(
              contentsOf: destination.appendingPathComponent("Contents/Info.plist")),
            info["CFBundleIdentifier"] as? String == "vn.tkey.input",
            info["CFBundleShortVersionString"] as? String == version
          else { return false }
          return true
        } catch { return false }
      }.value
      busy = false
      guard installed else {
        message = "Không thể xác minh hoặc cài bản mới. Hãy kiểm tra bộ cài trên GitHub."
        return
      }
      ready = nil
      message = "Đã cài bản mới. Hãy mở lại tKey."
      // Wait until the old menu-bar process exits before the single-instance check.
      let relaunch = Process()
      relaunch.executableURL = URL(fileURLWithPath: "/bin/sh")
      relaunch.arguments = [
        "-c", #"while kill -0 "$1" 2>/dev/null; do /bin/sleep 0.2; done; exec /usr/bin/open "$2""#,
        "tKey", String(getpid()), destination.path,
      ]
      do {
        try relaunch.run()
        NSApp.terminate(nil)
      } catch { return }
    }
  }
}
