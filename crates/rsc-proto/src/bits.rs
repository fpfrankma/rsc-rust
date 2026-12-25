//! The packed fields of the player and npc movement packets, highest bit first.

use crate::packet::{Result, Short};

#[derive(Debug, Clone)]
pub struct BitReader<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> BitReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, at: 0 }
    }

    pub fn left(&self) -> usize {
        self.data.len() * 8 - self.at
    }

    /// Looks at the next `len` bits without using them up.
    pub fn peek(&self, len: usize) -> Result<i32> {
        if len > self.left() {
            return Err(Short);
        }
        Ok((self.at..self.at + len).fold(0, |value, bit| {
            value << 1 | i32::from(self.data[bit / 8] >> (7 - bit % 8) & 1)
        }))
    }

    pub fn take(&mut self, len: usize) -> Result<i32> {
        let value = self.peek(len)?;
        self.at += len;
        Ok(value)
    }

    pub fn flag(&mut self) -> Result<bool> {
        Ok(self.take(1)? != 0)
    }

    /// A two's complement number.
    pub fn signed(&mut self, len: usize) -> Result<i32> {
        let value = self.take(len)?;
        Ok(if value >> (len - 1) != 0 { value - (1 << len) } else { value })
    }
}

#[derive(Debug, Clone, Default)]
pub struct BitWriter {
    data: Vec<u8>,
    len: usize,
}

impl BitWriter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds the low `len` bits of `value`.
    pub fn put(&mut self, value: i32, len: usize) -> &mut Self {
        for bit in (0..len).rev() {
            if self.len.is_multiple_of(8) {
                self.data.push(0);
            }
            self.data[self.len / 8] |= ((value >> bit & 1) as u8) << (7 - self.len % 8);
            self.len += 1;
        }
        self
    }

    /// The bytes so far, with the last one filled up with zeros.
    pub fn finish(self) -> Vec<u8> {
        self.data
    }
}
