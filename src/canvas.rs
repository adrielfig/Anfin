//! Shapes, texts and pictures for the window, drawn with Direct2D.

use crate::song::Picture;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::HDC;
use windows::core::{HSTRING, PCWSTR, Result, w};
use windows_numerics::{Matrix3x2, Vector2};

/// Places and sizes are in units of 1/96 inch, whatever the scale of the screen.
#[derive(Clone, Copy, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Rect { x, y, w, h }
    }

    pub fn contains(&self, (x, y): (f32, f32)) -> bool {
        (self.x..self.x + self.w).contains(&x) && (self.y..self.y + self.h).contains(&y)
    }

    fn d2d(&self) -> D2D_RECT_F {
        D2D_RECT_F { left: self.x, top: self.y, right: self.x + self.w, bottom: self.y + self.h }
    }

    fn rounded(&self, radius: f32) -> D2D1_ROUNDED_RECT {
        D2D1_ROUNDED_RECT { rect: self.d2d(), radiusX: radius, radiusY: radius }
    }
}

#[derive(Clone, Copy)]
pub enum Font {
    Small,
    Body,
    Title,
    SmallIcon,
    Icon,
    BigIcon,
}

#[derive(Clone, Copy)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// Colors are written as 0xRRGGBB.
pub struct Canvas {
    target: ID2D1DCRenderTarget,
    brush: ID2D1SolidColorBrush,
    writer: IDWriteFactory,
    fonts: [IDWriteTextFormat; 6], // in the order of `Font`
}

impl Canvas {
    /// The language decides the shape of some Chinese, Japanese and Korean characters.
    pub fn new(language: &str) -> Result<Self> {
        unsafe {
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let target = factory.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES {
                // The graphics driver would take more memory than all of Anfin.
                r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                pixelFormat: PIXELS,
                ..Default::default()
            })?;
            target.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let brush = target.CreateSolidColorBrush(&color(0), None)?;
            let writer: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let language = HSTRING::from(language);
            let font = |name: PCWSTR, weight, size| -> Result<IDWriteTextFormat> {
                let format = writer.CreateTextFormat(
                    name,
                    None,
                    weight,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    size,
                    &language,
                )?;
                format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
                Ok(format)
            };
            let text = w!("Segoe UI");
            let icons = w!("Segoe MDL2 Assets");
            let normal = DWRITE_FONT_WEIGHT_NORMAL;
            let fonts = [
                font(text, normal, 11.5)?,
                font(text, normal, 13.5)?,
                font(text, DWRITE_FONT_WEIGHT_SEMI_BOLD, 19.0)?,
                font(icons, normal, 10.0)?,
                font(icons, normal, 15.0)?,
                font(icons, normal, 20.0)?,
            ];
            Ok(Canvas { target, brush, writer, fonts })
        }
    }

    pub fn begin(&self, device: HDC, area: &RECT, dpi: f32, background: u32) -> Result<()> {
        unsafe {
            self.target.BindDC(device, area)?;
            self.target.SetDpi(dpi, dpi);
            self.target.BeginDraw();
            self.target.Clear(Some(&color(background)));
        }
        Ok(())
    }

    pub fn end(&self) -> Result<()> {
        unsafe { self.target.EndDraw(None, None) }
    }

    /// Limits what is drawn to this area, until `unclip`.
    pub fn clip(&self, area: Rect) {
        unsafe { self.target.PushAxisAlignedClip(&area.d2d(), D2D1_ANTIALIAS_MODE_ALIASED) };
    }

    pub fn unclip(&self) {
        unsafe { self.target.PopAxisAlignedClip() };
    }

    pub fn fill(&self, area: Rect, radius: f32, fill: u32) {
        unsafe {
            self.brush.SetColor(&color(fill));
            self.target.FillRoundedRectangle(&area.rounded(radius), &self.brush);
        }
    }

    pub fn outline(&self, area: Rect, radius: f32, line: u32) {
        unsafe {
            self.brush.SetColor(&color(line));
            self.target.DrawRoundedRectangle(&area.rounded(radius), &self.brush, 2.0, None);
        }
    }

    pub fn circle(&self, x: f32, y: f32, radius: f32, fill: u32) {
        let area = Rect::new(x - radius, y - radius, radius * 2.0, radius * 2.0);
        self.fill(area, radius, fill);
    }

    /// One line of text, cut with "…" if it does not fit.
    pub fn line(&self, text: &str, area: Rect, font: Font, align: Align, fill: u32) {
        let Ok(layout) = self.layout(text, font, area.w, area.h) else {
            return;
        };
        unsafe {
            let _ = layout.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
            if let Ok(dots) = self.writer.CreateEllipsisTrimmingSign(&self.fonts[font as usize]) {
                let trimming = DWRITE_TRIMMING {
                    granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                    ..Default::default()
                };
                let _ = layout.SetTrimming(&trimming, &dots);
            }
            let _ = layout.SetTextAlignment(match align {
                Align::Left => DWRITE_TEXT_ALIGNMENT_LEADING,
                Align::Center => DWRITE_TEXT_ALIGNMENT_CENTER,
                Align::Right => DWRITE_TEXT_ALIGNMENT_TRAILING,
            });
        }
        self.draw(&layout, area, fill);
    }

    /// Text on as many lines as it needs.
    pub fn paragraph(&self, text: &str, area: Rect, font: Font, fill: u32) {
        if let Ok(layout) = self.layout(text, font, area.w, area.h) {
            self.draw(&layout, area, fill);
        }
    }

    /// The width and height of a text that breaks into lines at `width`.
    pub fn measure(&self, text: &str, font: Font, width: f32) -> (f32, f32) {
        let mut size = DWRITE_TEXT_METRICS::default();
        if let Ok(layout) = self.layout(text, font, width, 0.0) {
            let _ = unsafe { layout.GetMetrics(&mut size) };
        }
        (size.widthIncludingTrailingWhitespace.ceil(), size.height.ceil())
    }

    fn layout(&self, text: &str, font: Font, w: f32, h: f32) -> Result<IDWriteTextLayout> {
        let text: Vec<u16> = text.encode_utf16().collect();
        unsafe { self.writer.CreateTextLayout(&text, &self.fonts[font as usize], w, h) }
    }

    fn draw(&self, layout: &IDWriteTextLayout, area: Rect, fill: u32) {
        unsafe {
            self.brush.SetColor(&color(fill));
            self.target.DrawTextLayout(
                Vector2 { x: area.x, y: area.y },
                layout,
                &self.brush,
                D2D1_DRAW_TEXT_OPTIONS_NONE,
            );
        }
    }

    pub fn bitmap(&self, picture: &Picture) -> Result<ID2D1Bitmap> {
        unsafe {
            self.target.CreateBitmap(
                D2D_SIZE_U { width: picture.width, height: picture.height },
                Some(picture.pixels.as_ptr() as *const _),
                picture.width * 4,
                &D2D1_BITMAP_PROPERTIES { pixelFormat: PIXELS, dpiX: 96.0, dpiY: 96.0 },
            )
        }
    }

    /// Fills a square with the middle of the picture.
    pub fn picture(&self, bitmap: &ID2D1Bitmap, area: Rect, radius: f32) {
        unsafe {
            let size = bitmap.GetSize();
            let scale = area.w / size.width.min(size.height);
            let transform = Matrix3x2 {
                m11: scale,
                m22: scale,
                m31: area.x + (area.w - size.width * scale) / 2.0,
                m32: area.y + (area.h - size.height * scale) / 2.0,
                ..Default::default()
            };
            let smooth = D2D1_BITMAP_BRUSH_PROPERTIES {
                interpolationMode: D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                ..Default::default()
            };
            let brush = D2D1_BRUSH_PROPERTIES { opacity: 1.0, transform };
            if let Ok(brush) = self.target.CreateBitmapBrush(bitmap, Some(&smooth), Some(&brush)) {
                self.target.FillRoundedRectangle(&area.rounded(radius), &brush);
            }
        }
    }
}

const PIXELS: D2D1_PIXEL_FORMAT =
    D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_IGNORE };

fn color(rgb: u32) -> D2D1_COLOR_F {
    let part = |shift: u32| (rgb >> shift & 0xff) as f32 / 255.0;
    D2D1_COLOR_F { r: part(16), g: part(8), b: part(0), a: 1.0 }
}
