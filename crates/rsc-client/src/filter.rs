//! Blanks out bad words, web addresses and IP addresses in chat. Which words is up to the cache.

use rsc_cache::{CacheError, Result, archive::Archive};
use rsc_proto::packet::{Reader, Short};

/// Words that would otherwise be caught by mistake.
const HARMLESS: [&str; 5] = ["cook", "cook's", "cooks", "seeks", "sheet"];

struct Word {
    letters: Vec<char>,
    /// Pairs of neighbours, before and after the word, that make it harmless. Mostly sorted.
    harmless_between: Vec<[u8; 2]>,
}

struct Domain {
    letters: Vec<char>,
    kind: i32,
}

pub struct Filter {
    bad: Vec<Word>,
    hosts: Vec<Word>,
    domains: Vec<Domain>,
    /// Hashes of three-letter pieces of ordinary words. Mostly sorted.
    fragments: Vec<i32>,
}

fn letters(r: &mut Reader) -> std::result::Result<Vec<char>, Short> {
    let len = r.u8()? as usize;
    Ok(r.text(len)?.chars().collect())
}

fn words(r: &mut Reader) -> std::result::Result<Vec<Word>, Short> {
    (0..r.i32()?).map(|_| {
        let letters = letters(r)?;
        let pairs = r.i32()?;
        let harmless_between = (0..pairs).map(|_| Ok([r.u8()? as u8, r.u8()? as u8])).collect::<std::result::Result<_, _>>()?;
        Ok(Word { letters, harmless_between })
    }).collect()
}

impl Filter {
    pub fn load(archive: &Archive) -> Result<Self> {
        let short = |_| CacheError::Truncated("chat filter");
        let (bad, hosts) = (archive.load("badenc.txt")?, archive.load("hostenc.txt")?);
        let (domains, fragments) = (archive.load("tldlist.txt")?, archive.load("fragmentsenc.txt")?);
        let mut r = Reader::new(&domains);
        let count = r.i32().map_err(short)?;
        let domains = (0..count).map(|_| {
            let kind = r.u8()?;
            Ok(Domain { kind, letters: letters(&mut r)? })
        }).collect::<std::result::Result<_, _>>().map_err(short)?;
        let mut r = Reader::new(&fragments);
        let count = r.i32().map_err(short)?;
        let fragments = (0..count).map(|_| r.u16()).collect::<std::result::Result<_, _>>().map_err(short)?;
        Ok(Self {
            bad: words(&mut Reader::new(&bad)).map_err(short)?,
            hosts: words(&mut Reader::new(&hosts)).map_err(short)?,
            domains,
            fragments,
        })
    }

    pub fn filter(&self, input: &str) -> String {
        let original: Vec<char> = input.chars().collect();
        let mut text: Vec<char> = original.iter().map(|c| c.to_lowercase().next().unwrap_or(*c)).collect();
        self.hide_domains(&mut text);
        for word in self.bad.iter().rev().chain(self.bad.iter().rev()).chain(self.hosts.iter().rev()) {
            self.hide_word(&mut text, &word.letters, &word.harmless_between);
        }
        hide_ip_addresses(&mut text);
        for word in HARMLESS.map(|word| word.chars().collect::<Vec<_>>()) {
            for at in 0..=original.len().saturating_sub(word.len()) {
                if original[at..].starts_with(&word) {
                    text[at..at + word.len()].copy_from_slice(&word);
                }
            }
        }
        for (shown, original) in text.iter_mut().zip(&original) {
            if *shown != '*' && original.is_ascii_uppercase() {
                *shown = *original;
            }
        }
        lower_after_first_small_letter(&mut text);
        text.into_iter().collect()
    }

    fn hide_domains(&self, text: &mut [char]) {
        let (mut dots, mut slashes) = (text.to_vec(), text.to_vec());
        self.hide_word(&mut dots, &['d', 'o', 't'], &[]);
        self.hide_word(&mut slashes, &['s', 'l', 'a', 's', 'h'], &[]);
        for domain in &self.domains {
            hide_domain(text, &dots, &slashes, domain);
        }
    }

    fn hide_word(&self, text: &mut [char], word: &[char], harmless_between: &[[u8; 2]]) {
        let plain = |c: char| is_special(c) && c != '\'';
        for start in 0..(text.len() + 1).saturating_sub(word.len()) {
            let (mut end, mut matched, mut spaced) = (start, 0, false);
            while end < text.len() {
                let (c, next) = (text[end], text.get(end + 1).copied().unwrap_or('\0'));
                let hit = word.get(matched).map_or(0, |letter| looks_like(*letter, c, next));
                if hit > 0 {
                    end += hit;
                    matched += 1;
                    continue;
                }
                if matched == 0 {
                    break;
                }
                let repeat = looks_like(word[matched - 1], c, next);
                if repeat > 0 {
                    end += repeat;
                    continue;
                }
                if matched >= word.len() || !is_filler(c) {
                    break;
                }
                spaced |= plain(c);
                end += 1;
            }
            if matched < word.len() {
                continue;
            }
            let before = start.checked_sub(1).map(|at| text[at]);
            let after = text.get(end).copied();
            let hide = if spaced {
                let (open_before, open_after) = (before.is_none_or(plain), after.is_none_or(plain));
                open_before && open_after || self.has_odd_piece(text, if open_before { start } else { start.saturating_sub(2) }, end)
            } else {
                let pair = [before, after].map(|c| neighbour(c.unwrap_or(' ')));
                !holds(harmless_between, pair)
            };
            if hide {
                // A match of two characters can run past the end.
                let end = end.min(text.len());
                text[start..end].fill('*');
            }
        }
    }

    /// Whether some word that starts in the range begins with a piece that no ordinary word has.
    fn has_odd_piece(&self, text: &[char], from: usize, to: usize) -> bool {
        let in_word = |c: char| !is_special(c) || c == '\'';
        (from..to).filter(|&at| in_word(text[at])).any(|at| {
            let mut piece = ['\0'; 3];
            let len = text[at..].iter().take(3).take_while(|c| in_word(**c)).count();
            piece[..len].copy_from_slice(&text[at..at + len]);
            let tail = len < 3 && at > 0 && in_word(text[at - 1]);
            !tail && !self.is_ordinary(piece)
        })
    }

    fn is_ordinary(&self, piece: [char; 3]) -> bool {
        if piece.iter().all(|c| c.is_ascii_digit() || *c == '\0') {
            return true;
        }
        let mut hash = 0;
        for c in piece.into_iter().rev() {
            hash = match c {
                'a'..='z' => hash * 38 + c as i32 - 96,
                '\'' => hash * 38 + 27,
                '0'..='9' => hash * 38 + c as i32 - 20,
                '\0' => hash,
                _ => {
                    hash = 0;
                    break;
                }
            };
        }
        holds(&self.fragments, hash)
    }
}

/// Some of the lists are not quite in order, so what is found depends on where the search looks. This looks in the same
/// places as the original.
fn holds<T: Copy + Ord>(list: &[T], wanted: T) -> bool {
    let (Some(first), Some(last)) = (list.first(), list.last()) else { return false };
    if [*first, *last].contains(&wanted) {
        return true;
    }
    let (mut low, mut high) = (0, list.len() - 1);
    while low != high && low + 1 != high {
        let middle = (low + high) / 2;
        match wanted.cmp(&list[middle]) {
            std::cmp::Ordering::Equal => return true,
            std::cmp::Ordering::Less => high = middle,
            std::cmp::Ordering::Greater => low = middle,
        }
    }
    false
}

fn is_special(c: char) -> bool {
    !c.is_ascii_alphanumeric()
}

/// Characters that people put between letters to dodge the filter.
fn is_filler(c: char) -> bool {
    !c.is_ascii_lowercase() || matches!(c, 'v' | 'x' | 'j' | 'q' | 'z')
}

fn neighbour(c: char) -> u8 {
    match c {
        'a'..='z' => c as u8 - b'a' + 1,
        '\'' => 28,
        '0'..='9' => c as u8 - b'0' + 29,
        _ => 27,
    }
}

/// How many characters of the text pass for this letter of a word.
fn looks_like(letter: char, c: char, next: char) -> usize {
    if letter == '*' {
        return 0;
    }
    if letter == c {
        return 1;
    }
    match (letter, c, next) {
        ('o' | '0', '(', ')') | ('f', 'p', 'h') | ('w', 'v', 'v') | ('b', '1', '3') | ('x', ')', '(') => 2,
        ('e', '3', _) | ('t', '7', _) | ('a', '4' | '@', _) | ('o', '0' | '*', _) => 1,
        ('i', 'y' | 'l' | 'j' | '!' | ':' | ';', _) | ('s', '5' | 'z' | '$', _) | ('l', '1', _) => 1,
        ('c', '(', _) | ('u', 'v', _) | ('g', '9' | '6', _) | ('0', 'o' | 'O', _) | ('1', 'l', _) => 1,
        (',', '.', _) | ('.', ',', _) | ('!', 'i', _) => 1,
        _ => 0,
    }
}

/// The same for domain names, which are matched more strictly.
fn looks_like_strict(letter: char, c: char, next: char) -> usize {
    if letter == c {
        return 1;
    }
    match (letter, c, next) {
        ('f', 'p', 'h') => 2,
        ('e', '3', _) | ('t', '7' | '+', _) | ('a', '4' | '@', _) | ('o', '0', _) | ('i', '1', _) | ('s', '5', _) => 1,
        ('g', '9', _) => 1,
        _ => 0,
    }
}

/// How sure it is that a dot comes before a domain, or a slash after it, going by the characters next to it.
/// `marked` has the spelled-out word blanked.
fn sign_strength<'a>(
    text: impl Iterator<Item = &'a char> + Clone, marked: impl Iterator<Item = &'a char>, signs: [char; 2], stars: usize,
) -> i32 {
    let Some(&nearest) = text.clone().next() else { return 2 };
    if text.take_while(|c| is_special(**c)).any(|c| signs.contains(c)) {
        return 3;
    }
    if marked.take_while(|c| is_special(**c)).filter(|c| **c == '*').count() >= stars {
        return 4;
    }
    is_special(nearest).into()
}

fn hide_domain(text: &mut [char], dots: &[char], slashes: &[char], domain: &Domain) {
    let word = &domain.letters;
    for start in 0..(text.len() + 1).saturating_sub(word.len()) {
        let (mut end, mut matched) = (start, 0);
        while end < text.len() {
            let (c, next) = (text[end], text.get(end + 1).copied().unwrap_or('\0'));
            let hit = word.get(matched).map_or(0, |letter| looks_like_strict(*letter, c, next));
            if hit > 0 {
                end += hit;
                matched += 1;
                continue;
            }
            if matched == 0 {
                break;
            }
            let repeat = looks_like_strict(word[matched - 1], c, next);
            if repeat > 0 {
                end += repeat;
                continue;
            }
            if matched >= word.len() || !is_special(c) {
                break;
            }
            end += 1;
        }
        if matched < word.len() {
            continue;
        }
        let dot = sign_strength(text[..start].iter().rev(), dots[..start].iter().rev(), [',', '.'], 3);
        let slash = sign_strength(text[end..].iter(), slashes[end..].iter(), ['\\', '/'], 5);
        let hide = match domain.kind {
            1 => dot > 0 && slash > 0,
            2 => dot > 2 && slash > 0 || dot > 0 && slash > 2,
            3 => dot > 0 && slash > 2,
            _ => false,
        };
        if !hide {
            continue;
        }
        let (mut first, mut last) = (start, end - 1);
        // Hide the sign and the word beyond it as well.
        if dot > 2 {
            if dot == 4 {
                extend(dots[..first].iter().rev(), |c| c == '*', |by| first -= by);
            }
            extend(text[..first].iter().rev(), |c| !is_special(c), |by| first -= by);
        }
        if slash > 2 {
            if slash == 4 {
                extend(slashes[last + 1..].iter(), |c| c == '*', |by| last += by);
            }
            extend(text[last + 1..].iter(), |c| !is_special(c), |by| last += by);
        }
        text[first..=last].fill('*');
    }
}

/// Reports how far the first run of wanted characters reaches, if there is one.
fn extend<'a>(chars: impl Iterator<Item = &'a char> + Clone, wanted: fn(char) -> bool, mut grow: impl FnMut(usize)) {
    let gap = chars.clone().take_while(|c| !wanted(**c)).count();
    let run = chars.skip(gap).take_while(|c| wanted(**c)).count();
    if run > 0 {
        grow(gap + run);
    }
}

/// Four numbers up to 255 with no letters between them.
fn hide_ip_addresses(text: &mut [char]) {
    let (mut from, mut parts, mut first) = (0, 0, 0);
    while let Some(digits) = text[from..].iter().position(char::is_ascii_digit).map(|at| from + at) {
        if text[from..digits].iter().any(|c| !is_special(*c) && !is_filler(*c)) {
            parts = 0;
        }
        if parts == 0 {
            first = digits;
        }
        from = digits + text[digits..].iter().take_while(|c| c.is_ascii_digit()).count();
        let number = text[digits..from].iter().fold(0_i32, |number, c| {
            number.wrapping_mul(10).wrapping_add(*c as i32 - 48)
        });
        parts = if number > 255 || from - digits > 8 { 0 } else { parts + 1 };
        if parts == 4 {
            text[first..from].fill('*');
            parts = 0;
        }
    }
}

/// Within a word, only capitals before the first small letter stay.
fn lower_after_first_small_letter(text: &mut [char]) {
    let mut start = true;
    for c in text {
        if !c.is_ascii_alphabetic() {
            start = true;
        } else if start {
            start = !c.is_ascii_lowercase();
        } else {
            c.make_ascii_lowercase();
        }
    }
}
