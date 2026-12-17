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
const LAST_NAV: usize = NAV + 6;
const METHOD_LINK: usize = 210;
const CODE_LINK: usize = 211;
const APPS_LINK: usize = 212;
const MACRO_LINK: usize = 213;
const ALL: usize = 7;

thread_local! {
    static THEME:Cell<usize>=const{Cell::new(0)};
    static IS_DARK:Cell<bool>=const{Cell::new(false)};
    static PAGE:Cell<usize>=const{Cell::new(0)};
    static SAMPLE:Cell<bool>=const{Cell::new(false)};
}
struct Palette {
    bg: u32,
    card: u32,
    field: u32,
    line: u32,
    edge: u32,
    ink: u32,
    muted: u32,
    accent: u32,
    tint: u32,
    soft: u32,
    selected: u32,
}
fn palette() -> Palette {
    let color = |light, dark| rgb(if IS_DARK.get() { dark } else { light });
    Palette {
        bg: color(0xf5ecef, 0x1f1418),
        card: color(0xffffff, 0x2b1d23),
        field: color(0xfaf3f5, 0x33232a),
        line: color(0xe7d9de, 0x42303a),
        edge: color(0xc9b3bc, 0x6b5560),
        ink: color(0x1d1217, 0xf6ecf0),
        muted: color(0x665059, 0xc4b0b9),
        accent: color(0x8a1c40, 0xb3305c),
        tint: color(0x8a1c40, 0xf2a3bb),
        soft: color(0xf4e1e8, 0x47202f),
        selected: color(0xe9d8de, 0x3a2831),
    }
}
unsafe fn redraw() {
    RedrawWindow(
        WINDOW.get(),
        null(),
        null_mut(),
        RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN,
    );
}
unsafe fn update_theme() {
    let mut light = 1u32;
    if THEME.get() == 0 {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            null_mut(),
            (&mut light as *mut u32).cast(),
            &mut 4,
        );
    }
    IS_DARK.set(THEME.get() == 2 || light == 0);
    redraw();
}

const PAGES: [(&str, &str, &str, &str); 7] = [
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
        "Telex VNI đặt dấu tự do gõ tắt viết tắt",
    ),
    (
        "Bảng mã",
        "Bảng mã đầu ra và ký tự tiếng Việt",
        "\u{e943}",
        "Unicode dựng sẵn",
    ),
    (
        "Phím tắt",
        "Điều khiển bộ gõ mà không cần rời bàn phím",
        "\u{e8d2}",
        "ctrl shift alt chuyển chế độ",
    ),
    (
        "Ứng dụng loại trừ",
        "Quyết định bộ gõ hoạt động ở đâu",
        "\u{e7f4}",
        "danh sách chỉ bật chương trình loại trừ exe",
    ),
    (
        "Nâng cao",
        "Giao diện, khởi động và tương thích",
        "\u{e713}",
        "trình duyệt địa chỉ màu sáng tối khởi động đăng nhập",
    ),
    (
        "Giới thiệu",
        "Thông tin phiên bản và giấy phép",
        "\u{e946}",
        "tKey phiên bản giấy phép thoát cập nhật github",
    ),
];
// page, control, accessible name, bounds
const CONTROLS: &[(usize, usize, &str, i32, i32, i32, i32)] = &[
    (ALL, SEARCH, "Tìm cài đặt", 52, 60, 178, 23),
    (0, VI, "V · Tiếng Việt", 799, 131, 126, 56),
    (0, EN, "E · English", 929, 131, 126, 56),
    (0, METHOD_LINK, "Kiểu gõ", 280, 244, 261, 74),
    (0, CODE_LINK, "Bảng mã", 553, 244, 262, 74),
    (0, APPS_LINK, "Ứng dụng loại trừ", 827, 244, 261, 74),
    (0, SAMPLE_BUTTON, "Xoá", 947, 342, 121, 30),
    (0, EDIT, "Nhập phím ở đây", 317, 409, 324, 28),
    (1, TELEX, "Telex", 281, 133, 806, 64),
    (1, VNI, "VNI", 281, 198, 806, 61),
    (1, MODERN, "Đặt dấu kiểu mới", 281, 276, 806, 58),
    (1, FREE, "Đặt dấu tự do", 281, 336, 806, 58),
    (1, EXPAND, "Gõ tắt", 281, 396, 806, 58),
    (1, ABBR, "Viết tắt", 310, 525, 112, 23),
    (1, VALUE, "Nội dung thay thế", 452, 525, 501, 23),
    (1, ADD, "Lưu", 978, 517, 90, 36),
    (1, LIST, "Danh sách gõ tắt", 300, 569, 663, 100),
    (1, REMOVE, "Xoá", 978, 569, 90, 36),
    (3, HOTKEY, "Chuyển Việt / Anh", 824, 99, 244, 34),
    (4, BLOCK, "Loại trừ", 750, 99, 144, 34),
    (4, ALLOW, "Chỉ bật tại đây", 896, 99, 172, 34),
    (4, EXCLUSIONS, "+  Thêm ứng dụng", 884, 177, 184, 36),
    (4, APP_LIST, "Danh sách ứng dụng", 301, 240, 764, 284),
    (4, REMOVE_APP, "Gỡ ứng dụng đã chọn", 860, 544, 208, 36),
    (5, AUTO, "Theo máy", 744, 99, 116, 34),
    (5, LIGHT, "Sáng", 862, 99, 102, 34),
    (5, DARK, "Tối", 966, 99, 102, 34),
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
    (0, HIDE, "Thu gọn", 905, 628, 98, 32),
    (0, QUIT, "Thoát", 1005, 628, 83, 32),
];
unsafe fn setup_panel() {
    for (i, page) in PAGES.iter().enumerate() {
        control(
            NAV + i,
            w!("BUTTON"),
            page.0,
            BS_OWNERDRAW as u32,
            rect(12, 100 + i as i32 * 42, 232, 40),
        );
    }
    for &(page, id, name, x, y, width, height) in CONTROLS {
        let bounds = rect(x, y, width, height);
        match id {
            SEARCH | EDIT | ABBR | VALUE => {
                control(id, w!("EDIT"), "", ES_AUTOHSCROLL as u32, bounds);
                SendMessageW(child(id), EM_SETCUEBANNER, 1, wide(name).as_ptr() as isize);
                SendMessageW(
                    child(id),
                    windows_sys::Win32::UI::Controls::EM_SETLIMITTEXT,
                    512,
                    0,
                );
            }
            LIST | APP_LIST => {
                control(
                    id,
                    w!("LISTBOX"),
                    "",
                    (LBS_NOTIFY | LBS_NOINTEGRALHEIGHT) as u32 | WS_VSCROLL,
                    bounds,
                );
                let row = SendMessageW(child(id), LB_GETITEMHEIGHT, 0, 0) as i32;
                if row > 0 {
                    let rows = (bounds.bottom - bounds.top) / row;
                    SetWindowPos(
                        child(id),
                        null_mut(),
                        0,
                        0,
                        bounds.right - bounds.left,
                        rows * row,
                        SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                }
            }
            _ => control(id, w!("BUTTON"), name, BS_OWNERDRAW as u32, bounds),
        }
        if page == ALL {
            ShowWindow(child(id), SW_SHOW);
        }
    }
}
unsafe fn show_sample() {
    SetWindowTextW(
        child(EDIT),
        if PREFS.get().vni {
            w!("Tie6ng1 Vie6t5")
        } else {
            w!("Tieengs Vieetj")
        },
    );
    SAMPLE.set(true);
    SetWindowTextW(child(SAMPLE_BUTTON), w!("Xoá"));
    InvalidateRect(child(SAMPLE_BUTTON), null(), 0);
}
unsafe fn sync_apps() {
    let list = child(APP_LIST);
    SendMessageW(list, LB_RESETCONTENT, 0, 0);
    for name in EXCLUDED.with_borrow(Clone::clone) {
        SendMessageW(list, LB_ADDSTRING, 0, wide(&name).as_ptr() as isize);
    }
    show_apps();
}
unsafe fn show_apps() {
    let show = PAGE.get() == 4 && EXCLUDED.with_borrow(|v| !v.is_empty());
    for id in [APP_LIST, REMOVE_APP] {
        ShowWindow(child(id), if show { SW_SHOW } else { SW_HIDE });
    }
}
unsafe fn focus_page() {
    if matches!(PAGE.get(), 0 | 2) {
        SetFocus(child(EDIT));
        if SAMPLE.get() {
            SendMessageW(
                child(EDIT),
                windows_sys::Win32::UI::Controls::EM_SETSEL,
                0,
                -1,
            );
        }
    } else {
        SetFocus(child(NAV + PAGE.get()));
    }
}
fn visible(page: usize, section: usize, id: usize) -> bool {
    page == section
        || section == ALL
        || (page == 2 && matches!(id, EDIT | SAMPLE_BUTTON))
        || (page == 6 && matches!(id, HIDE | QUIT))
}
unsafe fn go(page: usize) {
    PAGE.set(page);
    SetWindowTextW(child(SEARCH), w!(""));
    filter_nav();
    for &(section, id, ..) in CONTROLS {
        if section != ALL {
            ShowWindow(
                child(id),
                if visible(page, section, id) {
                    SW_SHOW
                } else {
                    SW_HIDE
                },
            );
        }
    }
    show_pairs();
    show_apps();
    focus_page();
    redraw();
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
unsafe fn filter_nav() -> Option<usize> {
    let query = fold(text(SEARCH).trim());
    let mut first = None;
    let mut y = 100;
    for (i, &(name, sub, _, tags)) in PAGES.iter().enumerate() {
        let button = child(NAV + i);
        if query.is_empty() || fold(&format!("{name} {sub} {tags}")).contains(&query) {
            first.get_or_insert(i);
            SetWindowPos(
                button,
                null_mut(),
                px(12),
                px(y),
                px(232),
                px(40),
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            y += 42;
        } else {
            ShowWindow(button, SW_HIDE);
        }
    }
    InvalidateRect(WINDOW.get(), &rect(0, 96, 252, 330), 0);
    first
}
unsafe fn panel_key(vk: u16) -> bool {
    match vk {
        VK_F if GetKeyState(VK_CONTROL as i32) < 0 => {
            SetFocus(child(SEARCH));
            SendMessageW(
                child(SEARCH),
                windows_sys::Win32::UI::Controls::EM_SETSEL,
                0,
                -1,
            );
        }
        VK_RETURN if GetFocus() == child(SEARCH) => {
            if let Some(i) = filter_nav() {
                go(i);
            }
        }
        VK_RETURN if GetFocus() == child(VALUE) => action(ADD),
        VK_ESCAPE if !text(SEARCH).is_empty() => {
            SetWindowTextW(child(SEARCH), w!(""));
        }
        VK_ESCAPE => action(HIDE),
        _ => return false,
    }
    true
}

fn mode() -> &'static str {
    if PREFS.get().enabled {
        "Tiếng Việt"
    } else {
        "English"
    }
}
fn method() -> &'static str {
    if PREFS.get().vni {
        "VNI"
    } else {
        "Telex"
    }
}
fn track() -> u32 {
    rgb(if IS_DARK.get() { 0xc55378 } else { 0x9f4160 })
}
unsafe fn keys(dc: HDC, mut x: i32, y: i32, shortcut: &str, inverse: bool) {
    let c = palette();
    let color = if inverse { WHITE } else { c.ink };
    let bg = if inverse { c.accent } else { c.card };
    for (i, key) in shortcut.split(" + ").enumerate() {
        if i > 0 {
            label(dc, rect(x, y, 21, 24), "+", 0, color, DT_CENTER);
            x += 21;
        }
        let width = (key.len() as i32 * 8 + 18).max(30);
        card(
            dc,
            rect(x, y, width, 24),
            if inverse { rgb(0xd69aad) } else { c.edge },
            5,
            bg,
        );
        card(
            dc,
            rect(x + 1, y + 1, width - 2, 22),
            if inverse { track() } else { c.field },
            4,
            c.edge,
        );
        label(dc, rect(x, y, width, 24), key, 5, color, DT_CENTER);
        x += width;
    }
}
unsafe fn paint(dc: HDC) {
    let c = palette();
    let p = PREFS.get();
    let page = PAGE.get();
    let hot = HOTKEYS[p.hot].0;
    let tile = |y, h| panel(dc, rect(280, y, 808, h), 8, c.line, c.bg);
    let rule = |y| fill(dc, rect(281, y, 806, 1), c.line);
    let line = |x, y, w, h, s: &str, f, color| label(dc, rect(x, y, w, h), s, f, color, DT_LEFT);
    let row = |y, title: &str, note: &str| {
        line(300, y + 8, 425, 22, title, 1, c.ink);
        line(300, y + 29, 515, 21, note, 5, c.muted);
    };
    let field = |id, x, y, w, h| {
        panel(
            dc,
            rect(x, y, w, h),
            6,
            if GetFocus() == child(id) {
                c.tint
            } else {
                c.line
            },
            c.card,
        )
    };
    fill(dc, rect(0, 0, WIDTH, HEIGHT), c.bg);
    card(dc, rect(15, 13, 21, 21), c.accent, 5, c.bg);
    label(dc, rect(15, 12, 21, 22), "V", 1, WHITE, DT_CENTER);
    line(44, 11, 45, 24, "tKey", 1, c.ink);
    line(90, 11, 120, 24, &format!("v{VERSION}"), 5, c.muted);
    field(SEARCH, 12, 52, 232, 36);
    line(25, 52, 24, 36, "\u{e721}", 4, c.muted);
    if (0..PAGES.len()).all(|i| IsWindowVisible(child(NAV + i)) == 0) && !text(SEARCH).is_empty() {
        line(26, 102, 206, 36, "Không tìm thấy cài đặt", 0, c.muted);
    }
    panel(dc, rect(12, 646, 232, 62), 8, c.line, c.bg);
    card(dc, rect(26, 660, 34, 34), c.accent, 8, c.card);
    label(
        dc,
        rect(26, 660, 34, 34),
        if p.enabled { "V" } else { "E" },
        7,
        WHITE,
        DT_CENTER,
    );
    line(72, 655, 166, 23, mode(), 1, c.ink);
    line(
        72,
        678,
        166,
        19,
        &format!("{} · Unicode", method()),
        5,
        c.muted,
    );
    line(280, 8, 808, 39, PAGES[page].0, 2, c.ink);
    line(280, 46, 808, 24, PAGES[page].1, 0, c.muted);
    match page {
        0 => {
            card(dc, rect(280, 86, 808, 146), c.accent, 8, c.bg);
            line(308, 107, 450, 23, "Chế độ gõ hiện tại", 0, WHITE);
            line(308, 130, 450, 43, mode(), 6, WHITE);
            keys(dc, 308, 183, hot, true);
            line(525, 183, 250, 24, "để chuyển nhanh", 0, WHITE);
            card(dc, rect(794, 126, 266, 66), rgb(0xd69aad), 10, c.accent);
            card(dc, rect(795, 127, 264, 64), track(), 9, c.accent);
            tile(503, 114);
            line(304, 517, 400, 24, "Phím tắt nhanh", 1, c.ink);
            for (x, title, shortcut) in [
                (304, "Chuyển Việt / Anh", hot),
                (561, "Tìm cài đặt", "Ctrl + F"),
                (819, "Thu gọn cửa sổ", "Esc"),
            ] {
                line(x, 548, 245, 22, title, 5, c.muted);
                keys(dc, x, 575, shortcut, false);
            }
            line(281, 628, 22, 32, "\u{e73e}", 4, c.tint);
            line(
                308,
                628,
                565,
                32,
                &format!("tKey đang chạy nền · Phiên bản {VERSION}"),
                5,
                c.muted,
            );
        }
        1 => {
            tile(86, 176);
            line(300, 86, 550, 46, "Chọn kiểu gõ", 1, c.ink);
            rule(132);
            rule(197);
            tile(274, 182);
            rule(334);
            rule(395);
            tile(468, 224);
            let count = PAIRS.with_borrow(Vec::len);
            line(
                300,
                480,
                580,
                30,
                &format!("Danh sách gõ tắt ({count})"),
                1,
                c.ink,
            );
            field(ABBR, 300, 517, 132, 36);
            field(VALUE, 442, 517, 521, 36);
            if count == 0 {
                line(300, 561, 540, 28, "Chưa có từ gõ tắt", 0, c.muted);
            }
        }
        2 => {
            tile(86, 128);
            line(300, 86, 550, 46, "Bảng mã đầu ra", 1, c.ink);
            fill(dc, rect(281, 133, 806, 76), c.soft);
            line(301, 133, 32, 76, "\u{e73e}", 4, c.tint);
            line(340, 146, 575, 24, "Unicode dựng sẵn", 1, c.ink);
            line(
                340,
                171,
                575,
                22,
                "Dùng trong tài liệu, trình duyệt và ứng dụng nhắn tin.",
                5,
                c.muted,
            );
            line(996, 133, 90, 76, "Đang dùng", 5, c.tint);
        }
        3 => {
            tile(86, 182);
            rule(146);
            rule(207);
            row(
                86,
                "Chuyển Việt / Anh",
                "Nhấn để chọn phím tắt cho các ứng dụng dùng tKey.",
            );
            row(147, "Tìm cài đặt", "Trong cửa sổ tKey");
            row(
                208,
                "Thu gọn cửa sổ",
                "tKey tiếp tục chạy trong khay hệ thống",
            );
            keys(dc, 967, 165, "Ctrl + F", false);
            keys(dc, 1026, 226, "Esc", false);
            if HOTKEYS[p.hot].1 == MODIFIERS_ONLY {
                line(282,275,802,28,"Nhấn Ctrl và Shift, rồi thả cả hai. Nếu có thêm phím khác, tKey sẽ giữ nguyên chế độ.",0,c.muted);
            }
        }
        4 => {
            tile(86, 60);
            row(
                86,
                "Phạm vi áp dụng",
                if p.allow_only {
                    "Chỉ dùng tKey trong các ứng dụng dưới đây."
                } else {
                    "Tự động gõ nguyên văn trong các ứng dụng dưới đây."
                },
            );
            tile(158, 441);
            let count = EXCLUDED.with_borrow(Vec::len);
            line(
                300,
                177,
                553,
                36,
                &format!("Danh sách ứng dụng ({count})"),
                1,
                c.ink,
            );
            rule(227);
            if count == 0 {
                label(
                    dc,
                    rect(305, 353, 756, 38),
                    "Chưa chọn ứng dụng",
                    1,
                    c.ink,
                    DT_CENTER,
                );
                label(
                    dc,
                    rect(305, 392, 756, 30),
                    if p.allow_only {
                        "tKey sẽ tắt ở tất cả ứng dụng khác cho đến khi bạn thêm ứng dụng."
                    } else {
                        "Chọn ứng dụng đang chạy hoặc tìm tệp .exe trên máy."
                    },
                    0,
                    c.muted,
                    DT_CENTER,
                );
            }
            line(
                281,
                605,
                797,
                28,
                "tKey nhận diện ứng dụng theo tên tệp .exe và lưu danh sách trên máy này.",
                5,
                c.muted,
            );
        }
        5 => {
            tile(86, 60);
            row(86, "Giao diện", "Chọn chế độ hiển thị của tKey");
            tile(158, 122);
            rule(219);
            tile(292, 62);
            row(292, "Gõ tắt", "Quản lý từ viết tắt và nội dung thay thế");
        }
        6 => {
            tile(86, 140);
            card(dc, rect(308, 114, 84, 84), c.accent, 20, c.card);
            label(dc, rect(308, 114, 84, 84), "V", 6, WHITE, DT_CENTER);
            line(416, 109, 500, 38, "tKey", 2, c.ink);
            line(
                416,
                149,
                571,
                22,
                "Bộ gõ tiếng Việt / English cho Windows",
                0,
                c.muted,
            );
            line(
                416,
                173,
                571,
                22,
                &format!("Phiên bản {VERSION}"),
                0,
                c.muted,
            );
            tile(372, 182);
            row(372, "Cập nhật tKey", &updater::status());
            rule(432);
            rule(492);
            tile(238, 122);
            rule(298);
            row(
                238,
                "Giấy phép sử dụng",
                "GNU GPL v2+ · Kế thừa X-UniKey 1.0.4 của Phạm Kim Long",
            );
            row(
                298,
                "Vị trí ứng dụng",
                &std::env::current_exe()
                    .unwrap_or_default()
                    .to_string_lossy(),
            );
        }
        _ => {}
    }
    if matches!(page, 0 | 2) {
        tile(330, 161);
        line(304, 345, 450, 24, "Gõ thử", 1, c.ink);
        line(
            304,
            374,
            340,
            22,
            &format!("Bạn gõ ({})", method()),
            5,
            c.muted,
        );
        line(714, 374, 338, 22, "Kết quả", 5, c.muted);
        card(
            dc,
            rect(304, 399, 350, 46),
            if GetFocus() == child(EDIT) {
                c.tint
            } else {
                c.line
            },
            6,
            c.card,
        );
        card(dc, rect(305, 400, 348, 44), c.field, 5, c.line);
        line(674, 399, 36, 46, "\u{e72a}", 4, c.tint);
        let raw = text(EDIT);
        let result = if p.enabled {
            crate::INPUT.with_borrow(|e| String::from_utf16_lossy(&e.preview(&raw)))
        } else {
            raw
        };
        line(714, 399, 350, 46, &result, 2, c.ink);
        line(
            304,
            451,
            758,
            26,
            if p.enabled {
                "Bộ gõ đang bật. Chuỗi phím được đổi thành tiếng Việt có dấu."
            } else {
                "Ở chế độ English, tKey giữ nguyên các phím bạn gõ."
            },
            5,
            c.muted,
        );
    }
}

unsafe fn draw(item: &DRAWITEMSTRUCT) {
    let id = item.CtlID as usize;
    let dc = item.hDC;
    let r = item.rcItem;
    let c = palette();
    let p = PREFS.get();
    let pressed = item.itemState & ODS_SELECTED != 0;
    let center = |s: &str, font, color| label(dc, r, s, font, color, DT_CENTER);
    let line = |x, y, w, h, s: &str, f, color| label(dc, rect(x, y, w, h), s, f, color, DT_LEFT);
    let name = text(id);
    match id {
        NAV..=LAST_NAV => {
            let i = id - NAV;
            let active = i == PAGE.get();
            fill(dc, r, c.bg);
            if active || pressed {
                card(dc, r, if pressed { c.soft } else { c.selected }, 6, c.bg);
                if active {
                    card(dc, rect(0, 12, 3, 17), c.accent, 1, c.selected);
                }
            }
            line(
                12,
                0,
                25,
                40,
                PAGES[i].2,
                4,
                if active { c.tint } else { c.ink },
            );
            line(44, 0, 185, 40, &name, usize::from(active), c.ink);
        }
        VI | EN => {
            let active = p.enabled == (id == VI);
            fill(dc, r, track());
            if active || pressed {
                card(
                    dc,
                    r,
                    if pressed { rgb(0xf7dfe7) } else { WHITE },
                    7,
                    track(),
                );
            }
            let color = if active || pressed {
                rgb(0x7a1536)
            } else {
                WHITE
            };
            label(
                dc,
                rect(0, 4, 126, 27),
                if id == VI { "V" } else { "E" },
                7,
                color,
                DT_CENTER,
            );
            label(
                dc,
                rect(0, 30, 126, 21),
                if id == VI {
                    "Tiếng Việt"
                } else {
                    "English"
                },
                5,
                color,
                DT_CENTER,
            );
        }
        METHOD_LINK | CODE_LINK | APPS_LINK => {
            let (i, title, desc) = match id {
                METHOD_LINK => (1, "Kiểu gõ", method().to_owned()),
                CODE_LINK => (2, "Bảng mã", "Unicode".to_owned()),
                _ => (
                    4,
                    if p.allow_only {
                        "Chỉ áp dụng"
                    } else {
                        "Loại trừ"
                    },
                    format!("{} ứng dụng", EXCLUDED.with_borrow(Vec::len)),
                ),
            };
            fill(dc, r, c.bg);
            panel(dc, r, 8, if pressed { c.tint } else { c.line }, c.bg);
            card(dc, rect(16, 17, 40, 40), c.soft, 9, c.card);
            label(dc, rect(16, 17, 40, 40), PAGES[i].2, 4, c.tint, DT_CENTER);
            line(68, 13, 181, 22, title, 5, c.muted);
            line(68, 34, 181, 24, &desc, 1, c.ink);
        }
        TELEX | VNI => {
            let active = p.vni == (id == VNI);
            let bg = if active || pressed { c.soft } else { c.card };
            fill(dc, r, bg);
            card(
                dc,
                rect(19, 21, 20, 20),
                if active { c.accent } else { c.muted },
                10,
                bg,
            );
            card(dc, rect(21, 23, 16, 16), bg, 8, bg);
            if active {
                card(dc, rect(24, 26, 10, 10), c.accent, 5, bg);
                line(716, 0, 85, 62, "Đang dùng", 5, c.tint);
            }
            line(55, 9, 580, 22, &name, 1, c.ink);
            line(
                55,
                31,
                629,
                21,
                if id == TELEX {
                    "aa → â  ·  ow → ơ  ·  w → ư  ·  s, f, r, x, j để đặt dấu"
                } else {
                    "a6 → â  ·  o7 → ơ  ·  u7 → ư  ·  phím 1–5 để đặt dấu"
                },
                5,
                c.muted,
            );
        }
        FREE | MODERN | EXPAND | LOGIN | LOCATION | AUTO_CHECK | PRELOAD => {
            let (active, note) = match id {
                AUTO_CHECK => (
                    p.automatic,
                    "Chỉ kiểm tra bản phát hành chính thức trên GitHub",
                ),
                PRELOAD => (p.preload, "Xác minh chữ ký và hỏi trước khi cài đặt"),
                FREE => (p.free, "Gõ banf hoặc bafn để viết bàn"),
                MODERN => (p.modern, "Viết hoà, thuý, khoẻ thay cho hòa, thúy, khỏe"),
                EXPAND => (p.expand, "Nhấn Space sau từ viết tắt để thay thế"),
                LOGIN => (AUTOSTART.get(), "Mở tKey khi đăng nhập máy tính"),
                _ => (
                    !p.literal,
                    if p.literal {
                        "Giữ nguyên phím khi nhập URL"
                    } else {
                        "Tìm kiếm có dấu trong trình duyệt"
                    },
                ),
            };
            let bg = if pressed { c.field } else { c.card };
            fill(dc, r, bg);
            line(19, 6, 650, 23, &name, 1, c.ink);
            line(19, 29, 650, 21, note, 5, c.muted);
            line(
                708,
                0,
                35,
                58,
                if active { "Bật" } else { "Tắt" },
                5,
                c.muted,
            );
            card(
                dc,
                rect(742, 18, 44, 22),
                if active { c.accent } else { c.muted },
                11,
                bg,
            );
            if !active {
                card(dc, rect(743, 19, 42, 20), bg, 10, c.muted);
            }
            card(
                dc,
                rect(if active { 768 } else { 746 }, 22, 14, 14),
                if active { WHITE } else { c.muted },
                7,
                if active { c.accent } else { bg },
            );
        }
        HIDE | QUIT | SAMPLE_BUTTON => {
            fill(dc, r, if id == SAMPLE_BUTTON { c.card } else { c.bg });
            if pressed {
                fill(dc, r, c.soft);
            }
            if id == SAMPLE_BUTTON {
                label(
                    dc,
                    r,
                    if SAMPLE.get() {
                        "Xoá"
                    } else {
                        "Dùng ví dụ"
                    },
                    5,
                    c.tint,
                    DT_RIGHT,
                );
            } else {
                center(&name, 0, c.muted);
            }
        }
        HOTKEY => {
            fill(dc, r, c.card);
            panel(dc, r, 6, if pressed { c.tint } else { c.edge }, c.card);
            line(12, 0, 190, 34, HOTKEYS[p.hot].0, 0, c.ink);
            line(212, 0, 28, 34, "\u{e70d}", 4, c.ink);
        }
        _ => {
            let active = match id {
                ADD | EXCLUSIONS | CHECK_UPDATE => true,
                ALLOW | BLOCK => p.allow_only == (id == ALLOW),
                AUTO | LIGHT | DARK => id - AUTO == THEME.get(),
                _ => false,
            };
            fill(dc, r, c.card);
            if active {
                card(dc, r, if pressed { track() } else { c.accent }, 6, c.card);
                center(&name, 1, WHITE);
            } else {
                card(dc, r, if pressed { c.soft } else { c.field }, 6, c.card);
                center(&name, 0, c.ink);
            }
        }
    }
    if item.itemState & ODS_FOCUS != 0 && item.itemState & ODS_NOFOCUSRECT == 0 {
        let mut inner = r;
        InflateRect(&mut inner, -px(3), -px(3));
        DrawFocusRect(dc, &inner);
    }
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
    fn controls_fit_each_page() {
        for dpi in [72, 88, 96, 120, 144, 168, 192, 240] {
            DPI.set(dpi);
            for page in 0..PAGES.len() {
                let mut boxes = Vec::new();
                for &(section, id, _, x, y, w, h) in CONTROLS {
                    if !visible(page, section, id) {
                        continue;
                    }
                    let r = rect(x, y, w, h);
                    assert!(
                        r.left >= 0 && r.top >= 0 && r.right <= px(WIDTH) && r.bottom <= px(HEIGHT)
                    );
                    for &(other, left, top, right, bottom) in &boxes {
                        assert!(
                            r.left >= right
                                || r.top >= bottom
                                || r.right <= left
                                || r.bottom <= top,
                            "Page {page}, DPI {dpi}, controls {id} and {other} overlap"
                        );
                    }
                    boxes.push((id, r.left, r.top, r.right, r.bottom));
                }
            }
        }
    }
}
