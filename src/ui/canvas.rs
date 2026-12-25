use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CLEARTYPE_QUALITY, CreateCompatibleBitmap, CreateCompatibleDC,
    CreateFontIndirectW, DeleteDC, DeleteObject, DrawTextW, EndPaint, HDC, HGDIOBJ, LOGFONTW,
    PAINTSTRUCT, SRCCOPY, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows_sys::Win32::Graphics::GdiPlus::{
    FillModeAlternate, GdipAddPathArc, GdipClosePathFigure, GdipCreateFromHDC, GdipCreatePath,
    GdipCreatePen1, GdipCreateSolidFill, GdipDeleteBrush, GdipDeleteGraphics, GdipDeletePath,
    GdipDeletePen, GdipDrawLine, GdipFillEllipse, GdipFillPath, GdipGraphicsClear,
    GdipScaleWorldTransform, GdipSetPixelOffsetMode, GdipSetSmoothingMode, GdiplusShutdown,
    GdiplusStartup, GdiplusStartupInput, GpGraphics, GpPath, GpPen, GpSolidFill,
    MatrixOrderPrepend, PixelOffsetModeHalf, SmoothingModeAntiAlias, UnitPixel,
};
use windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect;

use crate::logic::error::{Error, Result};

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn argb(color: u32) -> u32 {
    0xFF00_0000 | color
}

fn colorref(color: u32) -> u32 {
    color.swap_bytes() >> 8
}

pub struct GdiPlus(usize);

impl GdiPlus {
    pub fn start() -> Result<Self> {
        let mut token = 0;
        let mut input: GdiplusStartupInput = unsafe { std::mem::zeroed() };
        input.GdiplusVersion = 1;
        if unsafe { GdiplusStartup(&mut token, &input, null_mut()) } != 0 {
            return Err(Error::last("memulai GDI+"));
        }
        Ok(Self(token))
    }
}

impl Drop for GdiPlus {
    fn drop(&mut self) {
        unsafe { GdiplusShutdown(self.0) };
    }
}

pub struct Canvas {
    dc: HDC,
    graphics: *mut GpGraphics,
    font: HGDIOBJ,
    previous_font: HGDIOBJ,
    scale: f32,
}

impl Canvas {
    fn new(dc: HDC, scale: f32) -> Self {
        let mut info: LOGFONTW = unsafe { std::mem::zeroed() };
        info.lfHeight = -(13.0 * scale).round() as i32;
        info.lfWeight = 400;
        info.lfQuality = CLEARTYPE_QUALITY;
        for (target, source) in info.lfFaceName.iter_mut().zip(wide("Segoe UI")) {
            *target = source;
        }
        let mut graphics = null_mut();
        unsafe {
            let font = CreateFontIndirectW(&info);
            let previous_font = SelectObject(dc, font);
            SetBkMode(dc, TRANSPARENT as _);
            GdipCreateFromHDC(dc, &mut graphics);
            GdipSetSmoothingMode(graphics, SmoothingModeAntiAlias);
            GdipSetPixelOffsetMode(graphics, PixelOffsetModeHalf);
            GdipScaleWorldTransform(graphics, scale, scale, MatrixOrderPrepend);
            Self {
                dc,
                graphics,
                font,
                previous_font,
                scale,
            }
        }
    }

    pub fn clear(&self, color: u32) {
        unsafe { GdipGraphicsClear(self.graphics, argb(color)) };
    }

    pub fn round_rect(&self, x: f32, y: f32, width: f32, height: f32, radius: f32, color: u32) {
        let size = radius * 2.0;
        let right = x + width - size;
        let bottom = y + height - size;
        let mut path: *mut GpPath = null_mut();
        unsafe {
            GdipCreatePath(FillModeAlternate, &mut path);
            for (left, top, start) in [
                (x, y, 180.0),
                (right, y, 270.0),
                (right, bottom, 0.0),
                (x, bottom, 90.0),
            ] {
                GdipAddPathArc(path, left, top, size, size, start, 90.0);
            }
            GdipClosePathFigure(path);
        }
        self.with_brush(color, |brush| unsafe {
            GdipFillPath(self.graphics, brush.cast(), path);
        });
        unsafe { GdipDeletePath(path) };
    }

    pub fn circle(&self, x: f32, y: f32, radius: f32, color: u32) {
        let size = radius * 2.0;
        self.with_brush(color, |brush| unsafe {
            GdipFillEllipse(self.graphics, brush.cast(), x - radius, y - radius, size, size);
        });
    }

    pub fn line(&self, from: (f32, f32), to: (f32, f32), color: u32) {
        let mut pen: *mut GpPen = null_mut();
        unsafe {
            GdipCreatePen1(argb(color), 1.0, UnitPixel, &mut pen);
            GdipDrawLine(self.graphics, pen, from.0, from.1, to.0, to.1);
            GdipDeletePen(pen);
        }
    }

    pub fn text(&self, text: &str, area: [i32; 4], color: u32, format: u32) {
        let [left, top, right, bottom] = area.map(|value| (value as f32 * self.scale) as i32);
        let mut rect = RECT {
            left,
            top,
            right,
            bottom,
        };
        unsafe {
            SetTextColor(self.dc, colorref(color));
            DrawTextW(self.dc, wide(text).as_ptr(), -1, &mut rect, format);
        }
    }

    fn with_brush(&self, color: u32, paint: impl FnOnce(*mut GpSolidFill)) {
        let mut brush = null_mut();
        unsafe { GdipCreateSolidFill(argb(color), &mut brush) };
        paint(brush);
        unsafe { GdipDeleteBrush(brush.cast()) };
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            GdipDeleteGraphics(self.graphics);
            SelectObject(self.dc, self.previous_font);
            DeleteObject(self.font);
        }
    }
}

pub fn paint(window: HWND, scale: f32, draw: impl FnOnce(&Canvas)) {
    let mut info: PAINTSTRUCT = unsafe { std::mem::zeroed() };
    let mut area: RECT = unsafe { std::mem::zeroed() };
    unsafe {
        let screen = BeginPaint(window, &mut info);
        GetClientRect(window, &mut area);
        let memory = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, area.right, area.bottom);
        let previous = SelectObject(memory, bitmap);
        draw(&Canvas::new(memory, scale));
        BitBlt(screen, 0, 0, area.right, area.bottom, memory, 0, 0, SRCCOPY);
        SelectObject(memory, previous);
        DeleteObject(bitmap);
        DeleteDC(memory);
        EndPaint(window, &info);
    }
}