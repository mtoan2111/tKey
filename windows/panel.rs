// SPDX-License-Identifier: GPL-2.0-or-later
// Every card, box and tile of a page is composed once into a backdrop the size
// of the window. A control copies the part under it and draws on top, so edges
// and shadows match exactly and nothing is computed twice.
thread_local! {
    static THEME:Cell<usize>=const{Cell::new(0)};
    static IS_DARK:Cell<bool>=const{Cell::new(false)};
    static PAGE:Cell<usize>=const{Cell::new(0)};
    static SAMPLE:Cell<bool>=const{Cell::new(false)};
    static BACKDROP:RefCell<Option<Canvas>>=const{RefCell::new(None)};
    // The window gradient depends only on the theme and size.
    static GROUND:RefCell<Option<(bool, Canvas)>>=const{RefCell::new(None)};
    // The flat color behind each native edit or list box, for its brush.
    static FIELDS:RefCell<std::collections::BTreeMap<usize, u32>>=RefCell::new(Default::default());
}

// The design's glass look: radii in logical pixels, a large one meaning a pill.
const R_HERO: i32 = 42;
const R_CARD: i32 = 30;
const R_PILL: i32 = 999;
const R_INPUT: i32 = 14;
const R_TILE: i32 = 14;
const R_KEY: i32 = 7;

// Top of the try-it card on the overview; the encoding page drops it.
const SAMPLE_CARD: i32 = 424;

// Text colors, as COLORREF.
struct Palette {
    ink: u32,
    muted: u32,
    accent: u32,
    // Where the accent gradient ends.
    acc2: u32,
    tint: u32,
    // A switch that is off, and the ring of an unselected radio button.
    off: u32,
    ring: u32,
}
fn palette() -> Palette {
    let color = |light, dark| rgb(if IS_DARK.get() { dark } else { light });
    Palette {
        ink: color(0x1d1217, 0xf6ecf0),
        muted: color(0x665059, 0xc4b0b9),
        accent: color(0x8a1c40, 0xb3305c),
        acc2: color(0xb8315f, 0xd2527d),
        tint: color(0x8a1c40, 0xf2a3bb),
        off: color(0x9c8590, 0x7c6670),
        ring: color(0x8f7884, 0xb5a0aa),
    }
}
// Surfaces, as 0xRRGGBB with their opacity.
struct Glass {
    card: f32,
    chip: f32,
    rim: f32,
    shine: f32,
    foot: f32,
    line: (u32, f32),
    edge: (u32, f32),
    soft: (u32, f32),
    chosen: (u32, f32),
    shade: (u32, f32),
}
fn glass() -> Glass {
    if IS_DARK.get() {
        Glass {
            card: 0.09,
            chip: 0.08,
            rim: 0.18,
            shine: 0.28,
            foot: 0.06,
            line: (0xffffff, 0.10),
            edge: (0xffffff, 0.22),
            soft: (0xf2a3bb, 0.16),
            chosen: (0x4a2a38, 1.0),
            shade: (0x000000, 0.7),
        }
    } else {
        Glass {
            card: 0.42,
            chip: 0.34,
            rim: 0.7,
            shine: 0.95,
            foot: 0.35,
            line: (0x7a1c3c, 0.12),
            edge: (0x7a1c3c, 0.28),
            soft: (0x8a1c40, 0.13),
            chosen: (0xffffff, 0.92),
            shade: (0x6e0f32, 0.45),
        }
    }
}

unsafe fn redraw() {
    BACKDROP.set(None);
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
            rect(12, 100 + i as i32 * 50, 232, 46),
        );
    }
    for &(page, id, name, x, y, width, height) in CONTROLS {
        let bounds = rect(x, y, width, height);
        match id {
            SEARCH | EDIT | ABBR | VALUE | TYPO | FIX | RULE_SEARCH => {
                control(id, w!("EDIT"), "", ES_AUTOHSCROLL as u32, bounds);
                SendMessageW(child(id), EM_SETCUEBANNER, 1, wide(name).as_ptr() as isize);
                SetWindowSubclass(child(id), Some(hint_proc), id, 0);
                SendMessageW(
                    child(id),
                    windows_sys::Win32::UI::Controls::EM_SETLIMITTEXT,
                    512,
                    0,
                );
            }
            LIST | RULE_LIST | APP_LIST => setup_list(id, bounds),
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
// Windows draws the hint of an empty edit box in a fixed gray that disappears on
// the dark theme, so tKey paints it in the theme's own muted color.
unsafe extern "system" fn hint_proc(
    hwnd: HWND,
    message: u32,
    wp: WPARAM,
    lp: LPARAM,
    id: usize,
    _: usize,
) -> LRESULT {
    // Asked through DefSubclassProc: asking the window would come back here.
    let blank = || DefSubclassProc(hwnd, WM_GETTEXTLENGTH, 0, 0) == 0;
    if matches!(message, WM_GETTEXT | WM_GETTEXTLENGTH) {
        return DefSubclassProc(hwnd, message, wp, lp);
    }
    let empty = blank();
    if empty && matches!(message, WM_PAINT | WM_PRINTCLIENT) {
        let mut paint = std::mem::zeroed();
        let own = message == WM_PAINT && wp == 0;
        let dc = if own {
            BeginPaint(hwnd, &mut paint)
        } else {
            wp as HDC
        };
        let mut area = std::mem::zeroed();
        GetClientRect(hwnd, &mut area);
        SetDCBrushColor(dc, field_color(id));
        FillRect(dc, &area, GetStockObject(DC_BRUSH) as HBRUSH);
        area.left += (SendMessageW(hwnd, EM_GETMARGINS, 0, 0) & 0xffff) as i32;
        let hint = CONTROLS
            .iter()
            .find(|row| row.1 == id)
            .map_or("", |row| row.2);
        let font = if id == SEARCH { 13 } else { 0 };
        label(dc, area, hint, font, palette().muted, DT_LEFT);
        if own {
            EndPaint(hwnd, &paint);
        }
        return 0;
    }
    let result = DefSubclassProc(hwnd, message, wp, lp);
    // The box redraws only what it types; clear the hint when text comes or goes.
    if empty != blank() || matches!(message, WM_SETFOCUS | WM_KILLFOCUS) {
        InvalidateRect(hwnd, null(), 1);
    }
    result
}
unsafe fn sync_apps() {
    let list = child(APP_LIST);
    SendMessageW(list, LB_RESETCONTENT, 0, 0);
    for (name, mode) in PRESETS.with_borrow(Clone::clone) {
        // The mode is part of the text, so a screen reader hears it.
        let row = format!("{name}   ·   {}", mode_name(mode));
        SendMessageW(list, LB_ADDSTRING, 0, wide(&row).as_ptr() as isize);
    }
    show_apps();
}
unsafe fn show_apps() {
    let show = PAGE.get() == 4 && PRESETS.with_borrow(|apps| !apps.is_empty());
    for id in [APP_LIST] {
        ShowWindow(child(id), if show { SW_SHOW } else { SW_HIDE });
    }
}
// Keep the try-it box unfocused: the design shows the example at rest.
unsafe fn focus_page() {
    SetFocus(child(NAV + PAGE.get()));
}
unsafe fn go(page: usize) {
    // Hold painting while controls move, then show the finished page at once.
    let shown = IsWindowVisible(WINDOW.get()) != 0;
    if page != PAGE.get() {
        leave_page();
    }
    if shown {
        SendMessageW(WINDOW.get(), WM_SETREDRAW, 0, 0);
    }
    PAGE.set(page);
    still();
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
    if shown {
        SendMessageW(WINDOW.get(), WM_SETREDRAW, 1, 0);
    }
    focus_page();
    redraw();
    UpdateWindow(WINDOW.get());
    reveal_page();
}
unsafe fn filter_nav() -> Option<usize> {
    let query = fold(text(SEARCH).trim());
    let mut first = None;
    let mut y = 100;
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
                px(46),
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            y += 50;
        } else {
            ShowWindow(button, SW_HIDE);
        }
    }
    redraw();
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
// A control's rectangle in the window's client coordinates.
unsafe fn window_rect(handle: HWND) -> RECT {
    let mut r: RECT = zeroed();
    GetWindowRect(handle, &mut r);
    MapWindowPoints(null_mut(), WINDOW.get(), (&mut r as *mut RECT).cast(), 2);
    r
}
unsafe fn blit(dc: HDC, canvas: &Canvas) {
    blit_at(dc, 0, 0, canvas);
}
unsafe fn blit_at(dc: HDC, x: i32, y: i32, canvas: &Canvas) {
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

fn paint_ground(dark: bool) -> Canvas {
    let mut canvas = Canvas::new(0, 0, px(WIDTH), px(HEIGHT), 0);
    let all = shape(0, 0, WIDTH, HEIGHT, 0);
    // Base gradient, then three glows: centre, radii, color and strength.
    let (stops, glows) = if dark {
        (
            [0x2a1420, 0x1f1018, 0x150b10],
            [(0xd6487c, 0.5), (0xaa285a, 0.35), (0xc84659, 0.4)],
        )
    } else {
        (
            [0xfae4eb, 0xf5dae3, 0xf0d0db],
            [(0xde5484, 0.6), (0x96204c, 0.5), (0xf0a07c, 0.55)],
        )
    };
    canvas.paint(all, 1.0, gradient(all, 160.0, stops));
    let places = [
        ((112, 47), (322, 238)),
        ((1075, 125), (294, 224)),
        ((762, 842), (392, 280)),
    ];
    for (((x, y), (rx, ry)), (color, alpha)) in places.into_iter().zip(glows) {
        canvas.glow(
            (px(x) as f32, px(y) as f32),
            (px(rx) as f32, px(ry) as f32),
            color,
            alpha,
        );
    }
    canvas
}
fn ground() -> Canvas {
    let dark = IS_DARK.get();
    GROUND.with_borrow_mut(|slot| match slot {
        Some((kept, canvas)) if *kept == dark && canvas.width == px(WIDTH) => canvas.clone(),
        _ => {
            let canvas = paint_ground(dark);
            *slot = Some((dark, canvas.clone()));
            canvas
        }
    })
}

fn scaled(n: i32) -> f32 {
    px(n) as f32
}
// A CSS box shadow given in logical pixels.
fn cast(canvas: &mut Canvas, shape: Shape, shadow: (i32, i32, i32), color: (u32, f32)) {
    let (drop, blur, spread) = shadow;
    let drop = scaled(drop);
    canvas.drop_shadow(shape, drop, scaled(blur), scaled(spread), color.0, color.1);
}
// The bright rim of a pane: its border and the two inner edges.
fn rim(canvas: &mut Canvas, shape: Shape) {
    let g = glass();
    let inner = shape.inset(scaled(1));
    canvas.border(shape, scaled(1), 0xffffff, g.rim);
    canvas.highlight(inner, scaled(1), 0xffffff, g.shine);
    canvas.highlight(inner, -scaled(1), 0xffffff, g.foot);
}
// A raised pane of glass: the design's card.
fn pane(canvas: &mut Canvas, shape: Shape) {
    let g = glass();
    cast(canvas, shape, (14, 40, -18), g.shade);
    canvas.glass(shape, 0xffffff, g.card, 1.7);
    rim(canvas, shape);
}
fn card_at(canvas: &mut Canvas, x: i32, y: i32, w: i32, h: i32) {
    pane(canvas, shape(x, y, w, h, R_CARD));
}
// A flat outlined pill or box: secondary buttons, selects and trays.
fn chip(canvas: &mut Canvas, shape: Shape, edge: (u32, f32)) {
    canvas.fill(shape, 0xffffff, glass().chip);
    canvas.border(shape, scaled(1), edge.0, edge.1);
}
fn keycap(canvas: &mut Canvas, x: i32, y: i32, width: i32) {
    let g = glass();
    let cap = shape(x, y, width, 25, R_KEY);
    chip(canvas, cap, g.edge);
    // The heavier lower edge of a key.
    canvas.highlight(cap, -scaled(2), g.edge.0, g.edge.1);
}
fn hairline(canvas: &mut Canvas, x: i32, y: i32, w: i32) {
    let line = glass().line;
    canvas.fill(shape(x, y, w, 1, 0), line.0, line.1);
}
fn accent_fill(canvas: &mut Canvas, shape: Shape) {
    accent_blend(canvas, shape, 1.0);
}
fn accent_blend(canvas: &mut Canvas, shape: Shape, alpha: f32) {
    let c = palette();
    let (from, to) = (hex(c.accent), hex(c.acc2));
    canvas.paint(
        shape,
        alpha,
        gradient(shape, 135.0, [from, mix(from, to, 0.5), to]),
    );
}
// The gradient shape behind an icon, a letter or a primary button.
fn accent_tile(canvas: &mut Canvas, shape: Shape, shadow: (i32, i32, i32)) {
    cast(canvas, shape, shadow, (hex(palette().accent), 0.9));
    accent_fill(canvas, shape);
}
// An opaque box for a native control, matched to what lies under it.
fn field(canvas: &mut Canvas, id: usize, shape: Shape, white: f32, edge: (u32, f32)) {
    let under = canvas.sample(
        (shape.left + shape.right) as i32 / 2,
        (shape.top + shape.bottom) as i32 / 2,
    );
    let flat = mix(under, 0xffffff, white);
    canvas.fill(shape, flat, 1.0);
    canvas.border(shape, scaled(1), edge.0, edge.1);
    FIELDS.with_borrow_mut(|fields| fields.insert(id, rgb(flat)));
}
unsafe fn input_box(canvas: &mut Canvas, id: usize, x: i32, y: i32, w: i32, h: i32) {
    let g = glass();
    let edge = if GetFocus() == child(id) {
        (hex(palette().tint), 1.0)
    } else {
        g.line
    };
    field(canvas, id, shape(x, y, w, h, R_INPUT), g.chip, edge);
}
// tKey lives in the tray: the two full size canvases go when the window does.
fn release_canvases() {
    BACKDROP.take();
    GROUND.take();
}
unsafe fn field_color(id: usize) -> u32 {
    // A hidden window must not build, and keep, those canvases. Painting is
    // also held this way while a page changes, with its controls half moved.
    if IsWindowVisible(WINDOW.get()) != 0 {
        with_backdrop(|_| ());
    }
    FIELDS.with_borrow(|fields| fields.get(&id).copied().unwrap_or(rgb(0xfdf0f4)))
}
// The tray behind a row of exclusive choices.
fn tray_box(canvas: &mut Canvas, x: i32, y: i32, w: i32) {
    chip(canvas, shape(x, y, w, 44, R_PILL), glass().line);
}

// Position and width of each key in "Ctrl + Shift + Space".
fn key_width(key: &str) -> i32 {
    match key {
        "Shift" => 45,
        "Space" => 53,
        _ => 40,
    }
}
fn keycaps(mut x: i32, shortcut: &str) -> Vec<(i32, i32, &str)> {
    shortcut
        .split(" + ")
        .map(|key| {
            let width = key_width(key);
            let cap = (x, width, key);
            x += width + 20;
            cap
        })
        .collect()
}
// The left edge that makes a shortcut end at `right`.
fn keys_from(right: i32, shortcut: &str) -> i32 {
    let widths: i32 = shortcut.split(" + ").map(|k| key_width(k) + 20).sum();
    right - widths + 20
}
// The key hints of a page: left edge, top and shortcut.
fn page_keys(page: usize) -> Vec<(i32, i32, String)> {
    let hot = HOTKEYS[PREFS.get().hot].0;
    match page {
        0 => [(305, hot), (564, "Ctrl + F"), (824, "Esc")]
            .map(|(x, keys)| (x, 679, keys.to_owned()))
            .to_vec(),
        3 => {
            let right = 1068;
            let mut keys = vec![
                (keys_from(right, "Ctrl + F"), 205, "Ctrl + F".to_owned()),
                (keys_from(right, "Esc"), 266, "Esc".to_owned()),
            ];
            keys.extend((0..6).map(|i| {
                let shortcut = format!("Shift + F{}", 5 + i);
                (keys_from(right, &shortcut), 459 + i * 36, shortcut)
            }));
            keys
        }
        _ => Vec::new(),
    }
}

// The banner and the glass tray holding the two mode buttons.
fn overview_hero(canvas: &mut Canvas) {
    let banner = shape(280, 125, 808, 193, R_HERO);
    cast(canvas, banner, (22, 44, -22), (0x6e0f32, 0.8));
    canvas.paint(banner, 1.0, hero(banner, px(96) as f32 / 96.0));
    let tray = shape(792, 181, 264, 80, R_PILL);
    canvas.fill(tray, 0xffffff, 0.14);
    canvas.border(tray, scaled(1), 0xffffff, 0.3);
    // The status pill and the key hints are glass on the banner.
    canvas.fill(shape(312, 150, 126, 26, R_PILL), 0xffffff, 0.16);
    canvas.fill(shape(324, 159, 7, 7, R_PILL), 0x7fe3a8, 1.0);
    for (x, width, _) in keycaps(312, HOTKEYS[PREFS.get().hot].0) {
        let cap = shape(x, 269, width, 25, R_KEY);
        canvas.fill(cap, 0xffffff, 0.16);
        canvas.border(cap, scaled(1), 0xffffff, 0.45);
        canvas.highlight(cap, -scaled(2), 0xffffff, 0.45);
    }
}

// The resting surface of each control shown on this page. Drawn here so that
// shadows are not clipped to the control's own window.
unsafe fn control_surfaces(canvas: &mut Canvas, page: usize) {
    let g = glass();
    for &(section, id, ..) in CONTROLS {
        if !visible(page, section, id) || IsWindowVisible(child(id)) == 0 {
            continue;
        }
        let (x, y, w, h) = placed(id);
        let pill = shape(x, y, w, h, R_PILL);
        match id {
            ADD | CLIP | EXCLUSIONS | SAVE_RULE | CHECK_UPDATE => {
                accent_tile(canvas, pill, (8, 18, -8));
            }
            MAP | IMPORT | EXPORT | REMOVE | COPY_PAIR | CONVERT | FORGET | MACRO_LINK
            | LICENSES | FOLDER | NEW_RULE | DELETE_RULE | RESET_RULE | SOURCE | DEST | HOTKEY | MACRO_KEY
            | TRAY_FILL..=TRAY_EDGE_LAST | TRAY_RESET..=TRAY_RESET_LAST => {
                chip(canvas, pill, g.edge);
            }
            METHOD_ROW..=LAST_METHOD_ROW | ENCODING_ROW..=LAST_ENCODING_ROW => {
                card_at(canvas, x, y, w, h);
            }
            METHOD_LINK | CODE_LINK | APPS_LINK => {
                card_at(canvas, x, y, w, h);
                accent_tile(canvas, shape(x + 19, y + 19, 44, 44, R_TILE), (8, 16, -8));
            }
            _ => {}
        }
    }
}

unsafe fn compose() -> Canvas {
    let g = glass();
    let page = PAGE.get();
    let canvas = &mut ground();

    // Caption logo, search, navigation and the current mode.
    accent_fill(canvas, shape(14, 11, 18, 18, 6));
    let search = shape(12, 44, 232, 40, R_PILL);
    cast(canvas, search, (14, 40, -18), g.shade);
    let edge = if GetFocus() == child(SEARCH) {
        (hex(palette().tint), 1.0)
    } else {
        (0xffffff, g.rim)
    };
    field(canvas, SEARCH, search, g.card, edge);
    for i in 0..PAGES.len() {
        if IsWindowVisible(child(NAV + i)) == 0 {
            continue;
        }
        let r = window_rect(child(NAV + i));
        let face = Shape::new(r.left, r.top, r.right, r.bottom, px(R_PILL));
        let tile = Shape::new(
            r.left + px(8),
            r.top + px(7),
            r.left + px(40),
            r.top + px(39),
            px(R_PILL),
        );
        if i == page {
            pane(canvas, face.inset(1.0));
            accent_tile(canvas, tile, (6, 14, -6));
        } else {
            canvas.fill(tile, 0xffffff, g.chip);
        }
    }
    card_at(canvas, 12, 704, 232, 60);
    accent_fill(canvas, shape(27, 717, 34, 34, 11));

    match page {
        0 => {
            overview_hero(canvas);
            card_at(canvas, 280, 606, 808, 118);
        }
        1 => {
            card_at(canvas, 692, 155, 396, 360);
            for i in 1..=5 {
                hairline(canvas, 693, 155 + i * 55, 394);
            }
            card_at(canvas, 280, 529, 808, 235);
            input_box(canvas, ABBR, 300, 585, 132, 36);
            input_box(canvas, VALUE, 442, 585, 521, 36);
            if PAIRS.with_borrow(|pairs| !pairs.is_empty()) {
                hairline(canvas, 300, 632, 649);
            }
        }
        2 => card_at(canvas, 692, 155, 396, 299),
        3 => {
            card_at(canvas, 280, 125, 808, 184);
            hairline(canvas, 281, 186, 806);
            hairline(canvas, 281, 247, 806);
            card_at(canvas, 280, 321, 808, 112);
            hairline(canvas, 281, 377, 806);
            card_at(canvas, 280, 445, 808, 236);
        }
        4 => {
            card_at(canvas, 280, 125, 808, 447);
            hairline(canvas, 281, 185, 806);
            card_at(canvas, 280, 584, 808, 57);
        }
        5 => {
            card_at(canvas, 280, 125, 808, 74);
            tray_box(canvas, 812, 141, 256);
            card_at(canvas, 280, 211, 808, 352);
            for i in 1..7 {
                hairline(canvas, 281, 211 + i * 50, 806);
            }
            card_at(canvas, 280, 574, 808, 62);
            card_at(canvas, 280, 648, 808, 112);
            hairline(canvas, 281, 704, 806);
        }
        6 => {
            card_at(canvas, 280, 125, 808, 142);
            accent_tile(canvas, shape(309, 154, 84, 84, 26), (14, 28, -12));
            card_at(canvas, 280, 279, 808, 160);
            hairline(canvas, 281, 333, 806);
            hairline(canvas, 281, 386, 806);
            card_at(canvas, 280, 451, 808, 112);
            hairline(canvas, 281, 507, 806);
        }
        7 => {
            card_at(canvas, 280, 125, 808, 112);
            hairline(canvas, 281, 181, 806);
            card_at(canvas, 280, 248, 808, 516);
            input_box(canvas, TYPO, 300, 320, 290, 36);
            input_box(canvas, FIX, 605, 320, 358, 36);
            input_box(canvas, RULE_SEARCH, 300, 396, 663, 36);
            hairline(canvas, 300, 443, 649);
        }
        _ => {}
    }
    if matches!(page, 0 | 2) {
        let y = SAMPLE_CARD + sample_drop();
        card_at(canvas, 280, y, 808, 170);
        input_box(canvas, EDIT, 305, y + 76, 348, 45);
    }
    control_surfaces(canvas, page);
    for (x, y, shortcut) in page_keys(page) {
        for (x, width, _) in keycaps(x, &shortcut) {
            keycap(canvas, x, y, width);
        }
    }
    std::mem::replace(canvas, Canvas::new(0, 0, 0, 0, 0))
}
unsafe fn with_backdrop<T>(read: impl FnOnce(&Canvas) -> T) -> T {
    if BACKDROP.with_borrow(Option::is_none) {
        let fresh = compose();
        BACKDROP.set(Some(fresh));
    }
    BACKDROP.with_borrow(|canvas| read(canvas.as_ref().expect("composed above")))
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
unsafe fn show_methods() {
    let custom = PAGE.get() == 1 && method_count() > 5;
    ShowWindow(
        child(LAST_METHOD_ROW),
        if custom { SW_SHOW } else { SW_HIDE },
    );
}
// The encoding page shows the same try-it box lower down.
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

fn icon_font(page: usize) -> usize {
    // The command key sign is not in the icon font.
    if page == 3 {
        17
    } else {
        4
    }
}

unsafe fn paint(dc: HDC) {
    with_backdrop(|canvas| blit(dc, canvas));
    let c = palette();
    let p = PREFS.get();
    let page = PAGE.get();
    let line = |x, y, w, h, s: &str, f, color| label(dc, rect(x, y, w, h), s, f, color, DT_LEFT);
    let middle =
        |x, y, w, h, s: &str, f, color| label(dc, rect(x, y, w, h), s, f, color, DT_CENTER);
    // A title over a description, as in every settings row.
    let row = |x, y, w, title: &str, note: &str| {
        line(x, y, w, 19, title, 8, c.ink);
        line(x, y + 19, w, 16, note, 9, c.muted);
    };

    middle(14, 11, 18, 18, "V", 18, WHITE);
    line(42, 11, 300, 18, "tKey — Bộ gõ Việt / Anh", 9, c.ink);
    line(27, 44, 20, 40, "\u{e721}", 16, c.muted);
    if (0..PAGES.len()).all(|i| IsWindowVisible(child(NAV + i)) == 0) && !text(SEARCH).is_empty() {
        line(26, 102, 206, 36, "Không tìm thấy cài đặt", 13, c.muted);
    }
    middle(27, 717, 34, 34, if p.enabled { "V" } else { "E" }, 7, WHITE);
    line(73, 718, 165, 17, mode(), 15, c.ink);
    line(
        73,
        735,
        165,
        16,
        &format!("{} · {}", method(), ENCODINGS[p.encoding]),
        9,
        c.muted,
    );

    line(280, 41, 700, 46, PAGES[page].0, 2, c.ink);
    line(280, 86, 808, 19, PAGES[page].1, 0, c.muted);
    match page {
        0 => {
            line(337, 150, 100, 26, "Đang hoạt động", 9, WHITE);
            line(312, 183, 440, 54, mode(), 10, WHITE);
            line(
                312,
                236,
                440,
                19,
                &format!("{} · {}", method(), ENCODINGS[p.encoding]),
                0,
                WHITE,
            );
            let mut end = 312;
            for (i, (x, width, key)) in keycaps(312, HOTKEYS[p.hot].0).into_iter().enumerate() {
                if i > 0 {
                    middle(x - 20, 269, 20, 24, "+", 13, WHITE);
                }
                middle(x, 269, width, 24, key, 14, WHITE);
                end = x + width;
            }
            line(end + 14, 269, 180, 24, "để chuyển nhanh", 13, WHITE);
            line(305, 625, 400, 19, "Phím tắt nhanh", 5, c.ink);
            for (x, title) in [
                (305, "Chuyển Việt / Anh"),
                (564, "Tìm cài đặt"),
                (824, "Thu gọn cửa sổ"),
            ] {
                line(x, 656, 239, 16, title, 9, c.muted);
            }
        }
        1 => {
            line(285, 126, 260, 19, "Chọn kiểu gõ", 5, c.ink);
            line(697, 126, 300, 19, "Tuỳ chọn", 5, c.ink);
            line(713, 452, 196, 20, "Phím gõ tắt", 8, c.ink);
            let hint = match p.macro_key {
                1 => "Khớp thì không gửi Enter",
                2 => "Nhấn rồi thả Shift riêng",
                _ => "Giữ dấu cách sau khi thay",
            };
            line(713, 475, 196, 18, hint, 9, c.muted);
            let count = PAIRS.with_borrow(Vec::len);
            let paused = PAUSED_PAIRS.get();
            let title = if PAIR_READ_ERROR.get() {
                "Lỗi đọc gõ tắt · Xuất để sao lưu".to_owned()
            } else if paused > 0 {
                format!("Gõ tắt ({count}) · {paused} mục tạm ngừng")
            } else {
                format!("Danh sách gõ tắt ({count})")
            };
            line(
                304,
                541,
                500,
                32,
                &title,
                5,
                c.ink,
            );
            if count == 0 && !PAIR_READ_ERROR.get() {
                line(304, 637, 540, 28, "Chưa có từ gõ tắt", 9, c.muted);
            }
        }
        2 => {
            line(285, 126, 260, 19, "Bảng mã đầu ra", 5, c.ink);
            let paused = PAUSED_PAIRS.get();
            if paused > 0 {
                line(
                    450, 126, 226, 19,
                    &format!("{paused} gõ tắt tạm ngừng"),
                    9, c.muted,
                );
            }
            line(697, 126, 300, 19, "Công cụ", 5, c.ink);
            line(717, 176, 346, 19, "Chuyển mã văn bản", 5, c.ink);
            line(
                717,
                198,
                346,
                17,
                "Chuyển nội dung sang bảng mã khác.",
                13,
                c.muted,
            );
            line(717, 232, 100, 16, "Từ", 9, c.muted);
            line(717, 298, 100, 16, "Sang", 9, c.muted);
            line(
                717,
                420,
                346,
                16,
                "Clipboard thành văn bản thuần; tệp lưu riêng.",
                9,
                c.muted,
            );
        }
        3 => {
            row(
                301,
                139,
                500,
                "Chuyển Việt / Anh",
                "Phím tắt chính, dùng ở mọi ứng dụng",
            );
            row(301, 200, 500, "Tìm cài đặt", "Trong cửa sổ tKey");
            row(
                301,
                261,
                500,
                "Thu gọn cửa sổ",
                "tKey tiếp tục chạy trong khay hệ thống",
            );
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
                line(301, 454 + i as i32 * 36, 550, 34, title, 8, c.ink);
            }
            if HOTKEYS[p.hot].1 == MODIFIERS_ONLY {
                line(285, 692, 802, 18, "Nhấn Ctrl và Shift, rồi thả cả hai. Nếu có thêm phím khác, tKey sẽ giữ nguyên chế độ.", 9, c.muted);
            }
        }
        4 => {
            let count = PRESETS.with_borrow(|apps| apps.len());
            let heading = format!("Ứng dụng đã chọn ({count})");
            line(301, 146, 500, 19, &heading, 5, c.ink);
            if count == 0 {
                middle(281, 320, 806, 22, "Chưa có ứng dụng nào", 5, c.ink);
                middle(
                    281,
                    346,
                    806,
                    20,
                    "Mọi ứng dụng đang theo tKey. Thêm ứng dụng để đặt Việt hay Anh riêng.",
                    13,
                    c.muted,
                );
            }
            line(
                285,
                652,
                800,
                18,
                "Ứng dụng khác theo tKey. Lựa chọn áp dụng khi chuyển vào; phím tắt vẫn đổi được tạm thời.",
                9,
                c.muted,
            );
        }
        5 => {
            row(
                301,
                145,
                480,
                "Giao diện",
                "Màu nhấn burgundy giữ nguyên ở cả hai chế độ",
            );
            row(
                368,
                658,
                400,
                "Biểu tượng khay · E",
                "Chữ E khi gõ nguyên văn, không có nền",
            );
            row(
                368,
                714,
                400,
                "Biểu tượng khay · V",
                "Chữ V khi gõ tiếng Việt, không có nền",
            );
        }
        6 => {
            middle(309, 154, 84, 84, "V", 6, WHITE);
            line(417, 158, 480, 32, "tKey", 19, c.ink);
            line(
                417,
                190,
                480,
                19,
                "Bộ gõ tiếng Việt / English cho Windows",
                0,
                c.muted,
            );
            let admin = if admin::active() {
                " · Quyền quản trị"
            } else {
                ""
            };
            line(
                417,
                217,
                480,
                17,
                &format!("Phiên bản {VERSION}{admin}"),
                13,
                c.muted,
            );
            row(
                301,
                289,
                680,
                "Giấy phép sử dụng",
                "GNU GPL v2+ · Kế thừa X-UniKey 1.0.4 của Phạm Kim Long",
            );
            let place = std::env::current_exe()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            row(301, 342, 640, "Vị trí ứng dụng", &place);
            row(301, 395, 760, "Cập nhật tKey", &updater::status());
        }
        7 => {
            let count = crate::writing::DATA.lines().count();
            line(
                301,
                264,
                760,
                19,
                &format!("Quy tắc riêng và từ điển ({count} mục có sẵn)"),
                5,
                c.ink,
            );
            line(
                301,
                289,
                765,
                17,
                "Nhập một hoặc hai từ. Quy tắc riêng được ưu tiên và lưu trên máy này.",
                13,
                c.muted,
            );
            line(
                301,
                366,
                760,
                18,
                "Chọn một dòng để sửa. Enter để lưu và bật tự sửa. Khôi phục để dùng lại mục gốc.",
                9,
                c.muted,
            );
        }
        _ => {}
    }
    for (x, y, shortcut) in page_keys(page) {
        for (i, (x, width, key)) in keycaps(x, &shortcut).into_iter().enumerate() {
            if i > 0 {
                middle(x - 20, y, 20, 24, "+", 9, c.muted);
            }
            middle(x, y, width, 24, key, 14, c.ink);
        }
    }
    if matches!(page, 0 | 2) {
        let y = SAMPLE_CARD + sample_drop();
        line(305, y + 21, 400, 19, "Gõ thử", 5, c.ink);
        let typed = format!("Bạn gõ ({})", method());
        line(305, y + 54, 340, 16, &typed, 9, c.muted);
        line(715, y + 54, 338, 16, "Kết quả", 9, c.muted);
        line(675, y + 76, 30, 45, "\u{e72a}", 4, c.tint);
        line(715, y + 76, 360, 44, &sample_result(), 11, c.tint);
        line(305, y + 133, 758, 16, sample_note(), 9, c.muted);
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

// Shows a composed control, with a ring when the keyboard put the focus on it.
unsafe fn present(item: &DRAWITEMSTRUCT, canvas: &mut Canvas, face: Shape) {
    if item.itemState & ODS_FOCUS != 0 && item.itemState & ODS_NOFOCUSRECT == 0 {
        canvas.border(
            face.inset(px(1) as f32),
            px(2) as f32,
            hex(palette().tint),
            1.0,
        );
    }
    blit(item.hDC, canvas);
}

unsafe fn draw(item: &DRAWITEMSTRUCT) {
    if item.CtlType == windows_sys::Win32::UI::Controls::ODT_LISTBOX {
        return draw_row(item);
    }
    let id = item.CtlID as usize;
    let dc = item.hDC;
    let r = item.rcItem;
    let c = palette();
    let g = glass();
    let p = PREFS.get();
    let pressed = item.itemState & ODS_SELECTED != 0;
    let center = |s: &str, font, color| label(dc, r, s, font, color, DT_CENTER);
    let line = |x, y, w, h, s: &str, f, color| label(dc, rect(x, y, w, h), s, f, color, DT_LEFT);
    let name = text(id);
    let at = window_rect(item.hwndItem);
    let mut canvas = with_backdrop(|whole| whole.crop(at.left, at.top, r.right, r.bottom));
    let face = |radius| {
        Shape::new(
            at.left,
            at.top,
            at.left + r.right,
            at.top + r.bottom,
            px(radius),
        )
    };
    // A part of this control, in logical coordinates from its corner.
    let part = |x: i32, y: i32, w: i32, h: i32, radius: i32| {
        Shape::new(
            at.left + px(x),
            at.top + px(y),
            at.left + px(x + w),
            at.top + px(y + h),
            px(radius),
        )
    };
    let (_, _, w, h) = placed(id);
    match id {
        NAV..=LAST_NAV => {
            let i = id - NAV;
            let active = i == PAGE.get();
            if pressed {
                canvas.fill(face(R_PILL), g.soft.0, g.soft.1);
            }
            present(item, &mut canvas, face(R_PILL));
            label(
                dc,
                rect(8, 7, 32, 32),
                PAGES[i].2,
                icon_font(i),
                if active { WHITE } else { c.muted },
                DT_CENTER,
            );
            line(52, 0, 176, 45, &name, if active { 5 } else { 8 }, c.ink);
        }
        VI | EN => {
            let active = p.enabled == (id == VI);
            if active || pressed {
                let color = if pressed { 0xf7dfe7 } else { 0xffffff };
                canvas.fill(face(R_PILL), color, 1.0);
            }
            present(item, &mut canvas, face(R_PILL));
            let color = if active || pressed {
                rgb(0x7a1536)
            } else {
                WHITE
            };
            let (key, title, font) = if id == VI {
                ("V", "Tiếng Việt", if active { 15 } else { 13 })
            } else {
                ("E", "English", if active { 15 } else { 13 })
            };
            label(dc, rect(0, 12, w, 26), key, 12, color, DT_CENTER);
            label(dc, rect(0, 39, w, 17), title, font, color, DT_CENTER);
        }
        METHOD_LINK | CODE_LINK | APPS_LINK => {
            let (i, title, desc) = match id {
                METHOD_LINK => (1, "Kiểu gõ", method().to_owned()),
                CODE_LINK => (2, "Bảng mã", ENCODINGS[p.encoding].to_owned()),
                _ => (
                    4,
                    "Theo ứng dụng",
                    format!("{} ứng dụng", PRESETS.with_borrow(|apps| apps.len())),
                ),
            };
            if pressed {
                canvas.border(face(R_CARD), scaled(1), hex(c.tint), 1.0);
            }
            present(item, &mut canvas, face(R_CARD));
            label(dc, rect(19, 19, 44, 44), PAGES[i].2, 4, WHITE, DT_CENTER);
            line(77, 23, 150, 16, title, 9, c.muted);
            line(77, 39, 154, 21, &desc, 1, c.ink);
            line(w - 34, 33, 20, 16, "\u{e76c}", 16, c.muted);
        }
        METHOD_ROW..=LAST_METHOD_ROW | ENCODING_ROW..=LAST_ENCODING_ROW => {
            let (active, example) = if id >= ENCODING_ROW {
                let i = id - ENCODING_ROW;
                (p.encoding == i, encoding_example(i))
            } else {
                let i = id - METHOD_ROW;
                (p.method == i, method_example(i))
            };
            if active {
                canvas.fill(face(R_CARD), g.soft.0, g.soft.1);
                canvas.border(face(R_CARD), scaled(2), hex(c.accent), 1.0);
            } else if pressed {
                canvas.fill(face(R_CARD), g.soft.0, g.soft.1);
            }
            canvas.border(
                part(19, 18, 20, 20, R_PILL),
                scaled(2),
                hex(if active { c.accent } else { c.ring }),
                1.0,
            );
            if active {
                canvas.fill(part(24, 23, 10, 10, R_PILL), hex(c.accent), 1.0);
            }
            present(item, &mut canvas, face(R_CARD));
            line(
                55,
                10,
                w - 150,
                19,
                &name,
                if active { 5 } else { 8 },
                c.ink,
            );
            line(55, 29, w - 150, 16, example, 9, c.muted);
            if active {
                label(
                    dc,
                    rect(w - 100, 0, 80, h),
                    "Đang dùng",
                    14,
                    c.tint,
                    DT_RIGHT,
                );
            }
        }
        SOUND | SPELL | RESTORE | REMEMBER | EXTENDED | CASE | EN_MACRO | PUNCT | MACRO_COPY | FREE | MODERN
        | EXPAND | CAPITALIZE | AUTOCORRECT | ADMIN | LOGIN | LOCATION | AUTO_CHECK | PRELOAD
        | COMPLETION => {
            let (active, note) = match id {
                SPELL => (p.spell, "Tắt để đặt dấu cả khi âm tiết chưa hợp lệ"),
                RESTORE => (
                    p.restore,
                    "Trả lại từ như windows khi nhấn Space hoặc dấu câu",
                ),
                SOUND => (
                    p.sound,
                    "Phát âm báo của Windows khi chuyển Việt / Anh, như UniKey",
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
                EXPAND => (p.expand, "Thay từ viết tắt khi nhấn phím đã chọn"),
                MACRO_COPY => (p.macro_copy, "Dùng clipboard. Không lưu mật khẩu thật trong từ điển."),
                CAPITALIZE => (
                    p.capitalize,
                    "Viết hoa chữ đầu tiên sau dấu chấm và khoảng trắng",
                ),
                AUTOCORRECT => (
                    p.autocorrect,
                    "Sửa lỗi phổ biến và áp dụng quy tắc riêng. Nhấn Backspace ngay để hoàn tác.",
                ),
                ADMIN => admin::setting(),
                COMPLETION => (
                    p.completion,
                    "Cho ô tự chọn sẵn phần gợi ý, như Excel. Chèn rồi xoá một ký tự tạm.",
                ),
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
            // The row is the button, but its card keeps one color: only the
            // switch answers, and the keyboard ring goes around it.
            let top = (h - 28) / 2;
            let track = part(w - 68, top, 48, 28, R_PILL);
            let along = switch_position(id, active);
            canvas.fill(track, hex(c.off), 1.0);
            accent_blend(&mut canvas, track, along);
            let mut knob = part(w - 64, top + 4, 20, 20, R_PILL);
            knob.left += px(20) as f32 * along;
            knob.right += px(20) as f32 * along;
            cast(&mut canvas, knob, (1, 3, 0), (0x000000, 0.3));
            canvas.fill(knob, 0xffffff, 1.0);
            present(item, &mut canvas, part(w - 72, top - 4, 56, 36, R_PILL));
            line(20, h / 2 - 17, w - 130, 19, &name, 8, c.ink);
            line(20, h / 2 + 2, w - 130, 16, note, 9, c.muted);
            let state = if active { "Bật" } else { "Tắt" };
            label(dc, rect(w - 110, 0, 26, h), state, 9, c.muted, DT_RIGHT);
        }
        TRAY_FILL..=TRAY_EDGE_LAST => {
            let edge = id >= TRAY_EDGE;
            let (fill, outline) = tray_look(id % 2 == 1);
            let shown = if edge { outline } else { Some(fill) };
            if pressed {
                canvas.fill(face(R_PILL), g.soft.0, g.soft.1);
            }
            // A square of the color in use, or an empty frame for no outline.
            let swatch = part(11, (h - 18) / 2, 18, 18, 5);
            match shown {
                Some(color) => {
                    canvas.fill(swatch, color, 1.0);
                    canvas.border(swatch, scaled(1), 0x808080, 0.5);
                }
                None => canvas.border(swatch, scaled(1), 0x808080, 0.8),
            }
            present(item, &mut canvas, face(R_PILL));
            line(38, 0, w - 42, h, if edge { "Viền" } else { "Chữ" }, 13, c.ink);
        }
        TRAY_RESET..=TRAY_RESET_LAST => {
            if pressed {
                canvas.fill(face(R_PILL), g.soft.0, g.soft.1);
            }
            present(item, &mut canvas, face(R_PILL));
            center("Mặc định", 13, c.ink);
        }
        TRAY_VIEW..=TRAY_VIEW_LAST => {
            // The icon as the taskbar will show it, on the taskbar's own color.
            let vietnamese = id == TRAY_VIEW_LAST;
            let light = taskbar_light();
            let tile = part(0, 0, w, h, 10);
            canvas.fill(tile, if light { 0xf3f3f3 } else { 0x202020 }, 1.0);
            canvas.border(tile, scaled(1), if light { 0xcccccc } else { 0x4a4a4a }, 1.0);
            let size = px(32) as usize;
            let (fill, edge) = tray_look(vietnamese);
            let pixels = crate::trayicon::bitmap(if vietnamese { "V" } else { "E" }, size, fill, edge);
            let (x0, y0) = ((canvas.width as usize - size) / 2, (canvas.height as usize - size) / 2);
            for y in 0..size {
                for x in 0..size {
                    let p = pixels[y * size + x];
                    if p >> 24 != 0 {
                        let at = (y0 + y) * canvas.width as usize + x0 + x;
                        canvas.pixels[at] = mix(canvas.pixels[at], p & 0xffffff, (p >> 24) as f32 / 255.0);
                    }
                }
            }
            present(item, &mut canvas, face(10));
        }
        HIDE | MINIMIZE => {
            let close = id == HIDE;
            if pressed && close {
                canvas.fill(face(0), 0xc42b1c, 1.0);
            } else if pressed {
                canvas.fill(face(0), g.soft.0, g.soft.1);
            }
            present(item, &mut canvas, face(0));
            center(
                if close { "\u{e8bb}" } else { "\u{e921}" },
                16,
                if close && pressed { WHITE } else { c.ink },
            );
        }
        ADD | CLIP | EXCLUSIONS | SAVE_RULE | CHECK_UPDATE => {
            if pressed {
                canvas.fill(face(R_PILL), 0x000000, 0.18);
            }
            present(item, &mut canvas, face(R_PILL));
            center(&name, 15, WHITE);
        }
        MAP | IMPORT | EXPORT | REMOVE | COPY_PAIR | CONVERT | FORGET | MACRO_LINK | LICENSES
        | FOLDER | NEW_RULE | DELETE_RULE | RESET_RULE => {
            if pressed {
                canvas.fill(face(R_PILL), g.soft.0, g.soft.1);
            }
            present(item, &mut canvas, face(R_PILL));
            center(&name, 13, c.ink);
        }
        AUTO | LIGHT | DARK => {
            let active = id - AUTO == THEME.get();
            let inner = face(R_PILL);
            if active {
                cast(&mut canvas, inner.inset(1.0), (1, 4, 0), (0x3c0019, 0.22));
                canvas.fill(inner.inset(1.0), g.chosen.0, g.chosen.1);
            } else if pressed {
                canvas.fill(inner, g.soft.0, g.soft.1);
            }
            present(item, &mut canvas, inner);
            if active {
                center(&name, 15, c.tint);
            } else {
                center(&name, 13, c.ink);
            }
        }
        SOURCE | DEST | HOTKEY | MACRO_KEY => {
            let selected = match id {
                SOURCE => ENCODINGS[FROM.get()],
                DEST => ENCODINGS[TO.get()],
                MACRO_KEY => MACRO_KEYS[p.macro_key],
                _ => HOTKEYS[p.hot].0,
            };
            if pressed {
                canvas.border(face(R_PILL), scaled(1), hex(c.tint), 1.0);
            }
            present(item, &mut canvas, face(R_PILL));
            line(16, 0, w - 56, h, selected, 13, c.ink);
            line(w - 34, 0, 22, h, "\u{e70d}", 16, c.muted);
        }
        SAMPLE_BUTTON => {
            if pressed {
                canvas.fill(face(R_PILL), g.soft.0, g.soft.1);
            }
            present(item, &mut canvas, face(R_PILL));
            let title = if SAMPLE.get() {
                "Xoá"
            } else {
                "Dùng ví dụ"
            };
            label(dc, rect(0, 0, w - 10, h), title, 15, c.tint, DT_RIGHT);
        }
        _ => {
            present(item, &mut canvas, face(R_PILL));
            center(&name, 13, c.ink);
        }
    }
}
