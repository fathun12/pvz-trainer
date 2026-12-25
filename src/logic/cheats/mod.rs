mod catalog;
mod freeze;
mod patch;

pub use catalog::CATALOG;
use catalog::Action;

use super::error::Result;
use super::process::Process;

pub struct Cheats {
    addresses: [Result<Vec<usize>>; CATALOG.len()],
    enabled: [bool; CATALOG.len()],
}

impl Cheats {
    pub fn new(process: &Process, base: usize, image: &[u8]) -> Self {
        Self {
            addresses: std::array::from_fn(|index| match &CATALOG[index].action {
                Action::Freeze(_) => Ok(Vec::new()),
                Action::Patch(patches) => patches
                    .iter()
                    .map(|patch| patch.locate(process, base, image))
                    .collect(),
            }),
            enabled: [false; CATALOG.len()],
        }
    }

    pub fn is_enabled(&self, index: usize) -> bool {
        self.enabled[index]
    }

    pub fn toggle(&mut self, process: &Process, index: usize) -> Result<bool> {
        let addresses = self.addresses[index].as_ref().map_err(|error| *error)?;
        let enabled = !self.enabled[index];
        if let Action::Patch(patches) = &CATALOG[index].action {
            for (patch, &address) in patches.iter().zip(addresses) {
                patch.set(process, address, enabled)?;
            }
        }
        self.enabled[index] = enabled;
        Ok(enabled)
    }

    pub fn apply(&self, process: &Process, app: usize) -> Result<()> {
        CATALOG
            .iter()
            .zip(self.enabled)
            .filter_map(|(cheat, enabled)| match &cheat.action {
                Action::Freeze(freeze) if enabled => Some(freeze.apply(process, app)),
                _ => None,
            })
            .fold(Ok(()), Result::and)
    }

    pub fn restore(&mut self, process: &Process) {
        for index in 0..CATALOG.len() {
            if self.enabled[index] {
                let _ = self.toggle(process, index);
            }
        }
    }
}