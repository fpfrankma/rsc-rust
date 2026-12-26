//! The folder with the server's key and a file for each account.

use crate::{Account, secret};
use rsc_proto::rsa::{Key, Number};
use std::{collections::BTreeMap, error::Error, fs, io, path::{Path, PathBuf}};

pub struct Folder {
    path: PathBuf,
    /// Accounts that could not be written yet.
    unsaved: BTreeMap<i32, Account>,
}

/// The file with a new pair of keys.
pub fn new_keys() -> String {
    let (public, private) = Key::pair(|| secret() as u32);
    let lines = [("modulus", &public.modulus), ("public", &public.exponent), ("private", &private.exponent)];
    lines.iter().map(|(name, number)| format!("{name} = {}\n", number.to_decimal())).collect()
}

/// The public and the private key in that file.
pub fn read_keys(text: &str) -> Result<(Key, Key), String> {
    let number = |name: &str| {
        let line = text.lines().filter_map(|line| line.split_once('=')).find(|line| line.0.trim() == name);
        line.and_then(|line| Number::from_decimal(line.1.trim())).ok_or(format!("no {name}"))
    };
    let modulus = number("modulus")?;
    Ok((Key { exponent: number("public")?, modulus: modulus.clone() }, Key { exponent: number("private")?, modulus }))
}

/// Whether an account's file knows of a later login than its recovery file, or is another player's. Then a server that knows
/// nothing of recovery files has run since. The files' times would not do: they may change when somebody copies the folder.
fn is_newer(account: &Path, recovery: &Account) -> bool {
    let account = fs::read_to_string(account).ok().and_then(|text| Account::read(&text).ok());
    account.is_some_and(|a| a.created != recovery.created || a.last_login > recovery.last_login)
}

/// Gives a recovery file a name under which it is kept but not loaded.
fn set_aside(recovery: &Path) -> io::Result<PathBuf> {
    let mut number = 1;
    loop {
        let mut aside = recovery.as_os_str().to_owned();
        aside.push(format!(".old{number}"));
        let aside = PathBuf::from(aside);
        if !aside.try_exists()? {
            fs::rename(recovery, &aside)?;
            return Ok(aside);
        }
        number += 1;
    }
}

impl Folder {
    pub fn open(path: &Path) -> io::Result<Self> {
        fs::create_dir_all(path)?;
        let mut unsaved = BTreeMap::new();
        for file in fs::read_dir(path)? {
            let file = file?;
            let name = file.file_name();
            let Some(number) = name.to_str().and_then(|s| s.strip_suffix(".account.recovery")) else { continue };
            // Only restore the exact name we can retire on success (e.g. 1, never 01).
            let Some(id) = number.parse::<i32>().ok().filter(|id| id.to_string() == number) else { continue };
            let recovery = file.path();
            let explain = |error: io::Error| io::Error::new(error.kind(), format!(
                "cannot use the recovery file {}: {error}. To start with the last save that worked, move it to another folder",
                recovery.display(),
            ));
            // Only a complete snapshot published by finish is authoritative. Never use a partial .new file.
            let text = fs::read_to_string(&recovery).map_err(explain)?;
            let account = Account::read(&text).ok().filter(|a| a.write() == text)
                .ok_or_else(|| explain(io::Error::new(io::ErrorKind::InvalidData, "it is damaged")))?;
            // Neither version may be lost.
            if is_newer(&path.join(format!("{id}.account")), &account) {
                let aside = set_aside(&recovery).map_err(explain)?;
                eprintln!("{id}.account is newer than its recovery file, which is now {}", aside.display());
                continue;
            }
            unsaved.insert(id, account);
        }
        Ok(Self { path: path.into(), unsaved })
    }

    /// Writes a file so that at any time either the old one or the whole new one is there.
    fn write(&self, name: &str, text: &str) -> io::Result<()> {
        let new = self.path.join(format!("{name}.new"));
        fs::write(&new, text)?;
        fs::rename(new, self.path.join(name))
    }

    /// The public and the private key, which are made the first time.
    pub fn keys(&self) -> Result<(Key, Key), Box<dyn Error>> {
        let path = self.path.join("server.key");
        if !path.exists() {
            self.write("server.key", &new_keys())?;
        }
        Ok(read_keys(&fs::read_to_string(&path)?).map_err(|error| format!("{}: {error}", path.display()))?)
    }

    /// Settings with which the client finds this server.
    pub fn tell_clients(&self, port: u16, members: bool, key: &Key) -> io::Result<PathBuf> {
        let (modulus, exponent) = (key.modulus.to_decimal(), key.exponent.to_decimal());
        self.write("client.conf", &format!("port = {port}\nmembers = {members}\nmodulus = {modulus}\nexponent = {exponent}\n"))?;
        Ok(self.path.join("client.conf"))
    }

    /// Pending versions, including recovered players, take precedence over the last successful save.
    pub fn accounts(&self) -> Result<Vec<(i32, Account)>, Box<dyn Error>> {
        let mut accounts: Vec<_> = self.unsaved.iter().map(|(&id, a)| (id, a.clone())).collect();
        for file in fs::read_dir(&self.path)? {
            let path = file?.path();
            if path.extension().is_none_or(|end| end != "account") {
                continue;
            }
            let id = path.file_stem().and_then(|name| name.to_str()?.parse().ok());
            let id = id.ok_or_else(|| format!("{}: the name is not a number", path.display()))?;
            if self.unsaved.contains_key(&id) {
                continue;
            }
            let account = Account::read(&fs::read_to_string(&path)?).map_err(|line| format!("{}: cannot read {line:?}", path.display()))?;
            accounts.push((id, account));
        }
        Ok(accounts)
    }

    fn write_account(&self, name: &str, text: &str) -> io::Result<()> {
        let recovery = format!("{name}.recovery");
        let path = self.path.join(&recovery);
        if path.try_exists()? {
            // Publish through the recovery file so it can never outlive a newer successful save.
            self.write(&recovery, text)?;
            fs::rename(path, self.path.join(name))
        } else {
            self.write(name, text)
        }
    }

    /// Try each account once. A newer change replaces any pending version of that account.
    pub fn save(&mut self, changed: Vec<(i32, Account)>) -> io::Result<()> {
        self.unsaved.extend(changed);
        let mut errors = Vec::new();
        let mut first_kind = None;
        for (id, account) in std::mem::take(&mut self.unsaved) {
            let name = format!("{id}.account");
            if let Err(error) = self.write_account(&name, &account.write()) {
                first_kind.get_or_insert(error.kind());
                errors.push(format!("{name}: {error}"));
                self.unsaved.insert(id, account);
            }
        }
        match first_kind {
            Some(kind) => Err(io::Error::new(kind, errors.join(", "))),
            None => Ok(()),
        }
    }

    /// The last attempt before the server exits. Keep failures for the next start, and report them either way.
    pub(crate) fn finish(mut self, changed: Vec<(i32, Account)>) -> io::Result<()> {
        let Err(error) = self.save(changed) else { return Ok(()) };
        let mut message = format!("Final account save failed in {}: {error}", self.path.display());
        for (id, account) in &self.unsaved {
            let name = format!("{id}.account.recovery");
            match self.write(&name, &account.write()) {
                Ok(()) => message.push_str(&format!("\nSaved {name} for the next start")),
                Err(error) => message.push_str(&format!("\nCould not save {name}: {error}")),
            }
        }
        Err(io::Error::new(error.kind(), message))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player(name: &str) -> Account {
        Account { username: name.into(), ..Account::default() }
    }

    fn saved(path: &Path, name: &str) -> Account {
        Account::read(&fs::read_to_string(path.join(name)).unwrap()).unwrap()
    }

    #[test]
    fn a_failed_save_does_not_hold_up_other_accounts() {
        let path = std::env::temp_dir().join(format!("rsc-host-{}", secret()));
        let mut folder = Folder::open(&path).unwrap();
        let blocked = path.join("1.account.new");
        fs::create_dir(&blocked).unwrap();
        let error = folder.save(vec![(1, player("Oak")), (2, player("Ash")), (3, player("Elm"))]).unwrap_err();
        assert_eq!(saved(&path, "2.account"), player("Ash"));
        assert_eq!(saved(&path, "3.account"), player("Elm"));
        assert!(error.to_string().contains("1.account"));
        assert_eq!(folder.unsaved.keys().copied().collect::<Vec<_>>(), [1]);

        // A newer change supersedes the pending one. Already saved players must not be written again.
        fs::create_dir(path.join("2.account.new")).unwrap();
        folder.save(vec![(1, player("Oakley"))]).unwrap_err();
        fs::remove_dir(blocked).unwrap();
        folder.save(vec![]).unwrap();
        assert_eq!(saved(&path, "1.account"), player("Oakley"));
        assert!(folder.unsaved.is_empty());
        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn a_failed_final_replace_survives_restart_and_retries() {
        let path = std::env::temp_dir().join(format!("rsc-host-{}", secret()));
        let mut folder = Folder::open(&path).unwrap();
        // A directory in the way lets the temporary write succeed but prevents the final rename.
        let blocked = path.join("1.account");
        fs::create_dir(&blocked).unwrap();
        folder.save(vec![(1, player("Oak"))]).unwrap_err();
        let error = folder.finish(vec![(1, player("Oakley")), (2, player("Ash"))]).unwrap_err();
        assert!(error.to_string().contains("1.account.recovery"));
        assert_eq!(saved(&path, "1.account.recovery"), player("Oakley"));
        assert_eq!(saved(&path, "2.account"), player("Ash"));

        let mut folder = Folder::open(&path).unwrap();
        assert_eq!(folder.accounts().unwrap(), [(1, player("Oakley")), (2, player("Ash"))]);
        folder.save(vec![(1, player("Birch"))]).unwrap_err();
        assert_eq!(saved(&path, "1.account.recovery"), player("Birch"));
        fs::remove_dir(blocked).unwrap();
        folder.finish(vec![]).unwrap();
        assert!(!path.join("1.account.recovery").exists());
        assert_eq!(saved(&path, "1.account"), player("Birch"));
        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn shutdown_reports_all_failures_and_keeps_the_last_good_file() {
        let path = std::env::temp_dir().join(format!("rsc-host-{}", secret()));
        let mut folder = Folder::open(&path).unwrap();
        folder.save(vec![(1, player("Old"))]).unwrap();
        for name in ["1.account.new", "2.account.new", "2.account.recovery.new"] {
            fs::create_dir(path.join(name)).unwrap();
        }
        let error = folder.finish(vec![(1, player("Oak")), (2, player("Elm"))]).unwrap_err().to_string();
        assert!(error.contains("Saved 1.account.recovery") && error.contains("Could not save 2.account.recovery"), "{error}");
        assert_eq!(saved(&path, "1.account"), player("Old"));
        assert_eq!(Folder::open(&path).unwrap().accounts().unwrap(), [(1, player("Oak"))]);
        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn partial_writes_are_never_loaded_as_recovery() {
        let path = std::env::temp_dir().join(format!("rsc-host-{}", secret()));
        let mut folder = Folder::open(&path).unwrap();
        folder.save(vec![(1, player("Oak"))]).unwrap();
        fs::write(path.join("1.account.recovery.new"), "username\tElm\n").unwrap();
        fs::write(path.join("01.account.recovery"), player("Elm").write()).unwrap();
        assert_eq!(Folder::open(&path).unwrap().accounts().unwrap(), [(1, player("Oak"))]);
        fs::write(path.join("1.account.recovery"), "username\tElm\n").unwrap();
        assert!(matches!(Folder::open(&path), Err(error) if error.kind() == io::ErrorKind::InvalidData));
        fs::remove_file(path.join("1.account.recovery")).unwrap();
        fs::create_dir(path.join("1.account.recovery")).unwrap();
        assert!(Folder::open(&path).err().unwrap().to_string().contains("1.account.recovery"));
        assert_eq!(saved(&path, "1.account"), player("Oak"));
        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn a_newer_save_is_not_replaced_by_an_older_recovery_file() {
        let path = std::env::temp_dir().join(format!("rsc-host-{}", secret()));
        let mut folder = Folder::open(&path).unwrap();
        let known = |name: &str, created, last_login| Account { created, last_login, ..player(name) };
        let write = |name: &str, account: &Account| fs::write(path.join(name), account.write()).unwrap();
        // Oak played on without the recovery file, and then somebody else got the number.
        for (newer, aside) in [(known("Oak", 1, 8), "1.account.recovery.old1"), (known("Elm", 5, 0), "1.account.recovery.old2")] {
            write("1.account.recovery", &known("Oak", 1, 7));
            write("1.account", &newer);
            folder = Folder::open(&path).unwrap();
            assert_eq!(folder.accounts().unwrap(), [(1, newer)]);
            assert_eq!(saved(&path, aside), known("Oak", 1, 7));
            assert!(!path.join("1.account.recovery").exists());
        }
        // The usual case: saved in the same visit or an earlier one, or not to be read at all. The files' order does not matter.
        for older in [known("Old", 1, 7).write(), known("Old", 1, 6).write(), "male\tmaybe".into()] {
            write("1.account.recovery", &known("Birch", 1, 7));
            fs::write(path.join("1.account"), older).unwrap();
            folder = Folder::open(&path).unwrap();
            assert_eq!(folder.accounts().unwrap(), [(1, known("Birch", 1, 7))]);
        }
        folder.save(vec![]).unwrap();
        assert_eq!(saved(&path, "1.account"), known("Birch", 1, 7));
        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn files_come_back() {
        let path = std::env::temp_dir().join(format!("rsc-host-{}", secret()));
        let mut folder = Folder::open(&path).unwrap();
        let (public, private) = folder.keys().unwrap();
        assert_eq!(folder.keys().unwrap(), (public.clone(), private.clone()));
        assert_eq!(private.apply(&public.apply(b"hello").unwrap()).unwrap(), b"hello");

        let account = Account { username: "Oakley".into(), ..Account::default() };
        folder.save(vec![(3, account.clone())]).unwrap();
        assert_eq!(Folder::open(&path).unwrap().accounts().unwrap(), [(3, account)]);
        fs::write(path.join("4.account"), "male\tmaybe").unwrap();
        assert!(folder.accounts().unwrap_err().to_string().contains("male"));
        fs::remove_dir_all(path).unwrap();
    }
}
