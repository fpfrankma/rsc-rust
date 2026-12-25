//! Splits the byte stream into packets.
//!
//! A packet starts with its length, counting the opcode. From 160 up that takes two bytes. Below that it takes
//! one, and the packet's last byte is moved to the front.

use crate::isaac::Isaac;

const LONG: usize = 160;
/// The most a length can say. The original client's buffer is smaller still, at 5000.
pub const LONGEST: usize = (255 - LONG) * 256 + 255;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Packet {
    pub opcode: u8,
    pub body: Vec<u8>,
}

/// Adds a packet to `out`. With a cipher, its next number hides the opcode.
///
/// # Panics
/// If the packet is longer than [`LONGEST`].
pub fn write(out: &mut Vec<u8>, opcode: u8, body: &[u8], cipher: Option<&mut Isaac>) {
    let opcode = cipher.map_or(opcode, |cipher| opcode.wrapping_add(cipher.next_key() as u8));
    let len = body.len() + 1;
    assert!(len <= LONGEST, "a packet of {len} bytes cannot be sent");
    if len >= LONG {
        out.extend([(LONG + len / 256) as u8, len as u8, opcode]);
        out.extend(body);
    } else if let Some((last, rest)) = body.split_last() {
        out.extend([len as u8, *last, opcode]);
        out.extend(rest);
    } else {
        out.extend([1, opcode]);
    }
}

/// Collects received bytes until they make up packets.
#[derive(Debug, Default)]
pub struct Decoder {
    received: Vec<u8>,
    pub cipher: Option<Isaac>,
}

impl Decoder {
    pub fn push(&mut self, bytes: &[u8]) {
        self.received.extend(bytes);
    }

    /// How many bytes there are that are not taken yet.
    pub fn waiting(&self) -> usize {
        self.received.len()
    }

    /// Takes bytes that are not part of a packet, like the answer to a login.
    pub fn raw<const N: usize>(&mut self) -> Option<[u8; N]> {
        let taken = *self.received.first_chunk()?;
        self.received.drain(..N);
        Some(taken)
    }

    pub fn next_packet(&mut self) -> Option<Packet> {
        let first = usize::from(*self.received.first()?);
        let (start, len) = if first >= LONG {
            (2, (first - LONG) * 256 + usize::from(*self.received.get(1)?))
        } else {
            (1, first)
        };
        if len == 0 {
            // Means nothing. The original skips it too.
            self.received.drain(..start);
            return self.next_packet();
        }
        let mut packet = self.received.get(start..start + len)?.to_vec();
        self.received.drain(..start + len);
        if start == 1 {
            packet.rotate_left(1);
        }
        let opcode = packet.remove(0);
        let opcode = self.cipher.as_mut().map_or(opcode, |cipher| opcode.wrapping_sub(cipher.next_key() as u8));
        Some(Packet { opcode, body: packet })
    }
}
