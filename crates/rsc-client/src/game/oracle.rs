//! Replays the games that `oracle/game/GameOracle.java` played on the original, and compares every frame, sound and
//! packet. Run `oracle/run.sh` to create them.

use super::{Button, Game, Key, Setup};
use crate::net::Transport;
use rsc_cache::archive::Archive;
use rsc_proto::{frame::{self, Decoder}, isaac::Isaac, login::Login, opcode::ClientOp, rsa::{Key as RsaKey, Number}};
use std::{cell::RefCell, collections::VecDeque, fmt::Write, fs, io, path::PathBuf, rc::Rc, sync::atomic::{AtomicI64, Ordering::Relaxed}};

/// The pretend server's key. Protects nothing.
const MODULUS: &str = "6609974946035769674143813546382408272126874333245223069094187019836967575300994447171722523636205340123241490415611274431321398421035669431517082634392817";
const PRIVATE: &str = "4378880208997802404330802583727339328053776890186834990429730131883390821204219222045713684561231181570851654392382326350324833452877266243505044383618561";

/// The other end of the connection.
#[derive(Default)]
struct Server {
    answers: VecDeque<String>,
    code: u8,
    session: i64,
    decoder: Decoder,
    cipher: Option<Isaac>,
    outgoing: Vec<u8>,
    seen: Vec<String>,
    broken: bool,
}

struct Wire(Rc<RefCell<Server>>);

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        write!(text, "{byte:02x}").unwrap();
        text
    })
}

fn unhex(text: &str) -> Vec<u8> {
    (0..text.len()).step_by(2).map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap()).collect()
}

fn number(text: &str) -> Number {
    Number::from_decimal(text).unwrap()
}

impl Transport for Wire {
    fn send(&mut self, bytes: &[u8]) -> io::Result<()> {
        let mut server = self.0.borrow_mut();
        server.decoder.push(bytes);
        while let Some(packet) = server.decoder.next_packet() {
            let mut body = packet.body;
            if packet.opcode == ClientOp::Session as u8 && server.cipher.is_none() {
                let session = server.session;
                server.outgoing.extend(session.to_be_bytes());
            } else if packet.opcode == ClientOp::Login as u8 && server.cipher.is_none() {
                let key = RsaKey { exponent: number(PRIVATE), modulus: number(MODULUS) };
                let login = Login::decode(&body, &key).unwrap();
                assert_eq!(login.session(), server.session);
                let code = server.code;
                server.outgoing.push(code);
                server.cipher = Some(Isaac::new(login.keys));
                server.decoder.cipher = Some(Isaac::new(login.keys));
                // The original sends the same without encrypting it.
                body = vec![login.reconnecting.into(), 0, login.revision as u8, 0, 10];
                body.extend(login.keys.iter().flat_map(|key| key.to_be_bytes()));
                body.extend([0; 4]);
                body.extend(login.username.bytes().chain(login.password.bytes()));
            }
            server.seen.push(format!("s {} {}", packet.opcode, hex(&body)));
        }
        Ok(())
    }

    fn receive(&mut self, sink: &mut dyn FnMut(&[u8])) -> io::Result<()> {
        let mut server = self.0.borrow_mut();
        sink(&server.outgoing);
        server.outgoing.clear();
        if server.broken { Err(io::ErrorKind::ConnectionAborted.into()) } else { Ok(()) }
    }
}

fn hash(values: impl IntoIterator<Item = u32>) -> u64 {
    values.into_iter().fold(0xcbf29ce484222325, |hash, value| (hash ^ u64::from(value)).wrapping_mul(0x100000001b3))
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn key(code: i32, letter: u32) -> Option<Key> {
    Some(match code {
        8 => Key::Backspace,
        10 => Key::Enter,
        37 => Key::Left,
        39 => Key::Right,
        112 => Key::F1,
        _ => Key::Char(char::from_u32(letter)?),
    })
}

fn save(game: &Game, name: &str) {
    let s = &game.surface;
    let mut picture = format!("P6 {} {} 255\n", s.width, s.height).into_bytes();
    picture.extend(s.pixels.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]));
    fs::write(root().join("target/oracle/games").join(name).with_extension("ppm"), picture).unwrap();
    let c = &game.camera;
    let mut scene = format!("player {} {} floor {} {}\n", game.me().x, game.me().y, game.loaded.map_or(-1, |(floor, _)| floor), game.indoors);
    for y in 0..96 {
        let row: Vec<_> = (0..96).map(|x| game.world.flags(x, y).to_string()).collect();
        writeln!(scene, "flags {y} {}", row.join(" ")).unwrap();
    }
    writeln!(scene, "camera {} {} sway {} {} turn {} {} {} zoom {}", c.x, c.y, c.sway[0], c.sway[1], c.rotation, c.angle,
        c.turning, c.zoom).unwrap();
    let ids = game.scene.shown().iter().chain([&game.scene.view]);
    for (i, &id) in ids.enumerate() {
        let m = &game.scene.models[id];
        let last = i == game.scene.shown().len();
        let shape = m.shape();
        writeln!(scene, "{i} key {} size {} {} depth {} {} shape {shape}", if last { 0 } else { m.key }, m.num_vertices, m.num_faces,
            m.depth, m.visible).unwrap();
    }
    fs::write(root().join("target/oracle/games").join(name).with_extension("scene"), scene).unwrap();
}

/// Returns what went wrong, if anything.
fn replay(seed: i64) -> Result<usize, String> {
    let script = fs::read_to_string(root().join(format!("target/oracle/games/game{seed}.txt")))
        .map_err(|e| format!("{e}. Run oracle/run.sh first"))?;
    let mut lines = script.lines().enumerate().peekable();
    let members = lines.next().is_some_and(|(_, line)| line == "members");
    let server = Rc::new(RefCell::new(Server::default()));
    let wire = server.clone();
    let connect = Box::new(move || {
        let answer = wire.borrow_mut().answers.pop_front().ok_or(io::ErrorKind::NotFound)?;
        let (session, code) = answer.split_once(' ').ok_or(io::ErrorKind::ConnectionRefused)?;
        let mut server = wire.borrow_mut();
        *server = Server {
            answers: std::mem::take(&mut server.answers),
            session: u64::from_str_radix(session, 16).unwrap() as i64,
            code: code.parse().unwrap(),
            seen: std::mem::take(&mut server.seen),
            ..Server::default()
        };
        drop(server);
        Ok(Box::new(Wire(wire.clone())) as Box<dyn Transport>)
    });
    let key_pair = RsaKey { exponent: number("65537"), modulus: number(MODULUS) };
    let mut game = Game::load(Setup { members, seed, key: key_pair, connect }, |name| {
        Ok(Archive::from_file(&fs::read(root().join("reference/mudclient204/data204").join(name))?)?)
    }).map_err(|e| e.to_string())?;
    let mut frames = 0;
    while let Some((at, line)) = lines.next() {
        let mut parts = line.split(' ');
        let what = parts.next().unwrap();
        let numbers = || line.split(' ').skip(1).map(|part| part.parse::<i32>().unwrap()).collect::<Vec<_>>();
        let fail = |what: String| Err(format!("game {seed}, line {}, after {frames} good frames: {what}", at + 1));
        match what {
            "m" | "g" => game.mouse_moved(numbers()[0], numbers()[1]),
            "u" => game.mouse_up(numbers()[0], numbers()[1]),
            "d" => game.mouse_down(numbers()[0], numbers()[1], if numbers()[2] == 2 { Button::Right } else { Button::Left }),
            "k" => if let Some(key) = key(numbers()[0], numbers()[1] as u32) {
                game.key_down(key);
            },
            "K" => if let Some(key) = key(numbers()[0], 0) {
                game.key_up(key);
            },
            "p" => {
                let server = &mut *server.borrow_mut();
                let body = unhex(parts.nth(1).unwrap());
                let opcode = line.split(' ').nth(1).unwrap().parse().unwrap();
                frame::write(&mut server.outgoing, opcode, &body, server.cipher.as_mut());
            }
            "L" => server.borrow_mut().answers.push_back(line[2..].to_owned()),
            "z" => {
                (game.selected_spell, game.selected_item) = (numbers()[0].try_into().ok(), numbers()[1].try_into().ok());
                if let Some(slot) = game.selected_item {
                    game.selected_item_name = game.defs.items[game.inventory[slot].id].name.clone();
                }
            }
            "x" => server.borrow_mut().broken = true,
            "t" => {
                game.tick();
                for _ in 0..5000 {
                    if game.join.is_none() {
                        break;
                    }
                    game.tick();
                }
                let sounds = std::iter::from_fn(|| game.sounds.pop_front());
                let mut ours: Vec<_> = sounds.map(|s| format!("a {:x}", hash(s.into_iter().map(u32::from)))).collect();
                ours.append(&mut server.borrow_mut().seen);
                let mut theirs = Vec::new();
                while let Some((_, line)) = lines.next_if(|(_, line)| line.starts_with("a ") || line.starts_with("s ")) {
                    theirs.push(line);
                }
                ours.sort();
                theirs.sort_unstable();
                if ours != theirs {
                    return fail(format!("ours {ours:?}, theirs {theirs:?}"));
                }
            }
            "f" => {
                game.draw();
                let ours = format!("{:x}", hash(game.surface.pixels.iter().map(|&pixel| pixel as u32)));
                if ours != line[2..] {
                    save(&game, &format!("rust-{seed}"));
                    return fail(format!("frame {} differs", frames + 1));
                }
                frames += 1;
            }
            _ => return fail(format!("unknown line {line}")),
        }
    }
    Ok(frames)
}

#[test]
fn plays_like_the_original() {
    // Such as GAMES=1-40 for more.
    let games = std::env::var("GAMES").unwrap_or("1-8".into());
    let (first, last) = games.split_once('-').unwrap();
    let next = AtomicI64::new(first.parse().unwrap());
    let last: i64 = last.parse().unwrap();
    let results: Vec<_> = std::thread::scope(|scope| {
        let play = || {
            let seeds = std::iter::from_fn(|| Some(next.fetch_add(1, Relaxed)).filter(|seed| *seed <= last));
            seeds.map(|seed| {
                std::panic::catch_unwind(|| replay(seed)).unwrap_or_else(|_| Err(format!("game {seed} panicked")))
            }).collect::<Vec<_>>()
        };
        let threads: Vec<_> = (0..8).map(|_| scope.spawn(play)).collect();
        threads.into_iter().flat_map(|thread| thread.join().unwrap()).collect()
    });
    let wrong: Vec<_> = results.iter().filter_map(|result| result.as_ref().err()).collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
    println!("{} frames identical", results.iter().flatten().sum::<usize>());
}
