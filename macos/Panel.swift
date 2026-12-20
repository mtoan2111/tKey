// SPDX-License-Identifier: GPL-2.0-or-later
import AppKit
import SwiftUI
import UniformTypeIdentifiers

enum SectionID: Int, CaseIterable {
  case home, method, text, apps, shortcuts, general

  var title: String {
    ["Tổng quan", "Cách gõ", "Gõ tắt và sửa lỗi", "Ứng dụng", "Phím tắt", "Chung"][rawValue]
  }
  var subtitle: String {
    [
      "Trạng thái bộ gõ và lối tắt tới các thiết lập chính",
      "Kiểu gõ, bảng mã và cách đặt dấu",
      "Tự thay chữ khi bạn gõ: theo ý bạn, hoặc theo từ điển",
      "Chế độ riêng cho từng ứng dụng, game và các tuỳ chọn tương thích",
      "Điều khiển bộ gõ mà không cần rời bàn phím",
      "Giao diện, khởi động, cập nhật và thông tin về tKey",
    ][rawValue]
  }
  var icon: String {
    [
      "house", "keyboard", "textformat.abc", "macwindow", "command", "slider.horizontal.3",
    ][rawValue]
  }
  func matches(_ query: String) -> Bool {
    let tags = [
      "gõ thử trạng thái Việt English phím hay dùng",
      "telex vni simple viqr bảng mã unicode dựng sẵn tổ hợp tcvn3 vni windows chuyển mã clipboard tệp kiểm tra âm tiết đặt dấu kiểu mới tự do khôi phục tự định nghĩa sơ đồ",
      "gõ tắt viết tắt phím gõ tắt space enter shift phân biệt hoa thường dấu câu clipboard dán sao chép chính tả từ điển viết hoa dấu chấm tự sửa lỗi quy tắc riêng backspace",
      "theo ứng dụng loại trừ tiếng anh việt ghi nhớ danh sách chương trình game mode chat wasd auto enter thanh địa chỉ trình duyệt tương thích",
      "ctrl shift alt option chuyển chế độ phím tắt mở rộng tìm cài đặt thu nhỏ",
      "màu sáng tối giao diện khởi động đăng nhập âm thanh thanh menu biểu tượng cập nhật github phiên bản giấy phép thư mục tKey trợ năng thoát",
    ]
    return query.isEmpty
      || (title + " " + subtitle + " " + tags[rawValue]).localizedStandardContains(query)
  }
}

// The Windows panel's glass look: burgundy glows behind translucent panes, with
// large radii and pill shaped controls.
private struct Palette {
  let dark: Bool
  var ink: Color { Color(rgb: dark ? 0xf6ecf0 : 0x1d1217) }
  var muted: Color { Color(rgb: dark ? 0xc4b0b9 : 0x665059) }
  var accent: Color { Color(rgb: dark ? 0xb3305c : 0x8a1c40) }
  var acc2: Color { Color(rgb: dark ? 0xd2527d : 0xb8315f) }
  var tint: Color { Color(rgb: dark ? 0xf2a3bb : 0x8a1c40) }
  var off: Color { Color(rgb: dark ? 0x7c6670 : 0x9c8590) }
  var ring: Color { Color(rgb: dark ? 0xb5a0aa : 0x8f7884) }
  var card: Color { .white.opacity(dark ? 0.09 : 0.42) }
  var chip: Color { .white.opacity(dark ? 0.08 : 0.34) }
  var rim: Color { .white.opacity(dark ? 0.18 : 0.7) }
  var shine: Color { .white.opacity(dark ? 0.28 : 0.95) }
  var foot: Color { .white.opacity(dark ? 0.06 : 0.35) }
  var line: Color { dark ? .white.opacity(0.10) : Color(rgb: 0x7a1c3c).opacity(0.12) }
  var edge: Color { dark ? .white.opacity(0.22) : Color(rgb: 0x7a1c3c).opacity(0.28) }
  var soft: Color { Color(rgb: dark ? 0xf2a3bb : 0x8a1c40).opacity(dark ? 0.16 : 0.13) }
  var chosen: Color { dark ? Color(rgb: 0x4a2a38) : .white.opacity(0.92) }
  var shade: Color { dark ? .black.opacity(0.7) : Color(rgb: 0x6e0f32).opacity(0.45) }
  var gradient: LinearGradient {
    LinearGradient(colors: [accent, acc2], startPoint: .topLeading, endPoint: .bottomTrailing)
  }
}

// The window background: a soft gradient lit by three burgundy glows, placed as
// on the 1120 × 780 Windows panel.
private struct Ground: View {
  let p: Palette
  var body: some View {
    let glows: [(Int, Double, CGFloat, CGFloat, CGFloat, CGFloat)] =
      p.dark
      ? [
        (0xd6487c, 0.5, 112, 47, 322, 238), (0xaa285a, 0.35, 1075, 125, 294, 224),
        (0xc84659, 0.4, 762, 842, 392, 280),
      ]
      : [
        (0xde5484, 0.6, 112, 47, 322, 238), (0x96204c, 0.5, 1075, 125, 294, 224),
        (0xf0a07c, 0.55, 762, 842, 392, 280),
      ]
    GeometryReader { area in
      let sx = area.size.width / 1120
      let sy = area.size.height / 780
      ZStack {
        LinearGradient(
          colors: (p.dark ? [0x2a1420, 0x1f1018, 0x150b10] : [0xfae4eb, 0xf5dae3, 0xf0d0db])
            .map { Color(rgb: $0) },
          startPoint: UnitPoint(x: 0.3, y: 0), endPoint: UnitPoint(x: 0.7, y: 1))
        ForEach(glows.indices, id: \.self) { i in
          let (color, alpha, x, y, rx, ry) = glows[i]
          EllipticalGradient(
            colors: [Color(rgb: color).opacity(alpha), Color(rgb: color).opacity(0)],
            center: .center, startRadiusFraction: 0, endRadiusFraction: 0.5
          )
          .frame(width: rx * 2 * sx, height: ry * 2 * sy).position(x: x * sx, y: y * sy)
        }
      }
    }.clipped()
  }
}


// True while the user drags the window edge. The cut-out shadow below needs an
// offscreen pass per pane at every step, which made resizing lag.
private struct LiveResizeKey: EnvironmentKey { static let defaultValue = false }
extension EnvironmentValues {
  fileprivate var liveResize: Bool {
    get { self[LiveResizeKey.self] }
    set { self[LiveResizeKey.self] = newValue }
  }
}

// The pane drawn where the system has no Liquid Glass. The shadow is cut out
// under the pane so the translucent fill stays clean.
private struct GlassPane: View {
  let p: Palette
  var radius: CGFloat = 30
  @Environment(\.liveResize) private var resizing
  var body: some View {
    let shape = RoundedRectangle(cornerRadius: radius)
    ZStack {
      if !resizing {
        ZStack {
          shape.fill(Color.black).padding(.horizontal, 10).padding(.top, 6)
            .shadow(color: p.shade, radius: 16, x: 0, y: 10)
          shape.fill(Color.black).blendMode(.destinationOut)
        }.compositingGroup()
      }
      shape.fill(.ultraThinMaterial)
      shape.fill(p.card.opacity(0.45))
      shape.strokeBorder(
        LinearGradient(colors: [p.shine, p.rim, p.foot], startPoint: .top, endPoint: .bottom))
    }
  }
}

extension View {
  // Liquid Glass is the system material from macOS 26. Earlier systems draw the
  // translucent stand-in given here.
  @ViewBuilder fileprivate func liquid<S: Shape, F: View>(
    _ shape: S, tint: Color? = nil, interactive: Bool = false, clear: Bool = false,
    @ViewBuilder otherwise: () -> F
  ) -> some View {
    #if compiler(>=6.2)
      if #available(macOS 26.0, *) {
        glassEffect((clear ? Glass.clear : .regular).tint(tint).interactive(interactive), in: shape)
      } else {
        background { otherwise() }
      }
    #else
      background { otherwise() }
    #endif
  }
  fileprivate func tile(_ p: Palette, radius: CGFloat = 30, interactive: Bool = false) -> some View
  {
    frame(maxWidth: .infinity, alignment: .leading)
      .clipShape(RoundedRectangle(cornerRadius: radius))
      .liquid(RoundedRectangle(cornerRadius: radius), interactive: interactive) {
        GlassPane(p: p, radius: radius)
      }
  }
  // A glass pill for a button or menu face.
  fileprivate func capsule(_ p: Palette, pressed: Bool = false) -> some View {
    liquid(Capsule(), interactive: true) {
      Capsule().fill(pressed ? p.soft : p.chip).overlay(Capsule().strokeBorder(p.edge))
    }.contentShape(Capsule())
  }
  // The box behind a text field.
  fileprivate func well(_ p: Palette, height: CGFloat = 36, active: Bool = false) -> some View {
    padding(.horizontal, 14).frame(height: height)
      .background(p.chip, in: RoundedRectangle(cornerRadius: 14))
      .overlay(RoundedRectangle(cornerRadius: 14).strokeBorder(active ? p.tint : p.line))
  }
}

// Pill buttons: accent tinted glass for the main action, clear of color otherwise.
private struct PillButton: ButtonStyle {
  let p: Palette
  var primary = false
  func makeBody(configuration: Configuration) -> some View {
    Face(configuration: configuration, p: p, primary: primary)
  }
  private struct Face: View {
    @Environment(\.isEnabled) private var enabled
    let configuration: ButtonStyleConfiguration
    let p: Palette
    let primary: Bool
    private var label: some View {
      configuration.label.font(.system(size: 13, weight: primary ? .semibold : .regular))
        .foregroundColor(primary ? .white : p.ink).lineLimit(1)
        .padding(.horizontal, primary ? 18 : 14).frame(height: primary ? 36 : 32)
    }
    var body: some View {
      Group {
        if primary {
          label.liquid(Capsule(), tint: p.accent, interactive: true) {
            Capsule().fill(p.gradient).shadow(color: p.accent.opacity(0.55), radius: 7, y: 5)
          }.contentShape(Capsule())
        } else {
          label.capsule(p, pressed: configuration.isPressed)
        }
      }
      .opacity(!enabled ? 0.45 : configuration.isPressed && primary ? 0.8 : 1)
    }
  }
}

// "Bật / Tắt" beside the system switch, which is Liquid Glass from macOS 26.
private struct Switch: ToggleStyle {
  let p: Palette
  func makeBody(configuration: Configuration) -> some View {
    HStack(spacing: 12) {
      // Both words hold the width, so the row does not shift when switching.
      ZStack(alignment: .trailing) {
        Text("Bật").hidden()
        Text("Tắt").hidden()
        Text(configuration.isOn ? "Bật" : "Tắt")
      }.font(.system(size: 12)).foregroundColor(p.muted)
      if #available(macOS 26.0, *) {
        Toggle(isOn: configuration.$isOn) { configuration.label }
          .toggleStyle(.switch).labelsHidden().controlSize(.large).tint(p.accent)
      } else {
        drawn(configuration)
      }
    }
  }
  private func drawn(_ configuration: Configuration) -> some View {
    Button {
      configuration.isOn.toggle()
    } label: {
      ZStack {
        Capsule().fill(p.off)
        if configuration.isOn { Capsule().fill(p.gradient) }
        Circle().fill(.white).frame(width: 20, height: 20)
          .shadow(color: .black.opacity(0.3), radius: 1.5, y: 1)
          .offset(x: configuration.isOn ? 10 : -10)
      }.frame(width: 48, height: 28).contentShape(Capsule())
        .animation(
          NSWorkspace.shared.accessibilityDisplayShouldReduceMotion
            ? nil : .easeOut(duration: 0.16),
          value: configuration.isOn)
    }.buttonStyle(.plain).accessibilityRepresentation {
      Toggle(isOn: configuration.$isOn) { configuration.label }.toggleStyle(.switch)
    }
  }
}

private final class RuleFields {
  weak var first: Editor?
  weak var second: Editor?
  func focus(_ firstField: Bool) {
    guard let field = firstField ? first : second else { return }
    field.window?.makeFirstResponder(field)
    field.setSelectedRange(NSRange(location: field.string.utf16.count, length: 0))
    tk_reset()
  }
}

struct Panel: View {
  @ObservedObject var s: Settings
  var version = Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String
  @Environment(\.colorScheme) private var scheme
  @State private var query = ""
  @State private var hover: SectionID?
  @State private var typed: String?
  @State private var key = ""
  @State private var value = ""
  @State private var error = ""
  @State private var copiedKey: String?
  @State private var appError = ""
  @State private var running: [String: String] = [:]
  @FocusState private var searching: Bool
  @State private var resizing = false
  // Whether the page is wide enough to put two cards side by side.
  @State private var columns = true
  private var p: Palette { Palette(dark: s.theme == 0 ? scheme == .dark : s.theme == 2) }
  private var mode: String { s.enabled ? "Tiếng Việt" : "English" }
  private var method: String { methodNames[s.method] }
  @State private var from = 0
  @State private var to = 1
  @State private var feedback = ""
  private var sample: String {
    [3, 4].contains(s.method)
      ? "Tie^ng' Vie^t." : (s.method == 1 ? "Tie6ng1 Vie6t5" : "Tieengs Vieetj")
  }
  private var shortcut: [String] {
    hotkeys[s.hot].keys.map { ["⌃": "Ctrl", "⌥": "Option", "⇧": "Shift"][$0] ?? $0 }
  }
  private var matches: [SectionID] {
    SectionID.allCases.filter { $0.matches(query.trimmingCharacters(in: .whitespaces)) }
  }
  private var divider: some View { p.line.frame(height: 1) }

  var body: some View {
    VStack(spacing: 0) {
      caption
      HStack(spacing: 0) {
        sidebar
        ScrollViewReader { scroll in
          ScrollView {
            // Both pages lie in the same place while one fades into the other.
            ZStack(alignment: .topLeading) {
              VStack(alignment: .leading, spacing: 12) {
                VStack(alignment: .leading, spacing: 2) {
                  Text(s.page.title).font(.system(size: 32, weight: .semibold))
                  Text(s.page.subtitle).font(.system(size: 14)).foregroundColor(p.muted)
                }.padding(.bottom, 8)
                switch s.page {
                case .home: overview
                case .method: methods
                case .text: texts
                case .apps: applications
                case .shortcuts: shortcuts
                case .general: general
                }
              }.background(
                GeometryReader { area in
                  Color.clear
                    .onAppear { columns = area.size.width >= 760 }
                    .onChange(of: area.size.width) { width in
                      let wide = width >= 760
                      if wide != columns { columns = wide }
                    }
                }
              ).padding(.leading, 24).padding(.trailing, 32).padding(.bottom, 20)
                .frame(maxWidth: .infinity, alignment: .leading)
                .id(s.page).transition(.opacity)
            }.id("top")
              .animation(
                NSWorkspace.shared.accessibilityDisplayShouldReduceMotion
                  ? nil : .easeOut(duration: 0.16),
                value: s.page)
          }.onChange(of: s.page) { _ in scroll.scrollTo("top", anchor: .topLeading) }
            .onChange(of: editingRule) { key in
              if key != nil { scroll.scrollTo("ruleForm", anchor: .top) }
            }
        }
      }
    }.font(.system(size: 14)).foregroundColor(p.ink)
      .background(Ground(p: p))
      .overlay { if s.convertOpen { convertDialog } }
      .tint(p.accent).toggleStyle(Switch(p: p)).buttonStyle(PillButton(p: p))
      .environment(\.colorScheme, p.dark ? .dark : .light)
      .onChange(of: s.searchRequest) { _ in searching = true }
      .environment(\.liveResize, resizing)
      .onReceive(NotificationCenter.default.publisher(for: NSWindow.willStartLiveResizeNotification)) {
        _ in resizing = true
      }
      .onReceive(NotificationCenter.default.publisher(for: NSWindow.didEndLiveResizeNotification)) {
        _ in resizing = false
      }
      .frame(minWidth: 900, idealWidth: 1120, minHeight: 540, idealHeight: 780)
      .ignoresSafeArea()
  }

  private func go(_ page: SectionID) {
    query = ""
    searching = false
    s.page = page
  }

  // The window has no visible title bar; this strip sits beside the traffic lights.
  private var caption: some View {
    HStack(spacing: 8) {
      Text("V").font(.system(size: 11, weight: .bold)).foregroundColor(.white)
        .frame(width: 18, height: 18).background(p.gradient, in: RoundedRectangle(cornerRadius: 6))
      Text("tKey — Bộ gõ Việt / Anh").font(.system(size: 12))
      if let version {
        Text("v\(version)").font(.system(size: 12)).monospacedDigit().foregroundColor(p.muted)
      }
      Spacer()
    }.padding(.leading, 78).frame(height: 28).padding(.bottom, 12)
  }

  private var sidebar: some View {
    VStack(spacing: 4) {
      HStack(spacing: 10) {
        Image(systemName: "magnifyingglass").font(.system(size: 14)).foregroundColor(p.muted)
        TextField("Tìm cài đặt", text: $query).textFieldStyle(.plain).font(.system(size: 13))
          .focused($searching).onSubmit { if let first = matches.first { go(first) } }
        if !query.isEmpty {
          Button {
            query = ""
          } label: {
            Image(systemName: "xmark.circle.fill")
          }.buttonStyle(.plain).help("Xoá tìm kiếm")
        }
      }.padding(.horizontal, 15).frame(height: 40)
        .liquid(Capsule(), interactive: true) { GlassPane(p: p, radius: 20) }
        .overlay(Capsule().strokeBorder(searching ? p.tint : .clear))
        .padding(.bottom, 12)
      if matches.isEmpty {
        Text("Không tìm thấy cài đặt").foregroundColor(p.muted).padding(.top, 8)
      }
      ForEach(matches, id: \.self) { page in
        let on = s.page == page
        Button {
          go(page)
        } label: {
          HStack(spacing: 12) {
            Image(systemName: page.icon).font(.system(size: 14))
              .foregroundColor(on ? .white : p.muted).frame(width: 32, height: 32)
              .background {
                if on {
                  Circle().fill(p.gradient).shadow(color: p.accent.opacity(0.6), radius: 5, y: 3)
                } else {
                  Circle().fill(p.chip)
                }
              }
            Text(page.title).fontWeight(on ? .semibold : .regular)
            Spacer()
          }.padding(.horizontal, 8).frame(height: 46)
            .background {
              if on {
                Color.clear.liquid(Capsule(), interactive: true) { GlassPane(p: p, radius: 23) }
              } else if hover == page {
                Capsule().fill(p.soft)
              }
            }
            .contentShape(Capsule())
        }.buttonStyle(.plain).onHover { hover = $0 ? page : nil }
          .accessibilityAddTraits(on ? .isSelected : [])
      }
      Spacer(minLength: 0)
      HStack(spacing: 12) {
        Text(s.enabled ? "V" : "E").font(.system(size: 16, weight: .bold)).foregroundColor(.white)
          .frame(width: 34, height: 34).background(
            p.gradient, in: RoundedRectangle(cornerRadius: 11))
        detail(mode, "\(method) · \(encodingNames[s.encoding])")
      }.padding(.horizontal, 15).frame(height: 60).tile(p)
    }.padding(.horizontal, 12).padding(.top, 4).padding(.bottom, 16).frame(width: 256)
  }

  private func detail(_ name: String, _ note: String, oneLine: Bool = false) -> some View {
    VStack(alignment: .leading, spacing: 2) {
      Text(name).font(.system(size: 14, weight: .semibold)).lineLimit(oneLine ? 1 : nil)
      // A long bundle identifier shortens in the middle instead of breaking
      // into pieces of two or three letters.
      Text(note).font(.system(size: 12)).foregroundColor(p.muted)
        .lineLimit(oneLine ? 1 : nil).truncationMode(.middle)
        .fixedSize(horizontal: false, vertical: !oneLine)
    }
  }
  private func row<V: View>(
    _ name: String, _ note: String, height: CGFloat = 55, @ViewBuilder control: () -> V
  ) -> some View {
    HStack(spacing: 16) {
      VStack(alignment: .leading, spacing: 2) {
        Text(name)
        if !note.isEmpty {
          Text(note).font(.system(size: 12)).foregroundColor(p.muted).fixedSize(
            horizontal: false, vertical: true)
        }
      }
      Spacer(minLength: 0)
      control()
    }
    .padding(.horizontal, 20).padding(.vertical, 8).frame(minHeight: height)
  }
  private func heading(_ text: String) -> some View {
    Text(text).fontWeight(.semibold).padding(.leading, 5).frame(height: 24)
  }
  private func keys(_ list: [String], inverse: Bool = false) -> some View {
    HStack(spacing: 6) {
      ForEach(list.indices, id: \.self) { i in
        if i > 0 {
          Text("+").font(.system(size: 12)).foregroundColor(inverse ? .white : p.muted)
        }
        let cap = RoundedRectangle(cornerRadius: 7)
        Text(list[i]).font(.system(size: 12, weight: .semibold)).padding(.horizontal, 9).frame(
          minWidth: 40, minHeight: 25
        )
        .background(alignment: .bottom) {
          (inverse ? Color.white.opacity(0.45) : p.edge).frame(height: 2)
        }
        .background(inverse ? .white.opacity(0.16) : p.chip)
        .clipShape(cap)
        .overlay(cap.strokeBorder(inverse ? .white.opacity(0.45) : p.edge))
      }
    }.fixedSize()
  }
  private func summary(_ page: SectionID, _ title: String, _ text: String) -> some View {
    Button {
      go(page)
    } label: {
      HStack(spacing: 14) {
        Image(systemName: page.icon).font(.system(size: 18)).foregroundColor(.white)
          .frame(width: 44, height: 44).background(
            p.gradient, in: RoundedRectangle(cornerRadius: 14)
          )
          .shadow(color: p.accent.opacity(0.55), radius: 6, y: 4)
        VStack(alignment: .leading, spacing: 3) {
          Text(title).font(.system(size: 12)).foregroundColor(p.muted)
          Text(text).font(.system(size: 16, weight: .semibold)).minimumScaleFactor(0.8)
        }.lineLimit(1)
        Spacer(minLength: 0)
        Image(systemName: "chevron.right").font(.system(size: 11, weight: .semibold))
          .foregroundColor(p.muted)
      }.padding(.horizontal, 19).frame(height: 82).tile(p, interactive: true)
        .contentShape(RoundedRectangle(cornerRadius: 30))
    }.buttonStyle(.plain)
  }

  // The banner: burgundy gradient, one soft highlight and two rings.
  private var banner: some View {
    let shape = RoundedRectangle(cornerRadius: 42)
    return HStack(spacing: 16) {
      VStack(alignment: .leading, spacing: 4) {
        HStack(spacing: 7) {
          Circle().fill(Color(rgb: s.ready ? 0x7fe3a8 : 0xffc56b)).frame(width: 7, height: 7)
          Text(s.ready ? "Đang hoạt động" : "Chỉ gõ thử trong tKey").font(.system(size: 12))
        }.padding(.horizontal, 12).frame(height: 26).liquid(Capsule(), clear: true) {
          Capsule().fill(.white.opacity(0.16))
        }
        Text(mode).font(.system(size: 40, weight: .semibold)).lineLimit(1)
        Text("\(method) · \(encodingNames[s.encoding])")
        HStack(spacing: 14) {
          keys(shortcut, inverse: true)
          ViewThatFits {
            Text("để chuyển nhanh").font(.system(size: 13)).fixedSize()
            EmptyView()
          }
        }.padding(.top, 8)
      }
      Spacer(minLength: 0)
      HStack(spacing: 0) {
        ForEach([true, false], id: \.self) { vi in
          let active = s.enabled == vi
          Button {
            s.enabled = vi
          } label: {
            VStack(spacing: 2) {
              Text(vi ? "V" : "E").font(.system(size: 22, weight: .bold))
              Text(vi ? "Tiếng Việt" : "English").font(
                .system(size: 13, weight: active ? .semibold : .regular))
            }.frame(width: 124, height: 68).foregroundColor(
              active ? Color(rgb: 0x7a1536) : .white
            )
            .background(active ? Color.white : Color.clear, in: Capsule())
            .contentShape(Capsule())
          }.buttonStyle(.plain).accessibilityAddTraits(active ? .isSelected : [])
        }
      }.padding(6).liquid(Capsule(), clear: true) {
        Capsule().fill(.white.opacity(0.14)).overlay(Capsule().strokeBorder(.white.opacity(0.3)))
      }
    }.padding(.horizontal, 32).frame(height: 193).foregroundColor(.white)
      .background {
        ZStack {
          LinearGradient(
            colors: [Color(rgb: 0x46091f), Color(rgb: 0x861b3e), Color(rgb: 0xb0406a)],
            startPoint: UnitPoint(x: 0, y: 0), endPoint: UnitPoint(x: 1, y: 1))
          GeometryReader { area in
            let w = area.size.width
            let h = area.size.height
            EllipticalGradient(
              colors: [.white.opacity(0.2), .white.opacity(0)], center: UnitPoint(x: 0.35, y: 0.35),
              startRadiusFraction: 0, endRadiusFraction: 0.62
            )
            .frame(width: 320, height: 320).clipShape(Circle()).position(x: w - 90, y: 50)
            Circle().stroke(.white.opacity(0.16)).frame(width: 280, height: 280)
              .position(x: w - 290, y: h + 10)
            Circle().stroke(.white.opacity(0.1)).frame(width: 280, height: 280)
              .position(x: w - 350, y: h + 50)
          }
        }.clipShape(shape)
          .shadow(color: Color(rgb: 0x6e0f32).opacity(0.55), radius: 18, y: 14)
      }
  }

  // Two cards side by side when the page is wide, one under the other otherwise.
  @ViewBuilder private func split<A: View, B: View>(
    equal: Bool = false, @ViewBuilder _ a: () -> A, @ViewBuilder _ b: () -> B
  ) -> some View {
    if columns {
      HStack(alignment: .top, spacing: 12) {
        a().frame(maxHeight: equal ? .infinity : nil, alignment: .top)
        b().frame(maxHeight: equal ? .infinity : nil, alignment: .top)
      }.fixedSize(horizontal: false, vertical: equal)
    } else {
      VStack(alignment: .leading, spacing: 12) {
        a()
        b()
      }
    }
  }

  private var overview: some View {
    Group {
      banner
      HStack(spacing: 12) {
        summary(.method, "Cách gõ", "\(method) · \(encodingNames[s.encoding])")
        summary(.text, "Gõ tắt và sửa lỗi", "\(s.pairs.count) gõ tắt")
        summary(.apps, "Ứng dụng", "\(s.apps.count) ứng dụng riêng")
      }
      if !s.ready { AccessHelp(s: s).foregroundColor(Color(rgb: 0x72441a)) }
      practice
      HStack(spacing: 20) {
        Text("Phím hay dùng").fontWeight(.semibold).frame(width: 100, alignment: .leading)
        quick("Chuyển Việt / Anh", shortcut)
        quick("Khôi phục từ đang gõ", ["Shift", "F8"]).opacity(s.extended ? 1 : 0.55)
        quick("Bỏ qua phím kế tiếp", ["Shift", "F9"]).opacity(s.extended ? 1 : 0.55)
        Button("Tất cả phím tắt") { go(.shortcuts) }
      }.padding(.vertical, 16).padding(.horizontal, 24).tile(p)
    }
  }
  private func quick(_ title: String, _ items: [String]) -> some View {
    VStack(alignment: .leading, spacing: 8) {
      Text(title).foregroundColor(p.muted).font(.system(size: 12))
      keys(items)
    }.frame(maxWidth: .infinity, alignment: .leading)
  }
  private func result(_ raw: String) -> String {
    if !s.enabled && !s.autocorrect && !s.capitalize && !(s.englishMacros && s.expand) {
      return raw
    }
    var output = [UInt16](repeating: 0, count: 256)
    let size = tk_preview(raw, &output, output.count)
    if size > output.count {
      output = [UInt16](repeating: 0, count: size)
      _ = tk_preview(raw, &output, size)
    }
    return String(decoding: output.prefix(size), as: UTF16.self)
  }
  private var practice: some View {
    VStack(alignment: .leading, spacing: 10) {
      HStack {
        Text("Gõ thử").fontWeight(.semibold)
        Spacer()
        Button(typed == nil ? "Xoá" : "Dùng ví dụ") { typed = typed == nil ? "" : nil }
          .buttonStyle(.plain).font(.system(size: 13, weight: .semibold)).foregroundColor(p.tint)
      }
      HStack(spacing: 20) {
        VStack(alignment: .leading, spacing: 6) {
          Text("Bạn gõ (\(method))").foregroundColor(p.muted).font(.system(size: 12))
          TextField(
            "Nhập phím ở đây",
            text: Binding(get: { typed ?? sample }, set: { typed = String($0.prefix(512)) })
          )
          .font(.system(size: 20, design: .monospaced)).textFieldStyle(.plain).well(p, height: 45)
        }.frame(maxWidth: .infinity)
        Image(systemName: "arrow.right").font(.title2).foregroundColor(p.tint).padding(.top, 22)
        VStack(alignment: .leading, spacing: 6) {
          Text("Kết quả").foregroundColor(p.muted).font(.system(size: 12))
          Text(result(typed ?? sample)).font(.system(size: 30, weight: .semibold))
            .foregroundColor(p.tint).lineLimit(1).truncationMode(.head)
            .frame(height: 45).textSelection(.enabled)
        }.frame(maxWidth: .infinity, alignment: .leading)
      }
      Text(
        s.enabled
          ? "Bộ gõ đang bật. Chuỗi phím được đổi thành tiếng Việt có dấu."
          : s.capitalize || s.autocorrect
            ? "Chế độ English vẫn áp dụng các tuỳ chọn trong mục Chính tả."
            : "Chế độ English đang bật."
      )
      .font(.system(size: 12)).foregroundColor(p.muted)
    }.padding(.vertical, 18).padding(.horizontal, 24).tile(p)
  }
  private func copyPair(_ key: String) {
    guard s.macroCopy, let text = s.pairs[key] else { return }
    let board = NSPasteboard.general
    board.clearContents()
    guard board.setString(text, forType: .string) else {
      copiedKey = nil
      error = "Không thể sao chép. Hãy thử lại."
      return
    }
    copiedKey = key
    DispatchQueue.main.asyncAfter(deadline: .now() + 1.5) {
      if copiedKey == key { copiedKey = nil }
    }
  }
  private func save() {
    let trimmed = key.trimmingCharacters(in: .whitespacesAndNewlines)
    let k = s.exact ? trimmed : trimmed.lowercased()
    guard !k.contains("\0"), !value.contains("\0"), tk_validate(k, value) else {
      error = "Mã tối đa 64 chữ cái A–Z, số và dấu cách. Nội dung tối đa 255 đơn vị UTF-16, tính sau khi đổi sang bảng mã đang chọn."
      return
    }
    s.pairs[k] = value
    s.expand = true
    error = ""
    key = ""
    value = ""
  }

  private func report(_ message: String) {
    let alert = NSAlert()
    alert.messageText = message
    alert.runModal()
  }
  private func loadText(map: Bool) {
    let panel = NSOpenPanel()
    guard panel.runModal() == .OK, let url = panel.url else { return }
    guard let data = try? Data(contentsOf: url), data.count <= 512 * 1024,
      let raw = String(data: data, encoding: .utf8), !raw.contains("\0")
    else {
      report("Cần tệp UTF-8 tối đa 512 KB.")
      return
    }
    if map {
      guard tk_features(5, s.encoding, 0, raw) else {
        report("Sơ đồ không hợp lệ. Mỗi dòng có dạng s = Tone1.")
        return
      }
      s.keymap = raw
      s.method = 5
      return
    }
    var updated = s.pairs
    var count = 0
    for line in raw.split(whereSeparator: \.isNewline) {
      let parts = line.split(separator: "\t", maxSplits: 1)
      guard parts.count == 2, tk_validate(String(parts[0]), String(parts[1])) else {
        report("Tệp chưa được nhập. Mỗi dòng cần mã, một phím Tab và nội dung tối đa 255 đơn vị UTF-16 sau khi đổi sang bảng mã đang chọn.")
        return
      }
      updated[String(parts[0])] = String(parts[1])
      count += 1
    }
    guard count > 0 else { return }
    let confirm = NSAlert()
    confirm.messageText = "Nhập \(count) dòng gõ tắt?"
    confirm.informativeText = "Các mã trùng sẽ được thay thế."
    confirm.addButton(withTitle: "Nhập")
    confirm.addButton(withTitle: "Huỷ")
    guard confirm.runModal() == .alertFirstButtonReturn else { return }
    s.pairs = updated
    s.expand = true
  }
  private func saveData(_ data: Data, name: String, source: URL? = nil) {
    let panel = NSSavePanel()
    panel.nameFieldStringValue = name
    guard panel.runModal() == .OK, let url = panel.url else { return }
    if url.standardizedFileURL == source?.standardizedFileURL {
      report("Hãy chọn tệp khác để giữ bản gốc.")
      return
    }
    do { try data.write(to: url, options: .atomic) } catch { report("Không ghi được tệp.") }
  }
  private func exportPairs() {
    let rows = s.pairs.keys.sorted().map { "\($0)\t\(s.pairs[$0]!)\n" }.joined()
    saveData(Data(rows.utf8), name: "tKey.tsv")
  }
  private func convert(_ file: Bool) {
    let source: URL?
    let input: Data
    if file {
      let panel = NSOpenPanel()
      guard panel.runModal() == .OK, let url = panel.url else { return }
      source = url
      guard let data = try? Data(contentsOf: url, options: .mappedIfSafe) else {
        report("Không đọc được tệp.")
        return
      }
      input = data
    } else {
      source = nil
      guard let text = NSPasteboard.general.string(forType: .string) else {
        report("Clipboard chưa có văn bản.")
        return
      }
      input = Data(text.utf8)
    }
    guard input.count <= 8 * 1024 * 1024, !input.contains(0) else {
      report("Chỉ hỗ trợ văn bản thuần tối đa 8 MB.")
      return
    }
    let output: Data? = input.withUnsafeBytes { raw in
      let ptr = raw.bindMemory(to: UInt8.self).baseAddress
      let n = tk_convert(ptr, input.count, from, to, file, nil, 0)
      guard n >= 0 else { return nil }
      var data = Data(count: n)
      let size = data.withUnsafeMutableBytes { buf in
        tk_convert(ptr, input.count, from, to, file, buf.bindMemory(to: UInt8.self).baseAddress, n)
      }
      return size == n ? data : nil
    }
    guard let output else {
      report("Kiểm tra bảng mã nguồn và các ký tự ngoài bảng mã đích.")
      return
    }
    if let source {
      saveData(output, name: "tKey-" + source.lastPathComponent, source: source)
    } else if let text = String(data: output, encoding: .utf8) {
      let board = NSPasteboard.general
      board.clearContents()
      feedback =
        board.setString(text, forType: .string)
        ? "Đã chuyển văn bản trong clipboard." : "Không ghi được clipboard."
    }
  }
  // A glass pill that opens a menu of choices.
  private func menu<L: View>(
    _ title: String, _ names: [String], _ value: Binding<Int>, @ViewBuilder label: () -> L
  ) -> some View {
    Menu {
      Picker(title, selection: value) {
        ForEach(names.indices, id: \.self) { i in Text(names[i]).tag(i) }
      }.pickerStyle(.inline).labelsHidden()
        // Menu entries are toggles too: without this the panel's switch style
        // replaces every name with "Bật" or "Tắt".
        .toggleStyle(.automatic)
    } label: {
      label()
    }.menuStyle(.button).buttonStyle(.plain).menuIndicator(.hidden).accessibilityLabel(title)
  }
  private func select(_ title: String, _ names: [String], _ value: Binding<Int>) -> some View {
    VStack(alignment: .leading, spacing: 6) {
      Text(title).font(.system(size: 12)).foregroundColor(p.muted)
      menu(title, names, value) {
        HStack(spacing: 8) {
          Text(names[value.wrappedValue]).font(.system(size: 13)).lineLimit(1)
          Spacer(minLength: 0)
          Image(systemName: "chevron.down").font(.system(size: 10, weight: .semibold))
            .foregroundColor(p.muted)
        }.padding(.horizontal, 16).frame(height: 36).capsule(p)
      }
    }.frame(minWidth: 110, maxWidth: 190)
  }
  private var hotkeyNames: [String] {
    hotkeys.map {
      $0.keys.map { ["⌃": "Ctrl", "⌥": "Option", "⇧": "Shift"][$0] ?? $0 }.joined(separator: " + ")
    }
  }
  private func chooseApps() {
    let picker = NSOpenPanel()
    picker.title = "Chọn ứng dụng"
    picker.prompt = "Thêm"
    picker.allowedContentTypes = [.applicationBundle]
    picker.allowsMultipleSelection = true
    picker.directoryURL = URL(fileURLWithPath: "/Applications")
    guard picker.runModal() == .OK else { return }
    appError = ""
    var updated = s.apps
    for url in picker.urls {
      guard let id = Bundle(url: url)?.bundleIdentifier, id != Bundle.main.bundleIdentifier else {
        appError = "Không thể thêm \(url.lastPathComponent) vào danh sách."
        continue
      }
      if updated[id] == nil { updated[id] = s.preset(url.deletingPathExtension().lastPathComponent) }
    }
    s.apps = updated
  }

  private func readApps() {
    var apps: [String: String] = [:]
    for app in NSWorkspace.shared.runningApplications where app.activationPolicy == .regular {
      if let id = app.bundleIdentifier, id != Bundle.main.bundleIdentifier,
        let name = app.localizedName
      {
        apps[id] = name
      }
    }
    running = apps
  }
  private func appIcon(_ id: String, _ size: CGFloat) -> some View {
    Group {
      if let url = NSWorkspace.shared.urlForApplication(withBundleIdentifier: id) {
        Image(nsImage: NSWorkspace.shared.icon(forFile: url.path)).resizable()
      } else {
        Image(systemName: "app").resizable()
      }
    }.frame(width: size, height: size)
  }
  @ViewBuilder private func segment(
    _ title: String, _ names: [String], _ selection: Binding<Int>
  ) -> some View {
    if #available(macOS 26.0, *) {
      Picker(title, selection: selection) {
        ForEach(names.indices, id: \.self) { i in Text(names[i]).tag(i) }
      }.pickerStyle(.segmented).labelsHidden().controlSize(.large).fixedSize()
    } else {
      drawnSegment(title, names, selection)
    }
  }
  private func drawnSegment(_ title: String, _ names: [String], _ selection: Binding<Int>)
    -> some View
  {
    HStack(spacing: 2) {
      ForEach(names.indices, id: \.self) { i in
        let on = selection.wrappedValue == i
        Button {
          selection.wrappedValue = i
        } label: {
          Text(names[i]).font(.system(size: 12, weight: on ? .semibold : .regular))
            .padding(.horizontal, 11).frame(height: 28)
            .foregroundColor(on ? p.tint : p.ink)
            .background {
              if on {
                Capsule().fill(p.chosen)
                  .shadow(color: Color(rgb: 0x3c0019).opacity(0.22), radius: 2, y: 1)
              }
            }
            .contentShape(Capsule())
        }.buttonStyle(.plain).accessibilityAddTraits(on ? .isSelected : [])
      }
    }.padding(3).background(p.chip, in: Capsule())
      .overlay(Capsule().strokeBorder(p.line)).fixedSize()
      .accessibilityElement(children: .contain).accessibilityLabel(title)
  }
  @State private var fields = RuleFields()
  @State private var typo = ""
  @State private var replacement = ""
  @State private var ruleError = ""
  @State private var editingRule: String?
  @State private var ruleQuery = ""
  @State private var dictionaryPage = 0
  private var personalKeys: [String] {
    s.rules.keys.filter { Settings.dictionary[$0] == nil }.sorted()
  }
  private func clearRule() {
    typo = ""
    replacement = ""
    ruleError = ""
    editingRule = nil
    fields.focus(true)
  }
  private func editRule(_ key: String) {
    editingRule = key
    typo = key
    let local = s.rules[key] ?? ""
    replacement = local.isEmpty ? Settings.dictionary[key] ?? "" : local
    ruleError = ""
    DispatchQueue.main.async {
      fields.focus(false)
      fields.second?.selectAll(nil)
    }
  }
  private func saveRule() {
    let key = typo.trimmingCharacters(in: .whitespacesAndNewlines)
      .precomposedStringWithCanonicalMapping.lowercased()
    let fixed = replacement.trimmingCharacters(in: .whitespacesAndNewlines)
      .precomposedStringWithCanonicalMapping
    if key.isEmpty {
      ruleError = "Hãy nhập từ cần sửa vào ô Khi gõ."
      fields.focus(true)
      return
    }
    if fixed.isEmpty {
      ruleError = "Hãy nhập nội dung vào ô Thay bằng."
      fields.focus(false)
      return
    }
    guard !key.contains("\0"), !fixed.contains("\0"), tk_rule(key, fixed, false) else {
      ruleError =
        "Nhập một hoặc hai từ, mỗi từ tối đa 32 chữ cái. Nội dung thay thế phải khác và dài tối đa 64 ký tự."
      return
    }
    var updated = s.rules
    if let old = editingRule, old != key {
      guard Settings.dictionary[old] == nil else {
        ruleError = "Để đổi từ gốc, hãy tắt mục có sẵn và thêm quy tắc mới."
        return
      }
      guard updated[key] == nil && Settings.dictionary[key] == nil else {
        ruleError = "Đã có quy tắc cho từ này."
        return
      }
      updated.removeValue(forKey: old)
    }
    updated[key] = Settings.dictionary[key] == fixed ? nil : fixed
    s.rules = updated
    s.autocorrect = true
    clearRule()
  }
  private func ruleField(_ name: String, _ binding: Binding<String>, first: Bool) -> some View {
    ZStack(alignment: .leading) {
      ExpansionEditor(
        text: binding, enabled: s.enabled, label: name,
        register: { v in
          if first { fields.first = v } else { fields.second = v }
        },
        tab: { back in
          if first && !back {
            fields.focus(false)
          } else if !first && back {
            fields.focus(true)
          } else if first {
            fields.first?.window?.selectPreviousKeyView(nil)
          } else {
            fields.second?.window?.selectNextKeyView(nil)
          }
        }, save: { if first { fields.focus(false) } else { saveRule() } }
      ).frame(height: 19)
      if binding.wrappedValue.isEmpty {
        Text(name).foregroundColor(p.muted).allowsHitTesting(false)
      }
    }.clipped().well(p)
      .onChange(of: binding.wrappedValue) { _ in ruleError = "" }
  }

  // One choice of a radio list.
  private func radio(_ name: String, _ example: String, _ on: Bool, pick: @escaping () -> Void)
    -> some View
  {
    let shape = RoundedRectangle(cornerRadius: 16)
    return Button(action: pick) {
      HStack(spacing: 12) {
        ZStack {
          Circle().strokeBorder(on ? p.accent : p.ring, lineWidth: 2)
          if on { Circle().fill(p.accent).frame(width: 10, height: 10) }
        }.frame(width: 20, height: 20)
        VStack(alignment: .leading, spacing: 1) {
          Text(name).fontWeight(on ? .semibold : .regular)
          if !example.isEmpty {
            Text(example).font(.system(size: 12)).foregroundColor(p.muted)
          }
        }.lineLimit(1)
        Spacer(minLength: 0)
        if on {
          Text("Đang dùng").font(.system(size: 12, weight: .semibold)).foregroundColor(p.tint)
            .fixedSize()
        }
      }.padding(.horizontal, 12).frame(height: 52)
        .background(on ? p.soft : .clear, in: shape)
        .overlay(shape.strokeBorder(on ? p.accent : .clear, lineWidth: 1.5))
        .contentShape(shape)
    }.buttonStyle(.plain).accessibilityAddTraits(on ? .isSelected : [])
  }
  private func radioCard<B: View>(
    _ title: String, _ rows: [(String, String)], _ selected: Int,
    @ViewBuilder button: () -> B, pick: @escaping (Int) -> Void
  ) -> some View {
    VStack(alignment: .leading, spacing: 2) {
      HStack(spacing: 8) {
        Text(title).fontWeight(.semibold)
        Spacer(minLength: 0)
        button()
      }.padding(.leading, 10).padding(.trailing, 2).frame(minHeight: 40)
      ForEach(rows.indices, id: \.self) { i in
        radio(rows[i].0, rows[i].1, selected == i) { pick(i) }
      }
    }.padding(8).frame(maxHeight: .infinity, alignment: .top).tile(p)
  }
  // Rows of switches: two to a row on a wide page.
  private func switches(_ items: [(String, String, Binding<Bool>)]) -> some View {
    let per = columns ? 2 : 1
    return VStack(spacing: 0) {
      ForEach(Array(stride(from: 0, to: items.count, by: per)), id: \.self) { start in
        if start > 0 { divider }
        HStack(spacing: 0) {
          ForEach(start..<min(start + per, items.count), id: \.self) { i in
            if i > start { p.line.frame(width: 1).frame(maxHeight: .infinity) }
            row(items[i].0, items[i].1, height: 60) {
              Toggle(items[i].0, isOn: items[i].2)
            }.frame(maxWidth: .infinity)
          }
        }
      }
    }.tile(p)
  }

  private var methods: some View {
    Group {
      split(equal: true) {
        radioCard(
          "Kiểu gõ",
          (0..<(s.keymap.isEmpty ? 5 : 6)).map { i in
            (
              methodNames[i],
              [
                "aa → â  ·  w → ư  ·  s f r x j → dấu", "a6 → â  ·  u7 → ư  ·  1–5 → dấu",
                "Giữ w, [ và ]  ·  uw → ư", "a^ → â  ·  o+ → ơ  ·  ' ` ? ~ . → dấu",
                "a^ → â  ·  o* → ơ  ·  ' ` ? ~ . → dấu", "Sơ đồ phím đã nhập",
              ][i]
            )
          }, s.method
        ) {
          Button("Nạp sơ đồ…") { loadText(map: true) }.fixedSize()
            .help("Tệp UTF-8 theo mẫu của X-UniKey, mỗi dòng một phím")
        } pick: { s.method = $0 }
      } _: {
        VStack(alignment: .leading, spacing: 8) {
          radioCard(
            "Bảng mã đầu ra",
            encodingNames.indices.map { i in
              (
                encodingNames[i],
                i < 5
                  ? [
                    "Dùng được với hầu hết ứng dụng", "Dấu tách rời khỏi chữ cái",
                    "Phông .VnTime, .VnArial cũ", "Phông VNI-Times, VNI-Helve",
                    "ASCII: Tie^'ng Vie^.t",
                  ][i] : ""
              )
            }, s.encoding
          ) {
            Button("Chuyển mã văn bản…") { s.convertOpen = true }.fixedSize()
          } pick: { s.encoding = $0 }
          if !s.pausedPairs.isEmpty {
            Text("\(s.pausedPairs.count) gõ tắt tạm ngừng vì vượt 255 đơn vị UTF-16.")
              .font(.caption).foregroundColor(p.tint).padding(.leading, 5)
          }
        }
      }
      heading("Đặt dấu và âm tiết")
      switches([
        ("Kiểm tra âm tiết", "Không đặt dấu vào âm tiết chưa hợp lệ", $s.spelling),
        ("Đặt dấu kiểu mới", "Viết hoà, thuý, khoẻ thay cho hòa, thúy, khỏe", $s.modern),
        ("Đặt dấu tự do", "Cho phép nhập dấu sau phụ âm cuối", $s.free),
        ("Tự khôi phục phím gốc", "Trả lại từ như windows khi nhấn Space hoặc dấu câu", $s.restore),
      ])
      practice
    }
  }

  private var convertDialog: some View {
    ZStack {
      Color.black.opacity(0.45).ignoresSafeArea().onTapGesture { s.convertOpen = false }
      VStack(alignment: .leading, spacing: 20) {
        HStack(alignment: .top, spacing: 12) {
          VStack(alignment: .leading, spacing: 2) {
            Text("Chuyển mã văn bản").font(.system(size: 18, weight: .semibold))
            Text("Đổi nội dung sang bảng mã khác, không ảnh hưởng đến cách bạn đang gõ.")
              .font(.system(size: 13)).foregroundColor(p.muted)
          }
          Spacer(minLength: 0)
          Button {
            s.convertOpen = false
          } label: {
            Image(systemName: "xmark").font(.system(size: 12, weight: .medium))
              .frame(width: 32, height: 32).contentShape(Circle())
          }.buttonStyle(.plain).keyboardShortcut(.cancelAction).help("Đóng")
            .accessibilityLabel("Đóng")
        }
        HStack(alignment: .bottom, spacing: 12) {
          select("Từ", encodingNames, $from)
          Button {
            let old = from
            from = to
            to = old
          } label: {
            Image(systemName: "arrow.right").foregroundColor(p.tint).frame(width: 24, height: 36)
          }.buttonStyle(.plain).help("Đảo chiều")
          select("Sang", encodingNames, $to)
          Spacer(minLength: 0)
        }
        HStack(spacing: 10) {
          Button("Chuyển mã clipboard") { convert(false) }
            .buttonStyle(PillButton(p: p, primary: true)).disabled(from == to)
          Button("Chuyển tệp…") { convert(true) }.disabled(from == to)
        }
        Text(
          feedback.isEmpty
            ? "Clipboard thành văn bản thuần; tệp kết quả được lưu riêng. Khi bật Phím tắt mở rộng, nhấn Shift + F7 để mở nhanh."
            : feedback
        ).font(.system(size: 12)).foregroundColor(p.muted).fixedSize(horizontal: false, vertical: true)
      }.padding(.horizontal, 24).padding(.vertical, 22).frame(width: 520)
        .background(
          RoundedRectangle(cornerRadius: 28).fill(Color(rgb: p.dark ? 0x2a1a21 : 0xf8eef1))
        )
        .overlay(RoundedRectangle(cornerRadius: 28).strokeBorder(p.edge))
        .shadow(color: .black.opacity(0.45), radius: 30, y: 18)
        .padding(.leading, 256)
    }.accessibilityAddTraits(.isModal)
  }

  // Gõ tắt and Tự sửa lỗi share one page, a tab each.
  private var tabNote: String {
    s.textTab == 0
      ? "Gõ tắt: bạn tự đặt viết tắt, ví dụ bk thành bách khoa hà nội."
      : "Tự sửa lỗi: tKey sửa lỗi gõ phổ biến theo từ điển có sẵn và quy tắc riêng của bạn."
  }
  private var texts: some View {
    Group {
      HStack(alignment: .center, spacing: 16) {
        segment("Loại thay chữ", ["Gõ tắt của bạn", "Tự sửa lỗi"], $s.textTab)
        Spacer(minLength: 0)
        if columns {
          Text(tabNote).font(.system(size: 12)).foregroundColor(p.muted)
            .multilineTextAlignment(.trailing).frame(maxWidth: 430, alignment: .trailing)
        }
      }
      if !columns { Text(tabNote).font(.system(size: 12)).foregroundColor(p.muted) }
      if s.textTab == 0 { macroTab } else { fixTab }
    }
  }

  private func iconButton(
    _ symbol: String, _ label: String, tint: Bool = false, action: @escaping () -> Void
  ) -> some View {
    Button(action: action) {
      Image(systemName: symbol).font(.system(size: 14)).foregroundColor(tint ? p.tint : p.ink)
        .frame(width: 34, height: 34).contentShape(Circle())
    }.buttonStyle(.plain).help(label).accessibilityLabel(label)
  }

  private var macroTab: some View {
    split {
      macros
    } _: {
      macroOptions.frame(width: columns ? 360 : nil)
    }
  }
  private var macroOptions: some View {
    VStack(spacing: 0) {
      row("Bật gõ tắt", "Thay chữ viết tắt bằng nội dung đầy đủ", height: 58) {
        Toggle("Bật gõ tắt", isOn: $s.expand)
      }
      Group {
        divider
        row(
          "Kích hoạt bằng phím",
          ["Giữ dấu cách sau khi thay", "Khớp thì không gửi Enter", "Nhấn rồi thả Shift riêng"][
            s.macroKey], height: 58
        ) {
          menu("Phím gõ tắt", ["Space", "Enter", "Shift"], $s.macroKey) {
            HStack(spacing: 8) {
              Text(["Space", "Enter", "Shift"][s.macroKey]).font(.system(size: 13))
              Spacer(minLength: 0)
              Image(systemName: "chevron.down").font(.system(size: 10, weight: .semibold))
                .foregroundColor(p.muted)
            }.padding(.horizontal, 14).frame(width: 100, height: 34).capsule(p)
          }
        }
        divider
        row("Phân biệt hoa thường", "TP và tp có thể thay cho hai nội dung khác nhau", height: 58) {
          Toggle("Phân biệt hoa thường", isOn: $s.exact)
        }
        divider
        row("Gõ tắt trong chế độ Anh", "Vẫn thay chữ khi đang ở chế độ E", height: 58) {
          Toggle("Gõ tắt trong chế độ Anh", isOn: $s.englishMacros)
        }
        divider
        row("Gõ tắt trước dấu câu", "Giữ dấu câu sau cụm được thay thế", height: 58) {
          Toggle("Gõ tắt trước dấu câu", isOn: $s.punctuation)
        }
        divider
        row(
          "Sao chép gõ tắt để tự dán",
          "Dùng clipboard. Không lưu mật khẩu thật trong từ điển.", height: 58
        ) {
          Toggle("Sao chép gõ tắt để tự dán", isOn: $s.macroCopy)
        }
      }.opacity(s.expand ? 1 : 0.45)
    }.tile(p)
  }
  private var macros: some View {
    VStack(alignment: .leading, spacing: 0) {
      HStack(spacing: 8) {
        Text("Danh sách gõ tắt (\(s.pairs.count))").fontWeight(.semibold)
        Spacer(minLength: 0)
        Button("Nhập…") { loadText(map: false) }.fixedSize()
        Button("Xuất…") { exportPairs() }.disabled(s.pairs.isEmpty).fixedSize()
      }.padding(.leading, 20).padding(.trailing, 14).padding(.top, 12).padding(.bottom, 8)
      HStack(spacing: 8) {
        TextField("Viết tắt", text: $key).onSubmit(save).well(p, height: 38).frame(width: 118)
        ZStack(alignment: .leading) {
          ExpansionEditor(text: $value, enabled: s.enabled, save: save).frame(height: 19)
          if value.isEmpty {
            Text("Nội dung thay thế").foregroundColor(p.muted).allowsHitTesting(false)
          }
        }.clipped().well(p, height: 38)
        Button(s.pairs[s.exact ? key : key.lowercased()] == nil ? "Thêm" : "Lưu", action: save)
          .buttonStyle(PillButton(p: p, primary: true))
      }.textFieldStyle(.plain).padding(.leading, 20).padding(.trailing, 14).padding(.bottom, 12)
      if !error.isEmpty {
        Text(error).font(.caption).foregroundColor(p.tint).padding(.horizontal, 20)
          .padding(.bottom, 8)
      }
      if s.pairs.isEmpty {
        divider
        Text("Chưa có từ gõ tắt").foregroundColor(p.muted).font(.system(size: 13))
          .padding(.horizontal, 20).padding(.vertical, 16)
      }
      ForEach(s.pairs.keys.sorted(), id: \.self) { k in
        divider
        HStack(spacing: 10) {
          Text(k).font(.system(size: 13, design: .monospaced)).lineLimit(1)
            .frame(width: 84, alignment: .leading)
          Image(systemName: "arrow.right").font(.system(size: 11)).foregroundColor(p.muted)
          Text(s.pairs[k] ?? "").fontWeight(.semibold).lineLimit(1)
            .frame(maxWidth: .infinity, alignment: .leading)
          if s.pausedPairs.contains(k) {
            Text("Tạm ngừng").font(.caption).foregroundColor(p.tint)
          }
          if s.macroCopy {
            iconButton(copiedKey == k ? "checkmark" : "doc.on.doc", "Sao chép gõ tắt \(k)") {
              copyPair(k)
            }
          }
          iconButton("pencil", "Sửa gõ tắt \(k)") {
            key = k
            value = s.pairs[k] ?? ""
          }
          iconButton("trash", "Xoá gõ tắt \(k)", tint: true) {
            s.pairs.removeValue(forKey: k)
            if key == k {
              key = ""
              value = ""
            }
          }
        }.padding(.leading, 20).padding(.trailing, 10).frame(minHeight: 50)
      }
    }.tile(p)
  }

  private var fixTab: some View {
    Group {
      VStack(spacing: 0) {
        row(
          "Tự sửa lỗi gõ",
          "Sửa lỗi phổ biến và áp dụng quy tắc riêng. Nhấn Backspace ngay để hoàn tác.", height: 58
        ) {
          Toggle("Tự sửa lỗi gõ", isOn: $s.autocorrect)
        }
        divider
        row("Viết hoa chữ đầu câu", "Viết hoa chữ đầu tiên sau dấu chấm và khoảng trắng", height: 58)
        {
          Toggle("Viết hoa chữ đầu câu", isOn: $s.capitalize)
        }
      }.tile(p)
      ruleForm
      dictionary
    }
  }
  private var ruleForm: some View {
    VStack(alignment: .leading, spacing: 8) {
      Text(editingRule.map { "Đang sửa “\($0)”" } ?? "Thêm quy tắc riêng").fontWeight(.semibold)
        .id("ruleForm")
      Text("Khi bạn gõ chữ bên trái, tKey đổi thành chữ bên phải. Dùng cho lỗi hay gặp của riêng bạn.")
        .font(.system(size: 12)).foregroundColor(p.muted)
      HStack(spacing: 10) {
        ruleField("Khi gõ, ví dụ ko", $typo, first: true)
        Image(systemName: "arrow.right").foregroundColor(p.muted)
        ruleField("Thay bằng, ví dụ không", $replacement, first: false)
        if editingRule != nil { Button("Huỷ", action: clearRule) }
        Button(
          editingRule != nil || s.rules[typo.lowercased()] != nil
            || Settings.dictionary[typo.lowercased()] != nil ? "Lưu quy tắc" : "Thêm quy tắc",
          action: saveRule
        ).buttonStyle(PillButton(p: p, primary: true))
      }
      if !ruleError.isEmpty { Text(ruleError).foregroundColor(p.tint).font(.caption) }
    }.padding(.horizontal, 20).padding(.vertical, 16).tile(p)
  }

  private func chip(_ text: String, mine: Bool) -> some View {
    Text(text).font(.system(size: 12)).foregroundColor(mine ? p.tint : p.muted)
      .padding(.horizontal, 10).frame(height: 24)
      .background(mine ? p.soft : p.chip, in: Capsule())
  }
  private func ruleRow(_ k: String) -> some View {
    let original = Settings.dictionary[k]
    let local = s.rules[k]
    let builtin = original != nil
    let off = builtin && local == ""
    let edited = builtin && local != nil && local != ""
    let shown = off ? original ?? "" : local ?? original ?? ""
    return HStack(spacing: 10) {
      Text(k).font(.system(size: 13, design: .monospaced)).lineLimit(1)
        .frame(width: 130, alignment: .leading)
      Image(systemName: "arrow.right").font(.system(size: 11)).foregroundColor(p.muted)
      Text(shown).fontWeight(.semibold).strikethrough(off).lineLimit(1)
        .frame(maxWidth: .infinity, alignment: .leading)
      chip(builtin ? (edited ? "Đã sửa" : "Có sẵn") : "Của bạn", mine: !builtin || edited)
      HStack(spacing: 2) {
        Spacer(minLength: 0)
        if edited {
          iconButton("arrow.uturn.backward", "Khôi phục quy tắc \(k) về bản gốc") {
            s.rules.removeValue(forKey: k)
            if editingRule == k { clearRule() }
          }
        }
        iconButton("pencil", "Sửa quy tắc \(k)") { editRule(k) }
        if builtin {
          Toggle(
            "Dùng quy tắc \(k)",
            isOn: Binding(
              get: { s.rules[k] != "" },
              set: { on in
                if on {
                  s.rules.removeValue(forKey: k)
                } else {
                  s.rules[k] = ""
                  if editingRule == k { clearRule() }
                }
              })
          ).padding(.leading, 6)
        } else {
          iconButton("trash", "Xoá quy tắc \(k)", tint: true) {
            s.rules.removeValue(forKey: k)
            if editingRule == k { clearRule() }
          }
        }
      }.frame(width: builtin ? 190 : 110)
    }.padding(.leading, 20).padding(.trailing, 12).frame(minHeight: 48)
      .opacity(off ? 0.6 : 1)
  }
  private func resetDictionary() {
    let confirm = NSAlert()
    confirm.messageText = "Khôi phục từ điển mặc định?"
    confirm.informativeText =
      "Các mục có sẵn đã sửa hoặc đã tắt sẽ trở về như ban đầu. Quy tắc riêng của bạn được giữ nguyên."
    confirm.addButton(withTitle: "Khôi phục")
    confirm.addButton(withTitle: "Huỷ")
    guard confirm.runModal() == .alertFirstButtonReturn else { return }
    s.rules = s.rules.filter { Settings.dictionary[$0.key] == nil }
    if let old = editingRule, Settings.dictionary[old] != nil { clearRule() }
  }
  private var dictionary: some View {
    let q = ruleQuery.trimmingCharacters(in: .whitespacesAndNewlines)
    func hit(_ k: String) -> Bool {
      q.isEmpty || k.localizedStandardContains(q)
        || (Settings.dictionary[k] ?? "").localizedStandardContains(q)
        || (s.rules[k] ?? "").localizedStandardContains(q)
    }
    let all = personalKeys.filter(hit) + Settings.dictionary.keys.filter(hit).sorted()
    let last = max(0, (all.count - 1) / 5)
    let current = min(dictionaryPage, last)
    return VStack(alignment: .leading, spacing: 0) {
      HStack(spacing: 12) {
        HStack(alignment: .firstTextBaseline, spacing: 6) {
          Text("Từ điển").fontWeight(.semibold)
          Text("· \(Settings.dictionary.count) mục có sẵn, \(personalKeys.count) của bạn")
            .font(.system(size: 12)).foregroundColor(p.muted).lineLimit(1)
        }.fixedSize()
        HStack(spacing: 8) {
          Image(systemName: "magnifyingglass").font(.system(size: 13)).foregroundColor(p.muted)
          TextField("Tìm trong từ điển", text: $ruleQuery).textFieldStyle(.plain)
            .onChange(of: ruleQuery) { _ in dictionaryPage = 0 }
        }.padding(.horizontal, 14).frame(height: 36).frame(maxWidth: .infinity)
          .background(p.chip, in: Capsule()).overlay(Capsule().strokeBorder(p.line))
        Button("Khôi phục từ điển mặc định", action: resetDictionary).fixedSize()
      }.padding(.leading, 20).padding(.trailing, 14).padding(.vertical, 12)
      if all.isEmpty {
        divider
        Text("Không tìm thấy từ phù hợp.").foregroundColor(p.muted)
          .padding(.horizontal, 20).padding(.vertical, 16)
      }
      ForEach(Array(all.dropFirst(current * 5).prefix(5)), id: \.self) { k in
        divider
        ruleRow(k)
      }
      divider
      HStack(spacing: 12) {
        Text("Quy tắc của bạn có thể sửa hoặc xoá. Quy tắc có sẵn có thể tắt hoặc sửa riêng trên máy này.")
          .font(.system(size: 12)).foregroundColor(p.muted)
        Spacer(minLength: 0)
        if last > 0 {
          Button("Trước") { dictionaryPage = current - 1 }.disabled(current == 0)
          Text("\(current + 1) / \(last + 1)").monospacedDigit().font(.system(size: 12))
          Button("Sau") { dictionaryPage = current + 1 }.disabled(current == last)
        }
      }.padding(.horizontal, 20).padding(.vertical, 10)
    }.tile(p)
  }

  private func modeChoice(_ id: String) -> Int {
    if let game = s.apps[id]?.game, (1...3).contains(game) { return Int(game) + 2 }
    guard let own = s.apps[id]?.vietnamese else { return 2 }
    return own ? 0 : 1
  }
  private func setMode(_ id: String, _ choice: Int) {
    guard var app = s.apps[id] else { return }
    app.game = choice >= 3 ? UInt8(choice - 2) : nil
    app.vietnamese = choice == 2 ? nil : choice != 1
    s.apps[id] = app
  }
  private var applications: some View {
    Group {
      VStack(spacing: 0) {
        HStack {
          Text("Chế độ riêng cho từng ứng dụng (\(s.apps.count))").fontWeight(.semibold)
          Spacer()
          Button(action: chooseApps) { Label("Thêm ứng dụng", systemImage: "plus") }.buttonStyle(
            PillButton(p: p, primary: true))
        }.padding(.horizontal, 20).frame(height: 58)
        if !appError.isEmpty { Text(appError).foregroundColor(p.tint).padding(.bottom, 10) }
        if s.apps.isEmpty {
          divider
          VStack(spacing: 6) {
            Text("Chưa có ứng dụng nào").fontWeight(.semibold)
            Text("Thêm ứng dụng để chọn Việt, Anh hoặc Game Mode.")
              .font(.system(size: 13)).foregroundColor(p.muted)
          }.padding(28).frame(maxWidth: .infinity)
        }
        ForEach(s.apps.sorted { $0.value.name < $1.value.name }, id: \.key) { item in
          divider
          HStack(spacing: 14) {
            appIcon(item.key, 32)
            detail(item.value.name, item.key, oneLine: true)
              .frame(minWidth: 120, alignment: .leading)
            Spacer(minLength: 0)
            ModeButton(
              p: p, name: item.value.name, choice: modeChoice(item.key)
            ) { setMode(item.key, $0) }
            Button {
              s.apps.removeValue(forKey: item.key)
            } label: {
              Image(systemName: "xmark").frame(width: 28, height: 28)
            }.buttonStyle(.plain).help("Gỡ " + item.value.name)
          }.padding(.horizontal, 20).frame(minHeight: 60)
        }
        divider
        VStack(alignment: .leading, spacing: 12) {
          HStack {
            Text("Đang chạy · Nhấn để thêm vào danh sách").foregroundColor(p.muted).font(
              .system(size: 12))
            Spacer()
            Button(action: readApps) { Image(systemName: "arrow.clockwise") }.buttonStyle(.plain)
              .help("Làm mới")
          }
          LazyVGrid(columns: [GridItem(.adaptive(minimum: 170), spacing: 10)], spacing: 8) {
            ForEach(
              running.filter { s.apps[$0.key] == nil }.sorted { $0.value < $1.value }, id: \.key
            ) { item in
              Button {
                s.apps[item.key] = s.preset(item.value)
              } label: {
                HStack {
                  appIcon(item.key, 20)
                  Text(item.value).lineLimit(1)
                  Spacer()
                  Image(systemName: "plus").foregroundColor(p.tint)
                }
                .font(.system(size: 12)).padding(.horizontal, 10).frame(height: 34).capsule(p)
              }.buttonStyle(.plain)
            }
          }
        }.padding(20)
        divider
        row(
          "Ghi nhớ Việt / Anh theo ứng dụng",
          "Dùng phím tắt trong từng ứng dụng để lưu lựa chọn. Ưu tiên danh sách ở trên.",
          height: 56
        ) {
          Button("Quên lựa chọn") { s.forgetModes() }
          Toggle("Ghi nhớ", isOn: $s.remember)
        }
        divider
        Text("Bấm vào chế độ của từng ứng dụng để đổi. “Theo tKey” là dùng chế độ chung.")
          .font(.system(size: 12)).foregroundColor(p.muted)
          .padding(.horizontal, 20).padding(.vertical, 10).frame(maxWidth: .infinity, alignment: .leading)
      }.tile(p).onAppear(perform: readApps)
      heading("Tương thích")
      VStack(spacing: 0) {
        row(
          "Tiếng Việt trên thanh địa chỉ",
          s.literal ? "Giữ nguyên phím khi nhập URL" : "Tìm kiếm có dấu trong trình duyệt",
          height: 58
        ) {
          Toggle(
            "Tiếng Việt trên thanh địa chỉ",
            isOn: Binding(get: { !s.literal }, set: { s.literal = !$0 }))
        }
      }.tile(p)
    }
  }

  private var shortcuts: some View {
    Group {
      VStack(spacing: 0) {
        row("Chuyển Việt / Anh", "Phím chính, dùng ở mọi ứng dụng. Nhấn rồi thả cả hai phím.", height: 64) {
          menu("Chuyển Việt / Anh", hotkeyNames, $s.hot) {
            HStack(spacing: 8) {
              Text(hotkeyNames[s.hot]).font(.system(size: 13))
              Spacer(minLength: 0)
              Image(systemName: "chevron.down").font(.system(size: 10, weight: .semibold))
                .foregroundColor(p.muted)
            }.padding(.horizontal, 16).frame(minWidth: 150, minHeight: 36).capsule(p)
          }.fixedSize()
        }
      }.tile(p)
      if hotkeys[s.hot].code == nil {
        Text(
          "Nhấn Ctrl và Shift rồi thả cả hai để chuyển chế độ. Nếu nhấn thêm phím khác, tKey sẽ giữ nguyên chế độ."
        ).font(.system(size: 12)).foregroundColor(p.muted).padding(.leading, 5)
      }
      VStack(spacing: 0) {
        row("Phím tắt mở rộng", "Bật các tổ hợp Shift + F5 đến F10 bên dưới", height: 62) {
          Toggle("Phím tắt mở rộng", isOn: $s.extended)
        }
        Group {
          ForEach(0..<6, id: \.self) { i in
            divider
            row(
              [
                "Đổi kiểu gõ", "Đổi bảng mã", "Mở bộ chuyển mã", "Khôi phục từ đang gõ",
                "Bỏ qua phím kế tiếp", "Bỏ kiểm tra âm tiết cho một từ",
              ][i], "", height: 46
            ) {
              keys(["Shift", "F\(5+i)"])
            }
          }
        }.opacity(s.extended ? 1 : 0.45)
      }.tile(p)
      VStack(alignment: .leading, spacing: 0) {
        Text("Trong cửa sổ tKey").font(.system(size: 12)).foregroundColor(p.muted)
          .padding(.horizontal, 20).padding(.top, 12).padding(.bottom, 2)
        row("Tìm cài đặt", "", height: 42) { keys(["⌘", "F"]) }
        row("Thu nhỏ cửa sổ, tKey tiếp tục chạy trên thanh menu", "", height: 42) {
          keys(["⌘", "M"])
        }
      }.tile(p)
    }
  }

  private var general: some View {
    Group {
      split(equal: true) {
        titled("Giao diện và khởi động") {
          VStack(alignment: .leading, spacing: 10) {
            Text("Màu giao diện")
            // Settings stores 0 for the system theme, 1 light and 2 dark.
            segment(
              "Giao diện", ["Sáng", "Tối", "Theo máy"],
              Binding(get: { (s.theme + 2) % 3 }, set: { s.theme = ($0 + 1) % 3 }))
          }.padding(.horizontal, 20).padding(.vertical, 14).frame(maxWidth: .infinity, alignment: .leading)
          divider
          row("Khởi động cùng macOS", s.loginText, height: 58) {
            Toggle("Mở cùng macOS", isOn: Binding(get: { s.login }, set: s.setLogin))
          }
          divider
          row(
            "Âm thanh khi chuyển Việt / Anh",
            "Hai nốt đi lên khi bật tiếng Việt và đi xuống khi chuyển sang Anh", height: 58
          ) {
            Toggle("Âm thanh", isOn: $s.sound)
          }
        }
      } _: {
        titled("Cập nhật") { UpdateCard(updater: s.updater, p: p) }
      }
      split(equal: true) {
        titled("Biểu tượng thanh menu") {
          menuIcon("E", "Khi gõ nguyên văn", Color(rgb: 0xd9d9de))
          divider
          menuIcon("V", "Khi gõ tiếng Việt", Color(rgb: 0xf2a3bb))
          divider
          row(
            "Quyền Trợ năng",
            s.ready ? "Đã cấp. tKey đang gõ được ở mọi ứng dụng." : "Chưa cấp. tKey chưa gõ được ở ứng dụng khác.",
            height: 58
          ) {
            Image(systemName: s.ready ? "checkmark.circle.fill" : "exclamationmark.triangle.fill")
              .foregroundColor(s.ready ? p.tint : Color(rgb: 0xc27a1a))
          }
        }
      } _: {
        titled("Về tKey") {
          HStack(spacing: 14) {
            Text("V").font(.system(size: 28, weight: .bold)).foregroundColor(.white)
              .frame(width: 56, height: 56).background(
                p.gradient, in: RoundedRectangle(cornerRadius: 18)
              ).shadow(color: p.accent.opacity(0.55), radius: 6, y: 5)
            VStack(alignment: .leading, spacing: 2) {
              Text("tKey").font(.system(size: 17, weight: .semibold))
              Text("Bộ gõ tiếng Việt / English cho macOS").font(.system(size: 12))
                .foregroundColor(p.muted)
              Text("Phiên bản " + (version ?? "thử nghiệm")).font(.system(size: 12))
                .foregroundColor(p.muted)
            }
            Spacer(minLength: 0)
          }.padding(.horizontal, 18).padding(.vertical, 14)
          divider
          row("Giấy phép sử dụng", "GNU GPL v2+, kế thừa X-UniKey 1.0.4", height: 56) {
            Button("Xem") {
              if let url = Bundle.main.resourceURL?.appendingPathComponent("Licenses") {
                NSWorkspace.shared.open(url)
              }
            }
          }
          divider
          row("Vị trí ứng dụng", Bundle.main.bundlePath, height: 56) {
            Button("Mở Finder") {
              NSWorkspace.shared.activateFileViewerSelecting([Bundle.main.bundleURL])
            }
          }
          divider
          HStack {
            Spacer()
            Button("Thu gọn") { NSApp.keyWindow?.orderOut(nil) }
            Button("Thoát tKey") { NSApp.terminate(nil) }
          }.padding(.horizontal, 18).padding(.vertical, 10)
        }
      }
      if !s.ready { AccessHelp(s: s).foregroundColor(Color(rgb: 0x72441a)) }
    }
  }
  private func titled<C: View>(_ title: String, @ViewBuilder _ content: () -> C) -> some View {
    VStack(alignment: .leading, spacing: 8) {
      heading(title)
      VStack(spacing: 0) { content() }.frame(maxHeight: .infinity, alignment: .top).tile(p)
    }
  }
  private func menuIcon(_ letter: String, _ note: String, _ ink: Color) -> some View {
    HStack(spacing: 12) {
      Text(letter).font(.system(size: 20, weight: .heavy)).foregroundColor(ink)
        .frame(width: 40, height: 40).background(Color(rgb: 0x2a2a2e), in: RoundedRectangle(cornerRadius: 11))
      VStack(alignment: .leading, spacing: 1) {
        Text("Biểu tượng thanh menu · \(letter)")
        Text(note).font(.system(size: 12)).foregroundColor(p.muted)
      }
      Spacer(minLength: 0)
    }.padding(.horizontal, 18).padding(.vertical, 10).frame(minHeight: 60)
  }
}

// What the Updater shows, redrawn whenever it reports a change.
private struct UpdateCard: View {
  @ObservedObject var updater: Updater
  let p: Palette
  private var divider: some View { p.line.frame(height: 1) }
  private func row<V: View>(_ name: String, _ note: String, @ViewBuilder control: () -> V)
    -> some View
  {
    HStack(spacing: 16) {
      VStack(alignment: .leading, spacing: 2) {
        Text(name)
        Text(note).font(.system(size: 12)).foregroundColor(p.muted).fixedSize(
          horizontal: false, vertical: true)
      }
      Spacer(minLength: 0)
      control()
    }.padding(.horizontal, 20).padding(.vertical, 8).frame(minHeight: 58)
  }
  var body: some View {
    VStack(spacing: 0) {
      row("Tự kiểm tra mỗi ngày", "Chỉ kiểm tra bản phát hành chính thức trên GitHub") {
        Toggle("Kiểm tra cập nhật", isOn: $updater.automatic)
      }
      divider
      row("Tải sẵn bản mới", "Xác minh chữ ký và hỏi trước khi cài đặt") {
        Toggle("Tự động tải", isOn: $updater.preload)
      }
      divider
      HStack(spacing: 12) {
        Text(updater.message).font(.system(size: 12)).foregroundColor(p.muted)
          .fixedSize(horizontal: false, vertical: true)
        Spacer(minLength: 0)
        Button(updater.title) { updater.check(manual: true) }
          .buttonStyle(PillButton(p: p, primary: true)).disabled(updater.busy)
      }.padding(.horizontal, 20).padding(.vertical, 12)
    }
  }
}

// The edge of a view, found again when a menu has to open under it.
private final class AnchorBox { weak var view: NSView? }
private struct AnchorView: NSViewRepresentable {
  let box: AnchorBox
  func makeNSView(context: Context) -> NSView {
    let view = NSView()
    box.view = view
    return view
  }
  func updateNSView(_ view: NSView, context: Context) { box.view = view }
}
private final class MenuTarget: NSObject {
  let pick: (Int) -> Void
  init(_ pick: @escaping (Int) -> Void) { self.pick = pick }
  @objc func choose(_ item: NSMenuItem) { pick(item.tag) }
}

// One label with the application's mode. A click opens a menu in two groups,
// language and game, each choice with a line saying what it does.
private struct ModeButton: View {
  let p: Palette
  let name: String
  let choice: Int
  let pick: (Int) -> Void
  @State private var anchor = AnchorBox()
  static let names = ["Tiếng Việt", "Tiếng Anh", "Theo tKey", "Game Auto", "Game Enter", "Game T"]
  static let notes = [
    "", "", "Dùng chế độ chung của tKey", "Tự nhận ô nhập chữ",
    "Mở chat bằng Enter, đóng bằng Enter hoặc Esc",
    "Mở chat bằng phím T, đóng bằng Enter hoặc Esc",
  ]
  var body: some View {
    Button(action: open) {
      HStack(spacing: 8) {
        Text(Self.names[choice]).font(.system(size: 13, weight: choice >= 3 ? .semibold : .regular))
          .foregroundColor(choice >= 3 ? p.tint : p.ink).lineLimit(1)
        Spacer(minLength: 0)
        Image(systemName: "chevron.down").font(.system(size: 10, weight: .semibold))
          .foregroundColor(p.muted)
      }.padding(.horizontal, 16).frame(width: 150, height: 34).capsule(p)
    }.buttonStyle(.plain).background(AnchorView(box: anchor))
      .accessibilityLabel("Chế độ của \(name)").accessibilityValue(Self.names[choice])
  }
  private func open() {
    guard let view = anchor.view, let window = view.window else { return }
    let rect = window.convertToScreen(view.convert(view.bounds, to: nil))
    let target = MenuTarget(pick)
    let menu = NSMenu()
    menu.autoenablesItems = false
    menu.appearance = NSAppearance(named: p.dark ? .darkAqua : .aqua)
    let game = NSColor(srgbRed: p.dark ? 0.82 : 0.72, green: p.dark ? 0.32 : 0.19, blue: p.dark ? 0.49 : 0.37, alpha: 1)
    func header(_ text: String) {
      let item = NSMenuItem()
      item.isEnabled = false
      item.attributedTitle = NSAttributedString(
        string: text,
        attributes: [
          .font: NSFont.systemFont(ofSize: 11, weight: .semibold),
          .foregroundColor: NSColor.secondaryLabelColor, .kern: 0.6,
        ])
      menu.addItem(item)
    }
    func add(_ i: Int) {
      let item = NSMenuItem(title: Self.names[i], action: #selector(MenuTarget.choose(_:)), keyEquivalent: "")
      item.target = target
      item.tag = i
      item.state = i == choice ? .on : .off
      let line = NSMutableAttributedString(
        string: Self.names[i],
        attributes: [
          .font: NSFont.systemFont(ofSize: 13, weight: i == choice ? .semibold : .regular),
          .foregroundColor: i >= 3 ? game : NSColor.labelColor,
        ])
      if !Self.notes[i].isEmpty {
        line.append(
          NSAttributedString(
            string: "\n" + Self.notes[i],
            attributes: [
              .font: NSFont.systemFont(ofSize: 11), .foregroundColor: NSColor.secondaryLabelColor,
            ]))
      }
      item.attributedTitle = line
      menu.addItem(item)
    }
    header("NGÔN NGỮ")
    for i in 0..<3 { add(i) }
    menu.addItem(.separator())
    header("GAME")
    for i in 3..<6 { add(i) }
    menu.popUp(positioning: nil, at: NSPoint(x: rect.minX, y: rect.minY - 4), in: nil)
    withExtendedLifetime(target) {}
  }
}
