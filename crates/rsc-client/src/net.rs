//! The connection to the server.

use rsc_proto::{frame::{self, Decoder}, isaac::Isaac, opcode::ClientOp, packet::Writer};
use std::{io::{self, ErrorKind, Read, Write}, net::{TcpStream, ToSocketAddrs}};

/// Moves bytes without ever waiting. A browser build or a test can supply its own.
pub trait Transport {
    fn send(&mut self, bytes: &[u8]) -> io::Result<()>;

    /// Hands what has arrived to `sink`.
    fn receive(&mut self, sink: &mut dyn FnMut(&[u8])) -> io::Result<()>;
}

pub struct Tcp(TcpStream);

impl Tcp {
    /// Only ever connects to this computer. See the rules in PLAN.md.
    pub fn connect(address: impl ToSocketAddrs) -> io::Result<Self> {
        let address = address.to_socket_addrs()?.find(|address| address.ip().is_loopback());
        let address = address.ok_or_else(|| io::Error::new(ErrorKind::PermissionDenied, "not a server on this PC"))?;
        let stream = TcpStream::connect(address)?;
        stream.set_nodelay(true)?;
        stream.set_nonblocking(true)?;
        Ok(Self(stream))
    }
}

impl Transport for Tcp {
    fn send(&mut self, mut bytes: &[u8]) -> io::Result<()> {
        while !bytes.is_empty() {
            match self.0.write(bytes) {
                Ok(0) => return Err(ErrorKind::WriteZero.into()),
                Ok(sent) => bytes = &bytes[sent..],
                // The send buffer is full. The server reads all the time, so this passes quickly.
                Err(e) if e.kind() == ErrorKind::WouldBlock => std::thread::yield_now(),
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    fn receive(&mut self, sink: &mut dyn FnMut(&[u8])) -> io::Result<()> {
        let mut buffer = [0; 4096];
        loop {
            match self.0.read(&mut buffer) {
                Ok(0) => return Err(ErrorKind::ConnectionAborted.into()),
                Ok(len) => sink(&buffer[..len]),
                Err(e) if e.kind() == ErrorKind::WouldBlock => return Ok(()),
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
    }
}

pub struct Connection {
    transport: Box<dyn Transport>,
    pub decoder: Decoder,
    cipher: Option<Isaac>,
    outgoing: Vec<u8>,
}

impl Connection {
    pub fn new(transport: Box<dyn Transport>) -> Self {
        Self { transport, decoder: Decoder::default(), cipher: None, outgoing: Vec::new() }
    }

    /// Hides the opcodes of everything from here on, both ways.
    pub fn start_ciphers(&mut self, keys: [i32; 4]) {
        self.cipher = Some(Isaac::new(keys));
        self.decoder.cipher = Some(Isaac::new(keys));
    }

    /// Queues a packet for the next [`Connection::flush`].
    pub fn write(&mut self, opcode: ClientOp, body: &Writer) {
        frame::write(&mut self.outgoing, opcode as u8, &body.0, self.cipher.as_mut());
    }

    pub fn has_unsent(&self) -> bool {
        !self.outgoing.is_empty()
    }

    pub fn flush(&mut self) -> io::Result<()> {
        if self.outgoing.is_empty() {
            return Ok(());
        }
        let sent = self.transport.send(&self.outgoing);
        self.outgoing.clear();
        sent
    }

    pub fn receive(&mut self) -> io::Result<()> {
        self.transport.receive(&mut |bytes| self.decoder.push(bytes))
    }
}
