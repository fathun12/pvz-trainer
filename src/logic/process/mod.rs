mod handle;
mod memory;
pub mod module;

use std::os::windows::io::{AsRawHandle, OwnedHandle};

use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::Foundation::STILL_ACTIVE;
use windows_sys::Win32::System::Threading::{
    GetExitCodeProcess, OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_OPERATION,
    PROCESS_VM_READ, PROCESS_VM_WRITE,
};

use crate::logic::error::{Error, Result};

pub struct Process {
    pub pid: u32,
    handle: OwnedHandle,
}

impl Process {
    pub fn open(name: &str) -> Result<Self> {
        let pid = find_pid(name)?;
        let access =
            PROCESS_QUERY_INFORMATION | PROCESS_VM_OPERATION | PROCESS_VM_READ | PROCESS_VM_WRITE;
        let handle = handle::own(unsafe { OpenProcess(access, 0, pid) }, "membuka proses")?;
        Ok(Self { pid, handle })
    }

    pub fn is_running(&self) -> bool {
        let mut code = 0;
        let ok = unsafe { GetExitCodeProcess(self.handle.as_raw_handle(), &mut code) };
        ok != 0 && code == STILL_ACTIVE as u32
    }
}

fn find_pid(name: &str) -> Result<u32> {
    let snapshot = handle::own(
        unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) },
        "membuat snapshot proses",
    )?;
    let raw = snapshot.as_raw_handle();
    let mut entry: PROCESSENTRY32W = unsafe { std::mem::zeroed() };
    entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;

    let mut has_entry = unsafe { Process32FirstW(raw, &mut entry) } != 0;
    while has_entry {
        if name_matches(&entry.szExeFile, name) {
            return Ok(entry.th32ProcessID);
        }
        has_entry = unsafe { Process32NextW(raw, &mut entry) } != 0;
    }
    Err(Error::ProcessNotFound)
}

fn name_matches(wide: &[u16], name: &str) -> bool {
    let length = wide.iter().position(|&c| c == 0).unwrap_or(wide.len());
    String::from_utf16_lossy(&wide[..length]).eq_ignore_ascii_case(name)
}