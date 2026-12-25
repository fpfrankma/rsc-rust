//! The client in a window: `rsc-desktop [settings file]`. See [`Settings`] for what the file holds.
//!
//! `rsc-desktop solo [settings file]` plays alone: it brings its own server, and takes that one's settings. New names
//! just log in with the password they want to have.

// Without the window nothing uses the rest.
#![cfg_attr(not(windows), allow(dead_code, unused_imports))]

#[cfg(windows)]
mod windows;

use rsc_cache::archive::Archive;
use rsc_client::{game::{Button, Game, Key, Setup}, net::Tcp};
use rsc_host::tcp;
use rsc_proto::rsa::{Key as RsaKey, Number};
use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
    sync::{Arc, atomic::{AtomicBool, Ordering}, mpsc::{Receiver, channel}},
    thread::{self, JoinHandle, sleep},
    time::{Duration, Instant, SystemTime},
};

const WIDTH: i32 = 512;
const HEIGHT: i32 = 346;
const TICK: Duration = Duration::from_millis(20);
/// After a longer pause than this many ticks the game goes on from where it was, instead of catching up.
const MAX_BEHIND: u32 = 50;

/// What the player did, in the game's own coordinates.
enum Event {
    Move(i32, i32),
    Down(i32, i32, Button),
    Up(i32, i32),
    KeyDown(Key),
    KeyUp(Key),
    Close,
}

/// Lines such as `port = 43596`. `modulus` is the server's public key, `cache` the folder with the original's files.
struct Settings {
    port: u16,
    modulus: Number,
    exponent: Number,
    members: bool,
    cache: PathBuf,
}

impl Settings {
    const CACHE: &str = "reference/mudclient204/data204";

    fn parse(text: &str) -> Result<Self, Box<dyn Error>> {
        let (mut port, mut modulus, mut exponent) = (None, None, "65537");
        let (mut members, mut cache) = (true, PathBuf::from(Self::CACHE));
        for line in text.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('#')) {
            let (name, value) = line.split_once('=').ok_or_else(|| format!("expected name = value, not {line:?}"))?;
            let value = value.trim();
            match name.trim() {
                "port" => port = Some(value.parse()?),
                "modulus" => modulus = Some(value),
                "exponent" => exponent = value,
                "members" => members = value.parse()?,
                "cache" => cache = value.into(),
                name => return Err(format!("unknown setting {name:?}").into()),
            }
        }
        Ok(Self {
            port: port.ok_or("no port")?,
            modulus: modulus.and_then(Number::from_decimal).ok_or("no modulus")?,
            exponent: Number::from_decimal(exponent).ok_or("exponent is not a number")?,
            members,
            cache,
        })
    }
}

/// Passes what the player did on to the game. Returns false once the window is closed.
fn handle(game: &mut Game, events: &Receiver<Event>) -> bool {
    // A press and its release in one go would never be seen, so what follows a press waits for the next tick.
    for event in events.try_iter() {
        match event {
            Event::Move(x, y) => game.mouse_moved(x, y),
            Event::Down(x, y, button) => {
                game.mouse_down(x, y, button);
                return true;
            }
            Event::Up(x, y) => game.mouse_up(x, y),
            Event::KeyDown(key) => {
                game.key_down(key);
                return true;
            }
            Event::KeyUp(key) => game.key_up(key),
            Event::Close => return false,
        }
    }
    true
}

/// A server that only this program knows of, in a thread of its own.
struct Solo {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Solo {
    fn start(path: Option<&Path>) -> Result<(Self, Settings), Box<dyn Error>> {
        let mut settings = tcp::Settings { accounts: "cache/solo".into(), ..tcp::Settings::default() };
        if let Some(path) = path {
            settings = tcp::Settings::parse(&fs::read_to_string(path)?)?;
        }
        settings.address = std::net::Ipv4Addr::LOCALHOST.into();
        (settings.port, settings.open) = (0, true);
        let members = settings.members;
        let stop = Arc::new(AtomicBool::new(false));
        let (sender, ready) = channel();
        let (failed, stopped) = (sender.clone(), stop.clone());
        let thread = thread::Builder::new().name("server".into()).spawn(move || {
            let tell = |port, key: &RsaKey| drop(sender.send(Ok((port, key.clone()))));
            if let Err(error) = tcp::serve(&settings, tell, |_| !stopped.load(Ordering::Relaxed)) {
                drop(failed.send(Err(error.to_string())));
            }
        })?;
        let solo = Self { stop, thread: Some(thread) };
        let (port, key) = ready.recv().map_err(|_| "the server did not start")??;
        let cache = Settings::CACHE.into();
        Ok((solo, Settings { port, modulus: key.modulus, exponent: key.exponent, members, cache }))
    }
}

impl Drop for Solo {
    /// Waits until everything is saved.
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if self.thread.take().is_some_and(|thread| thread.join().is_err()) {
            eprintln!("The server ended badly");
        }
    }
}

fn load(port: u16, modulus: Number, exponent: Number, members: bool, cache: &Path) -> Result<Game, Box<dyn Error>> {
    let seed = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH)?.as_nanos() as i64;
    let connect = Box::new(move || Ok(Box::new(Tcp::connect(("127.0.0.1", port))?) as _));
    let setup = Setup { members, seed, key: RsaKey { exponent, modulus }, connect };
    Game::load(setup, |name| Ok(Archive::from_file(&fs::read(cache.join(name))?)?))
}

#[cfg(not(windows))]
fn main() -> Result<(), Box<dyn Error>> {
    Err("the window is only written for Windows so far; web/build.sh makes the one for a browser, which has the server in it too".into())
}

#[cfg(windows)]
fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (_solo, settings) = if args.first().is_some_and(|arg| arg == "solo") {
        let (solo, settings) = Solo::start(args.get(1).map(Path::new))?;
        (Some(solo), settings)
    } else {
        let path = args.first().map_or("cache/client.conf", String::as_str);
        let text = fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
        (None, Settings::parse(&text).map_err(|error| format!("{path}: {error}"))?)
    };
    let Settings { port, modulus, exponent, members, cache } = settings;
    let (window, events) = windows::Window::open("RuneScape Classic", WIDTH, HEIGHT)?;
    let mut speaker = windows::Speaker::open();
    let mut game = load(port, modulus, exponent, members, &cache)?;
    let mut due = Instant::now();
    loop {
        let now = Instant::now();
        if now > due + TICK * MAX_BEHIND {
            due = now;
        }
        while due <= now {
            due += TICK;
            if !handle(&mut game, &events) {
                game.close();
                return Ok(());
            }
            game.tick();
        }
        // Only the last of several sounds would be heard.
        if let (Some(sound), Some(speaker)) = (std::iter::from_fn(|| game.take_sound()).last(), &mut speaker) {
            speaker.play(sound);
        }
        game.draw();
        window.show(&game.surface.pixels);
        sleep(due.saturating_duration_since(Instant::now()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Needs the originals in reference/, which are not part of the repository.
    #[test]
    fn solo_lets_newcomers_in() {
        let place = std::env::temp_dir().join(format!("rsc-solo-{}", std::process::id()));
        fs::create_dir_all(&place).unwrap();
        let conf = place.join("solo.conf");
        fs::write(&conf, format!("data = ../../reference/openrsc/server\naccounts = {}\n", place.display())).unwrap();
        let (solo, settings) = Solo::start(Some(&conf)).unwrap();
        let cache = Path::new("../..").join(Settings::CACHE);
        let mut game = load(settings.port, settings.modulus, settings.exponent, true, &cache).unwrap();
        let run = |game: &mut Game, ticks: u32| (0..ticks).for_each(|_| {
            game.tick();
            sleep(Duration::from_millis(5));
        });
        let press = |game: &mut Game, key| {
            game.key_down(key);
            run(game, 1);
        };
        run(&mut game, 5);
        game.mouse_moved(256, 290);
        game.mouse_down(256, 290, Button::Left);
        run(&mut game, 2);
        game.mouse_up(256, 290);
        run(&mut game, 2);
        "solo".chars().for_each(|c| press(&mut game, Key::Char(c)));
        press(&mut game, Key::Enter);
        "testpass".chars().for_each(|c| press(&mut game, Key::Char(c)));
        press(&mut game, Key::Enter);
        run(&mut game, 400);
        game.close();
        drop((game, solo));
        let saved = fs::read_to_string(place.join("1.account")).unwrap();
        assert!(saved.contains("solo") && !saved.contains("testpass"));
        assert!(saved.contains("last_ip\t127.0.0.1"), "{saved}");
        fs::remove_dir_all(place).unwrap();
    }

    #[test]
    fn settings_parse() {
        let settings = Settings::parse("# local\nport = 43596\nmodulus=3233\n\nmembers = false\n").unwrap();
        assert_eq!((settings.port, settings.members), (43596, false));
        for bad in ["port = 1", "modulus = 1", "port = x\nmodulus = 1", "port = 1\nmodulus = 1\nhost = a", "port"] {
            assert!(Settings::parse(bad).is_err(), "{bad:?}");
        }
    }
}
