//! Accounts as text: a line for each thing that is known, with its name and then its parts, all with tabs between.

use super::store::{Account, Contact, Kept, Questions};

/// Something that can be written as parts and read back.
trait Saved: Sized {
    fn save(&self, to: &mut Vec<String>);
    fn load<'a>(from: &mut impl Iterator<Item = &'a str>) -> Option<Self>;
}

macro_rules! plain {
    ($($type:ty)*) => {$(
        impl Saved for $type {
            fn save(&self, to: &mut Vec<String>) {
                to.push(self.to_string());
            }
            fn load<'a>(from: &mut impl Iterator<Item = &'a str>) -> Option<Self> {
                from.next()?.parse().ok()
            }
        }
    )*};
}
plain! { i8 i32 i64 bool }

impl Saved for String {
    fn save(&self, to: &mut Vec<String>) {
        to.push(self.replace('\\', "\\\\").replace('\t', "\\t").replace('\n', "\\n").replace('\r', "\\r"));
    }
    fn load<'a>(from: &mut impl Iterator<Item = &'a str>) -> Option<Self> {
        let mut text = String::new();
        let mut from = from.next()?.chars();
        while let Some(c) = from.next() {
            text.push(match c {
                '\\' => match from.next()? {
                    't' => '\t',
                    'n' => '\n',
                    'r' => '\r',
                    c => c,
                },
                c => c,
            });
        }
        Some(text)
    }
}
impl<T: Saved> Saved for Vec<T> {
    fn save(&self, to: &mut Vec<String>) {
        to.push(self.len().to_string());
        self.iter().for_each(|x| x.save(to));
    }
    fn load<'a>(from: &mut impl Iterator<Item = &'a str>) -> Option<Self> {
        let count: usize = from.next()?.parse().ok()?;
        (0..count).map(|_| T::load(from)).collect()
    }
}
impl<T: Saved, const N: usize> Saved for [T; N] {
    fn save(&self, to: &mut Vec<String>) {
        self.iter().for_each(|x| x.save(to));
    }
    fn load<'a>(from: &mut impl Iterator<Item = &'a str>) -> Option<Self> {
        let all: Option<Vec<T>> = (0..N).map(|_| T::load(from)).collect();
        all?.try_into().ok()
    }
}
impl<T: Saved> Saved for Option<T> {
    fn save(&self, to: &mut Vec<String>) {
        self.is_some().save(to);
        self.iter().for_each(|x| x.save(to));
    }
    fn load<'a>(from: &mut impl Iterator<Item = &'a str>) -> Option<Self> {
        Some(if bool::load(from)? { Some(T::load(from)?) } else { None })
    }
}
impl<A: Saved, B: Saved> Saved for (A, B) {
    fn save(&self, to: &mut Vec<String>) {
        self.0.save(to);
        self.1.save(to);
    }
    fn load<'a>(from: &mut impl Iterator<Item = &'a str>) -> Option<Self> {
        Some((A::load(from)?, B::load(from)?))
    }
}
impl<A: Saved, B: Saved, C: Saved> Saved for (A, B, C) {
    fn save(&self, to: &mut Vec<String>) {
        self.0.save(to);
        self.1.save(to);
        self.2.save(to);
    }
    fn load<'a>(from: &mut impl Iterator<Item = &'a str>) -> Option<Self> {
        Some((A::load(from)?, B::load(from)?, C::load(from)?))
    }
}

macro_rules! parts {
    ($type:ident: $($field:ident)*) => {
        impl Saved for $type {
            fn save(&self, to: &mut Vec<String>) {
                $(self.$field.save(to);)*
            }
            fn load<'a>(from: &mut impl Iterator<Item = &'a str>) -> Option<Self> {
                Some($type { $($field: Saved::load(from)?),* })
            }
        }
    };
}
parts! { Kept: id catalog_id amount noted wielded durability }
parts! { Questions: username questions answers set_at set_from }
parts! { Contact: username full_name zip_code country email changed_at changed_from }

macro_rules! lines {
    ($($field:ident)*) => {
        impl Account {
            pub fn write(&self) -> String {
                // So that a field that is added to the account cannot be forgotten here.
                let Account { $($field),* } = self;
                let mut text = String::new();
                $(
                    let mut parts = vec![stringify!($field).to_string()];
                    $field.save(&mut parts);
                    text += &parts.join("\t");
                    text.push('\n');
                )*
                text
            }
            /// What is not in the text gets its default. The error is the first line that cannot be read.
            pub fn read(text: &str) -> Result<Self, String> {
                let mut account = Account::default();
                for line in text.lines().filter(|line| !line.is_empty()) {
                    let mut parts = line.split('\t');
                    let read = match parts.next() {
                        $(Some(stringify!($field)) => Saved::load(&mut parts).map(|value| account.$field = value),)*
                        _ => None,
                    };
                    if read.is_none() || parts.next().is_some() {
                        return Err(line.split('\t').next().unwrap_or_default().to_string());
                    }
                }
                Ok(account)
            }
        }
    };
}
lines! {
    username former_name taken_names email password previous_password earlier_password created created_from last_login last_ip group
    numbers looks male blocks switches muted_until max_levels levels experience capped inventory bank friends ignored
    quests cache kills recovery new_recovery contact
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accounts_come_back() {
        let kept = |id| Kept { id, catalog_id: 10, amount: 5000, noted: false, wielded: true, durability: 100 };
        let account = Account {
            username: "Oak\tley\\n".into(),
            email: "a\r\nb\\".into(),
            numbers: [1, -2, 3, 4, 5, 6, 7, 8, 9, 10],
            blocks: [0, 1, -1, 1],
            switches: [true, false, true],
            max_levels: vec![1, 99],
            inventory: vec![kept(1), kept(i64::MAX)],
            friends: vec![(5, "Birch".into(), String::new())],
            cache: vec![(3, "key".into(), "long:1".into())],
            recovery: Some(Questions { answers: vec!["x".into(), "y z".into()], set_at: -1, ..Questions::default() }),
            ..Account::default()
        };
        assert_eq!(Account::read(&account.write()).unwrap(), account);
        assert_eq!(Account::read("").unwrap(), Account::default());
        for bad in ["levels\t3\t1", "male\t2", "male", "male\ttrue\ttrue", "nothing\t1", "recovery\ttrue", "username\t\\"] {
            assert!(Account::read(bad).is_err(), "{bad:?}");
        }
    }
}
