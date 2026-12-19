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
const LAST_NAV: usize = NAV + 7;
const METHOD_LINK: usize = 210;
const CODE_LINK: usize = 211;
const APPS_LINK: usize = 212;
const MACRO_LINK: usize = 213;
const MACRO_KEY: usize = 214;
const MACRO_COPY: usize = 215;
const COPY_PAIR: usize = 216;
// Shared controls must never use a real page index.
const ALL: usize = usize::MAX;
const _: () = assert!(LAST_NAV - NAV + 1 == PAGES.len());

const PAGES: [(&str, &str, &str, &str); 8] = [
    (
        "Tổng quan",
        "Trạng thái bộ gõ và các thiết lập thường dùng",
        "\u{e80f}",
        "gõ thử trạng thái Việt English",
    ),
    (
        "Kiểu gõ",
        "Chọn cách bạn nhập dấu tiếng Việt",
        "\u{e765}",
        "Telex VNI Simple VIQR đặt dấu tự do khôi phục chính tả gõ tắt viết tắt phím gõ tắt Space Enter Shift",
    ),
    (
        "Bảng mã",
        "Bảng mã đầu ra và ký tự tiếng Việt",
        "\u{e943}",
        "Unicode dựng sẵn tổ hợp VNI Windows TCVN3 VIQR chuyển mã clipboard tệp",
    ),
    (
        "Phím tắt",
        "Điều khiển bộ gõ mà không cần rời bàn phím",
        "\u{2318}",
        "ctrl shift alt chuyển chế độ âm thanh",
    ),
    (
        "Theo ứng dụng",
        "Chọn Việt, Anh hoặc Game Mode",
        "\u{e7f4}",
        "ứng dụng loại trừ tiếng anh việt ghi nhớ danh sách chương trình exe game mode chat wasd",
    ),
    (
        "Nâng cao",
        "Giao diện, khởi động và tương thích",
        "\u{e9e9}",
        "ô tự điền gợi ý excel hoàn thành quyền quản trị admin administrator uac game trình duyệt địa chỉ màu sáng tối khởi động đăng nhập gõ tắt phân biệt hoa thường dấu câu sao chép tự dán mật khẩu clipboard biểu tượng khay tray icon màu chữ viền",
    ),
    (
        "Giới thiệu",
        "Thông tin phiên bản và giấy phép",
        "\u{e946}",
        "tKey phiên bản giấy phép thoát cập nhật github",
    ),
    ("Chính tả", "Viết hoa và sửa lỗi khi gõ tiếng Việt hoặc tiếng Anh", "\u{e8d2}", "từ điển viết hoa dấu chấm tự sửa lỗi quy tắc riêng backspace"),
];
// page, control, accessible name, bounds, measured from the design
const CONTROLS: &[(usize, usize, &str, i32, i32, i32, i32)] = &[
    (ALL, SEARCH, "Tìm cài đặt", 52, 54, 180, 20),
    (0, VI, "V · Tiếng Việt", 798, 187, 124, 68),
    (0, EN, "E · English", 926, 187, 124, 68),
    (0, METHOD_LINK, "Kiểu gõ", 280, 330, 261, 82),
    (0, CODE_LINK, "Bảng mã", 553, 330, 262, 82),
    (0, APPS_LINK, "Theo ứng dụng", 827, 330, 261, 82),
    (0, SAMPLE_BUTTON, "Xoá", 946, 436, 122, 30),
    (0, EDIT, "Nhập phím ở đây", 319, 511, 320, 24),
    (1, METHOD_ROW, "Telex", 280, 155, 396, 55),
    (1, METHOD_ROW + 1, "VNI", 280, 216, 396, 55),
    (1, METHOD_ROW + 2, "Simple Telex", 280, 277, 396, 55),
    (1, METHOD_ROW + 3, "VIQR", 280, 338, 396, 55),
    (1, METHOD_ROW + 4, "VIQR*", 280, 399, 396, 55),
    (1, LAST_METHOD_ROW, "Tự định nghĩa", 280, 460, 396, 55),
    (1, MAP, "Nạp sơ đồ…", 560, 118, 116, 32),
    (1, SPELL, "Kiểm tra âm tiết", 693, 156, 394, 55),
    (1, RESTORE, "Tự khôi phục phím gốc", 693, 211, 394, 55),
    (1, MODERN, "Đặt dấu kiểu mới", 693, 266, 394, 55),
    (1, FREE, "Đặt dấu tự do", 693, 321, 394, 55),
    (1, EXPAND, "Gõ tắt", 693, 376, 394, 55),
    (1, MACRO_KEY, "Phím gõ tắt", 921, 455, 147, 36),
    (1, IMPORT, "Nhập…", 824, 541, 116, 32),
    (1, EXPORT, "Xuất…", 952, 541, 116, 32),
    (1, ABBR, "Viết tắt", 310, 592, 112, 22),
    (1, VALUE, "Nội dung thay thế", 452, 592, 501, 22),
    (1, ADD, "Lưu", 978, 585, 90, 36),
    (1, LIST, "Danh sách gõ tắt", 300, 633, 663, 116),
    (1, REMOVE, "Xoá", 978, 633, 90, 36),
    (1, COPY_PAIR, "Sao chép", 978, 680, 90, 36),
    (2, ENCODING_ROW, "Unicode", 280, 155, 396, 55),
    (2, ENCODING_ROW + 1, "Unicode tổ hợp", 280, 216, 396, 55),
    (2, ENCODING_ROW + 2, "TCVN3", 280, 277, 396, 55),
    (2, ENCODING_ROW + 3, "VNI Windows", 280, 338, 396, 55),
    (2, LAST_ENCODING_ROW, "VIQR", 280, 399, 396, 55),
    (2, SOURCE, "Từ", 717, 252, 346, 38),
    (2, DEST, "Sang", 717, 318, 346, 38),
    (2, CLIP, "Chuyển mã clipboard", 717, 376, 168, 36),
    (2, CONVERT, "Chuyển tệp…", 895, 376, 168, 36),
    (3, HOTKEY, "Chuyển Việt / Anh", 824, 138, 244, 36),
    (
        3,
        SOUND,
        "Âm thanh khi chuyển Việt / Anh",
        281,
        322,
        806,
        55,
    ),
    (3, EXTENDED, "Phím tắt mở rộng", 281, 377, 806, 55),
    (4, EXCLUSIONS, "+  Thêm ứng dụng", 914, 138, 154, 36),
    (4, APP_LIST, "Danh sách ứng dụng", 281, 186, 806, 318),
    (4, FORGET, "Quên lựa chọn", 300, 522, 186, 36),
    (
        4,
        REMEMBER,
        "Ghi nhớ Việt / Anh theo ứng dụng",
        281,
        585,
        806,
        55,
    ),
    (5, LIGHT, "Sáng", 817, 146, 65, 34),
    (5, DARK, "Tối", 884, 146, 54, 34),
    (5, AUTO, "Theo Windows", 939, 146, 124, 34),
    (5, LOGIN, "Khởi động cùng Windows", 281, 212, 806, 50),
    (
        5,
        LOCATION,
        "Tiếng Việt trên thanh địa chỉ",
        281,
        262,
        806,
        50,
    ),
    (5, CASE, "Phân biệt hoa thường", 281, 312, 806, 50),
    (5, EN_MACRO, "Gõ tắt trong chế độ Anh", 281, 362, 806, 50),
    (5, PUNCT, "Gõ tắt trước dấu câu", 281, 412, 806, 50),
    (5, ADMIN, "Chạy với quyền quản trị", 281, 462, 806, 50),
    (5, COMPLETION, "Ô tự điền gợi ý", 281, 512, 806, 50),
    (5, MACRO_COPY, "Sao chép gõ tắt để tự dán", 281, 580, 617, 50),
    (5, MACRO_LINK, "Mở Kiểu gõ", 918, 587, 150, 36),
    (5, TRAY_VIEW, "Biểu tượng khay E", 300, 654, 44, 44),
    (5, TRAY_VIEW + 1, "Biểu tượng khay V", 300, 710, 44, 44),
    (5, TRAY_FILL, "Màu chữ E", 800, 659, 96, 34),
    (5, TRAY_FILL + 1, "Màu chữ V", 800, 715, 96, 34),
    (5, TRAY_EDGE, "Màu viền E", 904, 659, 96, 34),
    (5, TRAY_EDGE + 1, "Màu viền V", 904, 715, 96, 34),
    (5, TRAY_RESET, "Mặc định E", 1008, 659, 72, 34),
    (5, TRAY_RESET + 1, "Mặc định V", 1008, 715, 72, 34),
    (6, CHECK_UPDATE, "Kiểm tra cập nhật", 919, 178, 140, 36),
    (6, LICENSES, "Xem", 1007, 288, 60, 36),
    (6, FOLDER, "Mở thư mục", 955, 341, 112, 36),
    (6, AUTO_CHECK, "Tự kiểm tra mỗi ngày", 281, 452, 806, 55),
    (6, PRELOAD, "Tải sẵn bản mới", 281, 507, 806, 55),
    (7, CAPITALIZE, "Viết hoa sau dấu chấm", 281, 126, 806, 55),
    (7, AUTOCORRECT, "Tự sửa chính tả", 281, 181, 806, 55),
    (7, TYPO, "Khi gõ, ví dụ ko", 310, 327, 270, 22),
    (7, FIX, "Thay bằng, ví dụ không", 615, 327, 338, 22),
    (7, SAVE_RULE, "Lưu", 978, 320, 90, 36),
    (
        7,
        RULE_SEARCH,
        "Tìm từ gốc hoặc từ thay thế",
        310,
        403,
        640,
        22,
    ),
    (7, RULE_LIST, "Từ điển chính tả", 300, 444, 663, 300),
    (7, NEW_RULE, "Tạo mới", 978, 444, 90, 36),
    (7, DELETE_RULE, "Xoá / Tắt", 978, 492, 90, 36),
    (7, RESET_RULE, "Khôi phục", 978, 540, 90, 36),
    (ALL, MINIMIZE, "Thu nhỏ", 1028, 0, 46, 40),
    (ALL, HIDE, "Đóng", 1074, 0, 46, 40),
];

fn visible(page: usize, section: usize, id: usize) -> bool {
    page == section || section == ALL || (page == 2 && matches!(id, EDIT | SAMPLE_BUTTON))
}

// The try-it box is shared with the encoding page, where it sits lower.
const ENCODING_SAMPLE_DROP: i32 = 44;
fn bounds(page: usize, id: usize, table: (i32, i32, i32, i32)) -> (i32, i32, i32, i32) {
    match (page, id) {
        (2, EDIT | SAMPLE_BUTTON) => (table.0, table.1 + ENCODING_SAMPLE_DROP, table.2, table.3),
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
    fn spelling_fields_only_appear_on_the_spelling_page() {
        let mut ids = std::collections::HashSet::new();
        for &(section, id, ..) in CONTROLS {
            assert!(ids.insert(id), "duplicate control {id}");
            assert_eq!(section == ALL, matches!(id, SEARCH | MINIMIZE | HIDE));
            assert!(section == ALL || section < PAGES.len());
            if (CAPITALIZE..=RESET_RULE).contains(&id) {
                for page in 0..PAGES.len() {
                    assert_eq!(visible(page, section, id), page == 7, "{id} on page {page}");
                }
            }
        }
        for id in CAPITALIZE..=RESET_RULE {
            assert!(ids.contains(&id));
        }
    }

    #[test]
    fn controls_fit_each_page() {
        for dpi in [60, 72, 88, 96, 120, 144, 168, 192, 240] {
            let px = |n| scale(n, dpi);
            for page in 0..PAGES.len() {
                let mut boxes = Vec::new();
                for &(section, id, _, x, y, w, h) in CONTROLS {
                    if !visible(page, section, id) {
                        continue;
                    }
                    let (x, y, w, h) = bounds(page, id, (x, y, w, h));
                    let (x1, y1, x2, y2) = (px(x), px(y), px(x + w), px(y + h));
                    assert!(x1 >= 0 && y1 >= 0 && x2 <= px(WIDTH) && y2 <= px(HEIGHT));
                    for &(other, left, top, right, bottom) in &boxes {
                        assert!(
                            x1 >= right || y1 >= bottom || x2 <= left || y2 <= top,
                            "Page {page}, DPI {dpi}, controls {id} and {other} overlap"
                        );
                    }
                    boxes.push((id, x1, y1, x2, y2));
                }
            }
        }
    }
}
