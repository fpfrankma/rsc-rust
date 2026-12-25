//! Runs the server for whoever moves the bytes: sockets, a program that has the client in it too, or a test.

use rsc_content::prelude::*;
use rsc_proto::{
    frame::{self, Decoder},
    isaac::Isaac,
    login::Login,
    opcode::ClientOp,
    rsa::Key,
};
use std::{cell::Cell, hash::BuildHasher, io, rc::Rc};

pub mod files;
pub mod tcp;

pub use rsc_content::prelude::{Account, folder, problems};

/// Every program with the server in it has this. A browser's is quick enough as it is.
#[cfg(not(target_family = "wasm"))]
#[global_allocator]
static MEMORY: Blocks = Blocks;

/// How long a tick takes.
pub const TICK_MILLIS: u64 = 640;
/// Nobody has a reason to have this much waiting for the server.
const TOO_MUCH: usize = 70_000;

/// A number that nobody can guess.
pub fn secret() -> u64 {
    // Every state hashes with a new key, which comes from the system's source of randomness.
    std::hash::RandomState::new().hash_one(0)
}

/// Sets the server's clock, in milliseconds since 1970, for a test or where the system has none. Otherwise it is the system's.
pub fn set_clock(millis: i64) {
    System::set_time(Some(millis));
}

pub struct Options {
    pub members: bool,
    /// Lets new names in, with whatever password they first come with.
    pub open: bool,
}

pub struct Host {
    server: Server,
    key: Rc<Key>,
    open: bool,
}

impl Host {
    /// `files` hands out the original server's, such as from its [`folder`]. `key` is the private one, `accounts` what [`Host::changed`] gave earlier.
    ///
    /// # Panics
    /// If the thread has had a server before: it still has what the first one left in the original's static variables.
    pub fn new(
        files: impl Fn(&str) -> io::Result<Vec<u8>> + 'static,
        key: Key,
        options: &Options,
        accounts: impl IntoIterator<Item = (i32, Account)>,
    ) -> Self {
        thread_local! {
            static USED: Cell<bool> = const { Cell::new(false) };
        }
        assert!(!USED.replace(true), "a thread can only have one server");
        set_files(files);
        Random::new().set_seed(secret() as i64);
        let server = Server::new(|config| config.f().member_world.set(options.members), |server| {
            let store = Store::new(server);
            store.accounts().borrow_mut().extend(accounts);
            store.up()
        }, rsc_content::scripts());
        Self { server, key: Rc::new(key), open: options.open }
    }

    fn store(&self) -> Store {
        self.server.get_database().obj().cast()
    }

    /// Accounts that may be different from the last time.
    pub fn changed(&self) -> Vec<(i32, Account)> {
        self.store().changed()
    }

    pub fn players(&self) -> i32 {
        self.server.get_world().get_players().size()
    }

    /// Lets those in and out who want to, and moves the world on. Links have something to take afterwards.
    pub fn tick(&self) {
        self.server.get_login_executor().run();
        self.server.tick();
    }

    /// Makes an account. The error is for whoever asked for it.
    pub fn register(&self, name: &str, password: &str) -> Result<(), &'static str> {
        let name = DataConversions::sanitize_username(&Str::from(name));
        let database = self.server.get_database();
        let staff = ["m0d", "mod", "admin", "owner", "jagex", "global"];
        if !(2..=12).contains(&name.length()) || staff.iter().any(|word| name.str().to_lowercase().starts_with(word)) {
            Err("that name is not possible")
        } else if !(4..=20).contains(&password.chars().count()) {
            Err("a password has 4 to 20 characters")
        } else if database.player_exists_string(&name) {
            Err("that name is taken")
        } else {
            let password = DataConversions::hash_password(&Str::from(password), &null());
            database.create_player(&name, &s(""), &password, System::current_time_millis() / 1000, &s("127.0.0.1"));
            Ok(())
        }
    }

    /// Has everybody in [`Host::changed`] as they are now, once the next tick is over.
    pub fn save(&self) {
        self.server.get_world().get_players().each().for_each(|player| player.save());
    }

    /// Sends everybody away and saves them.
    pub fn stop(&self) {
        for player in self.server.get_world().get_players().each().collect::<Vec<_>>() {
            player.unregister(UnregisterForcefulness::FORCED, &s("The server stops"));
        }
        for _ in 0..3 {
            self.tick();
            self.server.get_login_executor().run();
        }
    }
}

class! {
    /// Somebody who wants in.
    pub Join(JoinFields): LoginRequest, "com.openrsc.server.net.rsc.LoginPacketHandler$2" [] {
    }
    methods {
        LOGIN_REQUEST_LOGIN_VALIDATED: fn(&Obj, i32) = |this, response| Join::of(this).login_validated(response);
        LOGIN_REQUEST_LOADING_COMPLETE: fn(&Obj, &Player) = |this, player| Join::of(this).loading_complete(player);
    }
}
impl Join {
    fn login_validated(&self, response: i32) {
        self.get_channel().write_and_flush(&PacketBuilder::new().write_byte(response).to_packet().obj());
        if response > LoginResponse::RECONNECT_SUCCESFUL && response != LoginResponse::NONE_OF_YOUR_CHARACTERS_CAN_LOGIN {
            self.get_channel().close();
        }
    }
    fn loading_complete(&self, player: &Player) {
        self.get_channel().attached().f().player.get().set(player);
        if player.get_last_login() == 0 {
            // Where newcomers learn the game.
            player.set_initial_location(&Point::location(216, 744));
            player.set_changing_appearance(true);
        }
        player.set_client_version(i32::from(rsc_proto::REVISION));
        player.set_client_limitations(&ClientLimitations::new(i32::from(rsc_proto::REVISION)));
        self.get_server().get_plugin_handler().handle_plugin_3(PlayerLoginTrigger::CLASS, player, &arr!([player.obj()]));
        ActionSender::send_login(player);
    }
}

/// One client's connection, as bytes.
pub struct Link {
    channel: Channel,
    decoder: Decoder,
    /// For what goes out. That and the decoder's are there once the client is in the game.
    cipher: Option<Isaac>,
    out: Vec<u8>,
    session: Option<i64>,
    /// Set once the client has sent its name and password.
    keys: Option<[i32; 4]>,
}

impl Link {
    pub fn new(host: &Host, address: &str) -> Self {
        let channel = Channel::new(&host.server, &Str::from(address));
        Self { channel, decoder: Decoder::default(), cipher: None, out: Vec::new(), session: None, keys: None }
    }

    /// False once it is over. There may still be bytes to take.
    pub fn is_open(&self) -> bool {
        self.channel.is_open()
    }

    pub fn is_in_game(&self) -> bool {
        self.is_open() && !self.channel.attached().is_null() && !self.channel.attached().player().is_null()
    }

    /// The client is gone.
    pub fn close(&self) {
        self.channel.close();
    }

    /// Bytes from the client.
    pub fn push(&mut self, host: &Host, bytes: &[u8]) {
        if !self.is_open() {
            return;
        }
        if let Err(error) = attempt(|| self.read(host, bytes)) {
            report("a connection", &error);
            self.close();
        }
    }

    fn read(&mut self, host: &Host, bytes: &[u8]) {
        self.decoder.push(bytes);
        self.start_ciphers();
        // After the name and password the client waits for an answer.
        while self.is_open() && (self.keys.is_none() || self.is_in_game()) {
            let Some(packet) = self.decoder.next_packet() else { break };
            if self.is_in_game() {
                self.channel.received(&Packet::new(i32::from(packet.opcode), packet.body));
            } else if packet.opcode == ClientOp::Session as u8 && packet.body.len() == 1 {
                let session = secret() as i64;
                self.session = Some(session);
                self.out.extend(session.to_be_bytes());
            } else if packet.opcode == ClientOp::Login as u8 && packet.body.len() > 10 {
                self.login(host, &packet.body);
            }
        }
        if self.decoder.waiting() > TOO_MUCH {
            self.close();
        }
    }

    fn login(&mut self, host: &Host, body: &[u8]) {
        let refused = |code| {
            self.channel.write_and_flush(&PacketBuilder::new().write_byte(code).to_packet().obj());
            self.channel.close();
        };
        let Ok(login) = Login::decode(body, &host.key) else { return refused(LoginResponse::SERVER_REJECT) };
        if login.revision != rsc_proto::REVISION {
            return refused(LoginResponse::CLIENT_UPDATED);
        }
        if self.session != Some(login.session()) {
            return refused(LoginResponse::SERVER_REJECT);
        }
        self.keys = Some(login.keys);
        let (name, password) = (Str::from(login.username.trim()), Str::from(login.password.trim()));
        if host.open && !host.store().player_exists_string(&DataConversions::sanitize_username(&name)) {
            // If it cannot be made, the answer is that there is no such name.
            let _ = host.register(name.str(), password.str());
        }
        let join = Join::create();
        LoginRequest::init_8(&join, &host.server, &self.channel, &name, &password, true, i32::from(login.revision), false, &null());
        host.server.get_login_executor().add(&join);
    }

    fn start_ciphers(&mut self) {
        if let (None, true, Some(keys)) = (&self.cipher, self.is_in_game(), self.keys) {
            self.cipher = Some(Isaac::new(keys));
            self.decoder.cipher = Some(Isaac::new(keys));
        }
    }

    /// Bytes for the client.
    pub fn take(&mut self) -> Vec<u8> {
        self.start_ciphers();
        for packet in self.channel.sent() {
            match u8::try_from(packet.get_id()) {
                Ok(opcode) => frame::write(&mut self.out, opcode, &packet.bytes(), self.cipher.as_mut()),
                // The answer to a login.
                Err(_) => self.out.extend(packet.bytes().iter()),
            }
        }
        std::mem::take(&mut self.out)
    }
}
