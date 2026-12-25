//! Names as numbers: base 37, with space, letters and digits in that order.

/// Case is lost, other characters count as spaces, and only the first 12 characters are used.
pub fn encode(name: &str) -> i64 {
    let spaced: String =
        name.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { ' ' }).collect();
    spaced.trim().bytes().take(12).fold(0, |hash, c| {
        hash * 37 + i64::from(match c {
            b'a'..=b'z' => c - b'a' + 1,
            b'0'..=b'9' => c - b'0' + 27,
            _ => 0,
        })
    })
}

/// Each word comes back with a capital.
pub fn decode(mut hash: i64) -> String {
    if hash < 0 {
        return "invalidName".to_owned();
    }
    let mut name = Vec::new();
    while hash != 0 {
        let digit = (hash % 37) as u8;
        hash /= 37;
        name.push(char::from(match digit {
            0 => b' ',
            1..27 if hash % 37 == 0 => b'A' + digit - 1,
            1..27 => b'a' + digit - 1,
            _ => b'0' + digit - 27,
        }));
    }
    name.iter().rev().collect()
}

/// Pads or cuts a name or password to `len` characters, with `_` for anything but letters and digits.
pub fn login_field(text: &str, len: usize) -> String {
    let clean = text.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' });
    clean.chain(std::iter::repeat(' ')).take(len).collect()
}
