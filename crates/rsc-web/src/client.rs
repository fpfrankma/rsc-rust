//! What the page calls to play. It calls `client_tick` fifty times a second.

use crate::{give, give_error, given, given_text, pack};
use rsc_cache::archive::Archive;
use rsc_client::{game::{Button, Game, Key, Setup}, net::Transport};
use rsc_host::files::read_keys;
use std::{cell::RefCell, error::Error, io::{self, ErrorKind}};

/// Special keys come as these, others as the character they write.
const KEYS: [(u32, Key); 6] = [
    (0x11_0000, Key::Backspace),
    (0x11_0001, Key::Enter),
    (0x11_0002, Key::Tab),
    (0x11_0003, Key::Left),
    (0x11_0004, Key::Right),
    (0x11_0005, Key::F1),
];

#[cfg(target_family = "wasm")]
#[link(wasm_import_module = "page")]
unsafe extern "C" {
    /// Opens a connection to the server, in place of any before.
    safe fn connect();
    fn send(bytes: *const u8, len: usize);
}

#[cfg(not(target_family = "wasm"))]
fn connect() {}
#[cfg(not(target_family = "wasm"))]
unsafe fn send(_: *const u8, _: usize) {}

/// What the server sent.
#[derive(Default)]
struct Arrived {
    bytes: Vec<u8>,
    over: bool,
}

thread_local! {
    static GAME: RefCell<Option<Game>> = const { RefCell::new(None) };
    static ARRIVED: RefCell<Arrived> = RefCell::default();
    static PICTURE: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

struct Page;

impl Transport for Page {
    fn send(&mut self, bytes: &[u8]) -> io::Result<()> {
        // SAFETY: The page copies the bytes before it returns.
        unsafe { send(bytes.as_ptr(), bytes.len()) };
        Ok(())
    }

    fn receive(&mut self, sink: &mut dyn FnMut(&[u8])) -> io::Result<()> {
        let arrived = ARRIVED.with_borrow_mut(|arrived| std::mem::take(&mut arrived.bytes));
        if !arrived.is_empty() {
            sink(&arrived);
        } else if ARRIVED.with_borrow(|arrived| arrived.over) {
            return Err(ErrorKind::ConnectionAborted.into());
        }
        Ok(())
    }
}

fn start(members: bool, seed: i64, keys: &str) -> Result<(), Box<dyn Error>> {
    let connect = Box::new(|| {
        ARRIVED.take();
        connect();
        Ok(Box::new(Page) as _)
    });
    let setup = Setup { members, seed, key: read_keys(keys)?.0, connect };
    GAME.set(Some(Game::load(setup, |name| Ok(Archive::from_file(&pack::read(&format!("client/{name}"))?)?))?));
    Ok(())
}

fn with<T: Default>(play: impl FnOnce(&mut Game) -> T) -> T {
    GAME.with_borrow_mut(|game| game.as_mut().map(play).unwrap_or_default())
}

/// The buffer has the server's file of keys.
#[unsafe(no_mangle)]
pub extern "C" fn client_start(members: bool, seed: i64) -> usize {
    give_error(start(members, seed, &given_text()))
}

/// The buffer has what the server sent.
#[unsafe(no_mangle)]
pub extern "C" fn client_receive() {
    let bytes = given();
    ARRIVED.with_borrow_mut(|arrived| arrived.bytes.extend(bytes));
}

/// The server has ended the connection.
#[unsafe(no_mangle)]
pub extern "C" fn client_over() {
    ARRIVED.with_borrow_mut(|arrived| arrived.over = true);
}

#[unsafe(no_mangle)]
pub extern "C" fn client_tick() {
    with(Game::tick);
}

/// Gives the picture: 512 by 346 dots of red, green, blue and 255.
#[unsafe(no_mangle)]
pub extern "C" fn client_draw() -> *const u8 {
    with(|game| {
        game.draw();
        PICTURE.with_borrow_mut(|picture| {
            picture.clear();
            picture.extend(game.surface.pixels.iter().flat_map(|dot| [(dot >> 16) as u8, (dot >> 8) as u8, *dot as u8, 255]));
        });
    });
    PICTURE.with_borrow(|picture| picture.as_ptr())
}

/// Gives a sound to play in place of the one before, if there is one: 16-bit samples, 8000 a second.
#[unsafe(no_mangle)]
pub extern "C" fn client_sound() -> usize {
    let sound = with(|game| std::iter::from_fn(|| game.take_sound()).last());
    give(sound.unwrap_or_default().into_iter().flat_map(i16::to_le_bytes).collect::<Vec<_>>())
}

#[unsafe(no_mangle)]
pub extern "C" fn client_mouse(x: i32, y: i32) {
    with(|game| game.mouse_moved(x, y));
}

#[unsafe(no_mangle)]
pub extern "C" fn client_press(x: i32, y: i32, right: bool) {
    with(|game| game.mouse_down(x, y, if right { Button::Right } else { Button::Left }));
}

#[unsafe(no_mangle)]
pub extern "C" fn client_release(x: i32, y: i32) {
    with(|game| game.mouse_up(x, y));
}

#[unsafe(no_mangle)]
pub extern "C" fn client_key(key: u32, down: bool) {
    let special = KEYS.iter().find(|(code, _)| *code == key).map(|(_, key)| *key);
    if let Some(key) = special.or(char::from_u32(key).map(Key::Char)) {
        with(|game| if down { game.key_down(key) } else { game.key_up(key) });
    }
}
