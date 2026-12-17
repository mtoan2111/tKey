// SPDX-License-Identifier: GPL-2.0-or-later
import AppKit
import SwiftUI
import UniformTypeIdentifiers

enum SectionID: Int, CaseIterable {
  case home, method, encoding, shortcuts, apps, writing, advanced, about

  var title: String {
    [
      "Tổng quan", "Kiểu gõ", "Bảng mã", "Phím tắt", "Ứng dụng loại trừ", "Chính tả", "Nâng cao",
      "Giới thiệu",
    ][
      rawValue]
  }
  var subtitle: String {
    [
      "Trạng thái bộ gõ và các thiết lập thường dùng", "Chọn cách bạn nhập dấu tiếng Việt",
      "Bảng mã đầu ra và ký tự tiếng Việt", "Điều khiển bộ gõ mà không cần rời bàn phím",
      "Quyết định bộ gõ hoạt động ở đâu", "Viết hoa và sửa lỗi khi gõ tiếng Việt hoặc tiếng Anh",
      "Giao diện, khởi động và tương thích",
      "Thông tin phiên bản và giấy phép",
    ][rawValue]
  }
  var icon: String {
    [
      "house", "keyboard", "chevron.left.forwardslash.chevron.right", "command", "rectangle.slash",
      "textformat.abc", "slider.horizontal.3", "info.circle",
    ][rawValue]
  }
  func matches(_ query: String) -> Bool {
    let tags = [
      "gõ thử trạng thái Việt English",
      "telex simple viqr vni chính tả khôi phục tự định nghĩa dấu tự do gõ tắt viết tắt",
      "unicode dựng sẵn tổ hợp tcvn3 vni windows viqr chuyển mã clipboard tệp",
      "ctrl shift alt option chuyển chế độ âm thanh",
      "ghi nhớ danh sách chỉ bật chương trình loại trừ",
      "từ điển viết hoa dấu chấm tự sửa lỗi quy tắc riêng backspace",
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
  @State private var appError = ""
  @State private var running: [String: String] = [:]
  @FocusState private var searching: Bool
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
            case .writing: writing
            case .advanced: advanced
            case .about: about
            }
          }.padding(.leading, 24).padding(.trailing, 32).padding(.top, 14).padding(.bottom, 22)
            .frame(maxWidth: .infinity, alignment: .leading)
        }.onChange(of: s.page) { _ in scroll.scrollTo("top", anchor: .topLeading) }
          .onChange(of: editingRule) { key in
            if key != nil { scroll.scrollTo("ruleForm", anchor: .top) }
          }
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
        detail(mode, "\(method) · \(encodingNames[s.encoding])")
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
        summary(.encoding, "Bảng mã", encodingNames[s.encoding])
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
          : s.capitalize || s.autocorrect
            ? "Chế độ English vẫn áp dụng các tuỳ chọn trong mục Chính tả."
            : "Chế độ English đang bật."
      )
      .font(.system(size: 12)).foregroundColor(p.muted)
    }.padding(.vertical, 19).padding(.horizontal, 24).tile(p)
  }

  private var methods: some View {
    Group {
      VStack(alignment: .leading, spacing: 0) {
        row(
          "Kiểu gõ",
          [
            "aa → â  ·  ow → ơ  ·  w → ư", "u7 → ư  ·  phím 1–5 để đặt dấu",
            "Giữ nguyên w, [ và ]  ·  uw → ư", "a^ → â  ·  o+ → ơ  ·  a' → á",
            "a^ → â  ·  o* → ơ  ·  a' → á", "Dùng sơ đồ phím đã nhập",
          ][s.method]
        ) {
          Picker("Kiểu gõ", selection: $s.method) {
            ForEach(0..<(s.keymap.isEmpty ? 5 : 6), id: \.self) { i in Text(methodNames[i]).tag(i) }
          }.labelsHidden().frame(width: 175)
        }
        divider
        row("Sơ đồ phím riêng", "Tệp UTF-8 theo mẫu của X-UniKey, mỗi dòng một phím") {
          Button("Nạp tệp…") { loadText(map: true) }
        }
        divider
        row("Kiểm tra âm tiết", "Tắt để đặt dấu cả khi âm tiết chưa hợp lệ") {
          Toggle("Kiểm tra âm tiết", isOn: $s.spelling)
        }
        divider
        row("Tự khôi phục phím gốc", "Trả lại từ như windows khi nhấn Space hoặc dấu câu") {
          Toggle("Tự khôi phục", isOn: $s.restore)
        }
      }.tile(p)
      VStack(spacing: 0) {
        row("Đặt dấu kiểu mới", "Viết hoà, thuý, khoẻ thay cho hòa, thúy, khỏe") {
          Toggle("Đặt dấu kiểu mới", isOn: $s.modern)
        }
        divider
        row(
          "Đặt dấu tự do", "Cho phép nhập dấu sau phụ âm cuối"
        ) { Toggle("Đặt dấu tự do", isOn: $s.free) }
        divider
        row("Gõ tắt", "Nhấn Space sau từ viết tắt để thay thế") {
          Toggle("Gõ tắt", isOn: $s.expand)
        }
      }.tile(p)
      VStack(spacing: 0) {
        row("Gõ tắt trong chế độ Anh", "Cho phép thay từ khi đang ở chế độ E") {
          Toggle("Gõ tắt trong chế độ Anh", isOn: $s.englishMacros)
        }
        divider
        row("Phân biệt hoa thường", "TP và tp có thể thay cho hai nội dung khác nhau") {
          Toggle("Phân biệt hoa thường", isOn: $s.exact)
        }
        divider
        row("Gõ tắt trước dấu câu", "Giữ dấu câu sau cụm được thay thế") {
          Toggle("Gõ tắt trước dấu câu", isOn: $s.punctuation)
        }
      }.tile(p)
      macros
    }
  }

  private var macros: some View {
    VStack(alignment: .leading, spacing: 12) {
      HStack {
        Text("Danh sách gõ tắt (\(s.pairs.count))").fontWeight(.semibold)
        Spacer()
        Button("Nhập…") { loadText(map: false) }
        Button("Xuất…") { exportPairs() }.disabled(s.pairs.isEmpty)
      }
      HStack(spacing: 12) {
        TextField("Viết tắt", text: $key).frame(width: 126).onSubmit(save)
        ZStack(alignment: .leading) {
          ExpansionEditor(text: $value, enabled: s.enabled, save: save).frame(height: 19)
          if value.isEmpty {
            Text("Nội dung thay thế").foregroundColor(p.muted).allowsHitTesting(false)
          }
        }.padding(.horizontal, 8).frame(height: 30).clipped()
          .overlay(RoundedRectangle(cornerRadius: 5).strokeBorder(p.edge))
        Button(s.pairs[s.exact ? key : key.lowercased()] == nil ? "Thêm" : "Lưu", action: save)
          .buttonStyle(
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
    let trimmed = key.trimmingCharacters(in: .whitespacesAndNewlines)
    let k = s.exact ? trimmed : trimmed.lowercased()
    guard !k.contains("\0"), !value.contains("\0"), tk_validate(k, value) else {
      error = "Mã tối đa 64 chữ cái A–Z, số và dấu cách. Nội dung tối đa 255 đơn vị UTF-16."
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
        report("Tệp chưa được nhập. Mỗi dòng cần mã, một phím Tab và nội dung.")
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
  private func charset(_ name: String, _ binding: Binding<Int>) -> some View {
    Picker(name, selection: binding) {
      ForEach(encodingNames.indices, id: \.self) { i in Text(encodingNames[i]).tag(i) }
    }.frame(width: 190)
  }
  private var encoding: some View {
    Group {
      row("Bảng mã đầu ra", "Unicode dựng sẵn phù hợp với hầu hết ứng dụng.") {
        charset("", $s.encoding)
      }.tile(p)
      VStack(alignment: .leading, spacing: 16) {
        Text("Chuyển mã văn bản").fontWeight(.semibold)
        HStack {
          charset("Từ", $from)
          Button {
            let old = from
            from = to
            to = old
          } label: {
            Image(systemName: "arrow.left.arrow.right")
          }
          charset("Sang", $to)
        }
        Text(
          "Chuyển clipboard sẽ thay nội dung hiện tại bằng văn bản thuần. Tệp kết quả được lưu riêng."
        ).font(.system(size: 13)).foregroundColor(p.muted)
        HStack {
          Button("Chuyển clipboard") { convert(false) }.buttonStyle(PrimaryButton(color: p.accent))
          Button("Chuyển tệp…") { convert(true) }
          Text(feedback).font(.caption)
        }.disabled(from == to)
      }.padding(20).tile(p)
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
        row(
          "Âm thanh khi chuyển Việt / Anh",
          "Hai nốt đi lên khi bật tiếng Việt và đi xuống khi chuyển sang Anh"
        ) {
          Toggle("Âm thanh", isOn: $s.sound)
        }
        divider
        row("Phím tắt mở rộng", "Bật khi cần dùng các tổ hợp Shift bên dưới") {
          Toggle("Phím tắt mở rộng", isOn: $s.extended)
        }
        ForEach(0..<6, id: \.self) { i in
          divider
          row(
            [
              "Đổi kiểu gõ", "Đổi bảng mã", "Mở bộ chuyển mã", "Khôi phục từ đang gõ",
              "Bỏ qua phím kế tiếp", "Bỏ kiểm tra âm tiết cho một từ",
            ][i], s.extended ? "Toàn hệ thống" : "Chưa bật"
          ) {
            keys(["Shift", "F\(5+i)"])
          }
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
        "Ghi nhớ Việt / Anh theo ứng dụng",
        "Dùng phím tắt trong từng ứng dụng để lưu lựa chọn. Ưu tiên danh sách bên dưới."
      ) {
        Button("Quên lựa chọn") { s.forgetModes() }
        Toggle("Ghi nhớ", isOn: $s.remember)
      }.tile(p)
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
    }.padding(.horizontal, 10).frame(height: 34).clipped()
      .overlay(RoundedRectangle(cornerRadius: 6).strokeBorder(p.edge))
      .onChange(of: binding.wrappedValue) { _ in ruleError = "" }
  }
  private func dictionaryRow(_ k: String) -> some View {
    let original = Settings.dictionary[k] ?? ""
    let local = s.rules[k]
    let disabled = local == ""
    return HStack(spacing: 12) {
      Text(k).fontWeight(.semibold).foregroundColor(p.tint).frame(
        maxWidth: .infinity, alignment: .leading)
      Image(systemName: "arrow.right").foregroundColor(p.muted)
      Text(disabled ? original : local ?? original).strikethrough(disabled).frame(
        maxWidth: .infinity, alignment: .leading)
      if local != nil {
        Button("Khôi phục") {
          s.rules.removeValue(forKey: k)
          if editingRule == k { clearRule() }
        }
      }
      Button("Sửa") { editRule(k) }
      Button(disabled ? "Đã tắt" : "Tắt") {
        s.rules[k] = ""
        if editingRule == k { clearRule() }
      }.disabled(disabled)
    }
  }
  private var dictionary: some View {
    let q = ruleQuery.trimmingCharacters(in: .whitespacesAndNewlines)
    let keys = Settings.dictionary.keys.filter { k in
      q.isEmpty || k.localizedStandardContains(q)
        || (Settings.dictionary[k] ?? "").localizedStandardContains(q)
        || (s.rules[k] ?? "").localizedStandardContains(q)
    }.sorted()
    let last = max(0, (keys.count - 1) / 8)
    let current = min(dictionaryPage, last)
    return VStack(alignment: .leading, spacing: 12) {
      HStack {
        Text("Từ điển có sẵn (\(keys.count))").fontWeight(.semibold)
        Spacer()
        TextField("Tìm từ gốc hoặc từ thay thế", text: $ruleQuery).textFieldStyle(.roundedBorder)
          .frame(width: 240)
          .onChange(of: ruleQuery) { _ in dictionaryPage = 0 }
      }
      Text("Sửa hoặc tắt từng mục trên máy này. Chọn Khôi phục để dùng lại bản gốc.").font(.caption)
        .foregroundColor(p.muted)
      if keys.isEmpty { Text("Không tìm thấy từ phù hợp.").foregroundColor(p.muted) }
      ForEach(Array(keys.dropFirst(current * 8).prefix(8)), id: \.self) { k in
        divider
        dictionaryRow(k)
      }
      if last > 0 {
        HStack {
          Spacer()
          Button("Trước") { dictionaryPage = current - 1 }.disabled(current == 0)
          Text("\(current+1) / \(last+1)").monospacedDigit()
          Button("Sau") { dictionaryPage = current + 1 }.disabled(current == last)
        }
      }
    }.padding(20).tile(p)
  }
  private var writing: some View {
    Group {
      VStack(spacing: 0) {
        row("Viết hoa sau dấu chấm", "Viết hoa chữ đầu tiên sau dấu chấm và khoảng trắng") {
          Toggle("Viết hoa sau dấu chấm", isOn: $s.capitalize)
        }
        divider
        row(
          "Tự sửa chính tả",
          "Sửa lỗi phổ biến và áp dụng quy tắc riêng. Nhấn Backspace ngay để hoàn tác."
        ) {
          Toggle("Tự sửa chính tả", isOn: $s.autocorrect)
        }
      }.tile(p)
      VStack(alignment: .leading, spacing: 14) {
        Text(editingRule.map { "Đang sửa “\($0)”" } ?? "Quy tắc riêng (\(personalKeys.count))")
          .fontWeight(.semibold).id("ruleForm")
        Text("Nhập một hoặc hai từ. Quy tắc riêng được ưu tiên và lưu trên máy này.")
          .foregroundColor(p.muted)
        HStack(spacing: 10) {
          ruleField("Khi gõ, ví dụ ko", $typo, first: true)
          Image(systemName: "arrow.right").foregroundColor(p.tint)
          ruleField("Thay bằng, ví dụ không", $replacement, first: false)
          if editingRule != nil { Button("Huỷ", action: clearRule) }
          Button(
            editingRule != nil || s.rules[typo.lowercased()] != nil
              || Settings.dictionary[typo.lowercased()] != nil ? "Lưu" : "Thêm",
            action: saveRule
          ).buttonStyle(PrimaryButton(color: p.accent))
        }
        if !ruleError.isEmpty { Text(ruleError).foregroundColor(p.tint).font(.caption) }
        Text("Tab để chuyển ô, Enter để lưu và bật tự sửa chính tả.").font(.caption)
          .foregroundColor(p.muted)
        ForEach(personalKeys, id: \.self) { k in
          divider
          HStack(spacing: 14) {
            Text(k).fontWeight(.semibold).foregroundColor(p.tint).frame(
              maxWidth: .infinity, alignment: .leading)
            Image(systemName: "arrow.right").foregroundColor(p.muted)
            Text(s.rules[k] ?? "").frame(maxWidth: .infinity, alignment: .leading)
            Button("Sửa") {
              editRule(k)
            }
            Button("Xoá") {
              s.rules.removeValue(forKey: k)
              if editingRule == k { clearRule() }
            }
          }
        }
      }.padding(20).tile(p)
      dictionary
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
