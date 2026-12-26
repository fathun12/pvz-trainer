use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{
    DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::Graphics::GdiPlus::{
    GdiplusShutdown, GdiplusStartup, GdiplusStartupInput,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::WM_MOUSELEAVE;
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow, SetProcessDpiAwarenessContext,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::canvas::Canvas;
use super::controls::{HEIGHT, TITLE_HEIGHT, WIDTH, zone_at};
use crate::logic::error::{Error, Result};

const CLASS: &str = "PvzTrainer";

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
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

pub fn focus_existing() -> bool {
    let handle = unsafe { FindWindowW(wide(CLASS).as_ptr(), null()) };
    if handle.is_null() {
        return false;
    }
    unsafe {
        ShowWindow(handle, SW_RESTORE);
        SetForegroundWindow(handle);
    }
    true
}

pub enum Event {
    Tick,
    Paint,
    Move(i32, i32),
    Leave,
    Click(i32, i32),
}

fn coordinates(lparam: LPARAM) -> (i32, i32) {
    (i32::from(lparam as i16), i32::from((lparam >> 16) as i16))
}

fn logical(window: HWND, x: i32, y: i32) -> (i32, i32) {
    let dpi = unsafe { GetDpiForWindow(window) }.max(96) as i32;
    (x * 96 / dpi, y * 96 / dpi)
}

pub struct Window {
    handle: HWND,
}

impl Window {
    pub fn create(title: &str) -> Result<Self> {
        unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        let class = wide(CLASS);
        let instance = unsafe { GetModuleHandleW(null()) };
        let mut info: WNDCLASSW = unsafe { std::mem::zeroed() };
        info.lpfnWndProc = Some(procedure);
        info.hInstance = instance;
        info.lpszClassName = class.as_ptr();
        info.hCursor = unsafe { LoadCursorW(null_mut(), IDC_ARROW) };
        info.hIcon = unsafe { LoadIconW(instance, 1 as *const u16) };

        if unsafe { RegisterClassW(&info) } == 0 {
            return Err(Error::last("mendaftarkan jendela"));
        }

        let handle = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                wide(title).as_ptr(),
                WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                instance,
                null(),
            )
        };
        if handle.is_null() {
            return Err(Error::last("membuat jendela"));
        }
        let corner = DWMWCP_ROUND;
        unsafe {
            DwmSetWindowAttribute(
                handle,
                DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                (&raw const corner).cast(),
                size_of_val(&corner) as u32,
            );
            let dpi = GetDpiForWindow(handle) as i32;
            let (width, height) = (WIDTH * dpi / 96, HEIGHT * dpi / 96);
            SetWindowPos(
                handle,
                null_mut(),
                (GetSystemMetrics(SM_CXSCREEN) - width) / 2,
                (GetSystemMetrics(SM_CYSCREEN) - height) / 2,
                width,
                height,
                SWP_NOZORDER,
            );
            ShowWindow(handle, SW_SHOW);
        }
        Ok(Self { handle })
    }

    pub fn run(&self, interval: u32, mut handle: impl FnMut(Event)) {
        unsafe { SetTimer(self.handle, 1, interval, None) };
        let mut message: MSG = unsafe { std::mem::zeroed() };
        while unsafe { GetMessageW(&mut message, null_mut(), 0, 0) } > 0 {
            let own = message.hwnd == self.handle;
            let (x, y) = coordinates(message.lParam);
            let (x, y) = logical(self.handle, x, y);
            match message.message {
                WM_TIMER if own => handle(Event::Tick),
                WM_PAINT if own => handle(Event::Paint),
                WM_MOUSEMOVE if own => {
                    self.track_leave();
                    handle(Event::Move(x, y));
                }
                WM_MOUSELEAVE if own => handle(Event::Leave),
                WM_LBUTTONUP if own => handle(Event::Click(x, y)),
                _ => unsafe {
                    TranslateMessage(&message);
                    DispatchMessageW(&message);
                },
            }
        }
    }

    pub fn paint(&self, draw: impl FnOnce(&Canvas)) {
        unsafe {
            let mut info: PAINTSTRUCT = std::mem::zeroed();
            let mut client: RECT = std::mem::zeroed();
            let screen = BeginPaint(self.handle, &mut info);
            GetClientRect(self.handle, &mut client);
            let buffer = CreateCompatibleDC(screen);
            let bitmap = CreateCompatibleBitmap(screen, client.right, client.bottom);
            let previous = SelectObject(buffer, bitmap);
            draw(&Canvas { hdc: buffer, dpi: GetDpiForWindow(self.handle) });
            BitBlt(screen, 0, 0, client.right, client.bottom, buffer, 0, 0, SRCCOPY);
            SelectObject(buffer, previous);
            DeleteObject(bitmap);
            DeleteDC(buffer);
            EndPaint(self.handle, &info);
        }
    }

    pub fn redraw(&self) {
        unsafe { InvalidateRect(self.handle, null(), 0) };
    }

    pub fn minimize(&self) {
        unsafe { ShowWindow(self.handle, SW_MINIMIZE) };
    }

    pub fn close(&self) {
        unsafe { DestroyWindow(self.handle) };
    }

    pub fn is_active(&self, game: Option<u32>) -> bool {
        let front = unsafe { GetForegroundWindow() };
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(front, &mut pid) };
        front == self.handle || game == Some(pid)
    }

    fn track_leave(&self) {
        let mut event = TRACKMOUSEEVENT {
            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
            dwFlags: TME_LEAVE,
            hwndTrack: self.handle,
            dwHoverTime: 0,
        };
        unsafe { TrackMouseEvent(&mut event) };
    }
}

pub fn alert(text: &str) {
    unsafe {
        MessageBoxW(null_mut(), wide(text).as_ptr(), wide("PvZ Trainer").as_ptr(), MB_ICONERROR)
    };
}

unsafe extern "system" fn procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        match message {
            WM_DESTROY => PostQuitMessage(0),
            WM_ERASEBKGND => return 1,
            WM_SETTINGCHANGE => {
                InvalidateRect(window, null(), 0);
            }
            WM_NCHITTEST => {
                let (x, y) = coordinates(lparam);
                let mut point = POINT { x, y };
                ScreenToClient(window, &mut point);
                let (x, y) = logical(window, point.x, point.y);
                let caption = y < TITLE_HEIGHT && zone_at(x, y).is_none();
                return (if caption { HTCAPTION } else { HTCLIENT }) as LRESULT;
            }
            WM_DPICHANGED => {
                let area = *(lparam as *const RECT);
                SetWindowPos(
                    window,
                    null_mut(),
                    area.left,
                    area.top,
                    area.right - area.left,
                    area.bottom - area.top,
                    SWP_NOZORDER,
                );
            }
            _ => return DefWindowProcW(window, message, wparam, lparam),
        }
        0
    }
}