mod pattern;

use pattern::Pattern;

use super::error::{Error, Result};

pub struct Signature {
    pub name: &'static str,
    pub pattern: &'static str,
    pub offset: usize,
}

impl Signature {
    pub fn find(&self, image: &[u8]) -> Result<usize> {
        Pattern::parse(self.pattern)?
            .find_unique(image)
            .map(|start| start + self.offset)
            .ok_or(Error::SignatureNotFound(self.name))
    }
}