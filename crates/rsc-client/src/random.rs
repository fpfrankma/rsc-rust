//! The generator behind Java's `Math.random`, so that runs can be repeated against the original.

use std::{cell::Cell, rc::Rc};

/// Copies draw from the same sequence.
#[derive(Clone)]
pub struct Random(Rc<Cell<i64>>);

impl Random {
    pub fn new(seed: i64) -> Self {
        Self(Rc::new(Cell::new((seed ^ 0x5_deec_e66d) & 0xffff_ffff_ffff)))
    }

    fn bits(&mut self, count: i64) -> i64 {
        self.0.set(self.0.get().wrapping_mul(0x5_deec_e66d).wrapping_add(11) & 0xffff_ffff_ffff);
        self.0.get() >> (48 - count)
    }

    /// From 0 up to but not including 1.
    pub fn fraction(&mut self) -> f64 {
        ((self.bits(26) << 27) + self.bits(27)) as f64 / (1_i64 << 53) as f64
    }

    /// From 0 up to but not including `limit`.
    pub fn below(&mut self, limit: i32) -> i32 {
        (self.fraction() * f64::from(limit)) as i32
    }
}
