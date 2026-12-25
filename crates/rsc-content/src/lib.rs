//! The game's content. All of it is translated from the original by tools/translate.
#![allow(clippy::all, unused, non_snake_case, non_upper_case_globals, unreachable_code)]

pub mod port;

pub mod prelude {
    pub use crate::port::*;
    pub use rsc_server::prelude::*;
}

pub use port::scripts::scripts;
