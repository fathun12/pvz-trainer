use std::ptr::null_mut;
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::Graphics::GdiPlus::*;
use windows_sys::Win32::UI::Shell::SHCreateMemStream;

#[derive(Clone, Copy)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Area {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        (self.x..self.x + self.w).contains(&x) && (self.y..self.y + self.h).contains(&y)
    }
}

#[derive(Clone, Copy)]
pub enum Font {
    Title,
    Body,
    Small,
    Icon,
}

pub struct Picture(*mut GpBitmap);

impl Picture {
    pub fn load(bytes: &[u8]) -> Self {
        let mut bitmap = null_mut();
        unsafe {
            let stream = SHCreateMemStream(bytes.as_ptr(), bytes.len() as u32);
            GdipCreateBitmapFromStream(stream, &mut bitmap);
        }
        Self(bitmap)
    }
}

pub struct Canvas {
    pub hdc: HDC,
    pub dpi: u32,
}

const fn colorref(rgb: u32) -> u32 {
    rgb.swap_bytes() >> 8
}

impl Canvas {
    pub fn px(&self, value: i32) -> i32 {
        value * self.dpi as i32 / 96
    }

    fn rect(&self, area: Area) -> RECT {
        RECT {
            left: self.px(area.x),
            top: self.px(area.y),
            right: self.px(area.x + area.w),
            bottom: self.px(area.y + area.h),
        }
    }

    pub fn fill(&self, area: Area, color: u32) {
        let rect = self.rect(area);
        unsafe {
            let brush = CreateSolidBrush(colorref(color));
            FillRect(self.hdc, &rect, brush);
            DeleteObject(brush);
        }
    }

    pub fn image(&self, area: Area, picture: &Picture) {
        let rect = self.rect(area);
        unsafe {
            let mut graphics = null_mut();
            GdipCreateFromHDC(self.hdc, &mut graphics);
            GdipSetInterpolationMode(graphics, InterpolationModeHighQualityBicubic);
            GdipSetPixelOffsetMode(graphics, PixelOffsetModeHalf);
            GdipDrawImageRectI(
                graphics,
                picture.0.cast(),
                rect.left,
                rect.top,
                rect.right - rect.left,
                rect.bottom - rect.top,
            );
            GdipDeleteGraphics(graphics);
        }
    }

    pub fn shade(&self, area: Area, alpha: u8) {
        let rect = self.rect(area);
        unsafe {
            let mut graphics = null_mut();
            let mut brush = null_mut();
            GdipCreateFromHDC(self.hdc, &mut graphics);
            GdipCreateSolidFill(u32::from(alpha) << 24, &mut brush);
            GdipFillRectangleI(
                graphics,
                brush.cast(),
                rect.left,
                rect.top,
                rect.right - rect.left,
                rect.bottom - rect.top,
            );
            GdipDeleteBrush(brush.cast());
            GdipDeleteGraphics(graphics);
        }
    }

    pub fn round(&self, area: Area, radius: i32, color: u32) {
        let rect = self.rect(area);
        let d = self.px(radius * 2).max(1);
        let (left, top) = (rect.left, rect.top);
        let (right, bottom) = (rect.right - d, rect.bottom - d);
        unsafe {
            let mut graphics = null_mut();
            let mut path = null_mut();
            let mut brush = null_mut();
            GdipCreateFromHDC(self.hdc, &mut graphics);
            GdipSetSmoothingMode(graphics, SmoothingModeAntiAlias);
            GdipCreatePath(FillModeAlternate, &mut path);
            for (x, y, start) in [
                (left, top, 180.0),
                (right, top, 270.0),
                (right, bottom, 0.0),
                (left, bottom, 90.0),
            ] {
                GdipAddPathArcI(path, x, y, d, d, start, 90.0);
            }
            GdipClosePathFigure(path);
            GdipCreateSolidFill(0xFF00_0000 | color, &mut brush);
            GdipFillPath(graphics, brush.cast(), path);
            GdipDeleteBrush(brush.cast());
            GdipDeletePath(path);
            GdipDeleteGraphics(graphics);
        }
    }

    pub fn text(&self, area: Area, value: &str, font: Font, color: u32, centered: bool) {
        let (face, size, weight) = match font {
            Font::Title => ("Georgia", 26, 400),
            Font::Body => ("Segoe UI", 15, 400),
            Font::Small => ("Segoe UI", 12, 400),
            Font::Icon => ("Segoe MDL2 Assets", 10, 400),
        };
        if value.is_empty() {
            return;
        }
        let wide: Vec<u16> = value.encode_utf16().collect();
        let mut rect = self.rect(area);
        let align = if centered { DT_CENTER } else { DT_LEFT };
        unsafe {
            let mut spec: LOGFONTW = std::mem::zeroed();
            spec.lfHeight = -self.px(size);
            spec.lfWeight = weight;
            spec.lfCharSet = DEFAULT_CHARSET;
            spec.lfQuality = CLEARTYPE_QUALITY;
            for (slot, unit) in spec.lfFaceName.iter_mut().zip(face.encode_utf16()) {
                *slot = unit;
            }
            let handle = CreateFontIndirectW(&spec);
            let previous = SelectObject(self.hdc, handle);
            SetBkMode(self.hdc, TRANSPARENT as _);
            SetTextColor(self.hdc, colorref(color));
            DrawTextW(
                self.hdc,
                wide.as_ptr(),
                wide.len() as i32,
                &mut rect,
                align | DT_VCENTER | DT_SINGLELINE,
            );
            SelectObject(self.hdc, previous);
            DeleteObject(handle);
        }
    }
}