//! Creates an account on the local test server, using the plain sign-up form of the earliest clients:
//! `account <port> <name> <password>`.

use rsc_proto::{name, packet::Writer};
use std::{error::Error, io::{Read, Write}, net::TcpStream, time::Duration};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [port, user, password] = &args[..] else { return Err("usage: account <port> <name> <password>".into()) };
    let mut form = Writer::new();
    form.u16(81).u8(2).i64(name::encode(user)).text(&name::login_field(password, 20)).text(&" ".repeat(40));
    form.i32(0).i32(0).i32(0);
    let mut stream = TcpStream::connect(("127.0.0.1", port.parse()?))?;
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    stream.write_all(&form.0)?;
    // A packet of its own that says nothing, then the answer as the last byte.
    let mut answer: Vec<u8> = Vec::new();
    let mut buffer = [0; 64];
    while let Ok(len @ 1..) = stream.read(&mut buffer) {
        answer.extend(&buffer[..len]);
    }
    println!("server answered {answer:?}");
    Ok(())
}
