//! Logs in to the local test server and lists what it sends: `login <port> <key.pem numbers> <name> <password>`.

use rsc_client::net::{Connection, Tcp};
use rsc_proto::{login::{Answer, Login, session_request}, opcode::{ClientOp, ServerOp}, packet::Writer, rsa::{Key, Number}};
use std::{collections::BTreeMap, error::Error, thread::sleep, time::{Duration, Instant}};

fn wait<T>(connection: &mut Connection, mut take: impl FnMut(&mut Connection) -> Option<T>) -> Result<T, Box<dyn Error>> {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(10) {
        connection.receive()?;
        if let Some(value) = take(connection) {
            return Ok(value);
        }
        sleep(Duration::from_millis(5));
    }
    Err("the server did not answer".into())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [port, modulus, user, password] = &args[..] else { return Err("usage: login <port> <modulus> <name> <password>".into()) };
    let key = Key {
        exponent: Number::from_decimal("65537").ok_or("bad exponent")?,
        modulus: Number::from_decimal(modulus).ok_or("bad modulus")?,
    };
    let mut connection = Connection::new(Box::new(Tcp::connect(("127.0.0.1", port.parse()?))?));
    connection.write(ClientOp::Session, &Writer(session_request(user)));
    connection.flush()?;
    let session = i64::from_be_bytes(wait(&mut connection, |c| c.decoder.raw())?);
    println!("session {session:x}");
    let login = Login::new(user, password, false, session, [1, 2]);
    connection.write(ClientOp::Login, &Writer(login.encode(&key).ok_or("key is too short")?));
    connection.flush()?;
    let [code] = wait(&mut connection, |c| c.decoder.raw())?;
    println!("answer {code}: {:?}", Answer::from_code(code));
    connection.start_ciphers(login.keys);
    let mut seen = BTreeMap::new();
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(4) {
        connection.receive()?;
        while let Some(packet) = connection.decoder.next_packet() {
            let name = ServerOp::from_code(packet.opcode).map_or(format!("unknown {}", packet.opcode), |op| format!("{op:?}"));
            let entry = seen.entry(name).or_insert((0, 0));
            *entry = (entry.0 + 1, entry.1 + packet.body.len());
        }
        sleep(Duration::from_millis(5));
    }
    for (name, (count, bytes)) in seen {
        println!("{name}: {count} packets, {bytes} bytes");
    }
    connection.write(ClientOp::Logout, &Writer::new());
    connection.flush()?;
    sleep(Duration::from_secs(1));
    Ok(())
}
