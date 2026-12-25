//! Makes the pack for the browser: pack <the original server's folder> <the original client's files> <to>
//!
//! It loads both, and packs just what they read. What comes out has Jagex's files in it, so it stays on this PC.

use rsc_cache::archive::Archive;
use rsc_client::game::{Game, Setup};
use rsc_host::{Host, Options, files::{new_keys, read_keys}, folder};
use std::{cell::RefCell, collections::BTreeMap, error::Error, fs, io, path::Path, rc::Rc};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [server, client, to] = &args[..] else { return Err("pack <server folder> <client files> <to>".into()) };
    let read: Rc<RefCell<BTreeMap<String, Vec<u8>>>> = Rc::default();

    let (from, seen) = (folder(Path::new(server)), read.clone());
    let (public, private) = read_keys(&new_keys())?;
    let host = Host::new(move |name| {
        let file = from(name)?;
        seen.borrow_mut().insert(name.into(), file.clone());
        Ok(file)
    }, private, &Options { members: true, open: true }, []);
    (0..10).for_each(|_| host.tick());

    let connect = Box::new(|| Err(io::ErrorKind::NotConnected.into()));
    Game::load(Setup { members: true, seed: 1, key: public, connect }, |name| {
        let file = fs::read(Path::new(client).join(name))?;
        let archive = Archive::from_file(&file)?;
        read.borrow_mut().insert(format!("client/{name}"), file);
        Ok(archive)
    })?;

    let mut pack = Vec::new();
    for (name, file) in read.borrow().iter() {
        println!("{:>9} {name}", file.len());
        rsc_web::pack::add(&mut pack, name, file);
    }
    println!("{:>9} in all", pack.len());
    Ok(fs::write(to, pack)?)
}
