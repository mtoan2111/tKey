// SPDX-License-Identifier: GPL-2.0-or-later
// The three list boxes, drawn as rows on their glass card. They stay native
// list boxes, so selection, keyboard and screen readers work as before.

thread_local! {
    static THUMB_DRAG:Cell<HWND>=const{Cell::new(null_mut())};
    // Wheel movement not yet worth a whole row, as touchpads send it.
    static WHEEL:Cell<i32>=const{Cell::new(0)};
}

// The strip on the right of a list that holds the scroll thumb.
const THUMB_STRIP: i32 = 14;

fn row_height(id: usize) -> i32 {
    match id {
        APP_LIST => 53,
        LIST => 51,
        RULE_LIST => 47,
        _ => 36,
    }
}

// The buttons a row carries itself, in the macro and dictionary lists.
#[derive(Clone, Copy, PartialEq)]
enum Tool {
    Copy,
    Edit,
    Delete,
    Switch,
}
// Kind of a dictionary row: the word after the dot of its text.
fn row_kind(text: &str) -> &str {
    text.rsplit_once('·').map_or("", |(_, kind)| kind.trim())
}
// Each button as kind, left, top, width and height in logical pixels from the
// left of its row. `wide` is the width of the list.
fn row_tools(id: usize, wide: i32, kind: &str) -> Vec<(Tool, i32, i32, i32, i32)> {
    if id == LIST {
        let delete = wide - THUMB_STRIP - 4 - 34;
        let mut tools = vec![(Tool::Edit, delete - 46, 8, 34, 34), (Tool::Delete, delete, 8, 34, 34)];
        if PREFS.get().macro_copy {
            tools.insert(0, (Tool::Copy, delete - 92, 8, 34, 34));
        }
        tools
    } else if kind == "Riêng" {
        vec![
            (Tool::Edit, wide - 99, 6, 34, 34),
            (Tool::Delete, wide - 63, 6, 34, 34),
        ]
    } else {
        vec![(Tool::Switch, wide - 69, 11, 40, 24)]
    }
}
// The button under a point of the macro or dictionary list, with its row.
unsafe fn tool_at(list: HWND, id: usize, x: i32, y: i32) -> Option<(usize, Tool)> {
    let (count, _, top) = list_extent(list);
    let row = SendMessageW(list, LB_GETITEMHEIGHT, 0, 0).max(1) as i32;
    let index = top + y / row;
    if y < 0 || index >= count {
        return None;
    }
    let mut area: RECT = zeroed();
    GetClientRect(list, &mut area);
    let wide = area.right * 96 / px(96).max(1);
    let text = item_text(list, index as u32);
    let (lx, ly) = (x * 96 / px(96).max(1), (y % row) * 96 / px(96).max(1));
    row_tools(id, wide, row_kind(&text))
        .into_iter()
        .find(|&(_, left, top, w, h)| (left..left + w).contains(&lx) && (top..top + h).contains(&ly))
        .map(|(tool, ..)| (index as usize, tool))
}

unsafe fn setup_list(id: usize, bounds: RECT) {
    control(
        id,
        w!("LISTBOX"),
        "",
        (LBS_NOTIFY | LBS_NOINTEGRALHEIGHT | LBS_OWNERDRAWFIXED | LBS_HASSTRINGS) as u32,
        bounds,
    );
    let list = child(id);
    let row = px(row_height(id));
    SendMessageW(list, LB_SETITEMHEIGHT, 0, row as isize);
    let rows = (bounds.bottom - bounds.top) / row;
    SetWindowPos(
        list,
        null_mut(),
        0,
        0,
        bounds.right - bounds.left,
        rows * row,
        SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
    );
    SetWindowSubclass(list, Some(list_proc), id, 0);
}

const APP_MODES: [(AppMode, &str); 6] = [
    (AppMode::Language(true), "Tiếng Việt"),
    (AppMode::Language(false), "Tiếng Anh"),
    (AppMode::Follow, "Theo tKey"),
    (AppMode::Game(crate::game::AUTO), "Game Auto"),
    (AppMode::Game(crate::game::ENTER), "Game Enter"),
    (AppMode::Game(crate::game::T), "Game T"),
];
// The label showing an application's mode; it opens the list of modes.
const SELECT_WIDTH: i32 = 148;
const SELECT_HEIGHT: i32 = 34;
// What each mode says about itself in the list, beside its name.
const MODE_NOTES: [&str; 6] = [
    "",
    "",
    "Dùng chế độ chung của tKey",
    "Tự nhận ô nhập chữ",
    "Mở chat bằng Enter, đóng bằng Enter hoặc Esc",
    "Mở chat bằng phím T, đóng bằng Enter hoặc Esc",
];
// The × after the choices, and the space before it.
const REMOVE_SIZE: i32 = 30;
const REMOVE_GAP: i32 = 10;

fn mode_name(mode: AppMode) -> &'static str {
    APP_MODES
        .iter()
        .find(|choice| choice.0 == mode)
        .map_or("", |choice| choice.1)
}
// Where the choices start, in logical pixels from the left of a row.
fn choices_left(width: i32) -> i32 {
    width * 96 / px(96).max(1) - THUMB_STRIP - 12 - REMOVE_SIZE - REMOVE_GAP - SELECT_WIDTH
}
enum Hit {
    Mode,
    Remove,
}
// The row of the application list under a point, and what is there.
unsafe fn row_hit(list: HWND, x: i32, y: i32) -> Option<(usize, Hit)> {
    let mut area: RECT = zeroed();
    GetClientRect(list, &mut area);
    let along = x - px(choices_left(area.right));
    let (count, _, top) = list_extent(list);
    let row = SendMessageW(list, LB_GETITEMHEIGHT, 0, 0).max(1) as i32;
    let index = top + y / row;
    if along < 0 || y < 0 || index >= count {
        return None;
    }
    let remove = px(SELECT_WIDTH + REMOVE_GAP);
    let hit = if along < px(SELECT_WIDTH) {
        Hit::Mode
    } else if (remove..remove + px(REMOVE_SIZE)).contains(&along) {
        Hit::Remove
    } else {
        return None;
    };
    Some((index as usize, hit))
}
// Opens the list of modes under the label of a row and applies the choice.
unsafe fn choose_mode(list: HWND, index: usize) {
    let Some(mode) = PRESETS.with_borrow(|apps| apps.values().nth(index).copied()) else {
        return;
    };
    let (_, _, top) = list_extent(list);
    let row = SendMessageW(list, LB_GETITEMHEIGHT, 0, 0).max(1) as i32;
    let mut area: RECT = zeroed();
    GetClientRect(list, &mut area);
    let mut at: RECT = zeroed();
    GetWindowRect(list, &mut at);
    let left = at.left + px(choices_left(area.right));
    let up = at.top + (index as i32 - top) * row + (row - px(SELECT_HEIGHT)) / 2;
    let anchor = RECT {
        left,
        top: up,
        right: left + px(SELECT_WIDTH),
        bottom: up + px(SELECT_HEIGHT),
    };
    let mut entries = vec![Entry::Header("NGÔN NGỮ")];
    for (i, (_, name)) in APP_MODES.iter().enumerate() {
        if i == 3 {
            entries.push(Entry::Separator);
            entries.push(Entry::Header("GAME"));
        }
        entries.push(if MODE_NOTES[i].is_empty() {
            Entry::Item(name.to_string())
        } else {
            Entry::Detailed(name.to_string(), MODE_NOTES[i])
        });
    }
    // Entries and modes line up except for the headings and the separator.
    let place = |i: usize| i + 1 + (i >= 3) as usize * 2;
    let current = APP_MODES.iter().position(|c| c.0 == mode).unwrap_or(2);
    SetFocus(list);
    SendMessageW(list, LB_SETCURSEL, index, 0);
    InvalidateRect(list, null(), 1);
    let Some(chosen) = dropdown_at(anchor, &entries, Some(place(current))) else {
        return;
    };
    if let Some(i) = (0..APP_MODES.len()).find(|&i| place(i) == chosen) {
        set_preset(index, APP_MODES[i].0);
    }
}

// Rows in the list, rows that fit and the first one shown.
unsafe fn list_extent(list: HWND) -> (i32, i32, i32) {
    let mut area: RECT = zeroed();
    GetClientRect(list, &mut area);
    let ask = |message| SendMessageW(list, message, 0, 0) as i32;
    let row = ask(LB_GETITEMHEIGHT).max(1);
    (ask(LB_GETCOUNT), area.bottom / row, ask(LB_GETTOPINDEX))
}
// Top and height of the scroll thumb, when there is more than fits.
unsafe fn thumb(list: HWND) -> Option<(i32, i32)> {
    let (count, fit, top) = list_extent(list);
    if count <= fit {
        return None;
    }
    let mut area: RECT = zeroed();
    GetClientRect(list, &mut area);
    let room = area.bottom - px(8);
    let height = (room * fit / count).max(px(28)).min(room);
    Some((px(4) + (room - height) * top / (count - fit), height))
}
unsafe fn scroll_list(list: HWND, top: i32) {
    let (count, fit, _) = list_extent(list);
    let top = top.clamp(0, (count - fit).max(0));
    SendMessageW(list, LB_SETTOPINDEX, top as usize, 0);
}
unsafe fn drag_thumb(list: HWND, y: i32) {
    let Some((_, height)) = thumb(list) else {
        return;
    };
    let mut area: RECT = zeroed();
    GetClientRect(list, &mut area);
    let (count, fit, _) = list_extent(list);
    let track = (area.bottom - px(8) - height).max(1);
    let along = (y - px(4) - height / 2).clamp(0, track);
    scroll_list(list, (along * (count - fit) + track / 2) / track);
}

unsafe extern "system" fn list_proc(
    hwnd: HWND,
    message: u32,
    wp: WPARAM,
    lp: LPARAM,
    id: usize,
    _: usize,
) -> LRESULT {
    // The questions asked below come back through here; answer them at once.
    if matches!(
        message,
        LB_GETITEMHEIGHT | LB_GETCOUNT | LB_GETTOPINDEX | LB_GETCURSEL | LB_GETTEXT | LB_GETTEXTLEN
    ) {
        return DefSubclassProc(hwnd, message, wp, lp);
    }
    let x = lp as i16 as i32;
    let y = (lp >> 16) as i16 as i32;
    match message {
        // The card shows through wherever there is no row.
        WM_ERASEBKGND => {
            if IsWindowVisible(WINDOW.get()) != 0 {
                let at = window_rect(hwnd);
                let mut area: RECT = zeroed();
                GetClientRect(hwnd, &mut area);
                let under =
                    with_backdrop(|whole| whole.crop(at.left, at.top, area.right, area.bottom));
                blit(wp as HDC, &under);
            }
            return 1;
        }
        WM_MOUSEWHEEL => {
            let moved = WHEEL.get() + (wp >> 16) as i16 as i32 * 3;
            WHEEL.set(moved % 120);
            let (_, _, top) = list_extent(hwnd);
            scroll_list(hwnd, top - moved / 120);
            return 0;
        }
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            let mut area: RECT = zeroed();
            GetClientRect(hwnd, &mut area);
            if x >= area.right - px(THUMB_STRIP) && thumb(hwnd).is_some() {
                THUMB_DRAG.set(hwnd);
                SetCapture(hwnd);
                drag_thumb(hwnd, y);
                return 0;
            }
            if let Some((index, tool)) = tool_at(hwnd, id, x, y).filter(|_| matches!(id, LIST | RULE_LIST)) {
                SetFocus(hwnd);
                SendMessageW(hwnd, LB_SETCURSEL, index, 0);
                InvalidateRect(hwnd, null(), 1);
                // The row fills the boxes above the list, as a click on it does.
                SendMessageW(
                    WINDOW.get(),
                    WM_COMMAND,
                    ((LBN_SELCHANGE as usize) << 16) | id,
                    hwnd as isize,
                );
                // A double click must not act twice on the row that moves up.
                if message == WM_LBUTTONDBLCLK {
                    return 0;
                }
                let top = SendMessageW(hwnd, LB_GETTOPINDEX, 0, 0) as i32;
                let kind = row_kind(&item_text(hwnd, index as u32)).to_owned();
                match (id, tool) {
                    (LIST, Tool::Edit) => {
                        SetFocus(child(ABBR));
                    }
                    (LIST, Tool::Copy) => action(COPY_PAIR),
                    (LIST, _) => {
                        action(REMOVE);
                        SetWindowTextW(child(ABBR), w!(""));
                        SetWindowTextW(child(VALUE), w!(""));
                    }
                    (_, Tool::Edit) => {
                        SetFocus(child(FIX));
                    }
                    (_, Tool::Switch) if kind == "Đã tắt" => action(ENABLE_RULE),
                    _ => action(DELETE_RULE),
                }
                scroll_list(hwnd, top);
                return 0;
            }
            if let Some((index, hit)) = row_hit(hwnd, x, y).filter(|_| id == APP_LIST) {
                match hit {
                    Hit::Mode if message == WM_LBUTTONDOWN => choose_mode(hwnd, index),
                    Hit::Mode => {}
                    // A double click must not also remove the row that moves up.
                    Hit::Remove if message == WM_LBUTTONDOWN => remove_app(index),
                    Hit::Remove => {}
                }
                return 0;
            }
        }
        // The keyboard and screen reader way to the ×.
        WM_KEYDOWN if id == APP_LIST && wp as u16 == VK_DELETE => {
            let selected = SendMessageW(hwnd, LB_GETCURSEL, 0, 0);
            if selected >= 0 {
                remove_app(selected as usize);
                let (count, _, _) = list_extent(hwnd);
                if count == 0 {
                    SetFocus(child(EXCLUSIONS));
                } else {
                    let next = (selected as i32).min(count - 1);
                    SendMessageW(hwnd, LB_SETCURSEL, next as usize, 0);
                    InvalidateRect(hwnd, null(), 1);
                }
            }
            return 0;
        }
        WM_KEYDOWN if id == APP_LIST && matches!(wp as u16, VK_SPACE | VK_RETURN | VK_RIGHT | VK_LEFT) => {
            let selected = SendMessageW(hwnd, LB_GETCURSEL, 0, 0);
            if selected >= 0 {
                choose_mode(hwnd, selected as usize);
            }
            return 0;
        }
        WM_KEYDOWN if matches!(id, LIST | RULE_LIST) && wp as u16 == VK_DELETE => {
            if SendMessageW(hwnd, LB_GETCURSEL, 0, 0) >= 0 {
                let top = SendMessageW(hwnd, LB_GETTOPINDEX, 0, 0) as i32;
                action(if id == LIST { REMOVE } else { DELETE_RULE });
                scroll_list(hwnd, top);
            }
            return 0;
        }
        // Space changes the mode; it does not start a name to look for.
        WM_CHAR if id == APP_LIST && wp == ' ' as usize => return 0,
        WM_MOUSEMOVE if THUMB_DRAG.get() == hwnd => {
            drag_thumb(hwnd, y);
            return 0;
        }
        WM_LBUTTONUP if THUMB_DRAG.get() == hwnd => {
            THUMB_DRAG.set(null_mut());
            ReleaseCapture();
            return 0;
        }
        WM_CAPTURECHANGED => THUMB_DRAG.set(null_mut()),
        _ => {}
    }
    // Keyboard and mouse selection paint single rows and shift pixels, which
    // would smear the card behind them: repaint the whole list instead.
    let state = || {
        (
            DefSubclassProc(hwnd, LB_GETTOPINDEX, 0, 0),
            DefSubclassProc(hwnd, LB_GETCURSEL, 0, 0),
        )
    };
    let before = state();
    let result = DefSubclassProc(hwnd, message, wp, lp);
    if before != state() {
        InvalidateRect(hwnd, null(), 1);
    }
    result
}

unsafe fn item_text(list: HWND, index: u32) -> String {
    let length = SendMessageW(list, LB_GETTEXTLEN, index as usize, 0);
    if length <= 0 {
        return String::new();
    }
    let mut buffer = vec![0u16; length as usize + 1];
    let copied = SendMessageW(
        list,
        LB_GETTEXT,
        index as usize,
        buffer.as_mut_ptr() as isize,
    );
    String::from_utf16_lossy(&buffer[..copied.max(0) as usize])
}

unsafe fn draw_row(item: &DRAWITEMSTRUCT) {
    // An empty list asks to draw a focus mark for no row.
    if item.itemID == u32::MAX {
        return;
    }
    let id = item.CtlID as usize;
    let list = item.hwndItem;
    let r = item.rcItem;
    let (width, height) = (r.right - r.left, r.bottom - r.top);
    let c = palette();
    let g = glass();
    let at = window_rect(list);
    let (left, top) = (at.left + r.left, at.top + r.top);
    let mut canvas = with_backdrop(|whole| whole.crop(left, top, width, height));
    let part = |x: i32, y: i32, w: i32, h: i32, radius: i32| Shape::new(x, y, x + w, y + h, radius);
    let selected = item.itemState & ODS_SELECTED != 0;
    let focused = item.itemState & ODS_FOCUS != 0 && item.itemState & ODS_NOFOCUSRECT == 0;
    let body = part(
        left + px(2),
        top + px(2),
        width - px(THUMB_STRIP + 4),
        height - px(4),
        px(12),
    );
    if selected {
        canvas.fill(body, g.soft.0, g.soft.1);
    } else {
        canvas.fill(
            part(
                left,
                top + height - px(1),
                width - px(THUMB_STRIP),
                px(1),
                0,
            ),
            g.line.0,
            g.line.1,
        );
    }
    if focused {
        canvas.border(body, px(2) as f32, hex(c.tint), 1.0);
    }

    let text = item_text(list, item.itemID);
    // Logical widths, measured from the left of the row.
    let wide = width * 96 / px(96).max(1);
    let end = wide - THUMB_STRIP - 12;
    let mut badge = None;
    if id == APP_LIST {
        let tile = part(left + px(20), top + px(9), px(34), px(34), px(11));
        accent_fill(&mut canvas, tile);
    } else if id == RULE_LIST {
        let kind = row_kind(&text).to_owned();
        let own = matches!(kind.as_str(), "Riêng" | "Đã sửa");
        let (x, pill_width) = (wide - 195, 66);
        let pill = part(left + px(x), top + px(12), px(pill_width), px(22), px(11));
        canvas.fill(pill, if own { g.soft.0 } else { g.line.0 }, if own { g.soft.1 } else { g.line.1 });
        let shown = match kind.as_str() {
            "Riêng" => "Của bạn",
            "Đã tắt" => "Có sẵn",
            other => other,
        };
        badge = Some((x, pill_width, shown.to_owned(), own));
        // Built in rules answer with a switch of their own.
        if let Some(&(_, sx, sy, sw, sh)) = row_tools(id, wide, &kind).iter().find(|t| t.0 == Tool::Switch) {
            let on = kind != "Đã tắt";
            let track = part(left + px(sx), top + px(sy), px(sw), px(sh), px(sh / 2));
            canvas.fill(track, hex(c.off), 1.0);
            if on {
                accent_blend(&mut canvas, track, 1.0);
            }
            let knob_left = left + px(sx + if on { 19 } else { 3 });
            let knob = Shape::new(knob_left, top + px(sy + 3), knob_left + px(18), top + px(sy + 21), px(9));
            cast(&mut canvas, knob, (1, 3, 0), (0x000000, 0.3));
            canvas.fill(knob, 0xffffff, 1.0);
        }
    }
    // The thumb runs down the whole list; each row paints its share of it.
    if let Some((from, length)) = thumb(list) {
        let shape = part(
            at.left + at.right - at.left - px(10),
            at.top + from,
            px(6),
            length,
            px(3),
        );
        canvas.fill(shape, hex(c.off), 0.65);
    }
    blit_at(item.hDC, r.left, r.top, &canvas);

    let write = |x: i32, y: i32, w: i32, h: i32, s: &str, font, color, align| {
        let area = RECT {
            left: r.left + px(x),
            top: r.top + px(y),
            right: r.left + px(x + w),
            bottom: r.top + px(y + h),
        };
        label(item.hDC, area, s, font, color, align);
    };
    if id == APP_LIST {
        let (file, mode) = text.rsplit_once('·').unwrap_or((&text, ""));
        let (file, mode) = (file.trim(), mode.trim());
        let left_edge = choices_left(width);
        let size = (px(SELECT_WIDTH), px(SELECT_HEIGHT));
        let origin = (left + px(left_edge), top + (height - size.1) / 2);
        let mut label_box = with_backdrop(|whole| whole.crop(origin.0, origin.1, size.0, size.1));
        if selected {
            label_box.fill(body, g.soft.0, g.soft.1);
        }
        let pill = part(origin.0, origin.1, size.0, size.1, size.1 / 2);
        label_box.fill(pill, 0xffffff, g.chip);
        label_box.border(pill, px(1) as f32, g.line.0, g.line.1);
        blit_at(item.hDC, r.left + px(left_edge), r.top + (height - size.1) / 2, &label_box);
        // Special modes are pink, so the applications that use one stand out.
        let special = APP_MODES.iter().position(|c| c.1 == mode).is_some_and(|i| i >= 3);
        let row_top = (height - size.1) / 2 * 96 / px(96).max(1);
        write(left_edge + 16, row_top, SELECT_WIDTH - 46, SELECT_HEIGHT, mode, if special { 15 } else { 13 }, if special { c.tint } else { c.ink }, DT_LEFT);
        write(left_edge + SELECT_WIDTH - 30, row_top, 20, SELECT_HEIGHT, "\u{e70d}", 16, c.muted, DT_CENTER);
        let cross = left_edge + SELECT_WIDTH + REMOVE_GAP;
        write(
            cross,
            11,
            REMOVE_SIZE,
            REMOVE_SIZE,
            "×",
            5,
            c.muted,
            DT_CENTER,
        );
        let name = file
            .rsplit_once('.')
            .filter(|(_, extension)| extension.eq_ignore_ascii_case("exe"))
            .map_or(file, |(stem, _)| stem);
        let initials: String = name.chars().take(2).collect();
        write(
            20,
            9,
            34,
            34,
            &initials.to_uppercase(),
            14,
            WHITE,
            DT_CENTER,
        );
        write(68, 9, left_edge - 80, 19, name, 5, c.ink, DT_LEFT);
        write(68, 28, left_edge - 80, 16, file, 9, c.muted, DT_LEFT);
        return;
    }
    let line = if id == RULE_LIST {
        text.rsplit_once('·').map_or(text.as_str(), |(line, _)| line)
    } else {
        text.as_str()
    };
    let (from, to) = line.split_once('→').unwrap_or((line, ""));
    let kind = row_kind(&text);
    let off = id == RULE_LIST && kind == "Đã tắt";
    let tools = row_tools(id, wide, if id == RULE_LIST { kind } else { "" });
    let (first, middle, last) = if id == LIST { (20, 96, 134) } else { (20, 202, 228) };
    let (ty, th) = (0, (r.bottom - r.top) * 96 / px(96).max(1) - 1);
    write(first, ty, middle - first - 8, th, from.trim(), 8, c.muted, DT_LEFT);
    write(middle, ty, 24, th, "→", 9, c.muted, DT_CENTER);
    let stop = tools.iter().map(|t| t.1).min().unwrap_or(end) - 8;
    let stop = badge.as_ref().map_or(stop, |b| b.0 - 8);
    write(last, ty, stop - last, th, to.trim(), 5, if off { c.muted } else { c.ink }, DT_LEFT);
    if let Some((x, pill_width, kind, own)) = badge {
        let color = if own { c.tint } else { c.muted };
        write(x, 12, pill_width, 22, &kind, 14, color, DT_CENTER);
    }
    let copied = COPIED.get() == item.itemID as isize;
    for (tool, x, y, w, h) in tools {
        match tool {
            Tool::Edit => write(x, y, w, h, "\u{e70f}", 4, c.muted, DT_CENTER),
            Tool::Delete => write(x, y, w, h, "\u{e74d}", 4, c.tint, DT_CENTER),
            Tool::Copy if copied => write(x, y, w, h, "\u{e73e}", 4, c.tint, DT_CENTER),
            Tool::Copy => write(x, y, w, h, "\u{e8c8}", 4, c.muted, DT_CENTER),
            Tool::Switch => write(x - 48, y - 4, 40, 32, if off { "Tắt" } else { "Dùng" }, 9, c.muted, DT_RIGHT),
        }
    }
}
