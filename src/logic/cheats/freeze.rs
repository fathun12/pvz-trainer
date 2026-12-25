use crate::logic::error::Result;
use crate::logic::process::Process;

pub struct Freeze {
    pub owner: usize,
    pub field: usize,
    pub value: u32,
}

impl Freeze {
    pub fn apply(&self, process: &Process, app: usize) -> Result<()> {
        let address = process.read_pointer(app + self.owner)? + self.field;
        if process.read_u32(address)? != self.value {
            process.write(address, &self.value.to_le_bytes())?;
        }
        Ok(())
    }
}