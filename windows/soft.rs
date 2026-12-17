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
        color = mix(
            color,
            0xffffff,
            0.2 * (1.0 - glow / (170.0 * unit)).max(0.0),
        );
        for (dx, dy, alpha) in [(290.0, 10.0, 0.16), (350.0, 50.0, 0.1)] {
            let ring = (x - (shape.right - dx * unit)).hypot(y - (shape.bottom + dy * unit));
            let edge = (ring - 140.0 * unit).abs();
            color = mix(color, 0xffffff, alpha * (unit - edge + 0.5).clamp(0.0, 1.0));
        }
        color
    }
}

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

    /// Draw before the shape itself. `drop` moves the shadow down.
    pub fn shadow(&mut self, shape: Shape, drop: f32, blur: f32, color: u32, alpha: f32) {
        let cast = Shape {
            top: shape.top + drop,
            bottom: shape.bottom + drop,
            ..shape
        };
        let blur = blur.max(1.0);
        self.each(cast.inset(-blur), |pixel, x, y| {
            let fade = (1.0 - (cast.distance(x, y) + blur / 2.0) / (blur * 1.5)).clamp(0.0, 1.0);
            if fade > 0.0 {
                *pixel = mix(*pixel, color, fade * fade * alpha);
            }
        });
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
        canvas.shadow(Shape::new(-20, -20, 30, 30, 6), 3.0, 9.0, 0xffffff, 1.0);
        canvas.fill(Shape::new(-20, -20, 30, 30, 6), 0xffffff, 1.0);
        assert!(canvas.pixels.iter().all(|&p| p == 0xffffff));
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
