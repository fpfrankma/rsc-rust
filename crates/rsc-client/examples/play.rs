//! Plays without a window: `play <port> <modulus> <name> <password> <folder> [step]...`
//!
//! Steps run in order: `wait:50` ticks, `move:x,y`, `click:x,y`, `right:x,y`, `type:text`, `enter`, `left:20` (ticks to
//! hold an arrow key), `do:Attack Goblin` (looks for something with that in its menu, and picks it), `shot:name` (writes name.ppm to the folder).

use rsc_cache::archive::Archive;
use rsc_client::{game::{Button, Game, Key, Setup}, net::Tcp};
use rsc_proto::rsa::{Key as RsaKey, Number};
use std::{error::Error, fs, thread::sleep, time::{Duration, Instant}};

fn run(game: &mut Game, ticks: u32) {
    for _ in 0..ticks {
        let start = Instant::now();
        game.tick();
        game.draw();
        sleep(Duration::from_millis(20).saturating_sub(start.elapsed()));
    }
}

fn point(text: &str) -> Result<(i32, i32), Box<dyn Error>> {
    let (x, y) = text.split_once(',').ok_or("expected x,y")?;
    Ok((x.parse()?, y.parse()?))
}

/// Moves the mouse over the picture until something offers `wanted`, then picks that from its menu.
fn pick(game: &mut Game, wanted: &str) -> bool {
    let offers = |game: &Game| game.choices().into_iter().find(|(text, _)| text.starts_with(wanted));
    let mut places: Vec<(i32, i32)> = (0..32).flat_map(|y| (0..64).map(move |x| (x * 8, y * 10 + 5))).collect();
    places.sort_by_key(|&(x, y)| (x - 256).pow(2) + (y - 170).pow(2));
    for (x, y) in places {
        game.mouse_moved(x, y);
        game.tick();
        game.draw();
        if offers(game).is_none() {
            continue;
        }
        game.mouse_down(x, y, Button::Right);
        run(game, 1);
        game.mouse_up(x, y);
        run(game, 1);
        // It may just have walked off.
        if let Some((_, Some((x, y)))) = offers(game) {
            game.mouse_moved(x, y);
            game.mouse_down(x, y, Button::Left);
            run(game, 1);
            game.mouse_up(x, y);
            run(game, 1);
            return true;
        }
        game.mouse_moved(0, 345);
        run(game, 2);
    }
    false
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [port, modulus, user, password, folder, steps @ ..] = &args[..] else {
        return Err("usage: play <port> <modulus> <name> <password> <folder> [step]...".into());
    };
    let port: u16 = port.parse()?;
    let start = Instant::now();
    let setup = Setup {
        members: true,
        seed: 1,
        key: RsaKey {
            exponent: Number::from_decimal("65537").ok_or("bad exponent")?,
            modulus: Number::from_decimal(modulus).ok_or("bad modulus")?,
        },
        connect: Box::new(move || Ok(Box::new(Tcp::connect(("127.0.0.1", port))?))),
    };
    let mut game = Game::load(setup, |name| {
        Ok(Archive::from_file(&fs::read(format!("reference/mudclient204/data204/{name}"))?)?)
    })?;
    println!("loaded in {:?}", start.elapsed());
    let click = |game: &mut Game, x, y, button| {
        game.mouse_moved(x, y);
        run(game, 2);
        game.mouse_down(x, y, button);
        run(game, 2);
        game.mouse_up(x, y);
        run(game, 2);
    };
    let write = |game: &mut Game, text: &str| text.chars().for_each(|c| {
        game.key_down(Key::Char(c));
        run(game, 1);
    });
    for step in steps {
        let (what, with) = step.split_once(':').unwrap_or((step, ""));
        match what {
            "login" => {
                click(&mut game, 256, 290, Button::Left);
                write(&mut game, user);
                game.key_down(Key::Enter);
                run(&mut game, 2);
                write(&mut game, password);
                game.key_down(Key::Enter);
            }
            "wait" => run(&mut game, with.parse()?),
            "move" => {
                let (x, y) = point(with)?;
                game.mouse_moved(x, y);
                run(&mut game, 2);
            }
            "click" | "right" => {
                let (x, y) = point(with)?;
                click(&mut game, x, y, if what == "click" { Button::Left } else { Button::Right });
            }
            "type" => write(&mut game, with),
            "do" => println!("{with}: {}", if pick(&mut game, with) { "picked" } else { "not found" }),
            "enter" => {
                game.key_down(Key::Enter);
                run(&mut game, 2);
            }
            "left" => {
                game.key_down(Key::Left);
                run(&mut game, with.parse()?);
                game.key_up(Key::Left);
            }
            "shot" => {
                let s = &game.surface;
                let mut picture = format!("P6 {} {} 255\n", s.width, s.height).into_bytes();
                picture.extend(s.pixels.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]));
                fs::write(format!("{folder}/{with}.ppm"), picture)?;
            }
            _ => return Err(format!("unknown step {step}").into()),
        }
    }
    Ok(())
}
