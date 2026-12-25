use std::os::windows::io::{FromRawHandle, OwnedHandle};

use windows_sys::Win32::Foundation::{HANDLE, INVALID_HANDLE_VALUE};

use crate::logic::error::{Error, Result};

pub fn own(raw: HANDLE, context: &'static str) -> Result<OwnedHandle> {
    if raw.is_null() || raw == INVALID_HANDLE_VALUE {
        return Err(Error::last(context));
    }
    Ok(unsafe { OwnedHandle::from_raw_handle(raw) })
}