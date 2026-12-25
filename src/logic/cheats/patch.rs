use crate::logic::error::{Error, Result};
use crate::logic::process::Process;
use crate::logic::scan::Signature;

pub struct Patch {
    pub signature: Signature,
    pub original: &'static [u8],
    pub patched: &'static [u8],
}

impl Patch {
    pub fn locate(&self, process: &Process, base: usize, image: &[u8]) -> Result<usize> {
        let address = base + self.signature.find(image)?;
        let mut current = vec![0; self.original.len()];
        process.read_into(address, &mut current)?;
        if current != self.original && current != self.patched {
            return Err(Error::UnexpectedBytes(self.signature.name));
        }
        self.set(process, address, false)?;
        Ok(address)
    }

    pub fn set(&self, process: &Process, address: usize, enabled: bool) -> Result<()> {
        let bytes = if enabled { self.patched } else { self.original };
        process.write(address, bytes)
    }
}