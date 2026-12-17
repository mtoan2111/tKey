// SPDX-License-Identifier: GPL-2.0-or-later
// Short movements in the panel: a switch sliding, a list unrolling, a page
// fading into the next. They run from timers, so keys are still handled between two frames, and they follow
// the system's "animation effects" setting.

use windows_sys::Win32::Storage::Xps::{PrintWindow, PW_CLIENTONLY};

const MOTION: usize = 804;
const FADE: usize = 805;
const FRAME_MS: u32 = 15;
const MOVE: Duration = Duration::from_millis(160);

struct Slide {
    id: usize,
    on: bool,
    from: f32,
    // Set by the first tick, so the time to repaint the panel is not skipped over.
    start: Option<Instant>,
}
impl Slide {
    fn position(&self) -> f32 {
        let to = f32::from(u8::from(self.on));
        self.from + (to - self.from) * ease(elapsed(self.start))
    }
}

thread_local! {
    // The switches as last drawn, and those still on their way.
    static SWITCHES:RefCell<BTreeMap<usize,bool>>=const{RefCell::new(BTreeMap::new())};
    static SLIDES:RefCell<Vec<Slide>>=const{RefCell::new(Vec::new())};
    // A picture of the page being left, lying over the next one while it fades.
    static LEAVING:Cell<HWND>=const{Cell::new(null_mut())};
    static LEFT_AT:Cell<Option<Instant>>=const{Cell::new(None)};
}

unsafe fn animations() -> bool {
    let mut on = 1i32;
    SystemParametersInfoW(
        SPI_GETCLIENTAREAANIMATION,
        0,
        (&mut on as *mut i32).cast(),
        0,
    );
    on != 0
}
// The share of a movement's time gone by since `start`.
fn elapsed(start: Option<Instant>) -> f32 {
    start.map_or(0.0, |start| {
        (start.elapsed().as_secs_f32() / MOVE.as_secs_f32()).min(1.0)
    })
}
// Fast at first, settling at the end.
fn ease(t: f32) -> f32 {
    let left = 1.0 - t.clamp(0.0, 1.0);
    1.0 - left * left * left
}

/// Where the knob of switch `id` stands, from 0 (off) to 1 (on), while it is
/// drawn in state `on`. A change since it was last drawn starts it moving.
unsafe fn switch_position(id: usize, on: bool) -> f32 {
    let before = SWITCHES.with_borrow_mut(|switches| switches.insert(id, on));
    let end = f32::from(u8::from(on));
    if before.is_some_and(|was| was != on) && animations() && IsWindowVisible(WINDOW.get()) != 0 {
        SLIDES.with_borrow_mut(|slides| {
            // Switched back on the way: turn around from where the knob is.
            let from = slides
                .iter()
                .find(|slide| slide.id == id)
                .map_or(1.0 - end, Slide::position);
            slides.retain(|slide| slide.id != id);
            slides.push(Slide {
                id,
                on,
                from,
                start: None,
            });
        });
        SetTimer(WINDOW.get(), MOTION, FRAME_MS, None);
    }
    SLIDES.with_borrow(|slides| {
        slides
            .iter()
            .find(|slide| slide.id == id)
            .map_or(end, Slide::position)
    })
}
unsafe fn move_frame() {
    let now = Instant::now();
    let moving: Vec<usize> = SLIDES.with_borrow_mut(|slides| {
        let moving = slides
            .iter_mut()
            .map(|slide| {
                slide.start.get_or_insert(now);
                slide.id
            })
            .collect();
        slides.retain(|slide| elapsed(slide.start) < 1.0);
        if slides.is_empty() {
            KillTimer(WINDOW.get(), MOTION);
        }
        moving
    });
    for id in moving {
        // Only the switch: the words beside it stay as they are.
        let row = child(id);
        let mut area: RECT = zeroed();
        GetClientRect(row, &mut area);
        area.left = area.right - px(72);
        InvalidateRect(row, &area, 0);
    }
}
// Another page: its switches are drawn where they stand.
fn still() {
    SWITCHES.with_borrow_mut(BTreeMap::clear);
    SLIDES.with_borrow_mut(Vec::clear);
}

fn opacity(alpha: u8) -> BLENDFUNCTION {
    BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8,
        BlendFlags: 0,
        SourceConstantAlpha: alpha,
        AlphaFormat: 0,
    }
}
// Called while the old page is still on screen. Only the part that changes is
// covered: the navigation and the caption buttons answer at once.
unsafe fn leave_page() {
    arrive();
    // Behind another application the picture would show on top of it.
    if IsWindowVisible(WINDOW.get()) == 0 || GetActiveWindow() != WINDOW.get() || !animations() {
        return;
    }
    let mut client: RECT = zeroed();
    GetClientRect(WINDOW.get(), &mut client);
    let from = POINT {
        x: px(268),
        y: px(38),
    };
    let size = SIZE {
        cx: client.right - from.x,
        cy: client.bottom - from.y,
    };
    let Some((dc, bitmap, _)) = layer(client.right, client.bottom) else {
        return;
    };
    if PrintWindow(WINDOW.get(), dc, PW_CLIENTONLY | PW_RENDERFULLCONTENT) != 0 {
        let mut origin = from;
        ClientToScreen(WINDOW.get(), &mut origin);
        // Clicks pass through it to the controls of the new page.
        let picture = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
            w!("STATIC"),
            null(),
            WS_POPUP,
            origin.x,
            origin.y,
            size.cx,
            size.cy,
            WINDOW.get(),
            null_mut(),
            null_mut(),
            null(),
        );
        if !picture.is_null() {
            UpdateLayeredWindow(
                picture,
                null_mut(),
                &origin,
                &size,
                dc,
                &from,
                0,
                &opacity(255),
                ULW_ALPHA,
            );
            ShowWindow(picture, SW_SHOWNOACTIVATE);
            LEAVING.set(picture);
        }
    }
    DeleteDC(dc);
    DeleteObject(bitmap);
}
// Called once the new page is painted underneath.
unsafe fn reveal_page() {
    if !LEAVING.get().is_null() {
        SetTimer(WINDOW.get(), FADE, FRAME_MS, None);
    }
}
unsafe fn fade_frame() {
    let start = LEFT_AT.get().unwrap_or_else(Instant::now);
    LEFT_AT.set(Some(start));
    let along = elapsed(Some(start));
    if along >= 1.0 {
        arrive();
        return;
    }
    UpdateLayeredWindow(
        LEAVING.get(),
        null_mut(),
        null(),
        null(),
        null_mut(),
        null(),
        0,
        &opacity((255.0 * (1.0 - ease(along))) as u8),
        ULW_ALPHA,
    );
}
// Ends a fade, also when the panel moves or hides before it is over.
unsafe fn arrive() {
    LEFT_AT.set(None);
    let picture = LEAVING.replace(null_mut());
    if !picture.is_null() {
        KillTimer(WINDOW.get(), FADE);
        DestroyWindow(picture);
    }
}
