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

impl Folder {
    pub fn open(path: &Path) -> io::Result<Self> {
        fs::create_dir_all(path)?;
        Ok(Self { path: path.into(), unsaved: BTreeMap::new() })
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

    pub fn accounts(&self) -> Result<Vec<(i32, Account)>, Box<dyn Error>> {
        let mut accounts = Vec::new();
        for file in fs::read_dir(&self.path)? {
            let path = file?.path();
            if path.extension().is_none_or(|end| end != "account") {
                continue;
            }
            let id = path.file_stem().and_then(|name| name.to_str()?.parse().ok());
            let id = id.ok_or_else(|| format!("{}: the name is not a number", path.display()))?;
            let account = Account::read(&fs::read_to_string(&path)?).map_err(|line| format!("{}: cannot read {line:?}", path.display()))?;
            accounts.push((id, account));
        }
        Ok(accounts)
    }

    /// Writes accounts, and those that failed before.
    pub fn save(&mut self, changed: Vec<(i32, Account)>) -> io::Result<()> {
        self.unsaved.extend(changed);
        while let Some(account) = self.unsaved.first_entry() {
            let (name, text) = (format!("{}.account", account.key()), account.get().write());
            self.write(&name, &text)?;
            self.unsaved.pop_first();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
