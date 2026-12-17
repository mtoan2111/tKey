// SPDX-License-Identifier: GPL-2.0-or-later
import AppKit
import SwiftUI
import UniformTypeIdentifiers

enum SectionID: Int, CaseIterable {
  case home, method, encoding, shortcuts, apps, advanced, about

  var title: String {
    ["Tổng quan", "Kiểu gõ", "Bảng mã", "Phím tắt", "Ứng dụng loại trừ", "Nâng cao", "Giới thiệu"][
      rawValue]
  }
  var subtitle: String {
    [
      "Trạng thái bộ gõ và các thiết lập thường dùng", "Chọn cách bạn nhập dấu tiếng Việt",
      "Bảng mã đầu ra và ký tự tiếng Việt", "Điều khiển bộ gõ mà không cần rời bàn phím",
      "Quyết định bộ gõ hoạt động ở đâu", "Giao diện, khởi động và tương thích",
      "Thông tin phiên bản và giấy phép",
    ][rawValue]
  }
  var icon: String {
    [
      "house", "keyboard", "chevron.left.forwardslash.chevron.right", "command", "rectangle.slash",
      "slider.horizontal.3", "info.circle",
    ][rawValue]
  }
  func matches(_ query: String) -> Bool {
    let tags = [
      "gõ thử trạng thái Việt English", "telex vni dấu tự do gõ tắt viết tắt", "unicode dựng sẵn",
      "ctrl shift alt option chuyển chế độ", "danh sách chỉ bật chương trình loại trừ",
      "trình duyệt địa chỉ màu sáng tối khởi động đăng nhập trợ năng",
      "tkey phiên bản giấy phép thoát cập nhật github",
    ]
    return query.isEmpty
      || (title + " " + subtitle + " " + tags[rawValue]).localizedStandardContains(query)
  }
}

private struct Palette {
  let dark: Bool
  var bg: Color { Color(rgb: dark ? 0x1f1418 : 0xf5ecef) }
  var card: Color { Color(rgb: dark ? 0x2b1d23 : 0xffffff) }
  var field: Color { Color(rgb: dark ? 0x33232a : 0xfaf3f5) }
  var line: Color { Color(rgb: dark ? 0x42303a : 0xe7d9de) }
  var edge: Color { Color(rgb: dark ? 0x6b5560 : 0xc9b3bc) }
  var ink: Color { Color(rgb: dark ? 0xf6ecf0 : 0x1d1217) }
  var muted: Color { Color(rgb: dark ? 0xc4b0b9 : 0x665059) }
  var accent: Color { Color(rgb: dark ? 0xb3305c : 0x8a1c40) }
  var tint: Color { Color(rgb: dark ? 0xf2a3bb : 0x8a1c40) }
  var soft: Color { Color(rgb: dark ? 0x47202f : 0xf4e1e8) }
  var selected: Color { Color(rgb: dark ? 0x3a2831 : 0xe9d8de) }
}

extension View {
  fileprivate func tile(_ p: Palette) -> some View {
    frame(maxWidth: .infinity, alignment: .leading)
      .background(p.card).clipShape(RoundedRectangle(cornerRadius: 8))
      .overlay(RoundedRectangle(cornerRadius: 8).strokeBorder(p.line))
  }
}
private struct PrimaryButton: ButtonStyle {
  let color: Color
  func makeBody(configuration: Configuration) -> some View {
    configuration.label.font(.system(size: 13, weight: .semibold)).foregroundColor(.white)
      .padding(.horizontal, 16).frame(height: 32)
      .background(
        color.opacity(configuration.isPressed ? 0.75 : 1), in: RoundedRectangle(cornerRadius: 6))
  }
}

private struct Switch: ToggleStyle {
  let p: Palette
  func makeBody(configuration: Configuration) -> some View {
    Button {
      configuration.isOn.toggle()
    } label: {
      HStack(spacing: 16) {
        Text(configuration.isOn ? "Bật" : "Tắt").font(.system(size: 12)).foregroundColor(p.muted)
        Capsule().fill(configuration.isOn ? p.accent : p.card)
          .overlay(
            RoundedRectangle(cornerRadius: 11).strokeBorder(configuration.isOn ? p.accent : p.muted)
          )
          .overlay(
            Circle().fill(configuration.isOn ? .white : p.muted).frame(width: 12, height: 12)
              .offset(x: configuration.isOn ? 11 : -11)
          )
          .frame(width: 44, height: 22)
      }
    }.buttonStyle(.plain).accessibilityRepresentation {
      Toggle(isOn: configuration.$isOn) { configuration.label }.toggleStyle(.switch)
    }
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
  @State private var appError = ""
  @State private var running: [String: String] = [:]
  @FocusState private var searching: Bool
  private var p: Palette { Palette(dark: s.theme == 0 ? scheme == .dark : s.theme == 2) }
  private var mode: String { s.enabled ? "Tiếng Việt" : "English" }
  private var method: String { s.vni ? "VNI" : "Telex" }
  private var sample: String { s.vni ? "Tie6ng1 Vie6t5" : "Tieengs Vieetj" }
  private var shortcut: [String] {
    hotkeys[s.hot].keys.map { ["⌃": "Ctrl", "⌥": "Option", "⇧": "Shift"][$0] ?? $0 }
  }
  private var matches: [SectionID] {
    SectionID.allCases.filter { $0.matches(query.trimmingCharacters(in: .whitespaces)) }
  }
  private var divider: some View { p.line.frame(height: 1) }

  var body: some View {
    HStack(spacing: 0) {
      sidebar
      ScrollViewReader { scroll in
        ScrollView {
          VStack(alignment: .leading, spacing: 12) {
            VStack(alignment: .leading, spacing: 3) {
              Text(s.page.title).font(.system(size: 28, weight: .semibold))
              Text(s.page.subtitle).font(.system(size: 14)).foregroundColor(p.muted)
            }.padding(.bottom, 7).id("top")
            switch s.page {
            case .home: overview
            case .method: methods
            case .encoding: encoding
            case .shortcuts: shortcuts
            case .apps: applications
            case .advanced: advanced
            case .about: about
            }
          }.padding(.leading, 24).padding(.trailing, 32).padding(.top, 14).padding(.bottom, 22)
            .frame(maxWidth: .infinity, alignment: .leading)
        }.onChange(of: s.page) { _ in scroll.scrollTo("top", anchor: .topLeading) }
      }
    }.font(.system(size: 14)).foregroundColor(p.ink).background(p.bg)
      .tint(p.accent).toggleStyle(Switch(p: p))
      .environment(\.colorScheme, p.dark ? .dark : .light)
      .onChange(of: s.searchRequest) { _ in searching = true }
      .frame(minWidth: 900, idealWidth: 1120, minHeight: 540, idealHeight: 740)
  }

  private func go(_ page: SectionID) {
    query = ""
    searching = false
    s.page = page
  }

  private var sidebar: some View {
    VStack(spacing: 2) {
      HStack(spacing: 8) {
        Text("V").font(.system(size: 12, weight: .bold)).foregroundColor(.white)
          .frame(width: 21, height: 21).background(p.accent, in: RoundedRectangle(cornerRadius: 5))
        Text("tKey").font(.system(size: 15, weight: .semibold))
        if let version {
          Text("v\(version)").font(.system(size: 12)).monospacedDigit().foregroundColor(p.muted)
        }
        Spacer()
      }.padding(.leading, 3).frame(height: 34)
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
      }.padding(.horizontal, 12).frame(height: 36).background(
        p.card, in: RoundedRectangle(cornerRadius: 6)
      )
      .overlay(RoundedRectangle(cornerRadius: 6).strokeBorder(searching ? p.accent : p.line))
      .overlay(alignment: .bottom) {
        RoundedRectangle(cornerRadius: 1).fill(searching ? p.accent : p.edge).frame(
          height: searching ? 2 : 1
        ).padding(.horizontal, 4)
      }
      .padding(.vertical, 10)
      if matches.isEmpty {
        Text("Không tìm thấy cài đặt").foregroundColor(p.muted).padding(.top, 18)
      }
      ForEach(matches, id: \.self) { page in
        let on = s.page == page
        Button {
          go(page)
        } label: {
          HStack(spacing: 12) {
            Image(systemName: page.icon).frame(width: 20).font(.system(size: 16)).foregroundColor(
              on ? p.tint : p.ink)
            Text(page.title).fontWeight(on ? .semibold : .regular)
            Spacer()
          }.padding(.horizontal, 12).frame(height: 40)
            .background(
              on ? p.selected : hover == page ? p.soft : .clear,
              in: RoundedRectangle(cornerRadius: 6)
            )
            .overlay(alignment: .leading) {
              if on { Capsule().fill(p.accent).frame(width: 3, height: 17) }
            }
            .contentShape(Rectangle())
        }.buttonStyle(.plain).onHover { hover = $0 ? page : nil }
          .accessibilityAddTraits(on ? .isSelected : [])
      }
      Spacer()
      HStack(spacing: 12) {
        Text(s.enabled ? "V" : "E").font(.system(size: 16, weight: .bold)).foregroundColor(.white)
          .frame(width: 34, height: 34).background(p.accent, in: RoundedRectangle(cornerRadius: 8))
        detail(mode, "\(method) · Unicode")
      }.padding(.horizontal, 14).frame(height: 62).tile(p)
    }.padding(.horizontal, 12).padding(.top, 6).padding(.bottom, 16).frame(width: 256)
  }

  private func detail(_ name: String, _ note: String) -> some View {
    VStack(alignment: .leading, spacing: 3) {
      Text(name).font(.system(size: 14, weight: .semibold))
      Text(note).font(.system(size: 12)).foregroundColor(p.muted).fixedSize(
        horizontal: false, vertical: true)
    }
  }
  private func row<V: View>(_ name: String, _ note: String, @ViewBuilder control: () -> V)
    -> some View
  {
    HStack(spacing: 16) {
      detail(name, note)
      Spacer()
      control()
    }
    .padding(.horizontal, 20).padding(.vertical, 12).frame(minHeight: 60)
  }
  private func keys(_ list: [String], inverse: Bool = false) -> some View {
    HStack(spacing: 7) {
      ForEach(list.indices, id: \.self) { i in
        if i > 0 { Text("+").font(.system(size: 12)) }
        Text(list[i]).font(.system(size: 12, weight: .semibold)).padding(.horizontal, 9).frame(
          minWidth: 30, minHeight: 24
        )
        .background(inverse ? .white.opacity(0.16) : p.field, in: RoundedRectangle(cornerRadius: 5))
        .overlay(
          RoundedRectangle(cornerRadius: 5).strokeBorder(inverse ? .white.opacity(0.45) : p.edge))
      }
    }.fixedSize()
  }
  private func summary(_ page: SectionID, _ title: String, _ text: String) -> some View {
    Button {
      go(page)
    } label: {
      HStack(spacing: 12) {
        Image(systemName: page.icon).font(.system(size: 18)).foregroundColor(p.tint)
          .frame(width: 40, height: 40).background(p.soft, in: RoundedRectangle(cornerRadius: 10))
        VStack(alignment: .leading, spacing: 4) {
          Text(title).font(.system(size: 12)).foregroundColor(p.muted)
          Text(text).font(.system(size: 15, weight: .semibold))
        }.lineLimit(1)
      }.padding(.horizontal, 16).frame(height: 74).tile(p).contentShape(Rectangle())
    }.buttonStyle(.plain)
  }
  private var overview: some View {
    Group {
      HStack(spacing: 12) {
        VStack(alignment: .leading, spacing: 5) {
          Text("Chế độ gõ hiện tại").font(.system(size: 13)).opacity(0.9)
          Text(mode).font(.system(size: 34, weight: .semibold)).lineLimit(1)
          HStack(spacing: 10) {
            keys(shortcut, inverse: true)
            ViewThatFits {
              Text("để chuyển nhanh").font(.system(size: 13)).fixedSize()
              EmptyView()
            }
          }.padding(.top, 5)
        }
        Spacer(minLength: 0)
        HStack(spacing: 4) {
          ForEach([true, false], id: \.self) { vi in
            let active = s.enabled == vi
            Button {
              s.enabled = vi
            } label: {
              VStack(spacing: 1) {
                Text(vi ? "V" : "E").font(.system(size: 20, weight: .bold))
                Text(vi ? "Tiếng Việt" : "English").font(
                  .system(size: 13, weight: active ? .semibold : .regular))
              }.frame(width: 126, height: 56).foregroundColor(
                active ? Color(rgb: 0x7a1536) : .white
              )
              .background(active ? Color.white : Color.clear, in: RoundedRectangle(cornerRadius: 7))
              .contentShape(Rectangle())
            }.buttonStyle(.plain).accessibilityAddTraits(active ? .isSelected : [])
          }
        }.padding(5).background(.white.opacity(0.16), in: RoundedRectangle(cornerRadius: 10))
          .overlay(RoundedRectangle(cornerRadius: 10).strokeBorder(.white.opacity(0.3)))
      }.padding(.horizontal, 28).frame(height: 146).foregroundColor(.white)
        .background(p.accent, in: RoundedRectangle(cornerRadius: 8))
      HStack(spacing: 12) {
        summary(.method, "Kiểu gõ", method)
        summary(.encoding, "Bảng mã", "Unicode")
        summary(.apps, s.allowOnly ? "Chỉ áp dụng" : "Loại trừ", "\(s.excluded.count) ứng dụng")
      }
      if !s.ready { AccessHelp(s: s).foregroundColor(Color(rgb: 0x72441a)) }
      practice
      VStack(alignment: .leading, spacing: 14) {
        Text("Phím tắt nhanh").fontWeight(.semibold)
        HStack(alignment: .top, spacing: 12) {
          quick("Chuyển Việt / Anh", shortcut)
          quick("Tìm cài đặt", ["⌘", "F"])
          quick("Thu nhỏ cửa sổ", ["⌘", "M"])
        }
      }.padding(.vertical, 18).padding(.horizontal, 24).tile(p)
      HStack(spacing: 8) {
        Image(systemName: s.ready ? "checkmark" : "exclamationmark.circle").foregroundColor(p.tint)
        Text(
          (s.ready ? "tKey đang chạy nền" : "Chỉ gõ thử trong tKey") + " · Phiên bản "
            + (version ?? "thử nghiệm"))
        Spacer()
        Button("Thu gọn") { NSApp.keyWindow?.orderOut(nil) }
        Button("Thoát") { NSApp.terminate(nil) }
      }.font(.system(size: 13)).foregroundColor(p.muted).buttonStyle(.plain)
    }
  }
  private func quick(_ title: String, _ items: [String]) -> some View {
    VStack(alignment: .leading, spacing: 8) {
      Text(title).foregroundColor(p.muted).font(.system(size: 12))
      keys(items)
    }.frame(maxWidth: .infinity, alignment: .leading)
  }
  private func result(_ raw: String) -> String {
    if !s.enabled { return raw }
    var output = [UInt16](repeating: 0, count: 256)
    let size = tk_preview(raw, &output, output.count)
    if size > output.count {
      output = [UInt16](repeating: 0, count: size)
      _ = tk_preview(raw, &output, size)
    }
    return String(decoding: output.prefix(size), as: UTF16.self)
  }
  private var practice: some View {
    VStack(alignment: .leading, spacing: 12) {
      HStack {
        Text("Gõ thử").fontWeight(.semibold)
        Spacer()
        Button(typed == nil ? "Xoá" : "Dùng ví dụ") { typed = typed == nil ? "" : nil }
          .buttonStyle(.plain).font(.system(size: 12)).foregroundColor(p.tint)
      }
      HStack(spacing: 20) {
        VStack(alignment: .leading, spacing: 6) {
          Text("Bạn gõ (\(method))").foregroundColor(p.muted).font(.system(size: 12))
          TextField(
            "Nhập phím ở đây",
            text: Binding(get: { typed ?? sample }, set: { typed = String($0.prefix(512)) })
          )
          .font(.system(size: 20, design: .monospaced)).textFieldStyle(.plain)
          .padding(.horizontal, 14).frame(height: 46).background(
            p.field, in: RoundedRectangle(cornerRadius: 6)
          )
          .overlay(RoundedRectangle(cornerRadius: 6).strokeBorder(p.line))
        }.frame(maxWidth: .infinity)
        Image(systemName: "arrow.right").font(.title2).foregroundColor(p.tint).padding(.top, 20)
        VStack(alignment: .leading, spacing: 6) {
          Text("Kết quả").foregroundColor(p.muted).font(.system(size: 12))
          Text(result(typed ?? sample)).font(.system(size: 28, weight: .semibold)).lineLimit(1)
            .truncationMode(.head)
            .frame(height: 46).textSelection(.enabled)
        }.frame(maxWidth: .infinity, alignment: .leading)
      }
      Text(
        s.enabled
          ? "Bộ gõ đang bật. Chuỗi phím được đổi thành tiếng Việt có dấu."
          : "Ở chế độ English, tKey giữ nguyên các phím bạn gõ."
      )
      .font(.system(size: 12)).foregroundColor(p.muted)
    }.padding(.vertical, 19).padding(.horizontal, 24).tile(p)
  }

  private func option(_ name: String, _ note: String, _ on: Bool, choose: @escaping () -> Void)
    -> some View
  {
    Button(action: choose) {
      HStack(spacing: 16) {
        Circle().strokeBorder(on ? p.accent : p.muted, lineWidth: 2).frame(width: 20, height: 20)
          .overlay { if on { Circle().fill(p.accent).frame(width: 10, height: 10) } }
        detail(name, note)
        Spacer()
        if on {
          Text("Đang dùng").foregroundColor(p.tint).font(.system(size: 12, weight: .semibold))
        }
      }.frame(height: 64).padding(.horizontal, 20).background(on ? p.soft : p.card).contentShape(
        Rectangle())
    }.buttonStyle(.plain).accessibilityAddTraits(on ? .isSelected : [])
  }

  private var methods: some View {
    Group {
      VStack(alignment: .leading, spacing: 0) {
        Text("Chọn kiểu gõ").fontWeight(.semibold).padding(.horizontal, 20).frame(height: 46)
        divider
        option("Telex", "aa → â  ·  ow → ơ  ·  w → ư  ·  s, f, r, x, j để đặt dấu", !s.vni) {
          s.vni = false
        }
        divider
        option("VNI", "a6 → â  ·  o7 → ơ  ·  u7 → ư  ·  phím 1–5 để đặt dấu", s.vni) {
          s.vni = true
        }
      }.tile(p)
      VStack(spacing: 0) {
        row("Đặt dấu kiểu mới", "Viết hoà, thuý, khoẻ thay cho hòa, thúy, khỏe") {
          Toggle("Đặt dấu kiểu mới", isOn: $s.modern)
        }
        divider
        row(
          "Đặt dấu tự do", s.vni ? "Gõ ban2 hoặc ba2n để viết bàn" : "Gõ banf hoặc bafn để viết bàn"
        ) { Toggle("Đặt dấu tự do", isOn: $s.free) }
        divider
        row("Gõ tắt", "Nhấn Space sau từ viết tắt để thay thế") {
          Toggle("Gõ tắt", isOn: $s.expand)
        }
      }.tile(p)
      macros
    }
  }

  private var macros: some View {
    VStack(alignment: .leading, spacing: 12) {
      Text("Danh sách gõ tắt (\(s.pairs.count))").fontWeight(.semibold)
      HStack(spacing: 12) {
        TextField("Viết tắt", text: $key).frame(width: 126).onSubmit(save)
        ZStack(alignment: .leading) {
          ExpansionEditor(text: $value, enabled: s.enabled, save: save).frame(height: 19)
          if value.isEmpty {
            Text("Nội dung thay thế").foregroundColor(p.muted).allowsHitTesting(false)
          }
        }.padding(.horizontal, 8).frame(height: 30).clipped()
          .overlay(RoundedRectangle(cornerRadius: 5).strokeBorder(p.edge))
        Button(s.pairs[key.lowercased()] == nil ? "Thêm" : "Lưu", action: save).buttonStyle(
          PrimaryButton(color: p.accent))
      }.textFieldStyle(.roundedBorder).controlSize(.large)
      if !error.isEmpty { Text(error).font(.caption).foregroundColor(p.tint) }
      if s.pairs.isEmpty {
        Text("Chưa có từ gõ tắt").foregroundColor(p.muted).font(.system(size: 13))
      }
      ForEach(s.pairs.keys.sorted(), id: \.self) { k in
        divider
        HStack(spacing: 14) {
          Text(k).font(.system(size: 14, weight: .semibold, design: .monospaced)).foregroundColor(
            p.tint
          ).frame(width: 116, alignment: .leading)
          Text(s.pairs[k] ?? "").lineLimit(1)
          Spacer()
          Button("Sửa") {
            key = k
            value = s.pairs[k] ?? ""
          }
          Button("Xoá") {
            s.pairs.removeValue(forKey: k)
            if key == k {
              key = ""
              value = ""
            }
          }
        }
      }
    }.padding(20).tile(p)
  }
  private func save() {
    let k = key.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
    guard tk_add(k, value) else {
      error = "Dùng 1–16 chữ cái A–Z hoặc số. Nội dung dài tối đa 60 ký tự."
      return
    }
    s.pairs[k] = value
    s.expand = true
    error = ""
    key = ""
    value = ""
  }

  private var encoding: some View {
    Group {
      VStack(alignment: .leading, spacing: 0) {
        Text("Bảng mã đầu ra").fontWeight(.semibold).padding(.horizontal, 20).frame(height: 46)
        divider
        HStack(spacing: 14) {
          Image(systemName: "checkmark.circle.fill").foregroundColor(p.tint).font(.title2)
          detail("Unicode dựng sẵn", "Dùng trong tài liệu, trình duyệt và ứng dụng nhắn tin.")
          Spacer()
          Text("Đang dùng").foregroundColor(p.tint).font(.system(size: 12, weight: .semibold))
        }.padding(20).background(p.soft)
      }.tile(p)
      practice
    }
  }
  private var shortcuts: some View {
    Group {
      VStack(alignment: .leading, spacing: 0) {
        row("Chuyển Việt / Anh", "Nhấn để chọn phím tắt cho các ứng dụng dùng tKey.") {
          Picker("Chuyển Việt / Anh", selection: $s.hot) {
            ForEach(hotkeys.indices, id: \.self) { i in
              Text(
                hotkeys[i].keys.map { ["⌃": "Ctrl", "⌥": "Option", "⇧": "Shift"][$0] ?? $0 }.joined(
                  separator: " + ")
              ).tag(i)
            }
          }.labelsHidden().frame(width: 215)
        }
        divider
        row("Tìm cài đặt", "Trong cửa sổ tKey") { keys(["⌘", "F"]) }
        divider
        row("Thu nhỏ cửa sổ", "tKey tiếp tục chạy trên thanh menu") { keys(["⌘", "M"]) }
      }.tile(p)
      if hotkeys[s.hot].code == nil {
        Text(
          "Nhấn Ctrl và Shift rồi thả cả hai để chuyển chế độ. Nếu nhấn thêm phím khác, tKey sẽ giữ nguyên chế độ."
        ).foregroundColor(p.muted)
      }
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
    var updated = s.excluded
    for url in picker.urls {
      guard let id = Bundle(url: url)?.bundleIdentifier, id != Bundle.main.bundleIdentifier else {
        appError = "Không thể thêm \(url.lastPathComponent) vào danh sách."
        continue
      }
      updated[id] = url.deletingPathExtension().lastPathComponent
    }
    s.excluded = updated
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
  private func segment(_ names: [String], _ selection: Binding<Int>) -> some View {
    HStack(spacing: 2) {
      ForEach(names.indices, id: \.self) { i in
        Button {
          selection.wrappedValue = i
        } label: {
          Text(names[i]).font(.system(size: 13, weight: .medium)).padding(.horizontal, 14).frame(
            height: 32
          )
          .foregroundColor(selection.wrappedValue == i ? .white : p.ink)
          .background(
            selection.wrappedValue == i ? p.accent : .clear, in: RoundedRectangle(cornerRadius: 6)
          )
          .contentShape(Rectangle())
        }.buttonStyle(.plain).accessibilityAddTraits(selection.wrappedValue == i ? .isSelected : [])
      }
    }.padding(4).background(p.field, in: RoundedRectangle(cornerRadius: 8))
      .overlay(RoundedRectangle(cornerRadius: 8).strokeBorder(p.line)).fixedSize()
  }
  private var applications: some View {
    Group {
      row(
        "Chế độ áp dụng",
        s.allowOnly
          ? "Các ứng dụng khác sẽ gõ nguyên văn." : "Tắt bộ gõ trong các ứng dụng bên dưới."
      ) {
        segment(
          ["Loại trừ", "Chỉ bật tại đây"],
          Binding(get: { s.allowOnly ? 1 : 0 }, set: { s.allowOnly = $0 == 1 }))
      }.tile(p)
      VStack(spacing: 0) {
        HStack {
          Text(
            (s.allowOnly ? "Ứng dụng được áp dụng" : "Ứng dụng bị loại trừ")
              + " (\(s.excluded.count))"
          ).fontWeight(.semibold)
          Spacer()
          Button(action: chooseApps) { Label("Thêm ứng dụng", systemImage: "plus") }.buttonStyle(
            PrimaryButton(color: p.accent)
          ).controlSize(.large)
        }.padding(.horizontal, 20).frame(height: 60)
        if !appError.isEmpty { Text(appError).foregroundColor(p.tint).padding(.bottom, 10) }
        divider
        if s.excluded.isEmpty {
          Text(
            s.allowOnly
              ? "Chưa chọn ứng dụng. tKey sẽ tắt ở tất cả ứng dụng khác."
              : "Chưa có ứng dụng nào. Chọn ứng dụng bên dưới hoặc nhấn Thêm ứng dụng."
          )
          .font(.system(size: 13)).foregroundColor(p.muted).padding(28)
        }
        ForEach(s.excluded.sorted { $0.value < $1.value }, id: \.key) { item in
          HStack(spacing: 14) {
            appIcon(item.key, 32)
            detail(item.value, item.key)
            Spacer()
            Text(s.allowOnly ? "Bật bộ gõ" : "Gõ nguyên văn").font(
              .system(size: 12, weight: .semibold)
            )
            .foregroundColor(p.tint).padding(.vertical, 4).padding(.horizontal, 10).background(
              p.soft, in: Capsule())
            Button {
              s.excluded.removeValue(forKey: item.key)
            } label: {
              Image(systemName: "xmark").frame(width: 28, height: 28)
            }.buttonStyle(.plain).help("Gỡ " + item.value)
          }.padding(.horizontal, 20).frame(height: 56)
          divider
        }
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
              running.filter { s.excluded[$0.key] == nil }.sorted { $0.value < $1.value }, id: \.key
            ) { item in
              Button {
                s.excluded[item.key] = item.value
              } label: {
                HStack {
                  appIcon(item.key, 20)
                  Text(item.value).lineLimit(1)
                  Spacer()
                  Image(systemName: "plus").foregroundColor(p.tint)
                }
                .font(.system(size: 12)).padding(.horizontal, 10).frame(height: 34)
                .background(p.card, in: Capsule()).overlay(
                  RoundedRectangle(cornerRadius: 17).strokeBorder(p.edge)
                )
                .contentShape(Capsule())
              }.buttonStyle(.plain)
            }
          }
        }.padding(20).background(p.field)
      }.tile(p).onAppear(perform: readApps)
    }
  }
  private var advanced: some View {
    Group {
      row("Giao diện", "Chọn chế độ hiển thị của tKey") {
        segment(["Theo máy", "Sáng", "Tối"], $s.theme)
      }.tile(p)
      VStack(spacing: 0) {
        row("Khởi động cùng macOS", s.loginText) {
          Toggle("Mở cùng macOS", isOn: Binding(get: { s.login }, set: s.setLogin))
        }
        divider
        row(
          "Tiếng Việt trên thanh địa chỉ",
          s.literal ? "Giữ nguyên phím khi nhập URL" : "Tìm kiếm có dấu trong trình duyệt"
        ) {
          Toggle(
            "Tiếng Việt trên thanh địa chỉ",
            isOn: Binding(get: { !s.literal }, set: { s.literal = !$0 }))
        }
      }.tile(p)
      if !s.ready { AccessHelp(s: s).foregroundColor(Color(rgb: 0x72441a)) }
      row("Gõ tắt", "Quản lý từ viết tắt và nội dung thay thế") {
        Button("Mở Kiểu gõ") { go(.method) }
      }.tile(p)
    }
  }
  private var about: some View {
    Group {
      HStack(spacing: 24) {
        Text("V").font(.system(size: 44, weight: .bold)).foregroundColor(.white)
          .frame(width: 84, height: 84).background(p.accent, in: RoundedRectangle(cornerRadius: 22))
        VStack(alignment: .leading, spacing: 5) {
          Text("tKey").font(.system(size: 24, weight: .semibold))
          Text("Bộ gõ tiếng Việt / English cho macOS").foregroundColor(p.muted)
          Text("Phiên bản " + (version ?? "thử nghiệm")).foregroundColor(p.muted)
        }
      }.padding(28).tile(p)
      UpdateCard(updater: s.updater, p: p)
      VStack(spacing: 0) {
        row("Giấy phép sử dụng", "GNU GPL v2+ · Kế thừa X-UniKey 1.0.4 của Phạm Kim Long") {
          Button("Xem") {
            if let url = Bundle.main.resourceURL?.appendingPathComponent("Licenses") {
              NSWorkspace.shared.open(url)
            }
          }
        }
        divider
        row("Vị trí ứng dụng", Bundle.main.bundlePath) {
          Button("Mở Finder") {
            NSWorkspace.shared.activateFileViewerSelecting([Bundle.main.bundleURL])
          }
        }
      }.tile(p)
      HStack {
        Spacer()
        Button("Thu gọn") { NSApp.keyWindow?.orderOut(nil) }
        Button("Thoát tKey") { NSApp.terminate(nil) }
      }
    }
  }
}

private struct UpdateCard: View {
  @ObservedObject var updater: Updater
  let p: Palette
  var body: some View {
    VStack(alignment: .leading, spacing: 12) {
      HStack {
        VStack(alignment: .leading, spacing: 3) {
          Text("Cập nhật tKey").fontWeight(.semibold)
          Text(updater.message).font(.system(size: 12)).foregroundColor(p.muted).fixedSize(
            horizontal: false, vertical: true)
        }
        Spacer()
        Button(updater.title) { updater.check(manual: true) }.buttonStyle(
          PrimaryButton(color: p.accent)
        ).disabled(updater.busy)
      }
      p.line.frame(height: 1)
      HStack {
        Text("Tự kiểm tra mỗi ngày")
        Spacer()
        Toggle("Kiểm tra cập nhật", isOn: $updater.automatic)
      }
      HStack {
        Text("Tải sẵn bản mới và hỏi trước khi cài")
        Spacer()
        Toggle("Tự động tải", isOn: $updater.preload)
      }
    }.padding(.vertical, 16).padding(.horizontal, 20).tile(p)
  }
}
