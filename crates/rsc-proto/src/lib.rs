//! The wire protocol of RuneScape Classic revisions 203 and 204, shared by the client and the server.

pub mod bits;
pub mod chat;
pub mod frame;
pub mod isaac;
pub mod login;
pub mod name;
pub mod opcode;
pub mod packet;
pub mod rsa;

/// The revision clients announce. 204 changed no packets, and OpenRSC only knows this format as 203.
pub const REVISION: u16 = 203;
