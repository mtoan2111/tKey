// SPDX-License-Identifier: GPL-2.0-or-later
// All coordinates are logical pixels. Layout and drawing share the same DPI transform.
const WIDTH: i32 = 1120;
const HEIGHT: i32 = 780;
// The caption strip the panel draws itself.
const TITLE: i32 = 40;
const VERSION: &str = env!("CARGO_PKG_VERSION");
const SEARCH: usize = 121;
const VI: usize = 122;
const EN: usize = 123;
const SAMPLE_BUTTON: usize = 124;
const APP_LIST: usize = 127;
const AUTO: usize = 129;
const LIGHT: usize = 130;
const DARK: usize = 131;
const LICENSES: usize = 132;
const FOLDER: usize = 133;
const CHECK_UPDATE: usize = 134;
const AUTO_CHECK: usize = 135;
const PRELOAD: usize = 136;
const MINIMIZE: usize = 137;
// The tray icon's colors, one of each for E and then for V.
const TRAY_FILL: usize = 170;
const TRAY_EDGE: usize = 172;
const TRAY_RESET: usize = 174;
const TRAY_VIEW: usize = 176;
const TRAY_EDGE_LAST: usize = TRAY_EDGE + 1;
const TRAY_RESET_LAST: usize = TRAY_RESET + 1;
const TRAY_VIEW_LAST: usize = TRAY_VIEW + 1;
// Type through a temporary character so a selected completion is replaced.
const COMPLETION: usize = 178;
const NAV: usize = 200;
const LAST_NAV: usize = NAV + 5;
const METHOD_LINK: usize = 210;
const APPS_LINK: usize = 212;
const MACRO_LINK: usize = 213;
const MACRO_KEY: usize = 214;
const MACRO_COPY: usize = 215;
const COPY_PAIR: usize = 216;
const TAB_MACRO: usize = 217;
const TAB_FIX: usize = 218;
const ALL_KEYS: usize = 219;
const CONVERT_OPEN: usize = 220;
const DIALOG_CLOSE: usize = 221;
// Shared controls must never use a real page index.
const ALL: usize = usize::MAX;
// What the content area shows. The six pages come first; the spelling tab of
// the third page and the convert dialog are views of their own.
const FIX_VIEW: usize = 6;
const DIALOG_VIEW: usize = 7;
const _: () = assert!(LAST_NAV - NAV + 1 == PAGES.len());

const PAGES: [(&str, &str, &str, &str); 6] = [
    (
        "Tổng quan",
        "Trạng thái bộ gõ và lối tắt tới các thiết lập chính",
        "\u{e80f}",
        "gõ thử trạng thái Việt English phím hay dùng",
    ),
    (
        "Cách gõ",
        "Kiểu gõ, bảng mã và cách đặt dấu",
        "\u{e765}",
        "Telex VNI Simple VIQR bảng mã Unicode dựng sẵn tổ hợp TCVN3 VNI Windows chuyển mã clipboard tệp kiểm tra âm tiết đặt dấu kiểu mới tự do khôi phục chính tả",
    ),
    (
        "Gõ tắt và sửa lỗi",
        "Tự thay chữ khi bạn gõ: theo ý bạn, hoặc theo từ điển",
        "\u{e8d2}",
        "gõ tắt viết tắt phím gõ tắt Space Enter Shift phân biệt hoa thường dấu câu clipboard dán sao chép chính tả từ điển viết hoa dấu chấm tự sửa lỗi quy tắc riêng backspace",
    ),
    (
        "Ứng dụng",
        "Chế độ riêng cho từng ứng dụng, game và các tuỳ chọn tương thích",
        "\u{e7f4}",
        "theo ứng dụng loại trừ tiếng anh việt ghi nhớ danh sách chương trình exe game mode chat wasd ô tự điền gợi ý excel quyền quản trị admin administrator uac trình duyệt thanh địa chỉ tương thích",
    ),
    (
        "Phím tắt",
        "Điều khiển bộ gõ mà không cần rời bàn phím",
        "\u{2318}",
        "ctrl shift alt chuyển chế độ phím tắt mở rộng tìm cài đặt thu gọn",
    ),
    (
        "Chung",
        "Giao diện, khởi động, cập nhật và thông tin về tKey",
        "\u{e9e9}",
        "màu sáng tối giao diện khởi động đăng nhập âm thanh biểu tượng khay tray icon màu chữ viền cập nhật github phiên bản giấy phép thư mục tKey",
    ),
];
// view, control, accessible name, bounds, measured from the design
const CONTROLS: &[(usize, usize, &str, i32, i32, i32, i32)] = &[
    (ALL, SEARCH, "Tìm cài đặt", 52, 54, 180, 20),
    // Tổng quan
    (0, VI, "V · Tiếng Việt", 798, 181, 124, 68),
    (0, EN, "E · English", 926, 181, 124, 68),
    (0, METHOD_LINK, "Cách gõ", 280, 324, 261, 78),
    (0, MACRO_LINK, "Gõ tắt và sửa lỗi", 553, 324, 261, 78),
    (0, APPS_LINK, "Ứng dụng", 827, 324, 261, 78),
    (0, SAMPLE_BUTTON, "Xoá", 946, 426, 122, 30),
    (0, EDIT, "Nhập phím ở đây", 319, 495, 320, 24),
    (0, ALL_KEYS, "Tất cả phím tắt", 943, 581, 120, 36),
    // Cách gõ
    (1, MAP, "Nạp sơ đồ…", 571, 132, 94, 30),
    (1, METHOD_ROW, "Telex", 289, 172, 380, 51),
    (1, METHOD_ROW + 1, "VNI", 289, 225, 380, 51),
    (1, METHOD_ROW + 2, "Simple Telex", 289, 278, 380, 51),
    (1, METHOD_ROW + 3, "VIQR", 289, 331, 380, 51),
    (1, METHOD_ROW + 4, "VIQR*", 289, 384, 380, 51),
    (1, LAST_METHOD_ROW, "Tự định nghĩa", 289, 437, 380, 51),
    (1, CONVERT_OPEN, "Chuyển mã văn bản…", 931, 132, 144, 30),
    (1, ENCODING_ROW, "Unicode", 699, 172, 380, 51),
    (1, ENCODING_ROW + 1, "Unicode tổ hợp", 699, 225, 380, 51),
    (1, ENCODING_ROW + 2, "TCVN3", 699, 278, 380, 51),
    (1, ENCODING_ROW + 3, "VNI Windows", 699, 331, 380, 51),
    (1, LAST_ENCODING_ROW, "VIQR", 699, 384, 380, 51),
    (1, SPELL, "Kiểm tra âm tiết", 281, 488, 402, 60),
    (1, MODERN, "Đặt dấu kiểu mới", 685, 488, 402, 60),
    (1, FREE, "Đặt dấu tự do", 281, 549, 402, 60),
    (1, RESTORE, "Tự khôi phục phím gốc", 685, 549, 402, 60),
    // Gõ tắt, tab Gõ tắt của bạn
    (2, TAB_MACRO, "Gõ tắt của bạn", 285, 124, 130, 36),
    (2, TAB_FIX, "Tự sửa lỗi", 417, 124, 99, 36),
    (2, IMPORT, "Nhập…", 560, 190, 68, 32),
    (2, EXPORT, "Xuất…", 636, 190, 63, 32),
    (2, ABBR, "Viết tắt", 311, 242, 84, 22),
    (2, VALUE, "Nội dung thay thế", 423, 242, 200, 22),
    (2, ADD, "Lưu", 641, 234, 58, 38),
    (2, LIST, "Danh sách gõ tắt", 300, 290, 306, 180),
    (2, REMOVE, "Xoá", 615, 290, 84, 34),
    (2, COPY_PAIR, "Sao chép", 615, 332, 84, 34),
    (2, EXPAND, "Gõ tắt", 727, 178, 360, 59),
    (2, MACRO_KEY, "Phím gõ tắt", 973, 249, 96, 34),
    (2, CASE, "Phân biệt hoa thường", 727, 296, 360, 59),
    (2, EN_MACRO, "Gõ tắt trong chế độ Anh", 727, 355, 360, 59),
    (2, PUNCT, "Gõ tắt trước dấu câu", 727, 414, 360, 59),
    (2, MACRO_COPY, "Dán qua clipboard", 727, 473, 360, 59),
    // Gõ tắt, tab Tự sửa lỗi
    (FIX_VIEW, AUTOCORRECT, "Tự sửa lỗi gõ", 281, 178, 806, 59),
    (FIX_VIEW, CAPITALIZE, "Viết hoa chữ đầu câu", 281, 237, 806, 59),
    (FIX_VIEW, TYPO, "Khi gõ, ví dụ ko", 311, 373, 210, 22),
    (FIX_VIEW, FIX, "Thay bằng, ví dụ không", 549, 373, 210, 22),
    (FIX_VIEW, RULE_SEARCH, "Tìm từ gốc hoặc từ thay thế", 787, 373, 210, 22),
    (FIX_VIEW, SAVE_RULE, "Lưu", 1015, 365, 58, 38),
    (FIX_VIEW, RULE_LIST, "Từ điển chính tả", 300, 413, 660, 180),
    (FIX_VIEW, NEW_RULE, "Tạo mới", 979, 413, 94, 34),
    (FIX_VIEW, DELETE_RULE, "Xoá / Tắt", 979, 455, 94, 34),
    (FIX_VIEW, RESET_RULE, "Khôi phục", 979, 497, 94, 34),
    // Ứng dụng
    (3, FORGET, "Quên lựa chọn", 772, 132, 146, 34),
    (3, EXCLUSIONS, "+  Thêm ứng dụng", 930, 132, 143, 34),
    (3, APP_LIST, "Danh sách ứng dụng", 281, 182, 806, 159),
    (3, REMEMBER, "Ghi nhớ Việt / Anh theo ứng dụng", 281, 414, 806, 58),
    (3, LOCATION, "Tiếng Việt trên thanh địa chỉ", 281, 516, 806, 59),
    (3, COMPLETION, "Ô tự điền gợi ý", 281, 575, 806, 59),
    (3, ADMIN, "Chạy với quyền quản trị", 281, 634, 806, 59),
    // Phím tắt
    (4, HOTKEY, "Chuyển Việt / Anh", 919, 134, 150, 36),
    (4, EXTENDED, "Phím tắt mở rộng", 281, 198, 806, 59),
    // Chung
    (5, LIGHT, "Sáng", 304, 195, 115, 34),
    (5, DARK, "Tối", 421, 195, 115, 34),
    (5, AUTO, "Theo Windows", 539, 195, 115, 34),
    (5, LOGIN, "Khởi động cùng Windows", 281, 248, 396, 59),
    (5, SOUND, "Âm thanh khi chuyển Việt / Anh", 281, 307, 396, 59),
    (5, TRAY_VIEW, "Biểu tượng khay E", 298, 420, 44, 44),
    (5, TRAY_VIEW + 1, "Biểu tượng khay V", 298, 512, 44, 44),
    (5, TRAY_FILL, "Màu chữ E", 298, 466, 120, 34),
    (5, TRAY_FILL + 1, "Màu chữ V", 298, 558, 120, 34),
    (5, TRAY_EDGE, "Màu viền E", 426, 466, 120, 34),
    (5, TRAY_EDGE + 1, "Màu viền V", 426, 558, 120, 34),
    (5, TRAY_RESET, "Mặc định E", 554, 466, 108, 34),
    (5, TRAY_RESET + 1, "Mặc định V", 554, 558, 108, 34),
    (5, AUTO_CHECK, "Tự kiểm tra mỗi ngày", 691, 147, 396, 59),
    (5, PRELOAD, "Tải sẵn bản mới", 691, 206, 396, 59),
    (5, CHECK_UPDATE, "Kiểm tra cập nhật", 929, 277, 140, 34),
    (5, LICENSES, "Xem", 1019, 469, 54, 32),
    (5, FOLDER, "Mở thư mục", 978, 526, 95, 32),
    // Hộp thoại chuyển mã
    (DIALOG_VIEW, DIALOG_CLOSE, "Đóng", 891, 286, 32, 32),
    (DIALOG_VIEW, SOURCE, "Từ", 453, 388, 213, 38),
    (DIALOG_VIEW, DEST, "Sang", 710, 388, 213, 38),
    (DIALOG_VIEW, CLIP, "Chuyển mã clipboard", 453, 446, 161, 36),
    (DIALOG_VIEW, CONVERT, "Chuyển tệp…", 624, 446, 109, 36),
    (ALL, MINIMIZE, "Thu nhỏ", 1028, 0, 46, 40),
    (ALL, HIDE, "Đóng", 1074, 0, 46, 40),
];

fn visible(view: usize, section: usize, id: usize) -> bool {
    view == section
        || section == ALL
        || (id == EDIT && matches!(view, 0 | 1))
        || (matches!(id, TAB_MACRO | TAB_FIX) && matches!(view, 2 | FIX_VIEW))
}

// A sixth typing method makes the first card of Cách gõ one row taller.
const CUSTOM_DROP: i32 = 53;
fn bounds(view: usize, id: usize, table: (i32, i32, i32, i32), drop: i32) -> (i32, i32, i32, i32) {
    match (view, id) {
        (1, EDIT) => (387, 641 + drop, 310, 24),
        (1, SPELL | MODERN | FREE | RESTORE) => (table.0, table.1 + drop, table.2, table.3),
        _ => table,
    }
}

fn fold(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|ch| !('\u{300}'..='\u{36f}').contains(ch))
        .map(|ch| {
            for group in [
                "aàáạảãâầấậẩẫăằắặẳẵ",
                "eèéẹẻẽêềếệểễ",
                "iìíịỉĩ",
                "oòóọỏõôồốộổỗơờớợởỡ",
                "uùúụủũưừứựửữ",
                "yỳýỵỷỹ",
                "dđ",
            ] {
                if group.contains(ch) {
                    return group.as_bytes()[0] as char;
                }
            }
            ch
        })
        .collect()
}

const MODE: usize = 101;
// One radio row per typing method, in METHODS order.
const METHOD_ROW: usize = 180;
const LAST_METHOD_ROW: usize = METHOD_ROW + 5;
const MAP: usize = 141;
const SPELL: usize = 142;
const RESTORE: usize = 143;
const SOUND: usize = 144;
const REMEMBER: usize = 145;
const EXTENDED: usize = 146;
const CASE: usize = 147;
const EN_MACRO: usize = 148;
const PUNCT: usize = 149;
const IMPORT: usize = 150;
const EXPORT: usize = 151;
// One radio row per output encoding, in ENCODINGS order.
const ENCODING_ROW: usize = 190;
const LAST_ENCODING_ROW: usize = ENCODING_ROW + 4;
const SOURCE: usize = 153;
const DEST: usize = 154;
const CLIP: usize = 155;
const CONVERT: usize = 156;
const FORGET: usize = 157;
const ADMIN: usize = 158;
const CAPITALIZE: usize = 159;
const AUTOCORRECT: usize = 160;
const TYPO: usize = 161;
const FIX: usize = 162;
const SAVE_RULE: usize = 163;
const RULE_LIST: usize = 164;
const DELETE_RULE: usize = 165;
const NEW_RULE: usize = 166;
const RULE_SEARCH: usize = 167;
const RESET_RULE: usize = 168;
const LOCATION: usize = 104;
const MODERN: usize = 105;
const HIDE: usize = 106;
const QUIT: usize = 107;
const OPEN: usize = 108;
const EDIT: usize = 109;
const LOGIN: usize = 111;
const FREE: usize = 112;
const EXPAND: usize = 113;
const HOTKEY: usize = 114;
const ABBR: usize = 115;
const VALUE: usize = 116;
const ADD: usize = 117;
const LIST: usize = 118;
const REMOVE: usize = 119;
const EXCLUSIONS: usize = 120;

fn scale(n: i32, dpi: i32) -> i32 {
    (n * dpi + 48) / 96
}
#[cfg(test)]
mod layout_tests {
    use super::*;

    #[test]
    fn search_ignores_diacritics() {
        assert_eq!(fold("Đặt dấu kiểu mới"), "dat dau kieu moi");
        assert_eq!(fold("U\u{31b}\u{301}ng dụng loại trừ"), "ung dung loai tru");
    }

    #[test]
    fn each_control_belongs_to_one_view_and_exists_once() {
        let mut ids = std::collections::HashSet::new();
        for &(section, id, ..) in CONTROLS {
            assert!(ids.insert(id), "duplicate control {id}");
            assert_eq!(section == ALL, matches!(id, SEARCH | MINIMIZE | HIDE));
            assert!(section == ALL || section <= DIALOG_VIEW);
        }
        for id in CAPITALIZE..=RESET_RULE {
            assert!(ids.contains(&id), "{id}");
        }
    }

    #[test]
    fn the_spelling_tab_and_dialog_hide_the_page_controls() {
        for &(section, id, ..) in CONTROLS {
            if matches!(id, AUTOCORRECT | CAPITALIZE | RULE_LIST) {
                assert!(visible(FIX_VIEW, section, id));
                assert!(!visible(2, section, id) && !visible(0, section, id));
            }
            if matches!(id, SOURCE | DEST | CLIP | CONVERT) {
                assert!(visible(DIALOG_VIEW, section, id));
                assert!(!visible(1, section, id));
            }
        }
    }

    #[test]
    fn controls_fit_each_view() {
        for drop in [0, CUSTOM_DROP] {
            for dpi in [60, 72, 88, 96, 120, 144, 168, 192, 240] {
                let px = |n| scale(n, dpi);
                for view in 0..=DIALOG_VIEW {
                    let mut boxes = Vec::new();
                    for &(section, id, _, x, y, w, h) in CONTROLS {
                        if !visible(view, section, id) {
                            continue;
                        }
                        let (x, y, w, h) = bounds(view, id, (x, y, w, h), drop);
                        let (x1, y1, x2, y2) = (px(x), px(y), px(x + w), px(y + h));
                        assert!(x1 >= 0 && y1 >= 0 && x2 <= px(WIDTH) && y2 <= px(HEIGHT));
                        for &(other, left, top, right, bottom) in &boxes {
                            assert!(
                                x1 >= right || y1 >= bottom || x2 <= left || y2 <= top,
                                "View {view}, DPI {dpi}, controls {id} and {other} overlap"
                            );
                        }
                        boxes.push((id, x1, y1, x2, y2));
                    }
                }
            }
        }
    }
}
