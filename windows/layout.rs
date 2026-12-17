// SPDX-License-Identifier: GPL-2.0-or-later
// All coordinates are logical pixels. Layout and drawing share the same DPI transform.
const WIDTH: i32 = 1120;
const HEIGHT: i32 = 724;
const VERSION: &str = env!("CARGO_PKG_VERSION");
const SEARCH: usize = 121;
const VI: usize = 122;
const EN: usize = 123;
const SAMPLE_BUTTON: usize = 124;
const BLOCK: usize = 125;
const ALLOW: usize = 126;
const APP_LIST: usize = 127;
const REMOVE_APP: usize = 128;
const AUTO: usize = 129;
const LIGHT: usize = 130;
const DARK: usize = 131;
const LICENSES: usize = 132;
const FOLDER: usize = 133;
const CHECK_UPDATE: usize = 134;
const AUTO_CHECK: usize = 135;
const PRELOAD: usize = 136;
const NAV: usize = 200;
const LAST_NAV: usize = NAV + 7;
const METHOD_LINK: usize = 210;
const CODE_LINK: usize = 211;
const APPS_LINK: usize = 212;
const MACRO_LINK: usize = 213;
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
        "Telex VNI Simple VIQR đặt dấu tự do khôi phục chính tả gõ tắt viết tắt",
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
        "\u{e8d2}",
        "ctrl shift alt chuyển chế độ âm thanh",
    ),
    (
        "Ứng dụng loại trừ",
        "Quyết định bộ gõ hoạt động ở đâu",
        "\u{e7f4}",
        "ghi nhớ danh sách chỉ bật chương trình loại trừ exe",
    ),
    (
        "Nâng cao",
        "Giao diện, khởi động và tương thích",
        "\u{e713}",
        "quyền quản trị admin administrator uac game trình duyệt địa chỉ màu sáng tối khởi động đăng nhập gõ tắt phân biệt hoa thường dấu câu",
    ),
    (
        "Giới thiệu",
        "Thông tin phiên bản và giấy phép",
        "\u{e946}",
        "tKey phiên bản giấy phép thoát cập nhật github",
    ),
    ("Chính tả", "Viết hoa và sửa lỗi khi gõ tiếng Việt hoặc tiếng Anh", "\u{e8d2}", "từ điển viết hoa dấu chấm tự sửa lỗi quy tắc riêng backspace"),
];
// page, control, accessible name, bounds
const CONTROLS: &[(usize, usize, &str, i32, i32, i32, i32)] = &[
    (ALL, SEARCH, "Tìm cài đặt", 48, 60, 184, 22),
    (0, VI, "V · Tiếng Việt", 799, 138, 124, 68),
    (0, EN, "E · English", 927, 138, 124, 68),
    (0, METHOD_LINK, "Kiểu gõ", 280, 276, 261, 80),
    (0, CODE_LINK, "Bảng mã", 553, 276, 262, 80),
    (0, APPS_LINK, "Ứng dụng loại trừ", 827, 276, 261, 80),
    (0, SAMPLE_BUTTON, "Xoá", 947, 378, 121, 30),
    (0, EDIT, "Nhập phím ở đây", 318, 440, 324, 29),
    (1, METHOD_ROW, "Telex", 280, 122, 360, 48),
    (1, METHOD_ROW + 1, "VNI", 280, 176, 360, 48),
    (1, METHOD_ROW + 2, "Simple Telex", 280, 230, 360, 48),
    (1, METHOD_ROW + 3, "VIQR", 280, 284, 360, 48),
    (1, METHOD_ROW + 4, "VIQR*", 280, 338, 360, 48),
    (1, LAST_METHOD_ROW, "Tự định nghĩa", 280, 392, 360, 48),
    (1, MAP, "Nạp sơ đồ…", 524, 82, 116, 32),
    (1, SPELL, "Kiểm tra âm tiết", 656, 126, 432, 60),
    (1, RESTORE, "Tự khôi phục phím gốc", 656, 188, 432, 60),
    (1, IMPORT, "Nhập…", 824, 470, 116, 32),
    (1, EXPORT, "Xuất…", 952, 470, 116, 32),
    (2, ENCODING_ROW, "Unicode", 280, 122, 360, 48),
    (2, ENCODING_ROW + 1, "Unicode tổ hợp", 280, 176, 360, 48),
    (2, ENCODING_ROW + 2, "TCVN3", 280, 230, 360, 48),
    (2, ENCODING_ROW + 3, "VNI Windows", 280, 284, 360, 48),
    (2, LAST_ENCODING_ROW, "VIQR", 280, 338, 360, 48),
    (2, SOURCE, "Từ", 680, 158, 384, 38),
    (2, DEST, "Sang", 680, 224, 384, 38),
    (2, CLIP, "Chuyển clipboard", 680, 326, 186, 36),
    (2, CONVERT, "Chuyển tệp…", 878, 326, 186, 36),
    (
        3,
        SOUND,
        "Âm thanh khi chuyển Việt / Anh",
        281,
        316,
        806,
        58,
    ),
    (3, EXTENDED, "Phím tắt mở rộng", 281, 376, 806, 58),
    (
        4,
        REMEMBER,
        "Ghi nhớ Việt / Anh theo ứng dụng",
        281,
        640,
        806,
        58,
    ),
    (4, FORGET, "Quên lựa chọn", 300, 544, 186, 36),
    (5, CASE, "Phân biệt hoa thường", 281, 366, 806, 58),
    (5, EN_MACRO, "Gõ tắt trong chế độ Anh", 281, 426, 806, 58),
    (5, PUNCT, "Gõ tắt trước dấu câu", 281, 486, 806, 58),
    (1, MODERN, "Đặt dấu kiểu mới", 656, 250, 432, 60),
    (1, FREE, "Đặt dấu tự do", 656, 312, 432, 60),
    (1, EXPAND, "Gõ tắt", 656, 374, 432, 60),
    (1, ABBR, "Viết tắt", 310, 521, 112, 23),
    (1, VALUE, "Nội dung thay thế", 452, 521, 501, 23),
    (1, ADD, "Lưu", 978, 514, 90, 36),
    (1, LIST, "Danh sách gõ tắt", 300, 562, 663, 140),
    (1, REMOVE, "Xoá", 978, 562, 90, 36),
    (3, HOTKEY, "Chuyển Việt / Anh", 824, 99, 244, 34),
    (4, BLOCK, "Loại trừ", 750, 99, 144, 34),
    (4, ALLOW, "Chỉ bật tại đây", 896, 99, 172, 34),
    (4, EXCLUSIONS, "+  Thêm ứng dụng", 884, 177, 184, 36),
    (4, APP_LIST, "Danh sách ứng dụng", 301, 240, 764, 284),
    (4, REMOVE_APP, "Gỡ ứng dụng đã chọn", 860, 544, 208, 36),
    (5, AUTO, "Theo máy", 744, 99, 116, 34),
    (5, LIGHT, "Sáng", 862, 99, 102, 34),
    (5, DARK, "Tối", 966, 99, 102, 34),
    (7, CAPITALIZE, "Viết hoa sau dấu chấm", 281, 88, 806, 58),
    (7, AUTOCORRECT, "Tự sửa chính tả", 281, 148, 806, 58),
    (7, TYPO, "Khi gõ, ví dụ ko", 310, 311, 270, 23),
    (7, FIX, "Thay bằng, ví dụ không", 615, 311, 338, 23),
    (7, SAVE_RULE, "Lưu", 978, 303, 90, 36),
    (
        7,
        RULE_SEARCH,
        "Tìm từ gốc hoặc từ thay thế",
        310,
        393,
        640,
        23,
    ),
    (7, RULE_LIST, "Từ điển chính tả", 300, 435, 663, 222),
    (7, RESET_RULE, "Khôi phục", 978, 535, 90, 36),
    (7, DELETE_RULE, "Xoá / Tắt", 978, 485, 90, 36),
    (7, NEW_RULE, "Tạo mới", 978, 435, 90, 36),
    (5, ADMIN, "Chạy với quyền quản trị", 281, 560, 806, 58),
    (5, LOGIN, "Khởi động cùng Windows", 281, 160, 806, 58),
    (
        5,
        LOCATION,
        "Tiếng Việt trên thanh địa chỉ",
        281,
        220,
        806,
        58,
    ),
    (5, MACRO_LINK, "Mở Kiểu gõ", 918, 306, 150, 34),
    (6, CHECK_UPDATE, "Kiểm tra ngay", 898, 385, 170, 34),
    (6, AUTO_CHECK, "Tự kiểm tra mỗi ngày", 281, 433, 806, 58),
    (6, PRELOAD, "Tải sẵn bản mới", 281, 493, 806, 58),
    (6, LICENSES, "Xem", 930, 251, 138, 34),
    (6, FOLDER, "Mở thư mục", 930, 311, 138, 34),
    (0, HIDE, "Thu gọn", 972, 656, 116, 36),
    (0, QUIT, "Thoát", 866, 656, 94, 36),
];

fn visible(page: usize, section: usize, id: usize) -> bool {
    page == section
        || section == ALL
        || (page == 2 && matches!(id, EDIT | SAMPLE_BUTTON))
        || (page == 6 && matches!(id, HIDE | QUIT))
}

// The try-it box is shared with the encoding page, where it sits lower.
const ENCODING_SAMPLE_DROP: i32 = 34;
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
            assert_eq!(section == ALL, id == SEARCH);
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
