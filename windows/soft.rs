// SPDX-License-Identifier: GPL-2.0-or-later
// Rounded shapes, gradients and soft shadows for the GDI panel. GDI has no per
// pixel alpha, so shapes are composed here and copied to the screen in one blit.
// Coordinates are physical window pixels, which lets a child control repeat the
// exact background its parent painted. Colors are 0xRRGGBB, the DIB layout.

#[derive(Clone, Copy)]
pub struct Shape {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub radius: f32,
}

impl Shape {
    pub fn new(left: i32, top: i32, right: i32, bottom: i32, radius: i32) -> Self {
        Self {
            left: left as f32,
            top: top as f32,
            right: right as f32,
            bottom: bottom as f32,
            radius: radius as f32,
        }
    }
    pub fn inset(self, by: f32) -> Self {
        Self {
            left: self.left + by,
            top: self.top + by,
            right: self.right - by,
            bottom: self.bottom - by,
            radius: (self.radius - by).max(0.0),
        }
    }
    // Signed distance to the outline, negative inside.
    fn distance(&self, x: f32, y: f32) -> f32 {
        let (hw, hh) = (
            (self.right - self.left) / 2.0,
            (self.bottom - self.top) / 2.0,
        );
        let radius = self.radius.min(hw).min(hh);
        let qx = (x - self.left - hw).abs() - hw + radius;
        let qy = (y - self.top - hh).abs() - hh + radius;
        qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - radius
    }
    fn coverage(&self, x: f32, y: f32) -> f32 {
        (0.5 - self.distance(x, y)).clamp(0.0, 1.0)
    }
}

pub fn mix(under: u32, over: u32, alpha: f32) -> u32 {
    let a = (alpha.clamp(0.0, 1.0) * 256.0 + 0.5) as u32;
    let mut out = 0;
    for shift in [0, 8, 16] {
        let (u, o) = ((under >> shift) & 255, (over >> shift) & 255);
        out |= ((o * a + u * (256 - a)) >> 8) << shift;
    }
    out
}

// The CSS saturate() filter.
fn saturate(color: u32, s: f32) -> u32 {
    let [r, g, b] = [16, 8, 0].map(|shift| ((color >> shift) & 255) as f32);
    let luma = 0.213 * r + 0.715 * g + 0.072 * b;
    [r, g, b].iter().fold(0, |out, &channel| {
        (out << 8) | (luma + (channel - luma) * s).clamp(0.0, 255.0) as u32
    })
}

/// A three color gradient across `shape`, using the CSS angle convention.
pub fn gradient(shape: Shape, degrees: f32, stops: [u32; 3]) -> impl Fn(f32, f32) -> u32 {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let (w, h) = (shape.right - shape.left, shape.bottom - shape.top);
    let length = ((w * sin).abs() + (h * cos).abs()).max(1.0);
    let (cx, cy) = (shape.left + w / 2.0, shape.top + h / 2.0);
    move |x, y| {
        let t = (((x - cx) * sin - (y - cy) * cos) / length + 0.5).clamp(0.0, 1.0);
        if t < 0.5 {
            mix(stops[0], stops[1], t * 2.0)
        } else {
            mix(stops[1], stops[2], t * 2.0 - 1.0)
        }
    }
}

/// The overview banner: burgundy gradient, one soft highlight and two rings.
/// `unit` is the number of physical pixels in one logical pixel.
pub fn hero(shape: Shape, unit: f32) -> impl Fn(f32, f32) -> u32 {
    let base = gradient(shape, 125.0, [0x46091f, 0x861b3e, 0xb0406a]);
    move |x, y| {
        let mut color = base(x, y);
        let glow = (x - (shape.right - 138.0 * unit)).hypot(y - (shape.top + 2.0 * unit));
        // The light is clipped to a 160 px circle reaching past the corner.
        let disc = (x - (shape.right - 90.0 * unit)).hypot(y - (shape.top + 50.0 * unit));
        let inside = (160.0 * unit - disc + 0.5).clamp(0.0, 1.0);
        color = mix(
            color,
            0xffffff,
            0.2 * (1.0 - glow / (194.0 * unit)).max(0.0) * inside,
        );
        for (dx, dy, alpha) in [(290.0, 10.0, 0.16), (350.0, 50.0, 0.1)] {
            let ring = (x - (shape.right - dx * unit)).hypot(y - (shape.bottom + dy * unit));
            let edge = (ring - 140.0 * unit).abs();
            color = mix(color, 0xffffff, alpha * (unit - edge + 0.5).clamp(0.0, 1.0));
        }
        color
    }
}

#[derive(Clone)]
pub struct Canvas {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
    pub pixels: Vec<u32>,
}

impl Canvas {
    pub fn new(left: i32, top: i32, width: i32, height: i32, background: u32) -> Self {
        let (width, height) = (width.max(0), height.max(0));
        Self {
            left,
            top,
            width,
            height,
            pixels: vec![background; (width * height) as usize],
        }
    }

    /// A copy of the part under a child window, which then draws on top of the
    /// same surfaces its parent shows.
    pub fn crop(&self, left: i32, top: i32, width: i32, height: i32) -> Self {
        let mut out = Self::new(left, top, width, height, 0);
        let from = (left - self.left).max(0);
        let to = (left - self.left + out.width).min(self.width);
        for y in 0..out.height {
            let source = top - self.top + y;
            if source < 0 || source >= self.height || to <= from {
                continue;
            }
            let start = (source * self.width + from) as usize;
            let target = (y * out.width + from - (left - self.left)) as usize;
            let count = (to - from) as usize;
            out.pixels[target..target + count].copy_from_slice(&self.pixels[start..start + count]);
        }
        out
    }

    /// A soft elliptical light, strongest at its centre.
    pub fn glow(&mut self, centre: (f32, f32), radius: (f32, f32), color: u32, alpha: f32) {
        let area = Shape {
            left: centre.0 - radius.0,
            top: centre.1 - radius.1,
            right: centre.0 + radius.0,
            bottom: centre.1 + radius.1,
            radius: 0.0,
        };
        self.each(area, |pixel, x, y| {
            let reach = ((x - centre.0) / radius.0).hypot((y - centre.1) / radius.1);
            if reach < 1.0 {
                *pixel = mix(*pixel, color, (1.0 - reach) * alpha);
            }
        });
    }

    /// The pixel at window coordinates, clamped to the canvas.
    pub fn sample(&self, x: i32, y: i32) -> u32 {
        let x = (x - self.left).clamp(0, (self.width - 1).max(0));
        let y = (y - self.top).clamp(0, (self.height - 1).max(0));
        self.pixels
            .get((y * self.width + x) as usize)
            .copied()
            .unwrap_or(0)
    }

    /// A translucent pane that deepens the colors behind it, as a CSS
    /// backdrop filter does over a smooth background.
    pub fn glass(&mut self, shape: Shape, tint: u32, alpha: f32, saturation: f32) {
        self.each(shape, |pixel, x, y| {
            let covered = shape.coverage(x, y);
            if covered > 0.0 {
                let pane = mix(saturate(*pixel, saturation), tint, alpha);
                *pixel = mix(*pixel, pane, covered);
            }
        });
    }

    /// A CSS box shadow: moved down by `drop`, grown by `spread`, softened by
    /// `blur` and drawn only outside the box, so translucent panes stay clean.
    pub fn drop_shadow(
        &mut self,
        shape: Shape,
        drop: f32,
        blur: f32,
        spread: f32,
        color: u32,
        alpha: f32,
    ) {
        let cast = Shape {
            top: shape.top + drop,
            bottom: shape.bottom + drop,
            ..shape
        }
        .inset(-spread);
        let sigma = (blur / 2.0).max(0.5);
        let radius = shape
            .radius
            .min((shape.right - shape.left) / 2.0)
            .min((shape.bottom - shape.top) / 2.0);
        self.each(cast.inset(-2.0 * sigma), |pixel, x, y| {
            // The middle of the box is never touched.
            if x > shape.left + radius
                && x < shape.right - radius
                && y > shape.top + 1.0
                && y < shape.bottom - 1.0
            {
                return;
            }
            let t = ((cast.distance(x, y) / sigma + 2.0) / 4.0).clamp(0.0, 1.0);
            let fade = 1.0 - t * t * (3.0 - 2.0 * t);
            let shade = alpha * fade * (1.0 - shape.coverage(x, y));
            if shade > 0.002 {
                *pixel = mix(*pixel, color, shade);
            }
        });
    }

    /// The bright edge of an inset shadow: the part of `shape` that the same
    /// shape moved down by `drop` no longer covers.
    pub fn highlight(&mut self, shape: Shape, drop: f32, color: u32, alpha: f32) {
        let moved = Shape {
            top: shape.top + drop,
            bottom: shape.bottom + drop,
            ..shape
        };
        self.each(shape, |pixel, x, y| {
            let edge = shape.coverage(x, y) * (1.0 - moved.coverage(x, y));
            if edge > 0.0 {
                *pixel = mix(*pixel, color, edge * alpha);
            }
        });
    }

    // Visit the pixel centers of `area` that fall on the canvas.
    fn each(&mut self, area: Shape, mut blend: impl FnMut(&mut u32, f32, f32)) {
        let x0 = (area.left.floor() as i32 - self.left).max(0);
        let y0 = (area.top.floor() as i32 - self.top).max(0);
        let x1 = (area.right.ceil() as i32 - self.left).min(self.width);
        let y1 = (area.bottom.ceil() as i32 - self.top).min(self.height);
        for y in y0..y1 {
            for x in x0..x1 {
                blend(
                    &mut self.pixels[(y * self.width + x) as usize],
                    (self.left + x) as f32 + 0.5,
                    (self.top + y) as f32 + 0.5,
                );
            }
        }
    }

    pub fn paint(&mut self, shape: Shape, alpha: f32, color: impl Fn(f32, f32) -> u32) {
        self.each(shape, |pixel, x, y| {
            let covered = shape.coverage(x, y);
            if covered > 0.0 {
                *pixel = mix(*pixel, color(x, y), covered * alpha);
            }
        });
    }

    pub fn fill(&mut self, shape: Shape, color: u32, alpha: f32) {
        self.paint(shape, alpha, |_, _| color);
    }

    pub fn border(&mut self, shape: Shape, width: f32, color: u32, alpha: f32) {
        let inner = shape.inset(width);
        self.each(shape, |pixel, x, y| {
            let ring = shape.coverage(x, y) - inner.coverage(x, y);
            if ring > 0.0 {
                *pixel = mix(*pixel, color, ring * alpha);
            }
        });
    }
}

/// One frame of a list unrolling, `height` rows of it: the top of the whole
/// picture, then `cap`, the rows that close it, so its lower edge and shadow
/// stay whole. `full` and `cap` are whole rows of `width`.
pub fn unroll(full: &[u32], cap: &[u32], frame: &mut [u32], width: i32, height: i32) {
    let size = (width * height).max(0) as usize;
    let top = size.saturating_sub(cap.len());
    frame[..top].copy_from_slice(&full[..top]);
    frame[top..size].copy_from_slice(&cap[cap.len() - (size - top)..]);
}

/// Turns an opaque picture into a premultiplied one for a window with per pixel
/// alpha: whole inside `shape`, clear outside it but for a soft shadow that
/// falls `drop` below and fades over `blur`.
pub fn cut_out(
    pixels: &mut [u32],
    width: i32,
    shape: Shape,
    drop: f32,
    blur: f32,
    strength: f32,
) {
    let below = Shape {
        top: shape.top + drop,
        bottom: shape.bottom + drop,
        ..shape
    };
    for (i, pixel) in pixels.iter_mut().enumerate() {
        let (x, y) = (
            (i as i32 % width) as f32 + 0.5,
            (i as i32 / width) as f32 + 0.5,
        );
        let cover = shape.coverage(x, y);
        let near = (1.0 - below.distance(x, y).max(0.0) / blur).clamp(0.0, 1.0);
        let alpha = cover + (1.0 - cover) * strength * near * near;
        let color = [16, 8, 0].iter().fold(0, |out, &shift| {
            out | ((((*pixel >> shift) & 255) as f32 * cover + 0.5) as u32) << shift
        });
        *pixel = color | ((alpha * 255.0 + 0.5) as u32) << 24;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixes_each_channel() {
        assert_eq!(mix(0x000000, 0xff8040, 0.0), 0x000000);
        assert_eq!(mix(0x000000, 0xff8040, 1.0), 0xff8040);
        assert_eq!(mix(0x000000, 0xff8040, 0.5), 0x7f4020);
    }

    #[test]
    fn rounds_corners_and_keeps_the_middle() {
        let mut canvas = Canvas::new(10, 20, 40, 20, 0);
        canvas.fill(Shape::new(10, 20, 50, 40, 8), 0xffffff, 1.0);
        let at = |x: i32, y: i32| canvas.pixels[(y * 40 + x) as usize];
        assert_eq!(at(0, 0), 0);
        assert_eq!(at(20, 0), 0xffffff);
        assert_eq!(at(0, 10), 0xffffff);
        assert_eq!(at(20, 10), 0xffffff);
    }

    #[test]
    fn clips_shapes_that_leave_the_canvas() {
        let mut canvas = Canvas::new(0, 0, 4, 4, 0);
        canvas.drop_shadow(
            Shape::new(-20, -20, 30, 30, 6),
            3.0,
            9.0,
            0.0,
            0xffffff,
            1.0,
        );
        canvas.fill(Shape::new(-20, -20, 30, 30, 6), 0xffffff, 1.0);
        assert!(canvas.pixels.iter().all(|&p| p == 0xffffff));
    }

    #[test]
    fn a_crop_repeats_the_parent_and_tolerates_the_edges() {
        let mut parent = Canvas::new(0, 0, 8, 8, 1);
        parent.fill(Shape::new(2, 2, 6, 6, 0), 2, 1.0);
        let inside = parent.crop(2, 2, 2, 2);
        assert_eq!(inside.pixels, [2, 2, 2, 2]);
        let over = parent.crop(6, -1, 4, 2);
        assert_eq!(over.pixels, [0, 0, 0, 0, 1, 1, 0, 0]);
    }

    #[test]
    fn glass_deepens_color_and_shadow_stays_outside() {
        assert_eq!(saturate(0x808080, 1.7), 0x808080);
        assert_eq!(saturate(0xff0000, 1.0), 0xff0000);
        let mut canvas = Canvas::new(0, 0, 40, 40, 0xffffff);
        let pane = Shape::new(10, 10, 30, 30, 4);
        canvas.drop_shadow(pane, 4.0, 8.0, 0.0, 0x000000, 1.0);
        assert_eq!(canvas.sample(20, 20), 0xffffff);
        assert_ne!(canvas.sample(20, 32), 0xffffff);
    }

    #[test]
    fn unrolls_the_top_and_keeps_the_closing_rows() {
        let full = [1, 1, 2, 2, 3, 3, 4, 4];
        let cap = [9, 9];
        let mut frame = [0; 8];
        unroll(&full, &cap, &mut frame, 2, 3);
        assert_eq!(&frame[..6], &[1, 1, 2, 2, 9, 9]);
        assert_eq!(&frame[6..], &[0, 0]);
    }

    #[test]
    fn cuts_a_window_out_with_clear_corners_and_a_shadow() {
        let mut pixels = vec![0xffffff; 40 * 40];
        cut_out(
            &mut pixels,
            40,
            Shape::new(10, 10, 30, 30, 8),
            2.0,
            8.0,
            0.5,
        );
        let at = |x: usize, y: usize| pixels[y * 40 + x];
        assert_eq!(at(20, 20), 0xffffffff);
        assert_eq!(at(0, 0), 0);
        // Below the pane: no color, part of the alpha.
        assert_eq!(at(20, 31) & 0xffffff, 0);
        assert!((1..255).contains(&(at(20, 31) >> 24)));
    }

    #[test]
    fn child_samples_match_the_parent() {
        let shape = Shape::new(280, 80, 1088, 264, 26);
        let mut parent = Canvas::new(0, 0, 1120, 300, 0);
        parent.paint(shape, 1.0, hero(shape, 1.0));
        let mut child = Canvas::new(799, 138, 10, 10, 0);
        child.paint(shape, 1.0, hero(shape, 1.0));
        assert_eq!(child.pixels[0], parent.pixels[138 * 1120 + 799]);
    }
}
