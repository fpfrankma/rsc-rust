//! A client that only speaks the protocol comes in, does a few things, leaves, and comes back to a new server.
//! Needs the original server in reference/, which is not part of the repository.

use rsc_host::{Account, Host, Link, Options, TICK_MILLIS, folder, problems, set_clock};
use rsc_proto::{
    frame::{self, Decoder, Packet},
    isaac::Isaac,
    login::{Login, session_request},
    opcode::ClientOp,
    packet::Writer,
    rsa::Key,
};
use std::{cell::Cell, path::Path};

thread_local! {
    static NOW: Cell<i64> = const { Cell::new(1_767_614_400_000) };
}

fn tick(host: &Host) {
    NOW.set(NOW.get() + TICK_MILLIS as i64);
    set_clock(NOW.get());
    host.tick();
}

struct Visitor<'a> {
    host: &'a Host,
    link: Link,
    decoder: Decoder,
    cipher: Option<Isaac>,
}

impl<'a> Visitor<'a> {
    fn new(host: &'a Host) -> Self {
        Self { host, link: Link::new(host, "127.0.0.1"), decoder: Decoder::default(), cipher: None }
    }

    fn send(&mut self, opcode: ClientOp, body: &[u8]) {
        let mut out = Vec::new();
        frame::write(&mut out, opcode as u8, body, self.cipher.as_mut());
        // However the bytes are cut up, they mean the same.
        for part in out.chunks(3) {
            self.link.push(self.host, part);
        }
    }

    fn receive(&mut self) {
        self.decoder.push(&self.link.take());
    }

    /// The answer to a login.
    fn login(&mut self, key: &Key, name: &str, password: &str) -> u8 {
        // Too many logins at once are refused.
        (0..3).for_each(|_| tick(self.host));
        self.send(ClientOp::Session, &session_request(name));
        self.receive();
        let session = i64::from_be_bytes(self.decoder.raw().unwrap());
        let login = Login::new(name, password, false, session, [1, 2]);
        self.send(ClientOp::Login, &login.encode(key).unwrap());
        tick(self.host);
        self.receive();
        self.cipher = Some(Isaac::new(login.keys));
        self.decoder.cipher = Some(Isaac::new(login.keys));
        let [answer] = self.decoder.raw().unwrap();
        answer
    }

    fn packets(&mut self, ticks: u32) -> Vec<Packet> {
        for _ in 0..ticks {
            tick(self.host);
        }
        self.receive();
        std::iter::from_fn(|| self.decoder.next_packet()).collect()
    }
}

/// Where a player is, from the server's own packet about it.
fn place(packets: &[Packet]) -> (u32, u32) {
    let packet = packets.iter().rfind(|packet| packet.opcode == 191).expect("no place");
    let bits = u32::from_be_bytes(packet.body[..4].try_into().unwrap());
    (bits >> 21, bits >> 8 & 0x1fff)
}

fn start(key: Key, open: bool, accounts: Vec<(i32, Account)>) -> Host {
    set_clock(NOW.get());
    Host::new(folder(Path::new("../../reference/openrsc/server")), key, &Options { members: true, open }, accounts)
}

fn first(public: &Key, private: Key) -> Vec<(i32, Account)> {
    let host = start(private, false, vec![]);
    assert_eq!(Visitor::new(&host).login(public, "Oakley", "secret"), 3, "there is nobody yet");
    for (name, password) in [("O", "secret"), ("Oakleyoakleyo", "secret"), ("Mod Oak", "secret"), ("Oakley", "abc")] {
        assert!(host.register(name, password).is_err(), "{name} {password}");
    }
    host.register("Oakley", "secret").unwrap();
    assert!(host.register("oakley", "secret").is_err(), "the name is taken");
    assert_eq!(Visitor::new(&host).login(public, "Oakley", "public"), 3, "the wrong password");

    let mut visitor = Visitor::new(&host);
    assert_eq!(visitor.login(public, "Oakley", "secret"), 0);
    assert_eq!(Visitor::new(&host).login(public, "Oakley", "secret"), 4, "already there");
    let packets = visitor.packets(2);
    assert_eq!(place(&packets), (216, 744), "newcomers start on the island");
    assert!(packets.iter().any(|packet| packet.opcode == 59), "newcomers choose what they look like");
    visitor.send(ClientOp::Appearance, &[0, 1, 2, 0, 2, 8, 14, 3]);
    visitor.packets(2);
    let mut walk = Writer::new();
    walk.u16(217).u16(745);
    visitor.send(ClientOp::Walk, &walk.0);
    assert_eq!(place(&visitor.packets(4)), (217, 745));
    assert_eq!(host.players(), 1);

    host.stop();
    assert!(!visitor.link.is_open());
    assert_eq!(host.players(), 0);
    let accounts = host.changed();
    assert_eq!(accounts.len(), 1);
    assert_eq!(problems(), [""; 0]);
    accounts
}

fn second(public: &Key, private: Key, accounts: Vec<(i32, Account)>) {
    let host = start(private, true, accounts);
    let mut visitor = Visitor::new(&host);
    assert_eq!(visitor.login(public, "Oakley", "secret"), 0);
    let packets = visitor.packets(2);
    assert_eq!(place(&packets), (217, 745), "back where they left");
    assert!(packets.iter().all(|packet| packet.opcode != 59));
    assert_eq!(Visitor::new(&host).login(public, "Birch", "secret"), 0, "this one lets new names in");
    assert_eq!(host.players(), 2);

    // Noise ends the connection or does nothing.
    let mut state = 1u32;
    for len in [1, 5, 300, 5000, 100_000] {
        let mut link = Link::new(&host, "127.0.0.2");
        let noise = (0..len).map(|_| {
            state = state.wrapping_mul(1_103_515_245).wrapping_add(12345);
            (state >> 16) as u8
        });
        link.push(&host, &noise.collect::<Vec<_>>());
        tick(&host);
        link.take();
    }
    assert_eq!(host.players(), 2);
    assert_eq!(problems(), [""; 0]);
}

#[test]
fn a_visit() {
    let mut state = 1u64;
    let (public, private) = Key::pair(|| {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (state >> 32) as u32
    });
    // Each server needs a thread of its own.
    let accounts = std::thread::scope(|scope| scope.spawn(|| first(&public, private.clone())).join().unwrap());
    let text = accounts[0].1.write();
    assert!(!text.contains("secret"), "passwords are never kept as they are");
    let accounts = vec![(accounts[0].0, Account::read(&text).unwrap())];
    std::thread::scope(|scope| scope.spawn(|| second(&public, private, accounts)).join().unwrap());
}
