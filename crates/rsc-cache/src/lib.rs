//! Readers for the RuneScape Classic cache (client revision 204).

pub mod archive;
pub mod bzip;
pub mod defs;
pub mod landscape;
pub mod model;
pub mod sprite;

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CacheError {
    /// Ran out of bytes while reading the named thing.
    Truncated(&'static str),
    /// The bytes are there but make no sense.
    Corrupt(&'static str),
    /// The archive has no entry with this name.
    Missing(String),
}

impl fmt::Display for CacheError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated(what) => write!(f, "ran out of data reading {what}"),
            Self::Corrupt(what) => write!(f, "corrupt data: {what}"),
            Self::Missing(name) => write!(f, "no archive entry named {name}"),
        }
    }
}

impl std::error::Error for CacheError {}

pub type Result<T> = std::result::Result<T, CacheError>;

/// Big-endian cursor over a cache file.
struct Bytes<'a> {
    data: &'a [u8],
    pos: usize,
    what: &'static str,
}

impl Bytes<'_> {
    fn u8(&mut self) -> Result<u8> {
        let byte = *self.data.get(self.pos).ok_or(CacheError::Truncated(self.what))?;
        self.pos += 1;
        Ok(byte)
    }

    fn u16(&mut self) -> Result<u16> {
        Ok(u16::from_be_bytes([self.u8()?, self.u8()?]))
    }
}
