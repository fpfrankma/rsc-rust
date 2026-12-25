//! Big-endian packet bodies.

use std::fmt;

/// A packet ended before a field did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Short;

impl fmt::Display for Short {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("packet is too short")
    }
}

impl std::error::Error for Short {}

pub type Result<T> = std::result::Result<T, Short>;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Writer(pub Vec<u8>);

impl Writer {
    pub fn new() -> Self {
        Self::default()
    }

    // Numbers are cut to size, as the original does.

    pub fn u8(&mut self, value: i32) -> &mut Self {
        self.bytes(&[value as u8])
    }

    pub fn u16(&mut self, value: i32) -> &mut Self {
        self.bytes(&(value as u16).to_be_bytes())
    }

    pub fn i32(&mut self, value: i32) -> &mut Self {
        self.bytes(&value.to_be_bytes())
    }

    pub fn i64(&mut self, value: i64) -> &mut Self {
        self.bytes(&value.to_be_bytes())
    }

    /// An item count: one byte below 128, otherwise four with the top bit set.
    pub fn count(&mut self, value: i32) -> &mut Self {
        if value < 128 { self.u8(value) } else { self.i32(value | i32::MIN) }
    }

    /// One byte per character. Anything past U+00FF is sent as `?`.
    pub fn text(&mut self, text: &str) -> &mut Self {
        self.0.extend(text.chars().map(|c| u8::try_from(c).unwrap_or(b'?')));
        self
    }

    pub fn bytes(&mut self, bytes: &[u8]) -> &mut Self {
        self.0.extend_from_slice(bytes);
        self
    }
}

#[derive(Debug, Clone)]
pub struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self(data)
    }

    pub fn left(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn bytes(&mut self, len: usize) -> Result<&'a [u8]> {
        let (taken, rest) = self.0.split_at_checked(len).ok_or(Short)?;
        self.0 = rest;
        Ok(taken)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N]> {
        let (taken, rest) = self.0.split_first_chunk().ok_or(Short)?;
        self.0 = rest;
        Ok(*taken)
    }

    pub fn u8(&mut self) -> Result<i32> {
        Ok(self.array::<1>()?[0].into())
    }

    pub fn i8(&mut self) -> Result<i32> {
        Ok(i8::from_be_bytes(self.array()?).into())
    }

    pub fn u16(&mut self) -> Result<i32> {
        Ok(u16::from_be_bytes(self.array()?).into())
    }

    pub fn i16(&mut self) -> Result<i32> {
        Ok(i16::from_be_bytes(self.array()?).into())
    }

    pub fn i32(&mut self) -> Result<i32> {
        Ok(i32::from_be_bytes(self.array()?))
    }

    pub fn i64(&mut self) -> Result<i64> {
        Ok(i64::from_be_bytes(self.array()?))
    }

    pub fn count(&mut self) -> Result<i32> {
        if *self.0.first().ok_or(Short)? < 128 { self.u8() } else { Ok(self.i32()? & i32::MAX) }
    }

    pub fn text(&mut self, len: usize) -> Result<String> {
        Ok(self.bytes(len)?.iter().map(|&byte| char::from(byte)).collect())
    }

    pub fn rest(&mut self) -> &'a [u8] {
        std::mem::take(&mut self.0)
    }

    pub fn rest_text(&mut self) -> String {
        self.rest().iter().map(|&byte| char::from(byte)).collect()
    }
}
