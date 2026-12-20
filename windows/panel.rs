// SPDX-License-Identifier: GPL-2.0-or-later
// Every card, box and tile of a page is composed once into a backdrop the size
// of the window. A control copies the part under it and draws on top, so edges
// and shadows match exactly and nothing is computed twice.
thread_local! {
    static THEME:Cell<usize>=const{Cell::new(0)};
    static IS_DARK:Cell<bool>=const{Cell::new(false)};
    static PAGE:Cell<usize>=const{Cell::new(0)};
    // The tab of the third page: 0 for shortcuts, 1 for spelling.
    static TAB:Cell<usize>=const{Cell::new(0)};
    // The convert dialog over the second page.
    static DIALOG:Cell<bool>=const{Cell::new(false)};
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
            rect(12, nav_top(i), 232, 46),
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
    let show = view() == 3 && PRESETS.with_borrow(|apps| !apps.is_empty());
    for id in [APP_LIST] {
        ShowWindow(child(id), if show { SW_SHOW } else { SW_HIDE });
    }
}
// Keep the try-it box unfocused: the design shows the example at rest.
unsafe fn focus_page() {
    SetFocus(child(NAV + PAGE.get()));
}
// What the content area shows: a page, the spelling tab, or the dialog.
fn view() -> usize {
    if DIALOG.get() {
        DIALOG_VIEW
    } else if PAGE.get() == 2 && TAB.get() == 1 {
        FIX_VIEW
    } else {
        PAGE.get()
    }
}
// Where each navigation button rests.
const NAV_TOPS: [i32; 6] = [94, 144, 194, 244, 294, 344];
fn nav_top(i: usize) -> i32 {
    NAV_TOPS[i]
}
unsafe fn go(page: usize) {
    if page != PAGE.get() || DIALOG.get() {
        leave_page();
    }
    DIALOG.set(false);
    PAGE.set(page);
    SetWindowTextW(child(SEARCH), w!(""));
    refresh();
    focus_page();
    redraw();
    UpdateWindow(WINDOW.get());
    reveal_page();
}
// Another tab of the same page, or the dialog opening and closing.
unsafe fn change_view(tab: usize, dialog: bool) {
    if tab == TAB.get() && dialog == DIALOG.get() {
        return;
    }
    leave_page();
    TAB.set(tab);
    DIALOG.set(dialog);
    refresh();
    if dialog {
        SetFocus(child(SOURCE));
    } else {
        focus_page();
    }
    redraw();
    UpdateWindow(WINDOW.get());
    reveal_page();
}
// Hold painting while controls move, then show the finished view at once.
unsafe fn refresh() {
    let shown = IsWindowVisible(WINDOW.get()) != 0;
    if shown {
        SendMessageW(WINDOW.get(), WM_SETREDRAW, 0, 0);
    }
    still();
    filter_nav();
    let now = view();
    for &(section, id, ..) in CONTROLS {
        if section != ALL {
            ShowWindow(
                child(id),
                if visible(now, section, id) {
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
}
unsafe fn filter_nav() -> Option<usize> {
    let query = fold(text(SEARCH).trim());
    let mut first = None;
    let mut y = NAV_TOPS[0];
    for i in 0..PAGES.len() {
        let (name, sub, _, tags) = PAGES[i];
        let button = child(NAV + i);
        if query.is_empty() || fold(&format!("{name} {sub} {tags}")).contains(&query) {
            first.get_or_insert(i);
            // A search lists what it found; no headings between.
            let top = if query.is_empty() { nav_top(i) } else { y };
            SetWindowPos(
                button,
                null_mut(),
                px(12),
                px(top),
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
        VK_ESCAPE if DIALOG.get() => change_view(TAB.get(), false),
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
fn custom_drop() -> i32 {
    if view() == 1 && method_count() > 5 {
        CUSTOM_DROP
    } else {
        0
    }
}
fn placed(id: usize) -> (i32, i32, i32, i32) {
    CONTROLS
        .iter()
        .find(|entry| entry.1 == id)
        .map_or((0, 0, 0, 0), |&(_, _, _, x, y, w, h)| {
            bounds(view(), id, (x, y, w, h), custom_drop())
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
// The key hints of a view: left edge, top and shortcut.
fn page_keys(view: usize) -> Vec<(i32, i32, String)> {
    let hot = HOTKEYS[PREFS.get().hot].0;
    match view {
        0 => [(429, hot), (598, "Shift + F8"), (766, "Shift + F9")]
            .map(|(x, keys)| (x, 598, keys.to_owned()))
            .to_vec(),
        4 => {
            let right = 1067;
            let mut keys = vec![
                (keys_from(right, "Ctrl + F"), 597, "Ctrl + F".to_owned()),
                (keys_from(right, "Esc"), 639, "Esc".to_owned()),
            ];
            keys.extend((0..6).map(|i| {
                let shortcut = format!("Shift + F{}", 5 + i);
                (keys_from(right, &shortcut), 272 + i * 47, shortcut)
            }));
            keys
        }
        DIALOG_VIEW => vec![(453, 510, "Shift + F7".to_owned())],
        _ => Vec::new(),
    }
}

// The banner and the glass tray holding the two mode buttons.
fn overview_hero(canvas: &mut Canvas) {
    let banner = shape(280, 119, 808, 193, R_HERO);
    cast(canvas, banner, (22, 44, -22), (0x6e0f32, 0.8));
    canvas.paint(banner, 1.0, hero(banner, px(96) as f32 / 96.0));
    let tray = shape(792, 175, 264, 80, R_PILL);
    canvas.fill(tray, 0xffffff, 0.14);
    canvas.border(tray, scaled(1), 0xffffff, 0.3);
    // The status pill and the key hints are glass on the banner.
    canvas.fill(shape(312, 144, 126, 26, R_PILL), 0xffffff, 0.16);
    canvas.fill(shape(324, 153, 7, 7, R_PILL), 0x7fe3a8, 1.0);
    for (x, width, _) in keycaps(312, HOTKEYS[PREFS.get().hot].0) {
        let cap = shape(x, 263, width, 25, R_KEY);
        canvas.fill(cap, 0xffffff, 0.16);
        canvas.border(cap, scaled(1), 0xffffff, 0.45);
        canvas.highlight(cap, -scaled(2), 0xffffff, 0.45);
    }
}

// The resting surface of each control shown in this view. Drawn here so that
// shadows are not clipped to the control's own window.
unsafe fn control_surfaces(canvas: &mut Canvas, view: usize) {
    let g = glass();
    for &(section, id, ..) in CONTROLS {
        if !visible(view, section, id) || IsWindowVisible(child(id)) == 0 {
            continue;
        }
        let (x, y, w, h) = placed(id);
        let pill = shape(x, y, w, h, R_PILL);
        match id {
            ADD | CLIP | EXCLUSIONS | SAVE_RULE | CHECK_UPDATE => {
                accent_tile(canvas, pill, (8, 18, -8));
            }
            MAP | IMPORT | EXPORT | CONVERT | FORGET | LICENSES | FOLDER
            | RESET_RULE | SOURCE | DEST | HOTKEY | MACRO_KEY
            | ALL_KEYS | CONVERT_OPEN | TRAY_FILL..=TRAY_EDGE_LAST
            | TRAY_RESET..=TRAY_RESET_LAST => {
                chip(canvas, pill, g.edge);
            }
            METHOD_LINK | MACRO_LINK | APPS_LINK => {
                card_at(canvas, x, y, w, h);
                accent_tile(canvas, shape(x + 19, y + 17, 44, 44, R_TILE), (8, 16, -8));
            }
            _ => {}
        }
    }
}
// A flat tray holding a row of exclusive choices.
fn tray_at(canvas: &mut Canvas, x: i32, y: i32, w: i32, h: i32) {
    chip(canvas, shape(x, y, w, h, R_PILL), glass().line);
}

unsafe fn compose() -> Canvas {
    let g = glass();
    let page = PAGE.get();
    let now = view();
    let drop = custom_drop();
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

    match now {
        0 => {
            overview_hero(canvas);
            card_at(canvas, 280, 414, 808, 133);
            input_box(canvas, EDIT, 305, 486, 348, 42);
            card_at(canvas, 280, 559, 808, 81);
        }
        1 => {
            card_at(canvas, 280, 119, 398, 325 + drop);
            card_at(canvas, 690, 119, 398, 325 + drop);
            card_at(canvas, 280, 487 + drop, 808, 123);
            hairline(canvas, 281, 548 + drop, 806);
            canvas.fill(shape(684, 488 + drop, 1, 121, 0), g.line.0, g.line.1);
            card_at(canvas, 280, 622 + drop, 808, 63);
            input_box(canvas, EDIT, 373, 634 + drop, 336, 37);
        }
        2 => {
            tray_at(canvas, 280, 119, 242, 46);
            card_at(canvas, 280, 177, 434, 312);
            input_box(canvas, ABBR, 301, 234, 104, 38);
            input_box(canvas, VALUE, 413, 234, 220, 38);
            if PAIRS.with_borrow(|pairs| !pairs.is_empty()) {
                hairline(canvas, 301, 282, 398);
            }
            card_at(canvas, 726, 177, 362, 355);
            for y in [237, 296, 355, 414, 473] {
                hairline(canvas, 727, y, 360);
            }
        }
        FIX_VIEW => {
            tray_at(canvas, 280, 119, 242, 46);
            card_at(canvas, 280, 177, 808, 119);
            hairline(canvas, 281, 237, 806);
            card_at(canvas, 280, 308, 808, 119);
            input_box(canvas, TYPO, 301, 372, 300, 38);
            input_box(canvas, FIX, 640, 372, 300, 38);
            card_at(canvas, 280, 439, 808, 329);
            input_box(canvas, RULE_SEARCH, 526, 452, 340, 36);
            hairline(canvas, 281, 499, 806);
            hairline(canvas, 281, 742, 806);
        }
        3 => {
            card_at(canvas, 280, 119, 808, 353);
            hairline(canvas, 281, 414, 806);
            card_at(canvas, 280, 515, 808, 178);
            hairline(canvas, 281, 575, 806);
            hairline(canvas, 281, 634, 806);
        }
        4 => {
            card_at(canvas, 280, 119, 808, 66);
            card_at(canvas, 280, 197, 808, 346);
            hairline(canvas, 281, 257, 806);
            card_at(canvas, 280, 555, 808, 118);
        }
        5 => {
            card_at(canvas, 280, 146, 396, 221);
            tray_at(canvas, 299, 190, 360, 44);
            hairline(canvas, 281, 247, 394);
            hairline(canvas, 281, 306, 394);
            card_at(canvas, 280, 412, 396, 219);
            hairline(canvas, 281, 521, 394);
            card_at(canvas, 692, 146, 396, 221);
            hairline(canvas, 693, 211, 394);
            hairline(canvas, 693, 276, 394);
            card_at(canvas, 692, 412, 396, 219);
            accent_tile(canvas, shape(711, 437, 56, 56, 18), (10, 22, -10));
            hairline(canvas, 693, 515, 394);
            hairline(canvas, 693, 573, 394);
        }
        DIALOG_VIEW => {
            // The page stays behind as bare glass; the dialog sits on top.
            let dialog = shape(428, 263, 520, 295, R_CARD);
            cast(canvas, dialog, (24, 60, -16), g.shade);
            canvas.glass(dialog, 0xffffff, if IS_DARK.get() { 0.14 } else { 0.8 }, 1.7);
            rim(canvas, dialog);
        }
        _ => {}
    }
    control_surfaces(canvas, now);
    for (x, y, shortcut) in page_keys(now) {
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
unsafe fn show_methods() {
    let custom = view() == 1 && method_count() > 5;
    ShowWindow(
        child(LAST_METHOD_ROW),
        if custom { SW_SHOW } else { SW_HIDE },
    );
    place_sample();
}
// The try-it box sits in a different place on the overview and typing pages.
unsafe fn place_sample() {
    for id in [EDIT, SAMPLE_BUTTON, SPELL, MODERN, FREE, RESTORE] {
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
    if page == 4 {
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
    let now = view();
    let drop = custom_drop();
    let line = |x, y, w, h, s: &str, f, color| label(dc, rect(x, y, w, h), s, f, color, DT_LEFT);
    let middle =
        |x, y, w, h, s: &str, f, color| label(dc, rect(x, y, w, h), s, f, color, DT_CENTER);
    let right =
        |x, y, w, h, s: &str, f, color| label(dc, rect(x, y, w, h), s, f, color, DT_RIGHT);
    // A title over a description, as in every settings row.
    let row = |x, y, w, title: &str, note: &str| {
        line(x, y, w, 19, title, 8, c.ink);
        line(x, y + 19, w, 16, note, 9, c.muted);
    };

    middle(14, 11, 18, 18, "V", 18, WHITE);
    line(42, 11, 300, 18, "tKey — Bộ gõ Việt / Anh", 9, c.ink);
    line(27, 44, 20, 40, "\u{e721}", 16, c.muted);
    let searching = !text(SEARCH).is_empty();
    if (0..PAGES.len()).all(|i| IsWindowVisible(child(NAV + i)) == 0) && searching {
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

    line(280, 43, 700, 40, PAGES[page].0, 11, c.ink);
    line(280, 84, 808, 19, PAGES[page].1, 0, c.muted);
    let count = PAIRS.with_borrow(Vec::len);
    match now {
        0 => {
            line(337, 144, 100, 26, "Đang hoạt động", 9, WHITE);
            line(312, 177, 440, 54, mode(), 10, WHITE);
            line(
                312,
                230,
                440,
                19,
                &format!("{} · {}", method(), ENCODINGS[p.encoding]),
                0,
                WHITE,
            );
            let mut end = 312;
            for (i, (x, width, key)) in keycaps(312, HOTKEYS[p.hot].0).into_iter().enumerate() {
                if i > 0 {
                    middle(x - 20, 263, 20, 24, "+", 13, WHITE);
                }
                middle(x, 263, width, 24, key, 14, WHITE);
                end = x + width;
            }
            line(end + 14, 263, 180, 24, "để chuyển nhanh", 13, WHITE);
            let words = [(305, "Gõ thử")];
            for (x, title) in words {
                line(x, 433, 70, 19, title, 5, c.ink);
            }
            line(380, 433, 540, 19, sample_note(), 9, c.muted);
            line(305, 464, 340, 16, &format!("Bạn gõ ({})", method()), 9, c.muted);
            line(715, 464, 338, 16, "Kết quả", 9, c.muted);
            line(675, 486, 30, 42, "\u{e72a}", 4, c.tint);
            line(715, 486, 360, 42, &sample_result(), 11, c.tint);
            line(305, 590, 100, 19, "Phím hay dùng", 5, c.ink);
            for (x, title) in [
                (429, "Chuyển Việt / Anh"),
                (598, "Khôi phục từ đang gõ"),
                (766, "Bỏ qua phím kế tiếp"),
            ] {
                line(x, 576, 149, 16, title, 9, c.muted);
            }
        }
        1 => {
            line(299, 138, 200, 19, "Kiểu gõ", 5, c.ink);
            line(709, 138, 200, 19, "Bảng mã đầu ra", 5, c.ink);
            line(284, 460 + drop, 800, 19, "Đặt dấu và âm tiết", 5, c.ink);
            line(301, 643 + drop, 70, 19, "Gõ thử", 5, c.ink);
            line(722, 634 + drop, 30, 37, "\u{e72a}", 4, c.tint);
            line(761, 634 + drop, 310, 37, &sample_result(), 19, c.tint);
        }
        2 | FIX_VIEW => {
            let hint = if now == 2 {
                "Gõ tắt: bạn tự đặt viết tắt, ví dụ bk thành bách khoa."
            } else {
                "Tự sửa lỗi: tKey sửa lỗi gõ phổ biến theo từ điển và quy tắc riêng."
            };
            right(540, 134, 548, 16, hint, 9, c.muted);
        }
        3 => {
            let apps = PRESETS.with_borrow(|apps| apps.len());
            let heading = format!("Chế độ riêng cho từng ứng dụng ({apps})");
            line(301, 140, 460, 19, &heading, 5, c.ink);
            if apps == 0 {
                middle(281, 240, 806, 22, "Chưa có ứng dụng nào", 5, c.ink);
                middle(
                    281,
                    266,
                    806,
                    20,
                    "Thêm ứng dụng để chọn Việt, Anh hoặc Game Mode.",
                    13,
                    c.muted,
                );
            }
            line(
                301,
                364,
                780,
                17,
                "Theo tKey: dùng chế độ chung. Game Auto: tự nhận ô nhập.",
                9,
                c.muted,
            );
            line(
                301,
                382,
                780,
                17,
                "Game Enter hoặc Game T: mở chat bằng phím tương ứng, Enter hoặc Esc để đóng chat.",
                9,
                c.muted,
            );
            line(284, 488, 800, 19, "Tương thích", 5, c.ink);
        }
        4 => {
            let note = if HOTKEYS[p.hot].1 == MODIFIERS_ONLY {
                "Phím chính, dùng ở mọi ứng dụng. Nhấn rồi thả cả hai phím."
            } else {
                "Phím chính, dùng ở mọi ứng dụng."
            };
            row(299, 135, 606, "Chuyển Việt / Anh", note);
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
                line(301, 275 + i as i32 * 47, 550, 19, title, 8, c.ink);
            }
            line(301, 567, 300, 16, "Trong cửa sổ tKey", 14, c.muted);
            line(301, 600, 400, 19, "Tìm cài đặt", 8, c.ink);
            line(301, 642, 600, 19, "Thu gọn cửa sổ, tKey vẫn chạy ở khay hệ thống", 8, c.ink);
        }
        5 => {
            line(284, 119, 390, 19, "Giao diện và khởi động", 5, c.ink);
            line(299, 161, 360, 19, "Màu giao diện", 8, c.ink);
            line(284, 385, 390, 19, "Biểu tượng khay hệ thống", 5, c.ink);
            row(351, 428, 310, "Biểu tượng khay · E", "Khi gõ nguyên văn");
            row(351, 537, 310, "Biểu tượng khay · V", "Khi gõ tiếng Việt");
            line(696, 119, 390, 19, "Cập nhật", 5, c.ink);
            line(711, 306, 206, 32, &updater::status(), 9, c.muted);
            line(696, 385, 390, 19, "Về tKey", 5, c.ink);
            middle(711, 437, 56, 56, "V", 12, WHITE);
            line(781, 438, 290, 22, "tKey", 1, c.ink);
            line(781, 460, 290, 16, "Bộ gõ tiếng Việt / English cho Windows", 9, c.muted);
            let admin = if admin::active() {
                " · Quyền quản trị"
            } else {
                ""
            };
            line(781, 476, 290, 16, &format!("Phiên bản {VERSION}{admin}"), 9, c.muted);
            line(711, 528, 298, 19, "Giấy phép sử dụng", 8, c.ink);
            line(711, 547, 298, 16, "GNU GPL v2+, kế thừa X-UniKey 1.0.4", 9, c.muted);
            line(711, 585, 257, 19, "Vị trí ứng dụng", 8, c.ink);
            line(711, 604, 257, 16, "Mở thư mục chứa tKey.exe", 9, c.muted);
        }
        DIALOG_VIEW => {
            line(453, 286, 426, 24, "Chuyển mã văn bản", 7, c.ink);
            line(
                453,
                312,
                470,
                34,
                "Đổi nội dung sang bảng mã khác, không ảnh hưởng đến cách bạn đang gõ.",
                13,
                c.muted,
            );
            line(453, 366, 213, 16, "Từ", 9, c.muted);
            line(710, 366, 213, 16, "Sang", 9, c.muted);
            middle(672, 388, 34, 38, "\u{e72a}", 4, c.tint);
            line(
                453,
                494,
                470,
                16,
                "Clipboard thành văn bản thuần; tệp lưu riêng. Mở nhanh bằng",
                9,
                c.muted,
            );
        }
        _ => {}
    }
    // Headings that belong to the lists of the macro and spelling views.
    if now == 2 {
        let paused = PAUSED_PAIRS.get();
        let title = if PAIR_READ_ERROR.get() {
            "Lỗi đọc gõ tắt · Xuất để sao lưu".to_owned()
        } else if paused > 0 {
            format!("Gõ tắt ({count}) · {paused} mục tạm ngừng")
        } else {
            format!("Danh sách gõ tắt ({count})")
        };
        line(301, 197, 250, 19, &title, 5, c.ink);
        if count == 0 && !PAIR_READ_ERROR.get() {
            line(304, 300, 280, 28, "Chưa có từ gõ tắt", 9, c.muted);
        }
        line(745, 249, 214, 19, "Kích hoạt bằng phím", 8, c.ink);
        let hint = match p.macro_key {
            1 => "Khớp thì không gửi Enter",
            2 => "Nhấn rồi thả Shift riêng",
            _ => "Giữ dấu cách sau khi thay",
        };
        line(745, 268, 214, 16, hint, 9, c.muted);
    }
    if now == FIX_VIEW {
        let total = crate::writing::DATA.lines().count();
        let mine = RULES.with_borrow(|rules| rules.iter().filter(|(k, _)| builtin(k).is_none()).count());
        line(301, 323, 700, 19, "Thêm quy tắc riêng", 5, c.ink);
        line(
            301,
            344,
            760,
            16,
            "Khi bạn gõ chữ bên trái, tKey đổi thành chữ bên phải. Dùng cho lỗi hay gặp của riêng bạn.",
            9,
            c.muted,
        );
        middle(601, 372, 39, 38, "\u{e72a}", 4, c.muted);
        line(301, 461, 60, 19, "Từ điển", 5, c.ink);
        line(
            353,
            463,
            170,
            16,
            &format!("· {total} mục có sẵn, {mine} của bạn"),
            9,
            c.muted,
        );
        line(536, 461, 24, 20, "\u{e721}", 16, c.muted);
        line(
            301,
            750,
            780,
            16,
            "Quy tắc có sẵn chỉ bật hoặc tắt được. Quy tắc của bạn có thể sửa hoặc xoá.",
            9,
            c.muted,
        );
    }
    for (x, y, shortcut) in page_keys(now) {
        for (i, (x, width, key)) in keycaps(x, &shortcut).into_iter().enumerate() {
            if i > 0 {
                middle(x - 20, y, 20, 24, "+", 9, c.muted);
            }
            middle(x, y, width, 24, key, 14, c.ink);
        }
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
        METHOD_LINK | MACRO_LINK | APPS_LINK => {
            let (i, title, desc) = match id {
                METHOD_LINK => (1, "Cách gõ", format!("{} · {}", method(), ENCODINGS[p.encoding])),
                MACRO_LINK => (
                    2,
                    "Gõ tắt và sửa lỗi",
                    format!("{} gõ tắt", PAIRS.with_borrow(Vec::len)),
                ),
                _ => (
                    3,
                    "Ứng dụng",
                    format!("{} ứng dụng riêng", PRESETS.with_borrow(|apps| apps.len())),
                ),
            };
            if pressed {
                canvas.border(face(R_CARD), scaled(1), hex(c.tint), 1.0);
            }
            present(item, &mut canvas, face(R_CARD));
            label(dc, rect(17, 17, 44, 44), PAGES[i].2, icon_font(i), WHITE, DT_CENTER);
            line(77, 21, 170, 16, title, 9, c.muted);
            line(77, 37, 176, 21, &desc, 15, c.ink);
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
                    "Phát âm báo của Windows khi chuyển Việt / Anh",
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
                MACRO_COPY => (p.macro_copy, "Dùng clipboard, không lưu mật khẩu thật"),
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
            line(20, h / 2 - 17, w - 100, 19, &name, 8, c.ink);
            line(20, h / 2 + 2, w - 100, 16, note, 9, c.muted);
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
            line(38, 0, w - 42, h, if edge { "Màu viền" } else { "Màu chữ" }, 13, c.ink);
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
        DIALOG_CLOSE => {
            if pressed {
                canvas.fill(face(R_PILL), g.soft.0, g.soft.1);
            }
            present(item, &mut canvas, face(R_PILL));
            center("\u{e711}", 16, c.ink);
        }
        TAB_MACRO | TAB_FIX => {
            let active = (id == TAB_FIX) == (TAB.get() == 1);
            let inner = face(R_PILL);
            if active {
                cast(&mut canvas, inner.inset(1.0), (1, 4, 0), (0x3c0019, 0.22));
                canvas.fill(inner.inset(1.0), g.chosen.0, g.chosen.1);
            } else if pressed {
                canvas.fill(inner, g.soft.0, g.soft.1);
            }
            present(item, &mut canvas, inner);
            center(&name, if active { 15 } else { 13 }, if active { c.tint } else { c.ink });
        }
        MAP | IMPORT | EXPORT | CONVERT | FORGET | LICENSES | FOLDER | RESET_RULE | ALL_KEYS
        | CONVERT_OPEN => {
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
