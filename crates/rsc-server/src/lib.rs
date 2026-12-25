//! The game server's engine. `port` is translated from the original by tools/translate, `native` is written by hand.
#![allow(clippy::all, unused, non_snake_case, non_upper_case_globals, unreachable_code)]

pub mod native;
pub mod port;

pub mod prelude {
    pub use crate::native::*;
    pub use crate::port::ids::*;
    pub use crate::port::*;
    pub use rsc_java::*;
}
