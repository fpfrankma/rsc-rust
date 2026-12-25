//! Chat text, packed so that common letters take half a byte.

const LETTERS: [char; 61] = [
    ' ', 'e', 't', 'a', 'o', 'i', 'h', 'n', 's', 'r', 'd', 'l', 'u', 'm', 'w', 'c', 'y', 'f', 'g', 'p', 'b', 'v', 'k',
    'x', 'j', 'q', 'z', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', ' ', '!', '?', '.', ',', ':', ';', '(', ')',
    '-', '&', '*', '\\', '\'', '@', '#', '+', '=', '\u{a3}', '$', '%', '"', '[', ']',
];
const LONGEST: usize = 80;

/// Letters past the first 13 take a whole byte, starting at 208.
const LONG_CODE: usize = 195;

pub fn encode(text: &str) -> Vec<u8> {
    let mut halves = Vec::new();
    for c in text.chars().take(LONGEST).flat_map(char::to_lowercase) {
        let code = LETTERS.iter().position(|&letter| letter == c).unwrap_or(0);
        if code < 13 {
            halves.push(code);
        } else {
            halves.extend([(code + LONG_CODE) >> 4, (code + LONG_CODE) & 15]);
        }
    }
    halves.chunks(2).map(|pair| (pair[0] << 4 | pair.get(1).unwrap_or(&0)) as u8).collect()
}

/// Also puts capitals after each stop, and blanks out `%` and late `@`, which would change colours.
pub fn decode(data: &[u8]) -> String {
    let mut text = Vec::new();
    let mut first_half = None;
    for half in data.iter().flat_map(|byte| [byte >> 4, byte & 15].map(usize::from)) {
        let code = match first_half.take() {
            Some(first) => (first << 4 | half) - LONG_CODE,
            None if half < 13 => half,
            None => {
                first_half = Some(half);
                continue;
            }
        };
        match LETTERS.get(code) {
            Some(&letter) => text.push(letter),
            None => return ".".to_owned(),
        }
    }
    let mut capital = true;
    for (i, c) in text.iter_mut().enumerate() {
        let original = *c;
        if original == '%' || original == '@' && i > 4 {
            *c = ' ';
        }
        if capital && original.is_ascii_lowercase() {
            c.make_ascii_uppercase();
            capital = false;
        }
        if matches!(original, '.' | '!') {
            capital = true;
        }
    }
    text.into_iter().collect()
}
