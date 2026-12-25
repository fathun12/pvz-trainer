use crate::logic::error::{Error, Result};

pub struct Pattern(Vec<Option<u8>>);

impl Pattern {
    pub fn parse(text: &str) -> Result<Self> {
        let bytes = text
            .split_whitespace()
            .map(|token| match token {
                "??" => Ok(None),
                hex => u8::from_str_radix(hex, 16)
                    .map(Some)
                    .map_err(|_| Error::InvalidPattern),
            })
            .collect::<Result<Vec<_>>>()?;

        if bytes.is_empty() {
            return Err(Error::InvalidPattern);
        }
        Ok(Self(bytes))
    }

    pub fn find_unique(&self, data: &[u8]) -> Option<usize> {
        let mut hits = data
            .windows(self.0.len())
            .enumerate()
            .filter(|(_, window)| self.matches(window))
            .map(|(index, _)| index);

        let first = hits.next()?;
        hits.next().is_none().then_some(first)
    }

    fn matches(&self, window: &[u8]) -> bool {
        self.0
            .iter()
            .zip(window)
            .all(|(expected, actual)| expected.is_none_or(|byte| byte == *actual))
    }
}