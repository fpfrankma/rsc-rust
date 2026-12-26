//! The server as a program: `rsc-host [settings file]`. See [`Settings`] for what the file holds.
//!
//! It takes commands while it runs: `register <name> <password>`, `players` and `stop`.

use rsc_host::{Host, files::Folder, tcp::{Settings, serve}};
use std::{error::Error, fs, process::ExitCode, sync::{atomic::{AtomicBool, Ordering}, mpsc}, thread};

static STOP: AtomicBool = AtomicBool::new(false);

/// Lets the server end properly when it is told to stop from outside.
fn listen_for_the_end() {
    extern "C" fn stop(_: i32) {
        STOP.store(true, Ordering::Relaxed);
    }
    unsafe extern "C" {
        fn signal(number: i32, handler: extern "C" fn(i32)) -> usize;
    }
    const INTERRUPT: i32 = 2;
    const TERMINATE: i32 = 15;
    // Sound: the handler only stores to an atomic, which is allowed at any time.
    unsafe {
        signal(INTERRUPT, stop);
        signal(TERMINATE, stop);
    }
}

fn command(host: &Host, line: &str) {
    match line.split_whitespace().collect::<Vec<_>>()[..] {
        [] => {}
        ["register", ref name @ .., password] if !name.is_empty() => match host.register(&name.join(" "), password) {
            Ok(()) => println!("{} can come in now", name.join(" ")),
            Err(why) => println!("{why}"),
        },
        ["players"] => println!("{} in the game", host.players()),
        ["stop"] => STOP.store(true, Ordering::Relaxed),
        _ => println!("register <name> <password>, players or stop"),
    }
}

/// The error as a text, and not as Rust shows it for looking into.
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let path = std::env::args().nth(1).unwrap_or("cache/host.conf".into());
    let text = fs::read_to_string(&path).map_err(|error| format!("{path}: {error}"))?;
    let settings = Settings::parse(&text).map_err(|error| format!("{path}: {error}"))?;
    listen_for_the_end();
    let (sender, commands) = mpsc::channel();
    thread::spawn(move || std::io::stdin().lines().map_while(Result::ok).try_for_each(|line| sender.send(line)));
    let ready = |port, key: &_| match Folder::open(&settings.accounts).and_then(|folder| folder.tell_clients(port, settings.members, key)) {
        Ok(path) => println!("Ready on {}:{port}. Clients find it with {}", settings.address, path.display()),
        Err(error) => println!("Ready on {}:{port}, but could not write that down for clients: {error}", settings.address),
    };
    serve(&settings, ready, |host| {
        commands.try_iter().for_each(|line| command(host, &line));
        !STOP.load(Ordering::Relaxed)
    })?;
    println!("Stopped");
    Ok(())
}
