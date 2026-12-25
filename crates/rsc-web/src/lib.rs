//! The client and the server for a browser. The page has an instance of its own for each, see web/.
//!
//! Text and bytes go through one buffer: JavaScript asks for `room`, fills it and calls a function, and what a function
//! leaves in the buffer is as long as the number it returns. Errors come back as text too, and nothing means that all is well.

pub mod client;
pub mod pack;
pub mod server;

use std::cell::RefCell;

thread_local! {
    static BUFFER: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Makes room for bytes that the next function gets.
#[unsafe(no_mangle)]
pub extern "C" fn room(len: usize) -> *mut u8 {
    BUFFER.with_borrow_mut(|buffer| {
        buffer.clear();
        buffer.resize(len, 0);
        buffer.as_mut_ptr()
    })
}

/// Where the bytes are that the last function left.
#[unsafe(no_mangle)]
pub extern "C" fn buffer() -> *const u8 {
    BUFFER.with_borrow(|buffer| buffer.as_ptr())
}

fn given() -> Vec<u8> {
    BUFFER.take()
}

fn given_text() -> String {
    String::from_utf8_lossy(&given()).into_owned()
}

fn give(bytes: impl Into<Vec<u8>>) -> usize {
    let bytes = bytes.into();
    let len = bytes.len();
    BUFFER.set(bytes);
    len
}

fn give_error<E: ToString>(result: Result<(), E>) -> usize {
    give(result.map_or_else(|error| error.to_string(), |()| String::new()))
}

/// Takes the pack of files that everything else needs.
#[unsafe(no_mangle)]
pub extern "C" fn take_files() -> usize {
    give_error(pack::open(given()))
}
