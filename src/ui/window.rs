use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
};
use windows_sys::Win32::Graphics::Gdi::{InvalidateRect, ScreenToClient};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::WM_MOUSELEAVE;
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_SYSTEM_AWARE, GetDpiForSystem, SetProcessDpiAwarenessContext,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CS_DROPSHADOW, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    GetForegroundWindow, GetMessageW, GetSystemMetrics, GetWindowThreadProcessId, HTCAPTION,
    HTCLIENT, IDC_ARROW, LoadCursorW, MB_ICONERROR, MSG, MessageBoxW, PostQuitMessage,
    FindWindowW, RegisterClassW, SM_CXSCREEN, SM_CYSCREEN, SW_MINIMIZE, SW_RESTORE,
    SetForegroundWindow, SetTimer, ShowWindow, TranslateMessage,
    WM_DESTROY, WM_LBUTTONUP, WM_MOUSEMOVE, WM_NCHITTEST, WM_PAINT, WM_TIMER, WNDCLASSW,
    WS_MINIMIZEBOX, WS_POPUP, WS_SYSMENU, WS_VISIBLE,
};

use super::canvas::{self, Canvas, wide};
use super::theme::{BORDER, MINIMIZE_LEFT, TITLE_HEIGHT};
use crate::logic::error::{Error, Result};

const CLASS: &str = "PvzTrainer";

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

fn scale() -> f32 {
    (unsafe { GetDpiForSystem() }) as f32 / 96.0
}

fn coordinates(lparam: LPARAM) -> (i32, i32) {
    (i32::from(lparam as i16), i32::from((lparam >> 16) as i16))
}

pub struct Window {
    handle: HWND,
    scale: f32,
}

impl Window {
    pub fn create(title: &str, width: i32, height: i32) -> Result<Self> {
        unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_SYSTEM_AWARE) };
        let scale = scale();
        let width = (width as f32 * scale).round() as i32;
        let height = (height as f32 * scale).round() as i32;
        let class = wide(CLASS);
        let instance = unsafe { GetModuleHandleW(null()) };
        let mut info: WNDCLASSW = unsafe { std::mem::zeroed() };
        info.style = CS_DROPSHADOW;
        info.lpfnWndProc = Some(procedure);
        info.hInstance = instance;
        info.lpszClassName = class.as_ptr();
        info.hCursor = unsafe { LoadCursorW(null_mut(), IDC_ARROW) };

        if unsafe { RegisterClassW(&info) } == 0 {
            return Err(Error::last("mendaftarkan jendela"));
        }

        let handle = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                wide(title).as_ptr(),
                WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX | WS_VISIBLE,
                (GetSystemMetrics(SM_CXSCREEN) - width) / 2,
                (GetSystemMetrics(SM_CYSCREEN) - height) / 2,
                width,
                height,
                null_mut(),
                null_mut(),
                instance,
                null(),
            )
        };
        if handle.is_null() {
            return Err(Error::last("membuat jendela"));
        }
        let window = Self { handle, scale };
        window.decorate(DWMWA_WINDOW_CORNER_PREFERENCE as u32, DWMWCP_ROUND as u32);
        window.decorate(DWMWA_BORDER_COLOR as u32, BORDER.swap_bytes() >> 8);
        Ok(window)
    }

    pub fn run(&self, interval: u32, mut handle: impl FnMut(Event)) {
        unsafe { SetTimer(self.handle, 1, interval, None) };
        let mut message: MSG = unsafe { std::mem::zeroed() };
        while unsafe { GetMessageW(&mut message, null_mut(), 0, 0) } > 0 {
            let own = message.hwnd == self.handle;
            match message.message {
                WM_TIMER if own => handle(Event::Tick),
                WM_PAINT if own => handle(Event::Paint),
                WM_MOUSEMOVE if own => {
                    self.track_leave();
                    let (x, y) = self.logical(message.lParam);
                    handle(Event::Move(x, y));
                }
                WM_MOUSELEAVE if own => handle(Event::Leave),
                WM_LBUTTONUP if own => {
                    let (x, y) = self.logical(message.lParam);
                    handle(Event::Click(x, y));
                }
                _ => unsafe {
                    TranslateMessage(&message);
                    DispatchMessageW(&message);
                },
            }
        }
    }

    pub fn paint(&self, draw: impl FnOnce(&Canvas)) {
        canvas::paint(self.handle, self.scale, draw);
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

    fn logical(&self, lparam: LPARAM) -> (i32, i32) {
        let (x, y) = coordinates(lparam);
        ((x as f32 / self.scale) as i32, (y as f32 / self.scale) as i32)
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

    fn decorate(&self, attribute: u32, value: u32) {
        unsafe {
            DwmSetWindowAttribute(
                self.handle,
                attribute,
                (&raw const value).cast(),
                size_of::<u32>() as u32,
            )
        };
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
    match message {
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            0
        }
        WM_NCHITTEST => {
            let (x, y) = coordinates(lparam);
            let mut point = POINT { x, y };
            unsafe { ScreenToClient(window, &mut point) };
            let scale = scale();
            let caption = (point.y as f32) < TITLE_HEIGHT as f32 * scale
                && (point.x as f32) < MINIMIZE_LEFT as f32 * scale;
            (if caption { HTCAPTION } else { HTCLIENT }) as LRESULT
        }
        _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
}