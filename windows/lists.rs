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
    if id == APP_LIST {
        53
    } else {
        36
    }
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
const CHOICE_WIDTH: i32 = 85;
const TRACK: i32 = APP_MODES.len() as i32 * CHOICE_WIDTH;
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
    width * 96 / px(96).max(1) - THUMB_STRIP - 12 - REMOVE_SIZE - REMOVE_GAP - TRACK
}
enum Hit {
    Choice(usize),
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
    let remove = px(TRACK + REMOVE_GAP);
    let hit = if along < px(TRACK) {
        Hit::Choice((along / px(CHOICE_WIDTH).max(1)).min(APP_MODES.len() as i32 - 1) as usize)
    } else if (remove..remove + px(REMOVE_SIZE)).contains(&along) {
        Hit::Remove
    } else {
        return None;
    };
    Some((index as usize, hit))
}
// The choice of the selected row, moved by `step` from where it stands.
unsafe fn step_choice(list: HWND, step: usize) {
    let selected = SendMessageW(list, LB_GETCURSEL, 0, 0);
    let Some(mode) =
        PRESETS.with_borrow(|apps| apps.values().nth(selected.max(0) as usize).copied())
    else {
        return;
    };
    if selected >= 0 {
        let at = APP_MODES.iter().position(|c| c.0 == mode).unwrap_or(2);
        set_preset(
            selected as usize,
            APP_MODES[(at + step) % APP_MODES.len()].0,
        );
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
            if let Some((index, hit)) = row_hit(hwnd, x, y).filter(|_| id == APP_LIST) {
                match hit {
                    Hit::Choice(choice) => {
                        SetFocus(hwnd);
                        SendMessageW(hwnd, LB_SETCURSEL, index, 0);
                        InvalidateRect(hwnd, null(), 1);
                        set_preset(index, APP_MODES[choice].0);
                    }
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
        WM_KEYDOWN if id == APP_LIST && matches!(wp as u16, VK_SPACE | VK_RIGHT | VK_LEFT) => {
            step_choice(
                hwnd,
                if wp as u16 == VK_LEFT {
                    APP_MODES.len() - 1
                } else {
                    1
                },
            );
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
    } else if let Some((_, kind)) = text.rsplit_once('·') {
        let kind = kind.trim().to_owned();
        let pill_width = 20 + kind.chars().count() as i32 * 7;
        let x = end - pill_width;
        let pill = part(left + px(x), top + px(7), px(pill_width), px(22), px(11));
        let own = matches!(kind.as_str(), "Riêng" | "Đã sửa");
        if own {
            canvas.fill(pill, g.soft.0, g.soft.1);
        } else if kind == "Đã tắt" {
            canvas.border(pill, px(1) as f32, g.edge.0, g.edge.1);
        } else {
            canvas.fill(pill, g.line.0, g.line.1);
        }
        badge = Some((x, pill_width, kind, own));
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
        let (track, size) = (TRACK, (px(TRACK), px(30)));
        let origin = (left + px(left_edge), top + px(11));
        let mut choices = with_backdrop(|whole| whole.crop(origin.0, origin.1, size.0, size.1));
        if selected {
            choices.fill(body, g.soft.0, g.soft.1);
        }
        let pill = part(origin.0, origin.1, px(track), size.1, size.1 / 2);
        choices.fill(pill, 0xffffff, g.chip);
        choices.border(pill, px(1) as f32, g.line.0, g.line.1);
        if let Some(at) = APP_MODES.iter().position(|c| c.1 == mode) {
            let chosen = part(
                origin.0 + px(at as i32 * CHOICE_WIDTH + 3),
                origin.1 + px(3),
                px(CHOICE_WIDTH - 6),
                size.1 - px(6),
                (size.1 - px(6)) / 2,
            );
            choices.fill(chosen, g.chosen.0, g.chosen.1);
        }
        blit_at(item.hDC, r.left + px(left_edge), r.top + px(11), &choices);
        for (i, choice) in APP_MODES.iter().enumerate() {
            let on = choice.1 == mode;
            write(
                left_edge + i as i32 * CHOICE_WIDTH,
                11,
                CHOICE_WIDTH,
                30,
                choice.1,
                if on { 14 } else { 9 },
                if on { c.tint } else { c.muted },
                DT_CENTER,
            );
        }
        let cross = left_edge + TRACK + REMOVE_GAP;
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
    let line = text
        .rsplit_once('·')
        .map_or(text.as_str(), |(line, _)| line);
    let (from, to) = line.split_once('→').unwrap_or((line, ""));
    let off = badge.as_ref().is_some_and(|b| b.2 == "Đã tắt");
    // The macro list sits beside buttons and is narrower than the dictionary.
    let (first, middle, last) = if wide < 500 { (14, 118, 146) } else { (16, 244, 280) };
    write(first, 0, middle - first - 4, 35, from.trim(), 8, c.muted, DT_LEFT);
    write(middle, 0, 24, 35, "→", 9, c.muted, DT_CENTER);
    let room = badge.as_ref().map_or(end, |b| b.0 - 8) - last;
    let color = if off { c.muted } else { c.ink };
    write(last, 0, room, 35, to.trim(), 5, color, DT_LEFT);
    if let Some((x, pill_width, kind, own)) = badge {
        let color = if own { c.tint } else { c.muted };
        write(x, 7, pill_width, 22, &kind, 14, color, DT_CENTER);
    }
}
