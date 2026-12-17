// SPDX-License-Identifier: GPL-2.0-or-later
// Panel text through DirectWrite, which keeps the designed glyph shapes and
// spacing. GDI fits every glyph to the pixel grid, so words look uneven.
use std::{cell::RefCell, ffi::c_void};
use windows::{
    core::{w, Interface, HSTRING, PCWSTR},
    Win32::{
        Foundation::RECT,
        Graphics::{
            Direct2D::{
                Common::{D2D1_ALPHA_MODE_IGNORE, D2D1_COLOR_F, D2D1_PIXEL_FORMAT, D2D_POINT_2F},
                D2D1CreateFactory, ID2D1DCRenderTarget, ID2D1Factory, D2D1_DRAW_TEXT_OPTIONS_NONE,
                D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_RENDER_TARGET_PROPERTIES,
                D2D1_RENDER_TARGET_TYPE_SOFTWARE, D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE,
            },
            DirectWrite::{
                DWriteCreateFactory, IDWriteFactory, IDWriteTextLayout1,
                DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_WEIGHT, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC, DWRITE_TEXT_ALIGNMENT_CENTER,
                DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_TEXT_RANGE,
                DWRITE_TRIMMING, DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                DWRITE_WORD_WRAPPING_NO_WRAP,
            },
            Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM,
            Gdi::HDC,
        },
    },
};

#[derive(Clone, Copy)]
pub enum Align {
    Left,
    Center,
    Right,
}

pub struct Style<'a> {
    pub face: &'a str,
    /// Em height in device pixels.
    pub size: f32,
    pub weight: i32,
    /// Extra space after each glyph, in em.
    pub tracking: f32,
}

struct Renderer {
    target: ID2D1DCRenderTarget,
    write: IDWriteFactory,
}

thread_local! {
    static RENDERER: RefCell<Option<Renderer>> = const { RefCell::new(None) };
}

unsafe fn renderer() -> windows::core::Result<Renderer> {
    let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
    let write: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
    // At 96 DPI one unit is one device pixel; the caller has already scaled.
    // Software rendering: a hardware target loads the graphics driver, far too
    // much memory for a program that stays in the tray.
    let target = factory.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES {
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: D2D1_ALPHA_MODE_IGNORE,
        },
        r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
        dpiX: 96.0,
        dpiY: 96.0,
        ..Default::default()
    })?;
    let system = write.CreateRenderingParams()?;
    target.SetTextRenderingParams(&write.CreateCustomRenderingParams(
        system.GetGamma(),
        system.GetEnhancedContrast(),
        system.GetClearTypeLevel(),
        system.GetPixelGeometry(),
        DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC,
    )?);
    target.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
    Ok(Renderer { target, write })
}

impl Renderer {
    unsafe fn line(
        &self,
        dc: *mut c_void,
        bounds: [i32; 4],
        text: &str,
        style: &Style,
        color: u32,
        align: Align,
    ) -> windows::core::Result<()> {
        let [left, top, right, bottom] = bounds;
        let (width, height) = ((right - left) as f32, (bottom - top) as f32);
        let format = self.write.CreateTextFormat(
            PCWSTR(HSTRING::from(style.face).as_ptr()),
            None,
            DWRITE_FONT_WEIGHT(style.weight),
            DWRITE_FONT_STYLE_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            style.size,
            w!("vi-vn"),
        )?;
        format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
        format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
        format.SetTextAlignment(match align {
            Align::Left => DWRITE_TEXT_ALIGNMENT_LEADING,
            Align::Center => DWRITE_TEXT_ALIGNMENT_CENTER,
            Align::Right => DWRITE_TEXT_ALIGNMENT_TRAILING,
        })?;
        let glyphs: Vec<u16> = text.encode_utf16().collect();
        let layout = self
            .write
            .CreateTextLayout(&glyphs, &format, width, height)?;
        if style.tracking != 0.0 {
            let all = DWRITE_TEXT_RANGE {
                startPosition: 0,
                length: glyphs.len() as u32,
            };
            layout.cast::<IDWriteTextLayout1>()?.SetCharacterSpacing(
                0.0,
                style.tracking * style.size,
                0.0,
                all,
            )?;
        }
        let ellipsis = self.write.CreateEllipsisTrimmingSign(&format)?;
        layout.SetTrimming(
            &DWRITE_TRIMMING {
                granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                ..Default::default()
            },
            &ellipsis,
        )?;
        let area = RECT {
            left,
            top,
            right,
            bottom,
        };
        self.target.BindDC(HDC(dc), &area)?;
        // A GDI colour is 0x00BBGGRR.
        let channel = |shift: u32| ((color >> shift) & 255) as f32 / 255.0;
        let brush = self.target.CreateSolidColorBrush(
            &D2D1_COLOR_F {
                r: channel(0),
                g: channel(8),
                b: channel(16),
                a: 1.0,
            },
            None,
        )?;
        self.target.BeginDraw();
        self.target.DrawTextLayout(
            D2D_POINT_2F { x: 0.0, y: 0.0 },
            &layout,
            &brush,
            D2D1_DRAW_TEXT_OPTIONS_NONE,
        );
        self.target.EndDraw(None, None)
    }
}

/// Draws one line, vertically centred in `bounds` (left, top, right, bottom).
/// Returns false when nothing was drawn, so the caller can fall back to GDI.
pub unsafe fn draw(
    dc: *mut c_void,
    bounds: [i32; 4],
    text: &str,
    style: &Style,
    color: u32,
    align: Align,
) -> bool {
    if text.is_empty() || bounds[2] <= bounds[0] || bounds[3] <= bounds[1] {
        return true;
    }
    RENDERER.with_borrow_mut(|slot| {
        if slot.is_none() {
            *slot = renderer().ok();
        }
        let Some(ready) = slot.as_ref() else {
            return false;
        };
        let drawn = ready.line(dc, bounds, text, style, color, align).is_ok();
        // A lost device is rebuilt on the next call.
        if !drawn {
            *slot = None;
        }
        drawn
    })
}
