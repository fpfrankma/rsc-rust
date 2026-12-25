//! Logging in. Before this the two sides swap a session packet and 8 raw bytes.

use crate::{REVISION, name, packet::{Reader, Short, Writer}, rsa::Key};

/// First byte of the encrypted block, which shows that it was decrypted properly.
const MAGIC: i32 = 10;
/// Names and passwords are padded to this many characters.
const FIELD: usize = 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Login {
    pub reconnecting: bool,
    pub revision: u16,
    /// Seeds for the ciphers on both sides. The last two are the session id.
    pub keys: [i32; 4],
    pub username: String,
    pub password: String,
}

/// Body of the session packet, which tells the server which login server the name belongs to.
pub fn session_request(username: &str) -> Vec<u8> {
    vec![(name::encode(&name::login_field(username, FIELD)) >> 16 & 31) as u8]
}

impl Login {
    /// `random` should be new for every login.
    pub fn new(username: &str, password: &str, reconnecting: bool, session: i64, random: [i32; 2]) -> Self {
        Self {
            reconnecting,
            revision: REVISION,
            keys: [random[0], random[1], (session >> 32) as i32, session as i32],
            username: name::login_field(username, FIELD),
            password: name::login_field(password, FIELD),
        }
    }

    pub fn session(&self) -> i64 {
        i64::from(self.keys[2]) << 32 | i64::from(self.keys[3] as u32)
    }

    /// Nothing if the key is too short.
    pub fn encode(&self, key: &Key) -> Option<Vec<u8>> {
        let mut block = Writer::new();
        block.u8(MAGIC);
        for part in self.keys {
            block.i32(part);
        }
        // Identifies the computer. The reference client always sends 0.
        block.i32(0);
        block.text(&self.username).u8(10).text(&self.password).u8(10);
        let mut sealed = key.apply(&block.0)?;
        // The server reads this as a signed number, so a set top bit needs a zero in front.
        if sealed.first().is_some_and(|byte| *byte >= 128) {
            sealed.insert(0, 0);
        }
        let mut body = Writer::new();
        body.u8(self.reconnecting.into()).u16(self.revision.into()).u8(0).u8(sealed.len() as i32).bytes(&sealed);
        Some(body.0)
    }

    pub fn decode(body: &[u8], key: &Key) -> Result<Self, Short> {
        let mut body = Reader::new(body);
        let reconnecting = body.u8()? == 1;
        let revision = body.u16()? as u16;
        body.u8()?;
        let len = body.u8()? as usize;
        let block = key.apply(body.bytes(len)?).ok_or(Short)?;
        let mut block = Reader::new(&block);
        if block.u8()? != MAGIC {
            return Err(Short);
        }
        let keys = [block.i32()?, block.i32()?, block.i32()?, block.i32()?];
        block.i32()?;
        let mut field = || {
            let text = block.text(FIELD)?;
            block.u8()?;
            Ok(text)
        };
        Ok(Self { reconnecting, revision, keys, username: field()?, password: field()? })
    }
}

/// What the login answer means to the client.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Welcome { moderator: bool },
    /// The old session goes on.
    Reconnected,
    /// Two lines to show, and whether the world is full.
    Refused { lines: [&'static str; 2], full: bool },
}

impl Answer {
    pub fn from_code(code: u8) -> Self {
        let lines = match code {
            0 | 25 => return Self::Welcome { moderator: code == 25 },
            1 => return Self::Reconnected,
            3 => ["Invalid username or password.", "Try again, or create a new account"],
            4 => ["That username is already logged in.", "Wait 60 seconds then retry"],
            5 => ["The client has been updated.", "Please reload this page"],
            6 => ["You may only use 1 character at once.", "Your ip-address is already in use"],
            7 => ["Login attempts exceeded!", "Please try again in 5 minutes"],
            8 => ["Error unable to login.", "Server rejected session"],
            9 => ["Error unable to login.", "Loginserver rejected session"],
            10 => ["That username is already in use.", "Wait 60 seconds then retry"],
            11 => ["Account temporarily disabled.", "Check your message inbox for details"],
            12 => ["Account permanently disabled.", "Check your message inbox for details"],
            14 => ["Sorry! This world is currently full.", "Please try a different world"],
            15 => ["You need a members account", "to login to this world"],
            16 => ["Error - no reply from loginserver.", "Please try again"],
            17 => ["Error - failed to decode profile.", "Contact customer support"],
            18 => ["Account suspected stolen.", "Press 'recover a locked account' on front page."],
            20 => ["Error - loginserver mismatch", "Please try a different world"],
            21 => ["Unable to login.", "That is not an RS-Classic account"],
            22 => ["Password suspected stolen.", "Press 'change your password' on front page."],
            _ => ["Error unable to login.", "Unrecognised response code"],
        };
        Self::Refused { lines, full: code == 14 }
    }
}
