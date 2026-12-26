use std::ptr::null_mut;
use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows_sys::w;

pub struct Theme {
    pub background: u32,
    pub surface: u32,
    pub hover: u32,
    pub text: u32,
    pub muted: u32,
    pub accent: u32,
    pub track: u32,
}

const LIGHT: Theme = Theme {
    background: 0xFFFFFF,
    surface: 0xF5F4F1,
    hover: 0xF0EFEC,
    text: 0x1F1E1D,
    muted: 0x73726C,
    accent: 0xD97757,
    track: 0xD8D6CF,
};

const DARK: Theme = Theme {
    background: 0x262624,
    surface: 0x30302E,
    hover: 0x3A3A37,
    text: 0xF5F4EF,
    muted: 0xA6A39A,
    accent: 0xD97757,
    track: 0x55534D,
};

pub fn current() -> &'static Theme {
    let mut light = 1u32;
    let mut size = size_of::<u32>() as u32;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            null_mut(),
            (&raw mut light).cast(),
            &mut size,
        );
    }
    if light == 0 { &DARK } else { &LIGHT }
}