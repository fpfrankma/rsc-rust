//! Repeats `oracle/ProtoOracle.java`'s random calls. Run `oracle/run.sh` to create the dump.

use rsc_proto::{bits::BitReader, chat, frame, isaac::Isaac, name, packet::Reader, rsa::{Key, Number}};
use std::{fmt::Write, fs, path::Path};

struct Random(u64);

impl Random {
    fn r(&mut self, lo: i32, hi: i32) -> i32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        lo + ((self.0 >> 33) % (hi - lo) as u64) as i32
    }

    fn bytes(&mut self, len: i32) -> Vec<u8> {
        (0..len).map(|_| self.r(0, 256) as u8).collect()
    }

    fn text(&mut self, len: i32) -> String {
        let letters: Vec<char> =
            " etaoihnsrdlumwcyfgpbvkxjqzETAOIN0123456789!?.,:;()-&*\\'@#+=\u{a3}$%\"[]~^{".chars().collect();
        (0..len).map(|_| letters[self.r(0, letters.len() as i32) as usize]).collect()
    }

    fn number(&mut self, bits: i32) -> Number {
        let mut bytes = self.bytes(bits / 8);
        bytes[0] |= 128;
        *bytes.last_mut().unwrap() |= 1;
        Number::from_bytes(&bytes)
    }
}

fn hex(data: &[u8]) -> String {
    data.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[test]
fn protocol_matches() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/oracle/proto.txt");
    let theirs = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{e}. Run oracle/run.sh first"));
    let mut rsa_lines = theirs.lines().filter(|line| line.starts_with("rsa "));
    let mut out = String::new();
    let mut w = |line: String| writeln!(out, "{line}").unwrap();
    let mut random = Random(77);
    let big = 1 << 30;

    for _ in 0..40 {
        let mut isaac = Isaac::new([random.r(0, big), random.r(0, big), -random.r(0, big), random.r(0, big)]);
        let hash = (0..2000).fold(0_i32, |hash, _| hash.wrapping_mul(31).wrapping_add(isaac.next_key() as i32));
        w(format!("isaac {hash}"));
    }
    for _ in 0..4000 {
        let len = random.r(0, 18);
        let text = random.text(len);
        let hash = name::encode(&text);
        w(format!("name {hash} {}|{}|", name::decode(hash), name::login_field(&text, 20)));
        let any = (i64::from(random.r(0, big)) << 32) + i64::from(random.r(0, big));
        w(format!("hash {}|", name::decode(any)));
        let len = random.r(0, 100);
        let packed = chat::encode(&random.text(len));
        w(format!("chat {} {}", hex(&packed), chat::decode(&packed)));
        let len = random.r(0, 40);
        w(format!("noise {}", chat::decode(&random.bytes(len))));
        let mut data = random.bytes(24);
        let (from, bits) = (random.r(0, 150), random.r(1, 24));
        let mut reader = BitReader::new(&data);
        for _ in 0..from {
            reader.take(1).unwrap();
        }
        w(format!("bits {}", reader.take(bits as usize).unwrap()));
        data[0] = random.r(0, 256) as u8;
        w(format!("count {}", Reader::new(&data).count().unwrap()));
    }
    for _ in 0..400 {
        let mut cipher = Isaac::new([random.r(0, 1000), 2, 3, 4]);
        let mut decoder = frame::Decoder::default();
        decoder.cipher = Some(cipher.clone());
        let (mut sent, mut packets) = (Vec::new(), Vec::new());
        for _ in 0..random.r(1, 6) {
            let opcode = random.r(0, 256) as u8;
            let len = if random.r(0, 3) == 0 { random.r(140, 700) } else { random.r(0, 30) };
            let body = random.bytes(len);
            frame::write(&mut sent, opcode, &body, Some(&mut cipher));
            packets.push(frame::Packet { opcode, body });
        }
        w(format!("frame {}", hex(&sent)));
        // In uneven pieces, as a network would deliver them.
        let mut received = Vec::new();
        for piece in sent.chunks(7) {
            decoder.push(piece);
            received.extend(std::iter::from_fn(|| decoder.next_packet()));
        }
        assert_eq!(received, packets);
        // The original's reader leaves the opcode hidden.
        let mut plain = frame::Decoder::default();
        plain.push(&sent);
        let read: String =
            std::iter::from_fn(|| plain.next_packet()).map(|p| format!(" {:02x}{}", p.opcode, hex(&p.body))).collect();
        w(format!("read{read}"));
    }
    for _ in 0..60 {
        let modulus = random.number(512);
        let bits = random.r(1, 9) * 8;
        let exponent = random.number(bits);
        let len = random.r(1, 62);
        let body = [vec![10], random.bytes(len)].concat();
        let theirs: Vec<&str> = rsa_lines.next().unwrap().split(' ').collect();
        assert_eq!(Number::from_decimal(theirs[1]).unwrap(), modulus);
        assert_eq!(Number::from_decimal(theirs[2]).unwrap(), exponent);
        let mut sealed = Key { exponent, modulus }.apply(&body).unwrap();
        if sealed[0] >= 128 {
            sealed.insert(0, 0);
        }
        w(format!("rsa {} {} {:02x}{}", theirs[1], theirs[2], sealed.len(), hex(&sealed)));
    }

    for (line, (a, b)) in out.lines().zip(theirs.lines()).enumerate() {
        assert_eq!(a, b, "line {}", line + 1);
    }
    assert_eq!(out.lines().count(), theirs.lines().count());
    println!("protocol: {} results identical", out.lines().count());
}
