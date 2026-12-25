//! What code translated from Java needs. Everything here behaves as in Java, down to what is an error and when.

mod array;
mod class;
mod error;
mod later;
mod library;
mod list;
mod map;
mod memory;
mod text;
mod value;

pub use array::*;
pub use class::*;
pub use error::*;
pub use later::*;
pub use library::*;
pub use list::*;
pub use map::*;
pub use memory::*;
pub use text::*;
pub use value::*;

pub use std::ops::Deref;
