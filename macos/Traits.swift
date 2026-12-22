// SPDX-License-Identifier: GPL-2.0-or-later
import AppKit

// What an application is built on, read from its own files. tKey keeps no list
// of application names: a browser, an Electron app or an embedded web view that
// did not exist when this was written is recognised the same way.
struct AppTraits: Equatable {
  // Ships Chromium's runtime: Chrome and its relatives, Electron, CEF.
  var chromium = false
  // Runs a separate web view application from inside its own bundle, so the
  // editor belongs to another process (WebView2).
  var embeds = false
  // Declares that it opens web addresses.
  var browser = false

  init(chromium: Bool = false, embeds: Bool = false, browser: Bool = false) {
    self.chromium = chromium
    self.embeds = embeds
    self.browser = browser
  }

  init(bundle: URL?) {
    guard let bundle else { return }
    chromium = Self.shipsChromium(bundle)
    embeds = !chromium && Self.children(bundle, "Contents/Helpers", "app").contains(where: Self.shipsChromium)
    let types = Bundle(url: bundle)?.infoDictionary?["CFBundleURLTypes"] as? [[String: Any]] ?? []
    let schemes = types.flatMap { $0["CFBundleURLSchemes"] as? [String] ?? [] }.map { $0.lowercased() }
    browser = schemes.contains("http") && schemes.contains("https")
  }

  private static func children(_ bundle: URL, _ folder: String, _ type: String) -> [URL] {
    let items = try? FileManager.default.contentsOfDirectory(
      at: bundle.appendingPathComponent(folder), includingPropertiesForKeys: nil)
    return (items ?? []).filter { $0.pathExtension == type }
  }

  // Every build of Chromium carries its own copy of the ICU data. The name of
  // the framework around it differs from one product to the next.
  private static func shipsChromium(_ bundle: URL) -> Bool {
    children(bundle, "Contents/Frameworks", "framework").contains {
      FileManager.default.fileExists(
        atPath: $0.appendingPathComponent("Resources/icudtl.dat").path)
    }
  }

  // Main thread only. The files of a running application do not change.
  private static var known: [URL: AppTraits] = [:]
  static func of(_ app: NSRunningApplication) -> AppTraits {
    guard let bundle = app.bundleURL else { return AppTraits() }
    if let traits = known[bundle] { return traits }
    let traits = AppTraits(bundle: bundle)
    known[bundle] = traits
    return traits
  }

  static func contains(_ bundle: URL, _ url: URL?) -> Bool {
    guard let path = url?.standardizedFileURL.path else { return false }
    return path.hasPrefix(bundle.standardizedFileURL.path + "/Contents/")
  }
}

// Web engines build their accessibility tree only when asked. Electron has its
// own switch. The shared one can disturb window managers, so it is used only
// where the application is known to run Chromium and has no switch of its own.
enum WebAccessibility {
  static let manual = "AXManualAccessibility"
  static let shared = "AXEnhancedUserInterface"

  // The next switch to turn on, or nil when nothing is left to do.
  static func next(chromium: Bool, manual: Bool?, manualFailed: Bool, shared: Bool) -> String? {
    if manual == true { return nil }
    if manual == false && !manualFailed { return Self.manual }
    guard chromium, !shared else { return nil }
    return manualFailed ? Self.shared : Self.manual
  }

  static func enable(_ target: AXUIElement, chromium: Bool) {
    func read(_ name: String) -> Bool? {
      var value: CFTypeRef?
      guard AXUIElementCopyAttributeValue(target, name as CFString, &value) == .success
      else { return nil }
      return (value as? Bool) == true
    }
    var failed = false
    while let name = next(
      chromium: chromium, manual: read(manual), manualFailed: failed, shared: read(shared) == true)
    {
      let result = AXUIElementSetAttributeValue(target, name as CFString, kCFBooleanTrue)
      // Web views can apply the shared switch and still report a failure.
      guard name == manual, result != .success else { return }
      failed = true
    }
  }

  // The editor can live in a process of its own, inside the application.
  static func enable(_ app: NSRunningApplication, traits: AppTraits) {
    var targets = [app]
    if traits.embeds, let bundle = app.bundleURL {
      targets += NSWorkspace.shared.runningApplications.filter {
        $0.processIdentifier != app.processIdentifier && AppTraits.contains(bundle, $0.bundleURL)
      }
    }
    for process in targets where !process.isTerminated {
      let target = AXUIElementCreateApplication(process.processIdentifier)
      guard AXUIElementSetMessagingTimeout(target, 0.15) == .success else { continue }
      enable(target, chromium: traits.chromium || traits.embeds)
    }
  }
}

// A launcher or quick-entry window takes the keyboard without becoming the
// active application. Spotlight is one of many. The active application, the
// target process of the key event and the system-wide focus all still name the
// window behind it. AppKit reports AXFrontmost for the application whose
// window holds the keyboard. Notification Center and some other system services
// always report it, with or without a window, so that alone proves nothing: the
// application must also name the element that takes the keys.
final class KeyboardPanel {
  enum Holder {
    case none, unknown
    case app(NSRunningApplication)
  }

  private var holder: NSRunningApplication?
  private var misses = 0
  private var watchUntil: TimeInterval = 0
  private var asked: TimeInterval = 0
  private var looking = false
  // Applications that answered the last time. Only these are asked during a
  // key press. The first question to an application, or one to a busy
  // application, takes tens of milliseconds and belongs to the background.
  private var prompt = Set<pid_t>()

  // The first list of windows takes far longer than the next ones.
  init() { look([0]) }

  // A shortcut or a click can open a panel. Letters do not.
  func expect() {
    watchUntil = ProcessInfo.processInfo.systemUptime + 2
    look([0.06, 0.12, 0.25, 0.5])
  }

  private func look(_ delays: [TimeInterval], again: Bool = false) {
    // The last panel is remembered until the next key, even after it closed. It
    // must not hide a new one.
    guard again || !looking, let delay = delays.first else {
      if again { looking = false }
      return
    }
    looking = true
    DispatchQueue.global(qos: .userInitiated).asyncAfter(deadline: .now() + delay) { [weak self] in
      let front = NSWorkspace.shared.frontmostApplication?.processIdentifier ?? 0
      var found: pid_t?
      var answered = Set<pid_t>()
      for pid in Self.candidates(front: front) {
        let answer = Self.ask(pid, patience: [0.2])
        if answer != .silent { answered.insert(pid) }
        if answer == .yes { found = pid; break }
      }
      DispatchQueue.main.async {
        guard let self else { return }
        self.prompt.formUnion(answered)
        if let found, self.holder?.processIdentifier != found,
          NSWorkspace.shared.frontmostApplication?.processIdentifier == front
        {
          self.hold(NSRunningApplication(processIdentifier: found))
        }
        self.look(Array(delays.dropFirst()), again: true)
      }
    }
  }

  private func hold(_ app: NSRunningApplication?) {
    holder = app
    misses = 0
  }

  static func shouldSearch(now: TimeInterval, watchUntil: TimeInterval, asked: TimeInterval) -> Bool {
    now < watchUntil || now - asked > 0.7
  }

  enum Answer {
    // `unfocused` claims the keyboard and has nothing to receive it.
    case silent, no, unfocused, yes
  }

  static func answer(_ result: AXError, _ values: [Any]) -> Answer {
    guard result != .cannotComplete else { return .silent }
    guard result == .success, values.count == 2, (values[0] as? Bool) == true else { return .no }
    // A missing attribute is returned as an error value inside the array.
    return CFGetTypeID(values[1] as CFTypeRef) == AXUIElementGetTypeID() ? .yes : .unfocused
  }

  private static func ask(_ pid: pid_t, patience: [Float]) -> Answer {
    // A service that draws inside the windows of others has none of its own.
    guard NSRunningApplication(processIdentifier: pid)?.activationPolicy != .prohibited
    else { return .no }
    let app = AXUIElementCreateApplication(pid)
    let keys = ["AXFrontmost", "AXFocusedUIElement"] as CFArray
    for limit in patience {
      var values: CFArray?
      guard AXUIElementSetMessagingTimeout(app, limit) == .success else { return .no }
      let result = AXUIElementCopyMultipleAttributeValues(app, keys, [], &values)
      let answer = Self.answer(result, values as? [Any] ?? [])
      if answer != .silent { return answer }
    }
    return .silent
  }

  func current(front: NSRunningApplication) -> Holder {
    let now = ProcessInfo.processInfo.systemUptime
    defer { asked = now }
    let search = Self.shouldSearch(now: now, watchUntil: watchUntil, asked: asked)
    let above = search ? Self.candidates(front: front.processIdentifier) : []
    if let panel = holder {
      if panel.isTerminated || panel.processIdentifier == front.processIdentifier
        || (search && !above.contains(panel.processIdentifier))
      {
        hold(nil)
      } else {
        // It can be busy with the results for the previous letter.
        switch Self.ask(panel.processIdentifier, patience: [0.015, 0.03, 0.1]) {
        case .yes:
          misses = 0
          return .app(panel)
        case .no: hold(nil)
        case .unfocused:
          // Its field can be missing for a moment while it redraws.
          misses += 1
          if misses < 3 { return .app(panel) }
          hold(nil)
        case .silent:
          // Do not send deletions to an unconfirmed window behind a panel.
          misses += 1
          if misses > 1 { hold(nil) }
          return .unknown
        }
      }
    }
    guard search else { return .none }
    // An application that does not answer must never hold up the keyboard.
    for pid in above where prompt.contains(pid) {
      guard ProcessInfo.processInfo.systemUptime - now < 0.015 else { break }
      switch Self.ask(pid, patience: [0.01]) {
      case .yes:
        guard let app = NSRunningApplication(processIdentifier: pid) else { continue }
        hold(app)
        return .app(app)
      case .no, .unfocused: continue
      case .silent: prompt.remove(pid)
      }
    }
    look([0])
    return .none
  }

  struct Window {
    var pid: pid_t
    var layer: Int
    var height: Double
  }

  // Owners of windows above the active application, front to back. Menu bar
  // items are too low to hold an editor.
  static func candidates(_ windows: [Window], front: pid_t, own: pid_t) -> [pid_t] {
    var found: [pid_t] = []
    for window in windows {
      if window.pid == front && window.layer == 0 { break }
      guard window.pid != front, window.pid != own, window.height >= 40,
        !found.contains(window.pid)
      else { continue }
      found.append(window.pid)
      if found.count == 8 { break }
    }
    return found
  }

  private static func candidates(front: pid_t) -> [pid_t] {
    let list = CGWindowListCopyWindowInfo(
      [.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as? [[String: Any]] ?? []
    return candidates(list.compactMap { window in
      guard let pid = window[kCGWindowOwnerPID as String] as? pid_t,
        let layer = window[kCGWindowLayer as String] as? Int,
        let bounds = window[kCGWindowBounds as String] as? [String: Any],
        let height = bounds["Height"] as? Double
      else { return nil }
      return Window(pid: pid, layer: layer, height: height)
    }, front: front, own: getpid())
  }
}
