//! What the worker calls to run the server. It calls `server_tick` every 640 milliseconds.

use crate::{give, give_error, given, given_text, pack};
use rsc_host::{Account, Host, Link, Options, files::{new_keys, read_keys}, problems};
use std::{cell::RefCell, collections::{BTreeMap, VecDeque}};

struct Running {
    host: Host,
    links: BTreeMap<u32, Link>,
    /// Accounts to be saved, as the page keeps them.
    unsaved: VecDeque<String>,
}

thread_local! {
    static SERVER: RefCell<Option<Running>> = const { RefCell::new(None) };
    static ACCOUNTS: RefCell<Vec<(i32, Account)>> = const { RefCell::new(Vec::new()) };
}

fn with<T: Default>(run: impl FnOnce(&mut Running) -> T) -> T {
    SERVER.with_borrow_mut(|server| server.as_mut().map(run).unwrap_or_default())
}

/// An account as the page keeps it: its number on the first line, and then what `Account::write` gives.
fn read_account(text: &str) -> Result<(i32, Account), String> {
    let (id, account) = text.split_once('\n').ok_or("an account without a number")?;
    let id = id.parse().map_err(|_| format!("{id:?} is not the number of an account"))?;
    Ok((id, Account::read(account).map_err(|line| format!("account {id}: cannot read {line:?}"))?))
}

/// Gives a new file of keys. The page keeps it for the next time.
#[unsafe(no_mangle)]
pub extern "C" fn server_keys() -> usize {
    give(new_keys())
}

/// The buffer has an account from an earlier time. To be called for each before the start.
#[unsafe(no_mangle)]
pub extern "C" fn server_account() -> usize {
    give_error(read_account(&given_text()).map(|account| ACCOUNTS.with_borrow_mut(|accounts| accounts.push(account))))
}

/// The buffer has the file of keys. Any new name is let in with the password it comes with.
#[unsafe(no_mangle)]
pub extern "C" fn server_start(members: bool) -> usize {
    give_error(read_keys(&given_text()).map(|(_, private)| {
        let host = Host::new(pack::read, private, &Options { members, open: true }, ACCOUNTS.take());
        SERVER.set(Some(Running { host, links: BTreeMap::new(), unsaved: VecDeque::new() }));
    }))
}

#[unsafe(no_mangle)]
pub extern "C" fn server_connect(client: u32) {
    with(|server| drop(server.links.insert(client, Link::new(&server.host, "127.0.0.1"))));
}

/// The buffer has what a client sent.
#[unsafe(no_mangle)]
pub extern "C" fn server_receive(client: u32) {
    let bytes = given();
    with(|server| if let Some(link) = server.links.get_mut(&client) { link.push(&server.host, &bytes) });
}

/// Gives what there is for a client.
#[unsafe(no_mangle)]
pub extern "C" fn server_take(client: u32) -> usize {
    give(with(|server| server.links.get_mut(&client).map(Link::take)).unwrap_or_default())
}

/// If a client is still connected. If not, it is forgotten.
#[unsafe(no_mangle)]
pub extern "C" fn server_has(client: u32) -> bool {
    with(|server| {
        let open = server.links.get(&client).is_some_and(Link::is_open);
        if !open {
            server.links.remove(&client);
        }
        open
    })
}

/// The client has gone.
#[unsafe(no_mangle)]
pub extern "C" fn server_close(client: u32) {
    with(|server| if let Some(link) = server.links.remove(&client) { link.close() });
}

/// `save` is for having everybody in what `server_saved` gives.
#[unsafe(no_mangle)]
pub extern "C" fn server_tick(save: bool) {
    with(|server| {
        if save {
            server.host.save();
        }
        server.host.tick();
        server.unsaved.extend(server.host.changed().iter().map(|(id, account)| format!("{id}\n{}", account.write())));
    });
}

/// Gives the next account to be saved, or nothing.
#[unsafe(no_mangle)]
pub extern "C" fn server_saved() -> usize {
    give(with(|server| server.unsaved.pop_front()).unwrap_or_default())
}

/// Gives what went wrong since the last time.
#[unsafe(no_mangle)]
pub extern "C" fn server_problems() -> usize {
    give(problems().join("\n"))
}
