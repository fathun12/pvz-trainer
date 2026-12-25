use std::ffi::c_void;
use std::os::windows::io::AsRawHandle;

use windows_sys::Win32::System::Diagnostics::Debug::{
    FlushInstructionCache, ReadProcessMemory, WriteProcessMemory,
};
use windows_sys::Win32::System::Memory::{PAGE_EXECUTE_READWRITE, VirtualProtectEx};

use super::Process;
use crate::logic::error::{Error, Result};

impl Process {
    pub fn read<const N: usize>(&self, address: usize) -> Result<[u8; N]> {
        let mut buffer = [0u8; N];
        self.read_into(address, &mut buffer)?;
        Ok(buffer)
    }

    pub fn read_into(&self, address: usize, buffer: &mut [u8]) -> Result<()> {
        let mut count = 0;
        let ok = unsafe {
            ReadProcessMemory(
                self.handle.as_raw_handle(),
                address as *const c_void,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                &mut count,
            )
        };
        ensure(ok != 0 && count == buffer.len(), "membaca memori")
    }

    pub fn read_u32(&self, address: usize) -> Result<u32> {
        self.read(address).map(u32::from_le_bytes)
    }

    pub fn read_pointer(&self, address: usize) -> Result<usize> {
        match self.read_u32(address)? {
            0 => Err(Error::NotInLevel),
            pointer => Ok(pointer as usize),
        }
    }

    pub fn write(&self, address: usize, data: &[u8]) -> Result<()> {
        let handle = self.handle.as_raw_handle();
        let target = address as *const c_void;
        let mut protection = 0;
        let unlocked = unsafe {
            VirtualProtectEx(handle, target, data.len(), PAGE_EXECUTE_READWRITE, &mut protection)
        };
        ensure(unlocked != 0, "membuka proteksi memori")?;

        let mut count = 0;
        let ok = unsafe {
            WriteProcessMemory(handle, target, data.as_ptr().cast(), data.len(), &mut count)
        };
        let result = ensure(ok != 0 && count == data.len(), "menulis memori");

        unsafe {
            VirtualProtectEx(handle, target, data.len(), protection, &mut protection);
            FlushInstructionCache(handle, target, data.len());
        }
        result
    }
}

fn ensure(success: bool, context: &'static str) -> Result<()> {
    if success {
        Ok(())
    } else {
        Err(Error::last(context))
    }
}