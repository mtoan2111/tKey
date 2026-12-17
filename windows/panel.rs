// SPDX-License-Identifier: GPL-2.0-or-later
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
    // Where the accent gradient ends.
    acc2: u32,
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
        ink: color(0x180e13, 0xfff7fa),
        muted: color(0x513b45, 0xdecfd6),
        accent: color(0x8a1c40, 0xb3305c),
        acc2: color(0xb8315f, 0xd2527d),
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

unsafe fn setup_panel() {
    for (i, page) in PAGES.iter().enumerate() {
        control(
            NAV + i,
            w!("BUTTON"),
            page.0,
            BS_OWNERDRAW as u32,
            rect(12, 104 + i as i32 * 48, 232, 44),
        );
    }
    for &(page, id, name, x, y, width, height) in CONTROLS {
        let bounds = rect(x, y, width, height);
        match id {
            SEARCH | EDIT | ABBR | VALUE | TYPO | FIX | RULE_SEARCH => {
                control(id, w!("EDIT"), "", ES_AUTOHSCROLL as u32, bounds);
                SendMessageW(child(id), EM_SETCUEBANNER, 1, wide(name).as_ptr() as isize);
                SendMessageW(
                    child(id),
                    windows_sys::Win32::UI::Controls::EM_SETLIMITTEXT,
                    512,
                    0,
                );
            }
            LIST | RULE_LIST | APP_LIST => {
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
        if PREFS.get().method == 1 {
            w!("Tie6ng1 Vie6t5")
        } else if matches!(PREFS.get().method, 3 | 4) {
            w!("Tie^ng' Vie^t.")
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
    place_sample();
    show_pairs();
    show_methods();
    show_apps();
    focus_page();
    redraw();
}
unsafe fn filter_nav() -> Option<usize> {
    let query = fold(text(SEARCH).trim());
    let mut first = None;
    let mut y = 104;
    for i in [0, 1, 2, 3, 4, 7, 5, 6] {
        let (name, sub, _, tags) = PAGES[i];
        let button = child(NAV + i);
        if query.is_empty() || fold(&format!("{name} {sub} {tags}")).contains(&query) {
            first.get_or_insert(i);
            SetWindowPos(
                button,
                null_mut(),
                px(12),
                px(y),
                px(232),
                px(44),
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            y += 48;
        } else {
            ShowWindow(button, SW_HIDE);
        }
    }
    InvalidateRect(WINDOW.get(), &rect(0, 100, 256, 390), 0);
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
        VK_RETURN if GetFocus() == child(TYPO) => {
            SetFocus(child(FIX));
        }
        VK_RETURN if GetFocus() == child(FIX) => action(SAVE_RULE),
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
    METHODS[PREFS.get().method]
}
fn track() -> u32 {
    rgb(if IS_DARK.get() { 0xc55378 } else { 0x9f4160 })
}
// Palette values are COLORREF. The soft canvas wants DIB order.
fn hex(color: u32) -> u32 {
    rgb(color)
}
fn shape(x: i32, y: i32, w: i32, h: i32, radius: i32) -> Shape {
    Shape::new(px(x), px(y), px(x + w), px(y + h), px(radius))
}
fn placed(id: usize) -> (i32, i32, i32, i32) {
    CONTROLS
        .iter()
        .find(|entry| entry.1 == id)
        .map_or((0, 0, 0, 0), |&(_, _, _, x, y, w, h)| {
            bounds(PAGE.get(), id, (x, y, w, h))
        })
}
unsafe fn blit(dc: HDC, canvas: &Canvas, x: i32, y: i32) {
    let mut info: BITMAPINFO = zeroed();
    info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    info.bmiHeader.biWidth = canvas.width;
    info.bmiHeader.biHeight = -canvas.height;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    SetDIBitsToDevice(
        dc,
        x,
        y,
        canvas.width as u32,
        canvas.height as u32,
        0,
        0,
        0,
        canvas.height as u32,
        canvas.pixels.as_ptr().cast(),
        &info,
        DIB_RGB_COLORS,
    );
}
fn soft_card(canvas: &mut Canvas, shape: Shape, face: u32, border: u32) {
    let (color, alpha) = if IS_DARK.get() {
        (0x000000, 0.35)
    } else {
        (0x5a0a28, 0.13)
    };
    canvas.shadow(shape, px(6) as f32, px(18) as f32, color, alpha);
    canvas.fill(shape, face, 1.0);
    canvas.border(shape, px(1) as f32, border, 1.0);
}
// The gradient square behind an icon or the V / E letter.
fn accent_tile(canvas: &mut Canvas, shape: Shape) {
    let c = palette();
    let (from, to) = (hex(c.accent), hex(c.acc2));
    canvas.shadow(shape, px(5) as f32, px(10) as f32, from, 0.35);
    canvas.paint(
        shape,
        1.0,
        gradient(shape, 135.0, [from, mix(from, to, 0.5), to]),
    );
}
// The overview banner and the glass tray holding the two mode buttons. The
// buttons repaint the same pixels behind their own rounded corners.
fn overview_hero(canvas: &mut Canvas) {
    let hero_shape = shape(280, 80, 808, 184, 26);
    canvas.paint(hero_shape, 1.0, hero(hero_shape, px(96) as f32 / 96.0));
    let tray = shape(794, 133, 262, 78, 20);
    canvas.fill(tray, 0xffffff, 0.14);
    canvas.border(tray, px(1) as f32, 0xffffff, 0.3);
}
// The banner and the three summary cards. A summary button composes the same
// layers, so the shadows continue across its rounded corners.
fn overview_top(canvas: &mut Canvas) {
    let c = palette();
    let banner = shape(280, 80, 808, 184, 26);
    canvas.shadow(banner, px(14) as f32, px(30) as f32, 0x6e0f32, 0.35);
    overview_hero(canvas);
    for id in [METHOD_LINK, CODE_LINK, APPS_LINK] {
        let (x, y, w, h) = placed(id);
        soft_card(canvas, shape(x, y, w, h, 18), hex(c.card), hex(c.line));
    }
}
// The method rows, the options card and the shorthand card. Every control on
// them composes the same layers behind itself.
fn method_backdrop(canvas: &mut Canvas) {
    let c = palette();
    for i in 0..method_count() {
        let (x, y, w, h) = placed(METHOD_ROW + i);
        soft_card(canvas, shape(x, y, w, h, 16), hex(c.card), hex(c.line));
    }
    for (x, y, w, h) in [(656, 122, 432, 318), (280, 456, 808, 256)] {
        soft_card(canvas, shape(x, y, w, h, 18), hex(c.card), hex(c.line));
    }
}
fn method_example(method: usize) -> &'static str {
    match method {
        0 => "aa → â  ·  w → ư",
        1 => "a6 → â  ·  u7 → ư",
        2 => "Giữ w, [ và ]  ·  uw → ư",
        3 => "a^ → â  ·  o+ → ơ",
        4 => "a^ → â  ·  o* → ơ",
        _ => "Sơ đồ phím đã nhập",
    }
}
fn encoding_example(encoding: usize) -> &'static str {
    match encoding {
        0 => "Dùng được với hầu hết ứng dụng",
        1 => "Dấu tách rời khỏi chữ cái",
        2 => "Phông .VnTime, .VnArial cũ",
        3 => "Phông VNI-Times, VNI-Helve",
        _ => "ASCII: Tie^'ng Vie^.t",
    }
}
fn sample_drop() -> i32 {
    if PAGE.get() == 2 {
        ENCODING_SAMPLE_DROP
    } else {
        0
    }
}
// The try-it card and its input box, on the overview and encoding pages.
unsafe fn sample_layers(canvas: &mut Canvas) {
    let c = palette();
    let y = 368 + sample_drop();
    soft_card(
        canvas,
        shape(280, y, 808, 146, 18),
        hex(c.card),
        hex(c.line),
    );
    let input = shape(304, y + 64, 350, 44, 14);
    canvas.fill(input, hex(c.field), 1.0);
    canvas.border(
        input,
        px(1) as f32,
        hex(if GetFocus() == child(EDIT) {
            c.tint
        } else {
            c.line
        }),
        1.0,
    );
}
// The encoding rows and the conversion card.
fn encoding_backdrop(canvas: &mut Canvas) {
    let c = palette();
    for i in 0..ENCODINGS.len() {
        let (x, y, w, h) = placed(ENCODING_ROW + i);
        soft_card(canvas, shape(x, y, w, h, 16), hex(c.card), hex(c.line));
    }
    soft_card(
        canvas,
        shape(656, 122, 432, 264, 18),
        hex(c.card),
        hex(c.line),
    );
}
// Outline of a switch or radio button that is off.
fn idle() -> u32 {
    if IS_DARK.get() {
        0x7c6670
    } else {
        0x9c8590
    }
}
unsafe fn show_methods() {
    let custom = PAGE.get() == 1 && method_count() > 5;
    ShowWindow(
        child(LAST_METHOD_ROW),
        if custom { SW_SHOW } else { SW_HIDE },
    );
}
unsafe fn radio_row(
    dc: HDC,
    r: RECT,
    id: usize,
    name: &str,
    example: &str,
    active: bool,
    pressed: bool,
    backdrop: fn(&mut Canvas),
) {
    let c = palette();
    let (x, y, w, h) = placed(id);
    let mut canvas = Canvas::new(px(x), px(y), r.right, r.bottom, hex(c.bg));
    backdrop(&mut canvas);
    let face = shape(x, y, w, h, 16);
    if active {
        canvas.fill(face, hex(c.soft), 1.0);
        canvas.border(face, px(2) as f32, hex(c.accent), 1.0);
    } else if pressed {
        canvas.fill(face, hex(c.field), 1.0);
        canvas.border(face, px(1) as f32, hex(c.tint), 1.0);
    }
    canvas.border(
        shape(x + 16, y + 14, 20, 20, 10),
        px(2) as f32,
        if active { hex(c.accent) } else { idle() },
        1.0,
    );
    if active {
        canvas.fill(shape(x + 21, y + 19, 10, 10, 5), hex(c.accent), 1.0);
    }
    blit(dc, &canvas, 0, 0);
    let line = |x, y, w, h, s: &str, f, color| label(dc, rect(x, y, w, h), s, f, color, DT_LEFT);
    line(48, 5, w - 140, 20, name, if active { 5 } else { 8 }, c.ink);
    line(48, 26, w - 140, 17, example, 9, c.muted);
    if active {
        label(
            dc,
            rect(w - 94, 0, 78, h),
            "Đang dùng",
            14,
            c.tint,
            DT_RIGHT,
        );
    }
}
// A labelled switch inside the options card.
unsafe fn soft_switch(dc: HDC, r: RECT, id: usize, note: &str, active: bool, pressed: bool) {
    let c = palette();
    let (x, y, w, h) = placed(id);
    let mut canvas = Canvas::new(px(x), px(y), r.right, r.bottom, hex(c.bg));
    method_backdrop(&mut canvas);
    if pressed {
        canvas.fill(shape(x + 6, y + 2, w - 12, h - 4, 12), hex(c.field), 1.0);
    }
    if id != SPELL {
        canvas.fill(shape(x + 18, y, w - 36, 1, 0), hex(c.line), 1.0);
    }
    let track = shape(x + w - 66, y + 16, 48, 28, 14);
    if active {
        let (from, to) = (hex(c.accent), hex(c.acc2));
        canvas.paint(
            track,
            1.0,
            gradient(track, 135.0, [from, mix(from, to, 0.5), to]),
        );
    } else {
        canvas.fill(track, idle(), 1.0);
    }
    let knob = shape(x + w - if active { 42 } else { 62 }, y + 20, 20, 20, 10);
    canvas.shadow(knob, px(1) as f32, px(3) as f32, 0x000000, 0.3);
    canvas.fill(knob, 0xffffff, 1.0);
    blit(dc, &canvas, 0, 0);
    let line = |x, y, w, h, s: &str, f, color| label(dc, rect(x, y, w, h), s, f, color, DT_LEFT);
    line(18, 10, w - 124, 22, &text(id), 8, c.ink);
    line(18, 32, w - 124, 18, note, 9, c.muted);
    label(
        dc,
        rect(w - 102, 0, 28, h),
        if active { "Bật" } else { "Tắt" },
        9,
        c.muted,
        DT_RIGHT,
    );
}
// Position and width of each key in "Ctrl + Shift + Space".
fn keycaps(mut x: i32, shortcut: &str) -> Vec<(i32, i32, &str)> {
    shortcut
        .split(" + ")
        .map(|key| {
            let width = (key.len() as i32 * 8 + 18).max(30);
            let cap = (x, width, key);
            x += width + 21;
            cap
        })
        .collect()
}
// The encoding page shows the same try-it box higher up.
unsafe fn place_sample() {
    for id in [EDIT, SAMPLE_BUTTON] {
        let (x, y, w, h) = placed(id);
        let r = rect(x, y, w, h);
        SetWindowPos(
            child(id),
            null_mut(),
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}
unsafe fn keys(dc: HDC, x: i32, y: i32, shortcut: &str) {
    let c = palette();
    for (i, (x, width, key)) in keycaps(x, shortcut).into_iter().enumerate() {
        if i > 0 {
            label(dc, rect(x - 21, y, 21, 24), "+", 0, c.ink, DT_CENTER);
        }
        card(dc, rect(x, y, width, 24), c.edge, 7, c.card);
        card(dc, rect(x + 1, y + 1, width - 2, 21), c.field, 6, c.edge);
        label(dc, rect(x, y, width, 24), key, 14, c.ink, DT_CENTER);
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
        line(300, y + 8, 425, 22, title, 8, c.ink);
        line(300, y + 29, 515, 21, note, 9, c.muted);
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
    let mut canvas = Canvas::new(0, 0, px(WIDTH), px(HEIGHT), hex(c.bg));
    accent_tile(&mut canvas, shape(20, 14, 24, 24, 8));
    soft_card(
        &mut canvas,
        shape(12, 50, 232, 40, 12),
        hex(c.card),
        hex(if GetFocus() == child(SEARCH) {
            c.tint
        } else {
            c.line
        }),
    );
    soft_card(
        &mut canvas,
        shape(12, 648, 232, 60, 18),
        hex(c.card),
        hex(c.line),
    );
    accent_tile(&mut canvas, shape(24, 661, 34, 34, 11));
    if page == 0 {
        overview_top(&mut canvas);
        canvas.fill(shape(312, 98, 136, 26, 13), 0xffffff, 0.16);
        canvas.fill(shape(324, 108, 7, 7, 4), 0x7fe3a8, 1.0);
        for (x, width, _) in keycaps(312, hot) {
            let cap = shape(x, 218, width, 24, 7);
            canvas.fill(cap, 0xffffff, 0.16);
            canvas.border(cap, px(1) as f32, 0xffffff, 0.45);
        }
        soft_card(
            &mut canvas,
            shape(280, 526, 808, 102, 18),
            hex(c.card),
            hex(c.line),
        );
    }
    if matches!(page, 0 | 2) {
        sample_layers(&mut canvas);
    }
    if page == 2 {
        encoding_backdrop(&mut canvas);
    }
    if page == 1 {
        method_backdrop(&mut canvas);
        for (id, x, w) in [(ABBR, 300, 132), (VALUE, 442, 521)] {
            let input = shape(x, 514, w, 36, 12);
            let edge = if GetFocus() == child(id) {
                c.tint
            } else {
                c.line
            };
            canvas.fill(input, hex(c.card), 1.0);
            canvas.border(input, px(1) as f32, hex(edge), 1.0);
        }
    }
    blit(dc, &canvas, 0, 0);
    label(dc, rect(20, 14, 24, 24), "V", 5, WHITE, DT_CENTER);
    line(54, 14, 45, 24, "tKey", 1, c.ink);
    line(100, 14, 120, 24, &format!("v{VERSION}"), 9, c.muted);
    line(24, 50, 24, 40, "\u{e721}", 4, c.muted);
    if (0..PAGES.len()).all(|i| IsWindowVisible(child(NAV + i)) == 0) && !text(SEARCH).is_empty() {
        line(26, 106, 206, 36, "Không tìm thấy cài đặt", 0, c.muted);
    }
    label(
        dc,
        rect(24, 661, 34, 34),
        if p.enabled { "V" } else { "E" },
        7,
        WHITE,
        DT_CENTER,
    );
    line(68, 657, 170, 22, mode(), 15, c.ink);
    line(
        68,
        678,
        170,
        20,
        &format!("{} · {}", method(), ENCODINGS[p.encoding]),
        9,
        c.muted,
    );
    line(280, 6, 808, 44, PAGES[page].0, 2, c.ink);
    line(280, 46, 808, 24, PAGES[page].1, 0, c.muted);
    match page {
        0 => {
            line(337, 98, 110, 26, "Đang hoạt động", 9, WHITE);
            line(310, 130, 440, 50, mode(), 10, WHITE);
            line(
                312,
                181,
                440,
                22,
                &format!("{} · {}", method(), ENCODINGS[p.encoding]),
                8,
                WHITE,
            );
            let mut end = 312;
            for (i, (x, width, key)) in keycaps(312, hot).into_iter().enumerate() {
                if i > 0 {
                    label(dc, rect(x - 21, 218, 21, 24), "+", 0, WHITE, DT_CENTER);
                }
                label(dc, rect(x, 218, width, 24), key, 14, WHITE, DT_CENTER);
                end = x + width;
            }
            line(end + 12, 218, 180, 24, "để chuyển nhanh", 13, WHITE);
            line(304, 540, 400, 22, "Phím tắt thường dùng", 5, c.ink);
            for (x, title, shortcut) in [
                (304, "Chuyển Việt / Anh", hot),
                (561, "Tìm cài đặt", "Ctrl + F"),
                (819, "Thu gọn cửa sổ", "Esc"),
            ] {
                line(x, 566, 245, 20, title, 9, c.muted);
                keys(dc, x, 590, shortcut);
            }
            line(281, 658, 22, 32, "\u{e73e}", 4, c.tint);
            line(
                308,
                658,
                540,
                32,
                &format!(
                    "tKey đang chạy nền · Phiên bản {VERSION}{}",
                    if admin::active() {
                        " · Quyền quản trị"
                    } else {
                        ""
                    }
                ),
                9,
                c.muted,
            );
        }
        1 => {
            line(282, 82, 230, 32, "Chọn kiểu gõ", 5, c.ink);
            line(658, 82, 300, 32, "Tuỳ chọn", 5, c.ink);
            let count = PAIRS.with_borrow(Vec::len);
            line(
                304,
                470,
                500,
                32,
                &format!("Danh sách gõ tắt ({count})"),
                5,
                c.ink,
            );
            if count == 0 {
                line(304, 564, 540, 28, "Chưa có từ gõ tắt", 9, c.muted);
            }
        }
        2 => {
            line(282, 82, 230, 32, "Bảng mã đầu ra", 5, c.ink);
            line(658, 82, 300, 32, "Chuyển mã văn bản", 5, c.ink);
            line(680, 136, 100, 20, "Từ", 9, c.muted);
            line(680, 202, 100, 20, "Sang", 9, c.muted);
            for (y, note) in [
                (272, "Chuyển clipboard sẽ thay nội dung bằng văn bản thuần."),
                (292, "Tệp kết quả được lưu riêng."),
            ] {
                line(680, y, 384, 20, note, 9, c.muted);
            }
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
            keys(dc, 967, 165, "Ctrl + F");
            keys(dc, 1026, 226, "Esc");
            tile(314, 122);
            rule(374);
            tile(448, 228);
            for (i, title) in [
                "Đổi kiểu gõ",
                "Đổi bảng mã",
                "Mở bộ chuyển mã",
                "Khôi phục từ đang gõ",
                "Bỏ qua phím kế tiếp",
                "Bỏ kiểm tra âm tiết cho một từ",
            ]
            .iter()
            .enumerate()
            {
                let y = 454 + i as i32 * 36;
                line(300, y, 550, 34, title, 0, c.ink);
                keys(dc, 941, y + 5, &format!("Shift + F{}", 5 + i));
            }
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
            tile(638, 62);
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
        7 => {
            tile(86, 122);
            rule(146);
            tile(220, 456);
            let count = crate::writing::DATA.lines().count();
            line(
                300,
                232,
                760,
                30,
                &format!("Quy tắc riêng và từ điển ({count} mục có sẵn)"),
                1,
                c.ink,
            );
            line(
                300,
                263,
                765,
                24,
                "Nhập một hoặc hai từ. Quy tắc riêng được ưu tiên và lưu trên máy này.",
                0,
                c.muted,
            );
            field(RULE_SEARCH, 300, 385, 663, 36);
            field(TYPO, 300, 303, 290, 36);
            field(FIX, 605, 303, 358, 36);
            line(
                300,
                347,
                760,
                26,
                "Chọn một dòng để sửa. Enter để lưu và bật tự sửa. Khôi phục để dùng lại mục gốc.",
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
            tile(364, 182);
            tile(558, 62);
            rule(424);
            rule(484);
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
        let y = sample_drop();
        line(304, 382 + y, 400, 22, "Gõ thử", 5, c.ink);
        line(
            304,
            408 + y,
            340,
            20,
            &format!("Bạn gõ ({})", method()),
            9,
            c.muted,
        );
        line(700, 408 + y, 338, 20, "Kết quả", 9, c.muted);
        line(664, 432 + y, 30, 44, "\u{e72a}", 4, c.tint);
        line(700, 431 + y, 370, 46, &sample_result(), 11, c.tint);
        line(304, 484 + y, 758, 20, sample_note(), 9, c.muted);
    }
}

unsafe fn sample_result() -> String {
    let p = PREFS.get();
    let raw = text(EDIT);
    if p.enabled || p.autocorrect || p.capitalize || p.expand && p.english_macros {
        crate::INPUT.with_borrow(|e| String::from_utf16_lossy(&e.preview(&raw)))
    } else {
        raw
    }
}
fn sample_note() -> &'static str {
    if PREFS.get().enabled {
        "Bộ gõ đang bật. Chuỗi phím được đổi thành tiếng Việt có dấu."
    } else {
        "Chế độ English vẫn áp dụng các tuỳ chọn trong mục Chính tả."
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
            let mut canvas = Canvas::new(0, 0, r.right, r.bottom, hex(c.bg));
            let face = shape(2, 1, 228, 40, 14);
            if active {
                canvas.shadow(face, px(2) as f32, px(5) as f32, 0x5a0a28, 0.16);
                canvas.fill(face, hex(c.card), 1.0);
            }
            if pressed {
                canvas.fill(face, hex(c.selected), 1.0);
            }
            let tile = shape(8, 5, 32, 32, 10);
            if active {
                accent_tile(&mut canvas, tile);
            } else {
                canvas.fill(tile, hex(c.card), 1.0);
            }
            blit(dc, &canvas, 0, 0);
            label(
                dc,
                rect(8, 5, 32, 32),
                PAGES[i].2,
                4,
                if active { WHITE } else { c.muted },
                DT_CENTER,
            );
            line(52, 0, 176, 42, &name, if active { 5 } else { 8 }, c.ink);
        }
        VI | EN => {
            let active = p.enabled == (id == VI);
            let (x, y, w, h) = placed(id);
            let mut canvas = Canvas::new(px(x), px(y), r.right, r.bottom, hex(c.bg));
            overview_hero(&mut canvas);
            if active || pressed {
                let face = if pressed { 0xf7dfe7 } else { 0xffffff };
                canvas.fill(shape(x, y, w, h, 15), face, 1.0);
            }
            blit(dc, &canvas, 0, 0);
            let color = if active || pressed {
                rgb(0x7a1536)
            } else {
                WHITE
            };
            label(
                dc,
                rect(0, 10, w, 28),
                if id == VI { "V" } else { "E" },
                12,
                color,
                DT_CENTER,
            );
            label(
                dc,
                rect(0, 39, w, 20),
                if id == VI {
                    "Tiếng Việt"
                } else {
                    "English"
                },
                13,
                color,
                DT_CENTER,
            );
        }
        METHOD_LINK | CODE_LINK | APPS_LINK => {
            let (i, title, desc) = match id {
                METHOD_LINK => (1, "Kiểu gõ", method().to_owned()),
                CODE_LINK => (2, "Bảng mã", ENCODINGS[p.encoding].to_owned()),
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
            let (x, y, w, h) = placed(id);
            let mut canvas = Canvas::new(px(x), px(y), r.right, r.bottom, hex(c.bg));
            overview_top(&mut canvas);
            if pressed {
                let edge = shape(x, y, w, h, 18);
                canvas.border(edge, px(1) as f32, hex(c.tint), 1.0);
            }
            accent_tile(&mut canvas, shape(x + 18, y + 18, 44, 44, 14));
            blit(dc, &canvas, 0, 0);
            label(dc, rect(18, 18, 44, 44), PAGES[i].2, 4, WHITE, DT_CENTER);
            line(76, 17, 150, 20, title, 9, c.muted);
            line(76, 38, 154, 24, &desc, 1, c.ink);
            line(232, 28, 22, 24, "\u{e76c}", 4, c.muted);
        }
        METHOD_ROW..=LAST_METHOD_ROW => {
            let i = id - METHOD_ROW;
            let example = method_example(i);
            let active = p.method == i;
            radio_row(dc, r, id, &name, example, active, pressed, method_backdrop);
        }
        ENCODING_ROW..=LAST_ENCODING_ROW => {
            let i = id - ENCODING_ROW;
            let example = encoding_example(i);
            let active = p.encoding == i;
            radio_row(
                dc,
                r,
                id,
                &name,
                example,
                active,
                pressed,
                encoding_backdrop,
            );
        }
        SOURCE | DEST => {
            let selected = ENCODINGS[if id == SOURCE { FROM.get() } else { TO.get() }];
            let mut canvas = Canvas::new(0, 0, r.right, r.bottom, hex(c.card));
            let face = Shape::new(0, 0, r.right, r.bottom, px(12));
            canvas.fill(face, hex(c.field), 1.0);
            let edge = if pressed { c.tint } else { c.edge };
            canvas.border(face, px(1) as f32, hex(edge), 1.0);
            blit(dc, &canvas, 0, 0);
            line(14, 0, 330, 38, selected, 8, c.ink);
            line(350, 0, 24, 38, "\u{e70d}", 4, c.muted);
        }
        SOUND | SPELL | RESTORE | REMEMBER | EXTENDED | CASE | EN_MACRO | PUNCT | FREE | MODERN
        | EXPAND | CAPITALIZE | AUTOCORRECT | ADMIN | LOGIN | LOCATION | AUTO_CHECK | PRELOAD => {
            let (active, note) = match id {
                SPELL => (p.spell, "Tắt để đặt dấu cả khi âm tiết chưa hợp lệ"),
                RESTORE => (
                    p.restore,
                    "Trả lại từ như windows khi nhấn Space hoặc dấu câu",
                ),
                SOUND => (
                    p.sound,
                    "Hai nốt đi lên khi bật tiếng Việt, đi xuống khi chuyển sang Anh",
                ),
                REMEMBER => (
                    p.remember,
                    "Dùng phím tắt trong từng ứng dụng để lưu lựa chọn. Ưu tiên danh sách trên.",
                ),
                EXTENDED => (p.extended, "Bật khi cần dùng các tổ hợp Shift bên dưới"),
                CASE => (p.exact, "TP và tp có thể thay cho hai nội dung khác nhau"),
                EN_MACRO => (p.english_macros, "Cho phép thay từ khi đang ở chế độ E"),
                PUNCT => (p.punctuation, "Giữ dấu câu sau cụm được thay thế"),
                AUTO_CHECK => (
                    p.automatic,
                    "Chỉ kiểm tra bản phát hành chính thức trên GitHub",
                ),
                PRELOAD => (p.preload, "Xác minh chữ ký và hỏi trước khi cài đặt"),
                FREE => (p.free, "Cho phép nhập dấu sau phụ âm cuối"),
                MODERN => (p.modern, "Viết hoà, thuý, khoẻ thay cho hòa, thúy, khỏe"),
                EXPAND => (p.expand, "Nhấn Space sau từ viết tắt để thay thế"),
                CAPITALIZE => (
                    p.capitalize,
                    "Viết hoa chữ đầu tiên sau dấu chấm và khoảng trắng",
                ),
                AUTOCORRECT => (
                    p.autocorrect,
                    "Sửa lỗi phổ biến và áp dụng quy tắc riêng. Nhấn Backspace ngay để hoàn tác.",
                ),
                ADMIN => admin::setting(),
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
            if matches!(id, SPELL | RESTORE | MODERN | FREE | EXPAND) {
                soft_switch(dc, r, id, note, active, pressed);
            } else {
                let bg = if pressed { c.field } else { c.card };
                fill(dc, r, bg);
                line(19, 6, 650, 23, &name, 8, c.ink);
                line(19, 29, 650, 21, note, 9, c.muted);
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
        }
        HIDE | QUIT | ADD | MAP | IMPORT | EXPORT | REMOVE | CLIP | CONVERT => {
            // Some of these sit on a card, the others on the window.
            let under = if matches!(id, ADD | IMPORT | EXPORT | REMOVE | CLIP | CONVERT) {
                c.card
            } else {
                c.bg
            };
            let mut canvas = Canvas::new(0, 0, r.right, r.bottom, hex(under));
            let face = Shape::new(0, 0, r.right, r.bottom, px(12));
            if matches!(id, HIDE | ADD | CLIP) {
                let (from, to) = (hex(c.accent), hex(c.acc2));
                let (from, to) = if pressed {
                    (hex(track()), hex(track()))
                } else {
                    (from, to)
                };
                canvas.paint(
                    face,
                    1.0,
                    gradient(face, 135.0, [from, mix(from, to, 0.5), to]),
                );
                blit(dc, &canvas, 0, 0);
                center(&name, 15, WHITE);
            } else {
                canvas.fill(face, hex(if pressed { c.soft } else { c.card }), 1.0);
                canvas.border(face, px(1) as f32, hex(c.edge), 1.0);
                blit(dc, &canvas, 0, 0);
                center(&name, 13, c.ink);
            }
        }
        SAMPLE_BUTTON => {
            fill(dc, r, if pressed { c.soft } else { c.card });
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
        }
        HOTKEY => {
            fill(dc, r, c.card);
            panel(dc, r, 6, if pressed { c.tint } else { c.edge }, c.card);
            line(12, 0, 190, 34, HOTKEYS[p.hot].0, 0, c.ink);
            line(212, 0, 28, 34, "\u{e70d}", 4, c.ink);
        }
        _ => {
            let active = match id {
                SAVE_RULE | EXCLUSIONS | CHECK_UPDATE => true,
                ALLOW | BLOCK => p.allow_only == (id == ALLOW),
                AUTO | LIGHT | DARK => id - AUTO == THEME.get(),
                _ => false,
            };
            fill(dc, r, c.card);
            if active {
                card(dc, r, if pressed { track() } else { c.accent }, 6, c.card);
                center(&name, 15, WHITE);
            } else {
                card(dc, r, if pressed { c.soft } else { c.field }, 6, c.card);
                center(&name, 13, c.ink);
            }
        }
    }
    if item.itemState & ODS_FOCUS != 0 && item.itemState & ODS_NOFOCUSRECT == 0 {
        let mut inner = r;
        InflateRect(&mut inner, -px(3), -px(3));
        DrawFocusRect(dc, &inner);
    }
}
