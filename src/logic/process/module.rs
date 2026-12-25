use std::os::windows::io::AsRawHandle;

use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, MODULEENTRY32W, Module32FirstW, Module32NextW, TH32CS_SNAPMODULE,
    TH32CS_SNAPMODULE32,
};

use super::{Process, handle, name_matches};
use crate::logic::error::{Error, Result};

pub struct Module {
    pub base: usize,
    pub size: usize,
}

impl Module {
    pub fn image(&self, process: &Process) -> Vec<u8> {
        const PAGE: usize = 0x1000;
        let mut image = vec![0; self.size];
        for (index, chunk) in image.chunks_mut(PAGE).enumerate() {
            let _ = process.read_into(self.base + index * PAGE, chunk);
        }
        image
    }
}

pub fn find(pid: u32, name: &str) -> Result<Module> {
    let snapshot = handle::own(
        unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid) },
        "membuat snapshot modul",
    )?;
    let raw = snapshot.as_raw_handle();
    let mut entry: MODULEENTRY32W = unsafe { std::mem::zeroed() };
    entry.dwSize = size_of::<MODULEENTRY32W>() as u32;

    let mut has_entry = unsafe { Module32FirstW(raw, &mut entry) } != 0;
    while has_entry {
        if name_matches(&entry.szModule, name) {
            return Ok(Module {
                base: entry.modBaseAddr as usize,
                size: entry.modBaseSize as usize,
            });
        }
        has_entry = unsafe { Module32NextW(raw, &mut entry) } != 0;
    }
    Err(Error::ModuleNotFound)
}