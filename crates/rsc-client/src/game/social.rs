//! Friends, ignored players and private messages.

use super::{Game, Message};
use rsc_proto::{chat, name, opcode::{ClientOp, ServerOp}, packet::{Reader, Writer}};
use std::error::Error;

const LIMIT: usize = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Friend {
    pub hash: i64,
    /// 0 is offline and 255 is this world.
    pub world: i32,
}

impl Game {
    pub(super) fn handle_social(&mut self, op: ServerOp, r: &mut Reader) -> Result<(), Box<dyn Error>> {
        match op {
            ServerOp::FriendList => {
                let count = r.u8()?;
                self.friends = (0..count).map(|_| {
                    Ok::<_, Box<dyn Error>>(Friend { hash: r.i64()?, world: r.u8()? })
                }).collect::<Result<_, _>>()?;
                self.sort_friends();
            }
            ServerOp::FriendStatusChange => {
                let new = Friend { hash: r.i64()?, world: r.u8()? };
                if let Some(friend) = self.friends.iter_mut().find(|friend| friend.hash == new.hash) {
                    let old = std::mem::replace(friend, new);
                    let change = match (old.world, new.world) {
                        (0, 1..) => Some("in"),
                        (1.., 0) => Some("out"),
                        _ => None,
                    };
                    if let Some(change) = change {
                        self.server_message(&format!("@pri@{} has logged {change}", name::decode(new.hash)));
                    }
                } else {
                    self.friends.push(new);
                }
                self.sort_friends();
            }
            ServerOp::IgnoreList => {
                let count = r.u8()?;
                self.ignored = (0..count).map(|_| r.i64()).collect::<Result<_, _>>()?;
            }
            ServerOp::PrivacySettings => {
                for setting in &mut self.privacy {
                    *setting = r.u8()? != 0;
                }
            }
            ServerOp::FriendMessage => {
                let (from, id) = (r.i64()?, r.i32()?);
                if self.seen_messages.contains(&id) {
                    return Ok(());
                }
                self.seen_messages[self.seen_at] = id;
                self.seen_at = (self.seen_at + 1) % self.seen_messages.len();
                let text = self.filter.filter(&chat::decode(r.rest()));
                self.server_message(&format!("@pri@{}: tells you {text}", name::decode(from)));
            }
            _ => {}
        }
        Ok(())
    }

    /// This world first, then others, then offline.
    fn sort_friends(&mut self) {
        self.friends.sort_by_key(|friend| match friend.world {
            255 => 0,
            0 => 2,
            _ => 1,
        });
    }

    fn send_name(&mut self, op: ClientOp, hash: i64) {
        let mut w = Writer::new();
        w.i64(hash);
        self.send(op, &w);
    }

    pub(super) fn add_friend(&mut self, name: &str) {
        let hash = name::encode(name);
        self.send_name(ClientOp::FriendAdd, hash);
        if self.friends.len() < LIMIT && self.friends.iter().all(|friend| friend.hash != hash) {
            self.friends.push(Friend { hash, world: 0 });
        }
    }

    pub(super) fn remove_friend(&mut self, hash: i64) {
        self.send_name(ClientOp::FriendRemove, hash);
        if let Some(at) = self.friends.iter().position(|friend| friend.hash == hash) {
            self.friends.remove(at);
        }
        self.server_message(&format!("@pri@{} has been removed from your friends list", name::decode(hash)));
    }

    pub(super) fn add_ignored(&mut self, name: &str) {
        let hash = name::encode(name);
        self.send_name(ClientOp::IgnoreAdd, hash);
        if self.ignored.len() < LIMIT && !self.ignored.contains(&hash) {
            self.ignored.push(hash);
        }
    }

    pub(super) fn remove_ignored(&mut self, hash: i64) {
        self.send_name(ClientOp::IgnoreRemove, hash);
        if let Some(at) = self.ignored.iter().position(|ignored| *ignored == hash) {
            self.ignored.remove(at);
        }
    }

    /// Colour codes at the start say which kind of message it is.
    pub(super) fn server_message(&mut self, text: &str) {
        if text.starts_with("@bor@") {
            self.message(text, Message::Border);
        } else if text.starts_with("@que@") {
            self.message(&format!("@whi@{text}"), Message::Quest);
        } else if text.starts_with("@pri@") {
            self.message(text, Message::Private);
        } else {
            self.message(text, Message::Game);
        }
    }
}
