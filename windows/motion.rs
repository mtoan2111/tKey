// SPDX-License-Identifier: GPL-2.0-or-later
// Short movements in the panel: a switch sliding, a list unrolling. They run
// from timers, so keys are still handled between two frames, and they follow
// the system's "animation effects" setting.

const MOTION: usize = 804;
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
