// SPDX-License-Identifier: GPL-2.0-or-later
// The tray icon: the letter E or V on a clear background, drawn at run time so
// that its colors follow the taskbar or the user's choice. Colors are 0xRRGGBB;
// pixels are straight (not premultiplied) 0xAARRGGBB, which is what icons use.

// A letter's own color when nothing is chosen: the taskbar's text color, with
// the English E dimmed so the two states differ at a glance.
pub fn default_fill(light_taskbar: bool, vietnamese: bool) -> u32 {
    match (light_taskbar, vietnamese) {
        (true, true) => 0x1a1a1a,
        (true, false) => 0x6e6e6e,
        (false, true) => 0xe2e2e2,
        (false, false) => 0xa0a0a0,
    }
}

// How far an outline reaches, in pixels, for an icon of this size.
pub fn edge_width(size: usize) -> usize {
    (size / 16).max(1)
}

// Move the glyph to the middle of its square. Fonts leave room for ascenders
// and descenders that a lone capital never uses.
pub fn center(mask: &[u8], size: usize) -> Vec<u8> {
    let mut out = vec![0; mask.len()];
    let (mut x0, mut y0, mut x1, mut y1) = (size, size, 0, 0);
    for y in 0..size {
        for x in 0..size {
            if mask[y * size + x] > 0 {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x + 1);
                y1 = y1.max(y + 1);
            }
        }
    }
    if x1 <= x0 {
        return out;
    }
    let (w, h) = (x1 - x0, y1 - y0);
    let (left, top) = ((size.saturating_sub(w)) / 2, (size.saturating_sub(h)) / 2);
    for y in 0..h.min(size) {
        for x in 0..w.min(size) {
            out[(top + y) * size + left + x] = mask[(y0 + y) * size + x0 + x];
        }
    }
    out
}

// Color a glyph mask. The outline is the mask grown by edge_width and sits
// under the fill.
pub fn compose(mask: &[u8], size: usize, fill: u32, edge: Option<u32>) -> Vec<u32> {
    let reach = edge_width(size) as isize;
    let at = |x: isize, y: isize| {
        if x < 0 || y < 0 || x >= size as isize || y >= size as isize {
            0
        } else {
            mask[y as usize * size + x as usize]
        }
    };
    let channels = |c: u32| [16, 8, 0].map(|s| ((c >> s) & 255) as f32);
    let (f, e) = (channels(fill), channels(edge.unwrap_or(0)));
    let mut out = vec![0; size * size];
    for y in 0..size as isize {
        for x in 0..size as isize {
            let af = at(x, y) as f32 / 255.0;
            let ae = if edge.is_some() {
                let mut grown = 0;
                for dy in -reach..=reach {
                    for dx in -reach..=reach {
                        grown = grown.max(at(x + dx, y + dy));
                    }
                }
                grown as f32 / 255.0
            } else {
                0.0
            };
            let alpha = af + ae * (1.0 - af);
            if alpha <= 0.0 {
                continue;
            }
            let mut pixel = (alpha * 255.0 + 0.5) as u32;
            for i in 0..3 {
                let value = (f[i] * af + e[i] * ae * (1.0 - af)) / alpha;
                pixel = (pixel << 8) | (value + 0.5).min(255.0) as u32;
            }
            out[y as usize * size + x as usize] = pixel;
        }
    }
    out
}

#[cfg(windows)]
pub use gdi::{bitmap, icon};

#[cfg(windows)]
mod gdi {
    use super::*;
    use std::{mem::zeroed, ptr::null_mut};
    use windows_sys::Win32::{Foundation::RECT, Graphics::Gdi::*, UI::WindowsAndMessaging::*};

    // The letter as a mask: white text on black, drawn with plain grayscale
    // smoothing because colored fringes would not survive a clear background.
    unsafe fn glyph(letter: &str, size: usize, edge: bool) -> Vec<u8> {
        let dc = CreateCompatibleDC(null_mut());
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = size as i32;
        info.bmiHeader.biHeight = -(size as i32);
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        let mut bits = null_mut();
        let dib = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if dib.is_null() || bits.is_null() {
            DeleteDC(dc);
            return vec![0; size * size];
        }
        // Transparent text only paints the glyph. Initialise all other pixels.
        std::ptr::write_bytes(bits.cast::<u32>(), 0, size * size);
        let old = SelectObject(dc, dib);
        // A capital is about 0.7 em tall. Leave room for the outline.
        // Reserve at least one whole pixel on each side at small sizes.
        let margin = (size as f32 * 0.04).ceil() as usize + if edge { edge_width(size) } else { 0 };
        let room = size.saturating_sub(2 * margin).max(1) as f32;
        let face: Vec<u16> = "Segoe UI\0".encode_utf16().collect();
        let font = CreateFontW(
            -((room / 0.7).round() as i32),
            0,
            0,
            0,
            700,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            OUT_TT_PRECIS as u32,
            CLIP_DEFAULT_PRECIS as u32,
            ANTIALIASED_QUALITY as u32,
            (DEFAULT_PITCH | FF_DONTCARE) as u32,
            face.as_ptr(),
        );
        let old_font = SelectObject(dc, font);
        SetTextColor(dc, 0xffffff);
        SetBkMode(dc, TRANSPARENT as i32);
        let mut area = RECT {
            left: 0,
            top: 0,
            right: size as i32,
            bottom: size as i32,
        };
        let text: Vec<u16> = letter.encode_utf16().collect();
        DrawTextW(
            dc,
            text.as_ptr(),
            text.len() as i32,
            &mut area,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
        // Finish any batched GDI work before reading the DIB directly.
        GdiFlush();
        let pixels = std::slice::from_raw_parts(bits as *const u32, size * size);
        let mask = pixels.iter().map(|p| (p & 255) as u8).collect();
        SelectObject(dc, old_font);
        DeleteObject(font);
        SelectObject(dc, old);
        DeleteObject(dib);
        DeleteDC(dc);
        mask
    }

    // The finished picture of a letter, square and centred.
    pub unsafe fn bitmap(letter: &str, size: usize, fill: u32, edge: Option<u32>) -> Vec<u32> {
        let mask = center(&glyph(letter, size, edge.is_some()), size);
        compose(&mask, size, fill, edge)
    }

    // An icon from such a picture. The caller destroys it. Null on failure.
    pub unsafe fn icon(pixels: &[u32], size: usize) -> HICON {
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = size as i32;
        info.bmiHeader.biHeight = -(size as i32);
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        let mut bits = null_mut();
        let color = CreateDIBSection(null_mut(), &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if color.is_null() || bits.is_null() {
            return null_mut();
        }
        std::ptr::copy_nonoverlapping(pixels.as_ptr(), bits as *mut u32, size * size);
        // The mask only has to exist: the alpha channel decides what shows.
        let mask = CreateBitmap(size as i32, size as i32, 1, 1, std::ptr::null());
        let mut made: ICONINFO = zeroed();
        made.fIcon = 1;
        made.hbmMask = mask;
        made.hbmColor = color;
        let icon = CreateIconIndirect(&made);
        DeleteObject(mask);
        DeleteObject(color);
        icon
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dot(size: usize, x: usize, y: usize) -> Vec<u8> {
        let mut mask = vec![0; size * size];
        mask[y * size + x] = 255;
        mask
    }

    #[test]
    fn a_plain_letter_has_no_background() {
        let mask = dot(16, 8, 8);
        let out = compose(&mask, 16, 0xff8000, None);
        assert_eq!(out[8 * 16 + 8], 0xffff8000);
        assert_eq!(out.iter().filter(|&&p| p != 0).count(), 1);
    }

    #[test]
    fn partial_coverage_keeps_the_color_and_lowers_alpha() {
        let mut mask = dot(16, 3, 3);
        mask[3 * 16 + 3] = 128;
        let out = compose(&mask, 16, 0x336699, None);
        assert_eq!(out[3 * 16 + 3] >> 24, 128);
        assert_eq!(out[3 * 16 + 3] & 0xffffff, 0x336699);
    }

    #[test]
    fn an_outline_surrounds_the_fill_without_changing_it() {
        let mask = dot(16, 8, 8);
        let out = compose(&mask, 16, 0xffffff, Some(0xff0000));
        assert_eq!(out[8 * 16 + 8], 0xffffffff);
        // The ring is one pixel wide at this size, edge colored, opaque.
        for (x, y) in [(7, 8), (9, 8), (8, 7), (8, 9), (7, 7), (9, 9)] {
            assert_eq!(out[y * 16 + x], 0xffff0000, "{x},{y}");
        }
        assert_eq!(out[6 * 16 + 8], 0);
        assert_eq!(out.iter().filter(|&&p| p != 0).count(), 9);
        // A soft fill edge blends toward the outline color, never toward black.
        let mut soft = dot(16, 8, 8);
        soft[8 * 16 + 8] = 100;
        let out = compose(&soft, 16, 0xffffff, Some(0xff0000));
        let blended = out[8 * 16 + 8];
        assert_eq!(blended >> 24, 161);
        assert_eq!((blended >> 16) & 255, 255);
        assert!((blended >> 8) & 255 > 100 && (blended >> 8) & 255 < 255);
        assert_eq!(out[8 * 16 + 7], 0x64ff0000);
    }

    #[test]
    fn bigger_icons_get_a_wider_outline() {
        assert_eq!([16, 24, 32, 48].map(edge_width), [1, 1, 2, 3]);
        let out = compose(&dot(32, 16, 16), 32, 0xffffff, Some(0));
        assert_ne!(out[16 * 32 + 14], 0);
        assert_eq!(out[16 * 32 + 13], 0);
    }

    #[test]
    fn the_glyph_is_centred() {
        let mut mask = vec![0; 16 * 16];
        for y in 0..6 {
            for x in 0..4 {
                mask[y * 16 + x] = 255;
            }
        }
        let out = center(&mask, 16);
        let rows: Vec<_> = (0..16).filter(|&y| (0..16).any(|x| out[y * 16 + x] > 0)).collect();
        let cols: Vec<_> = (0..16).filter(|&x| (0..16).any(|y| out[y * 16 + x] > 0)).collect();
        assert_eq!((rows[0], *rows.last().unwrap()), (5, 10));
        assert_eq!((cols[0], *cols.last().unwrap()), (6, 9));
        assert_eq!(center(&vec![0; 256], 16), vec![0; 256]);
    }

    #[test]
    fn defaults_follow_the_taskbar_and_tell_the_modes_apart() {
        for light in [false, true] {
            assert_ne!(default_fill(light, true), default_fill(light, false));
        }
        assert_ne!(default_fill(true, true), default_fill(false, true));
    }

    #[cfg(windows)]
    #[test]
    fn letters_are_drawn_on_a_clear_background() {
        unsafe {
            for size in [16, 24, 32] {
                for letter in ["E", "V"] {
                    let pixels = bitmap(letter, size, 0xffffff, None);
                    let covered = pixels.iter().filter(|&&p| p >> 24 != 0).count();
                    let total = size * size;
                    assert!(covered > total / 12 && covered < total / 2, "{letter} {size}: {covered}");
                    // Corners stay clear, and every drawn pixel is the fill color.
                    assert_eq!(pixels[0], 0);
                    assert!(pixels.iter().all(|&p| p >> 24 == 0 || p & 0xffffff == 0xffffff));
                    // Centred within a pixel.
                    let xs: Vec<_> = (0..size).filter(|&x| (0..size).any(|y| pixels[y * size + x] >> 24 != 0)).collect();
                    assert!(xs[0].abs_diff(size - 1 - xs.last().unwrap()) <= 1, "{letter} {size}");
                    let handle = icon(&pixels, size);
                    assert!(!handle.is_null());
                    windows_sys::Win32::UI::WindowsAndMessaging::DestroyIcon(handle);
                }
            }
        }
    }
}
