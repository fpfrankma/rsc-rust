//! The server on a port, with its accounts in files.

use crate::{Host, Link, Options, TICK_MILLIS, files::Folder, problems};
use rsc_proto::rsa::Key;
use std::{
    error::Error,
    io::{ErrorKind, Read, Write},
    net::{IpAddr, Ipv4Addr, TcpListener, TcpStream},
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};

const TICK: Duration = Duration::from_millis(TICK_MILLIS);
/// After a longer pause than this many ticks the world goes on from where it was, instead of catching up.
const MAX_BEHIND: u32 = 5;
/// How long a client may take to get into the game, and to take its last bytes.
const PATIENCE: Duration = Duration::from_secs(30);
/// Clients that let this much pile up are not reading.
const TOO_MUCH: usize = 1 << 20;

/// Lines such as `port = 43596`.
pub struct Settings {
    /// Only this computer can connect unless another address is given here.
    pub address: IpAddr,
    /// 0 takes any that is free.
    pub port: u16,
    /// The folder of the original server, with its maps and definitions.
    pub data: PathBuf,
    /// Where accounts and the key are kept.
    pub accounts: PathBuf,
    pub members: bool,
    /// Whether anybody can come in under a new name.
    pub open: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            address: Ipv4Addr::LOCALHOST.into(),
            port: 43594,
            data: "reference/openrsc/server".into(),
            accounts: "cache/accounts".into(),
            members: true,
            open: false,
        }
    }
}

impl Settings {
    pub fn parse(text: &str) -> Result<Self, Box<dyn Error>> {
        let mut settings = Self::default();
        for line in text.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('#')) {
            let (name, value) = line.split_once('=').ok_or_else(|| format!("expected name = value, not {line:?}"))?;
            let value = value.trim();
            match name.trim() {
                "address" => settings.address = value.parse()?,
                "port" => settings.port = value.parse()?,
                "data" => settings.data = value.into(),
                "accounts" => settings.accounts = value.into(),
                "members" => settings.members = value.parse()?,
                "open" => settings.open = value.parse()?,
                name => return Err(format!("unknown setting {name:?}").into()),
            }
        }
        Ok(settings)
    }
}

struct Client {
    stream: TcpStream,
    link: Link,
    out: Vec<u8>,
    /// When it came, or when it was last in the game.
    since: Instant,
}

impl Client {
    /// Moves what there is to move. False once there is nothing more to do for it.
    fn serve(&mut self, host: &Host) -> bool {
        let mut buffer = [0; 4096];
        // Whoever sends more than this waits for the next round.
        for _ in 0..4 {
            match self.stream.read(&mut buffer) {
                Ok(0) => self.link.close(),
                Ok(len) => {
                    self.link.push(host, &buffer[..len]);
                    continue;
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => {}
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(_) => self.link.close(),
            }
            break;
        }
        self.out.extend(self.link.take());
        while !self.out.is_empty() {
            match self.stream.write(&self.out) {
                Ok(0) => return self.lost(),
                Ok(len) => drop(self.out.drain(..len)),
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(_) => return self.lost(),
            }
        }
        if self.link.is_in_game() {
            self.since = Instant::now();
        }
        if self.out.len() > TOO_MUCH || self.since.elapsed() > PATIENCE {
            return self.lost();
        }
        self.link.is_open() || !self.out.is_empty()
    }

    fn lost(&self) -> bool {
        self.link.close();
        false
    }
}

/// Runs the server until `go_on`, which is asked about a hundred times a second, says no. `ready` is told the port and the
/// public key once clients can come. Returns an error if any final account save failed, even if a recovery copy was made.
pub fn serve(settings: &Settings, ready: impl FnOnce(u16, &Key), mut go_on: impl FnMut(&Host) -> bool) -> Result<(), Box<dyn Error>> {
    let mut folder = Folder::open(&settings.accounts)?;
    let (public, private) = folder.keys()?;
    let listener = TcpListener::bind((settings.address, settings.port))?;
    listener.set_nonblocking(true)?;
    let port = listener.local_addr()?.port();
    let host = Host::new(crate::folder(&settings.data), private, &Options { members: settings.members, open: settings.open }, folder.accounts()?);
    ready(port, &public);

    let mut clients: Vec<Client> = Vec::new();
    let mut due = Instant::now();
    while go_on(&host) {
        while let Ok((stream, from)) = listener.accept() {
            if stream.set_nonblocking(true).and(stream.set_nodelay(true)).is_ok() {
                clients.push(Client { stream, link: Link::new(&host, &from.ip().to_string()), out: Vec::new(), since: Instant::now() });
            }
        }
        let now = Instant::now();
        if now >= due {
            host.tick();
            if let Err(error) = folder.save(host.changed()) {
                eprintln!("Could not save accounts, trying again soon: {error}");
            }
            problems().iter().for_each(|problem| eprintln!("{problem}"));
            due = if now > due + TICK * MAX_BEHIND { now } else { due } + TICK;
        }
        clients.retain_mut(|client| client.serve(&host));
        thread::sleep(due.saturating_duration_since(Instant::now()).min(Duration::from_millis(10)));
    }
    host.stop();
    let result = folder.finish(host.changed());
    problems().iter().for_each(|problem| eprintln!("{problem}"));
    clients.retain_mut(|client| client.serve(&host));
    result?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_parse() {
        let settings = Settings::parse("# mine\nport = 1\nmembers=false\n").unwrap();
        assert_eq!((settings.port, settings.members, settings.address.is_loopback()), (1, false, true));
        for bad in ["port", "port = x", "address = here", "members = 1", "colour = red"] {
            assert!(Settings::parse(bad).is_err(), "{bad:?}");
        }
    }
}
