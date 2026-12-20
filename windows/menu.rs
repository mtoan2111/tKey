// SPDX-License-Identifier: GPL-2.0-or-later
// The panel's drop-down lists, drawn to match its glass instead of the system's
// square white menu. A screen reader gets the system menu, which it can read.

const MENU_CLASS: *const u16 = w!("tKeyMenu");
// Logical room around the pane for its shadow, inside it, and its tallest size.
const MENU_SHADOW: i32 = 16;
const MENU_PAD: i32 = 6;
const MENU_TALLEST: i32 = 420;

thread_local! {
    // The picture on screen, kept for anything that asks the window to print.
    static MENU_IMAGE: Cell<HDC> = const { Cell::new(null_mut()) };
}

enum Entry {
    Item(String),
    // An item with a line of explanation under its name.
    Detailed(String, &'static str),
    Header(&'static str),
    Separator,
}
impl Entry {
    fn height(&self) -> i32 {
        match self {
            Entry::Item(_) => 32,
            Entry::Detailed(..) => 50,
            Entry::Header(_) => 26,
            Entry::Separator => 9,
        }
    }
}

/// Opens a list under control `id` and returns the index of the chosen item.
unsafe fn dropdown(id: usize, entries: &[Entry], checked: Option<usize>) -> Option<usize> {
    let mut anchor: RECT = zeroed();
    GetWindowRect(child(id), &mut anchor);
    dropdown_at(anchor, entries, checked)
}
/// The same, under a part of the window given in screen coordinates.
unsafe fn dropdown_at(anchor: RECT, entries: &[Entry], checked: Option<usize>) -> Option<usize> {
    let mut reading = 0i32;
    SystemParametersInfoW(
        SPI_GETSCREENREADER,
        0,
        (&mut reading as *mut i32).cast(),
        0,
    );
    if reading != 0 {
        return system_menu(anchor, entries, checked);
    }
    Menu::open(anchor, entries, checked)?.run()
}

unsafe fn system_menu(anchor: RECT, entries: &[Entry], checked: Option<usize>) -> Option<usize> {
    let menu = CreatePopupMenu();
    for (i, entry) in entries.iter().enumerate() {
        match entry {
            Entry::Separator => AppendMenuW(menu, MF_SEPARATOR, 0, null()),
            Entry::Header(title) => AppendMenuW(menu, MF_GRAYED, 0, wide(title).as_ptr()),
            Entry::Detailed(name, note) => AppendMenuW(
                menu,
                if checked == Some(i) {
                    MF_CHECKED
                } else {
                    MF_STRING
                },
                i + 1,
                wide(&format!("{}\t{note}", name.replace('&', "&&"))).as_ptr(),
            ),
            Entry::Item(name) => AppendMenuW(
                menu,
                if checked == Some(i) {
                    MF_CHECKED
                } else {
                    MF_STRING
                },
                i + 1,
                wide(&name.replace('&', "&&")).as_ptr(),
            ),
        };
    }
    let choice = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_RIGHTALIGN,
        anchor.right,
        anchor.bottom,
        0,
        WINDOW.get(),
        null(),
    ) as usize;
    DestroyMenu(menu);
    choice.checked_sub(1)
}

struct Menu<'a> {
    entries: &'a [Entry],
    checked: Option<usize>,
    hot: Option<usize>,
    // The first entry shown, when they do not all fit.
    first: usize,
    // Logical size of the pane, and of the room for rows inside it.
    width: i32,
    room: i32,
    origin: POINT,
    window: HWND,
    dc: HDC,
    bitmap: HBITMAP,
    bits: *mut u32,
    // While it unrolls: the frame on screen, the rows that close it, whether it
    // grows upwards, when it began and how far its top is below its final place.
    frame_dc: HDC,
    frame_bitmap: HBITMAP,
    frame_bits: *mut u32,
    cap: Vec<u32>,
    upward: bool,
    start: Option<Instant>,
    moving: bool,
    lowered: Cell<i32>,
}

// A bitmap for a layered window, selected into its own device context.
unsafe fn layer(width: i32, height: i32) -> Option<(HDC, HBITMAP, *mut u32)> {
    let mut info: BITMAPINFO = zeroed();
    info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    info.bmiHeader.biWidth = width;
    info.bmiHeader.biHeight = -height;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    let dc = CreateCompatibleDC(null_mut());
    let mut bits = null_mut();
    let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    if bitmap.is_null() {
        DeleteDC(dc);
        return None;
    }
    SelectObject(dc, bitmap);
    Some((dc, bitmap, bits.cast()))
}
// The lower end of an empty pane, with its shadow.
fn closing_rows(width: i32) -> Vec<u32> {
    let c = glass();
    let (wide_px, tall_px) = (px(width + 2 * MENU_SHADOW), px(2 * MENU_SHADOW + 48));
    let base = if IS_DARK.get() { 0x37212b } else { 0xfcf0f4 };
    let mut canvas = Canvas::new(0, 0, wide_px, tall_px, base);
    let pane = shape(MENU_SHADOW, MENU_SHADOW, width, 48, 16);
    canvas.border(pane, scaled(1), c.edge.0, c.edge.1);
    let mut pixels = canvas.pixels;
    cut_out(&mut pixels, wide_px, pane, scaled(6), scaled(14), 0.35);
    pixels.split_off(pixels.len() - (wide_px * px(MENU_SHADOW + 16)) as usize)
}

impl<'a> Menu<'a> {
    unsafe fn open(anchor: RECT, entries: &'a [Entry], checked: Option<usize>) -> Option<Self> {
        let logical = |n: i32| n * 96 / px(96).max(1);
        let screen = GetDC(null_mut());
        let previous = SelectObject(screen, FONTS.get()[8]);
        let longest = entries
            .iter()
            .filter_map(|entry| {
                let (text, font) = match entry {
                    Entry::Item(name) => (wide(name), 8),
                    Entry::Detailed(name, note) => {
                        // The explanation is smaller; count it by its own font.
                        let both = [(wide(name), 8), (wide(note), 9)];
                        let mut widest = 0;
                        for (text, font) in both {
                            SelectObject(screen, FONTS.get()[font]);
                            let mut size: SIZE = zeroed();
                            GetTextExtentPoint32W(screen, text.as_ptr(), text.len() as i32 - 1, &mut size);
                            widest = widest.max(logical(size.cx));
                        }
                        return Some(widest);
                    }
                    Entry::Header(title) => (wide(title), 8),
                    Entry::Separator => return None,
                };
                SelectObject(screen, FONTS.get()[font]);
                let mut size: SIZE = zeroed();
                GetTextExtentPoint32W(screen, text.as_ptr(), text.len() as i32 - 1, &mut size);
                Some(logical(size.cx))
            })
            .max()
            .unwrap_or(0);
        SelectObject(screen, previous);
        ReleaseDC(null_mut(), screen);

        let mut monitor: MONITORINFO = zeroed();
        monitor.cbSize = size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(
            MonitorFromRect(&anchor, MONITOR_DEFAULTTONEAREST),
            &mut monitor,
        );
        let work = monitor.rcWork;
        let total: i32 = entries.iter().map(Entry::height).sum();
        let tallest = logical(work.bottom - work.top) - 2 * MENU_PAD - 16;
        let room = total.min(tallest.min(MENU_TALLEST));
        let width = (longest + 60)
            .max(logical(anchor.right - anchor.left).min(320))
            .max(200);
        let (wide_px, tall_px) = (
            px(width + 2 * MENU_SHADOW),
            px(room + 2 * MENU_PAD + 2 * MENU_SHADOW),
        );
        // Right edges line up; above the control when there is no room below.
        let x = (anchor.right - px(width))
            .min(work.right - px(width))
            .max(work.left)
            - px(MENU_SHADOW);
        let pane = px(room + 2 * MENU_PAD);
        let below = anchor.bottom + px(4);
        let y = if below + pane <= work.bottom {
            below
        } else {
            (anchor.top - px(4) - pane).max(work.top)
        } - px(MENU_SHADOW);

        let instance = GetModuleHandleW(null());
        let mut class: WNDCLASSW = zeroed();
        class.hInstance = instance;
        class.lpszClassName = MENU_CLASS;
        class.lpfnWndProc = Some(menu_proc);
        class.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        // Fails harmlessly once the class exists.
        RegisterClassW(&class);
        let window = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
            MENU_CLASS,
            MENU_CLASS,
            WS_POPUP,
            x,
            y,
            wide_px,
            tall_px,
            WINDOW.get(),
            null_mut(),
            instance,
            null(),
        );
        if window.is_null() {
            return None;
        }
        let full = layer(wide_px, tall_px);
        let frame = layer(wide_px, tall_px);
        let (Some((dc, bitmap, bits)), Some((frame_dc, frame_bitmap, frame_bits))) = (full, frame)
        else {
            for (dc, bitmap, _) in [full, frame].into_iter().flatten() {
                DeleteDC(dc);
                DeleteObject(bitmap);
            }
            DestroyWindow(window);
            return None;
        };
        MENU_IMAGE.set(dc);
        let moving = animations();
        let mut menu = Self {
            entries,
            checked,
            hot: checked,
            first: 0,
            width,
            room,
            origin: POINT { x, y },
            window,
            dc,
            bitmap,
            bits,
            frame_dc,
            frame_bitmap,
            frame_bits,
            cap: if moving {
                closing_rows(width)
            } else {
                Vec::new()
            },
            upward: y + px(MENU_SHADOW) < anchor.top,
            start: None,
            moving,
            lowered: Cell::new(0),
        };
        menu.reveal();
        Some(menu)
    }

    // Entries on screen with their logical top inside the pane.
    fn rows(&self) -> impl Iterator<Item = (usize, i32, &Entry)> {
        let room = self.room;
        self.entries
            .iter()
            .enumerate()
            .skip(self.first)
            .scan(MENU_PAD, move |top, (i, entry)| {
                let at = *top;
                *top += entry.height();
                (*top <= room + MENU_PAD).then_some((i, at, entry))
            })
    }
    // The furthest the list scrolls: its last entry at the bottom.
    fn furthest(&self) -> usize {
        let mut height = 0;
        let fit = self
            .entries
            .iter()
            .rev()
            .take_while(|entry| {
                height += entry.height();
                height <= self.room
            })
            .count();
        self.entries.len() - fit
    }
    fn reveal(&mut self) {
        let Some(hot) = self.hot else {
            return;
        };
        self.first = self.first.min(hot);
        while self.first < hot && !self.rows().any(|row| row.0 == hot) {
            self.first += 1;
        }
    }
    fn step(&mut self, forward: bool) {
        let items: Vec<usize> = (0..self.entries.len())
            .filter(|&i| matches!(self.entries[i], Entry::Item(_) | Entry::Detailed(..)))
            .collect();
        let next = match self.hot.and_then(|hot| items.iter().position(|&i| i == hot)) {
            Some(at) if forward => (at + 1) % items.len(),
            Some(at) => (at + items.len() - 1) % items.len(),
            None if forward => 0,
            None => items.len().saturating_sub(1),
        };
        self.hot = items.get(next).copied();
        self.reveal();
    }
    fn contains(&self, x: i32, y: i32) -> bool {
        x >= px(MENU_SHADOW)
            && x < px(MENU_SHADOW + self.width)
            && y >= px(MENU_SHADOW)
            && y < px(MENU_SHADOW + self.room + 2 * MENU_PAD)
    }
    fn item_at(&self, x: i32, y: i32) -> Option<usize> {
        if !self.contains(x, y) {
            return None;
        }
        self.rows()
            .find(|&(_, top, entry)| {
                y >= px(MENU_SHADOW + top) && y < px(MENU_SHADOW + top + entry.height())
            })
            .filter(|row| matches!(row.2, Entry::Item(_) | Entry::Detailed(..)))
            .map(|row| row.0)
    }

    unsafe fn show(&self) {
        let c = palette();
        let g = glass();
        let s = MENU_SHADOW;
        let tall = self.room + 2 * MENU_PAD;
        let (wide_px, tall_px) = (px(self.width + 2 * s), px(tall + 2 * s));
        let base = if IS_DARK.get() { 0x37212b } else { 0xfcf0f4 };
        let mut canvas = Canvas::new(0, 0, wide_px, tall_px, base);
        let pane = shape(s, s, self.width, tall, 16);
        canvas.border(pane, scaled(1), g.edge.0, g.edge.1);
        for (i, top, entry) in self.rows() {
            if matches!(entry, Entry::Separator) {
                canvas.fill(
                    shape(s + 12, s + top + 4, self.width - 24, 1, 0),
                    g.line.0,
                    g.line.1,
                );
            } else if self.hot == Some(i) {
                canvas.fill(
                    shape(s + MENU_PAD, s + top, self.width - 2 * MENU_PAD, entry.height(), 10),
                    g.soft.0,
                    g.soft.1,
                );
            }
        }
        let total: i32 = self.entries.iter().map(Entry::height).sum();
        if total > self.room {
            let length = (self.room * self.room / total).max(28);
            let top = (self.room - length) * self.first as i32 / self.furthest().max(1) as i32;
            canvas.fill(
                shape(s + self.width - 6, s + MENU_PAD + top, 3, length, 2),
                hex(c.off),
                0.65,
            );
        }
        let count = (wide_px * tall_px) as usize;
        std::ptr::copy_nonoverlapping(canvas.pixels.as_ptr(), self.bits, count);
        let write = |x: i32, y: i32, w: i32, h: i32, text: &str, font, color| {
            label(self.dc, rect(x, y, w, h), text, font, color, DT_LEFT);
        };
        for (i, top, entry) in self.rows() {
            match entry {
                Entry::Item(name) => {
                    let chosen = self.checked == Some(i);
                    if chosen {
                        write(s + 16, s + top, 18, 32, "\u{e73e}", 16, c.tint);
                    }
                    let font = if chosen { 5 } else { 8 };
                    write(s + 40, s + top, self.width - 50, 32, name, font, c.ink);
                }
                Entry::Detailed(name, note) => {
                    let chosen = self.checked == Some(i);
                    if chosen {
                        write(s + 16, s + top + 5, 18, 20, "\u{e73e}", 16, c.tint);
                    }
                    let font = if chosen { 5 } else { 8 };
                    write(s + 40, s + top + 5, self.width - 50, 20, name, font, c.ink);
                    write(s + 40, s + top + 26, self.width - 50, 18, note, 9, c.muted);
                }
                Entry::Header(title) => {
                    write(s + 16, s + top + 4, self.width - 28, 20, title, 14, c.muted)
                }
                Entry::Separator => {}
            }
        }
        GdiFlush();
        cut_out(
            std::slice::from_raw_parts_mut(self.bits, count),
            wide_px,
            pane,
            scaled(6),
            scaled(14),
            0.35,
        );
        self.present();
    }

    // Puts the picture on screen, or as much of it as has unrolled.
    unsafe fn present(&self) {
        let wide_px = px(self.width + 2 * MENU_SHADOW);
        let tall_px = px(self.room + 2 * MENU_PAD + 2 * MENU_SHADOW);
        let along = if self.moving {
            ease(elapsed(self.start))
        } else {
            1.0
        };
        let closing = self.cap.len() as i32 / wide_px;
        let height = ((tall_px as f32 * (0.4 + 0.6 * along)) as i32)
            .max(2 * closing)
            .min(tall_px);
        let source = if height < tall_px {
            let count = (wide_px * tall_px) as usize;
            unroll(
                std::slice::from_raw_parts(self.bits, count),
                &self.cap,
                std::slice::from_raw_parts_mut(self.frame_bits, count),
                wide_px,
                height,
            );
            self.frame_dc
        } else {
            self.dc
        };
        self.lowered
            .set(if self.upward { tall_px - height } else { 0 });
        let origin = POINT {
            x: self.origin.x,
            y: self.origin.y + self.lowered.get(),
        };
        let size = SIZE {
            cx: wide_px,
            cy: height,
        };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: (255.0 * along) as u8,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        UpdateLayeredWindow(
            self.window,
            null_mut(),
            &origin,
            &size,
            source,
            &POINT { x: 0, y: 0 },
            0,
            &blend,
            ULW_ALPHA,
        );
    }

    unsafe fn run(mut self) -> Option<usize> {
        self.show();
        ShowWindow(self.window, SW_SHOWNOACTIVATE);
        SetCapture(self.window);
        // Wakes the loop to notice that another window took the focus.
        SetTimer(self.window, 1, 100, None);
        if self.moving {
            SetTimer(self.window, 2, FRAME_MS, None);
        }
        let mut msg: MSG = zeroed();
        let chosen = loop {
            if GetMessageW(&mut msg, null_mut(), 0, 0) <= 0 {
                PostQuitMessage(msg.wParam as i32);
                break None;
            }
            let at = (
                msg.lParam as i16 as i32,
                (msg.lParam >> 16) as i16 as i32,
            );
            let own = msg.hwnd == self.window;
            let before = (self.hot, self.first);
            match msg.message {
                WM_KEYDOWN | WM_SYSKEYDOWN => match msg.wParam as u16 {
                    VK_UP => self.step(false),
                    VK_DOWN => self.step(true),
                    VK_RETURN | VK_SPACE => break self.hot,
                    VK_ESCAPE | VK_TAB | VK_MENU | VK_F4 => break None,
                    _ => {}
                },
                WM_KEYUP | WM_SYSKEYUP => {}
                WM_TIMER if own && msg.wParam == 2 => {
                    self.start.get_or_insert_with(Instant::now);
                    if elapsed(self.start) >= 1.0 {
                        KillTimer(self.window, 2);
                    }
                    self.present();
                }
                WM_MOUSEMOVE if own => self.hot = self.item_at(at.0, at.1 + self.lowered.get()),
                WM_MOUSEWHEEL => {
                    let up = (msg.wParam >> 16) as i16 > 0;
                    self.first = if up {
                        self.first.saturating_sub(2)
                    } else {
                        (self.first + 2).min(self.furthest())
                    };
                }
                WM_LBUTTONDOWN | WM_RBUTTONDOWN if own => {
                    if !self.contains(at.0, at.1 + self.lowered.get()) {
                        break None;
                    }
                }
                WM_LBUTTONUP if own => {
                    if let Some(i) = self.item_at(at.0, at.1 + self.lowered.get()) {
                        break Some(i);
                    }
                }
                _ => {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
            if before != (self.hot, self.first) {
                self.show();
            }
            let front = GetForegroundWindow();
            if GetCapture() != self.window || !(front.is_null() || front == WINDOW.get()) {
                break None;
            }
        };
        ReleaseCapture();
        MENU_IMAGE.set(null_mut());
        DestroyWindow(self.window);
        DeleteDC(self.dc);
        DeleteObject(self.bitmap);
        DeleteDC(self.frame_dc);
        DeleteObject(self.frame_bitmap);
        chosen
    }
}

unsafe extern "system" fn menu_proc(hwnd: HWND, message: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if message == WM_PRINTCLIENT {
        let mut area: RECT = zeroed();
        GetClientRect(hwnd, &mut area);
        BitBlt(
            wp as HDC,
            0,
            0,
            area.right,
            area.bottom,
            MENU_IMAGE.get(),
            0,
            0,
            SRCCOPY,
        );
        return 0;
    }
    DefWindowProcW(hwnd, message, wp, lp)
}
