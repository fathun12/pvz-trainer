use std::{fmt, io};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Copy)]
pub enum Error {
    ProcessNotFound,
    ModuleNotFound,
    InvalidPattern,
    SignatureNotFound(&'static str),
    UnexpectedBytes(&'static str),
    NotInLevel,
    Win32 { context: &'static str, code: u32 },
}

impl Error {
    pub fn last(context: &'static str) -> Self {
        Self::Win32 {
            context,
            code: io::Error::last_os_error().raw_os_error().unwrap_or_default() as u32,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ProcessNotFound => f.write_str("game belum berjalan"),
            Self::ModuleNotFound => f.write_str("modul game tidak ditemukan"),
            Self::InvalidPattern => f.write_str("format signature salah"),
            Self::SignatureNotFound(name) => write!(f, "signature {name} tidak cocok tepat satu kali"),
            Self::UnexpectedBytes(name) => write!(f, "byte {name} tidak sesuai"),
            Self::NotInLevel => f.write_str("belum masuk level"),
            Self::Win32 { context, code } => write!(f, "gagal {context} (kode {code})"),
        }
    }
}