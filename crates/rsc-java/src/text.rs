//! Strings, which can be null and are shared, and putting them together.

use crate::{Array, Java, Object, throw_new};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::rc::Rc;

#[derive(Clone, Default)]
pub enum Str {
    #[default]
    Null,
    Static(&'static str),
    Shared(Rc<str>),
}

/// A string constant.
pub const fn s(text: &'static str) -> Str {
    Str::Static(text)
}

/// A character constant. Java's are 16 bits wide.
pub const fn ch(c: char) -> u16 {
    c as u16
}

impl From<String> for Str {
    fn from(text: String) -> Str {
        Str::Shared(text.into())
    }
}

impl From<&str> for Str {
    fn from(text: &str) -> Str {
        Str::Shared(text.into())
    }
}

fn outside(index: i32) -> ! {
    throw_new("StringIndexOutOfBoundsException", &format!("index {index}"))
}

impl Str {
    pub const CLASS: crate::ClassRef = crate::ClassRef(None);

    pub fn of(value: &(impl Text + ?Sized)) -> Str {
        let mut out = String::new();
        value.put_text(&mut out);
        Str::from(out)
    }
    /// The text as Rust has it. An error if it is null.
    #[track_caller]
    pub fn str(&self) -> &str {
        match self {
            Str::Null => throw_new("NullPointerException", &std::panic::Location::caller().to_string()),
            Str::Static(t) => t,
            Str::Shared(t) => t,
        }
    }
    pub fn new_bytes(bytes: &Array<i8>) -> Str {
        Str::from(bytes.each().map(|b| b as u8 as char).collect::<String>())
    }
    pub fn new_bytes_string(bytes: &Array<i8>, _charset: &Str) -> Str {
        Str::new_bytes(bytes)
    }
    pub fn new_chars(chars: &Array<u16>) -> Str {
        Str::from(chars.each().map(|c| char::from_u32(c as u32).unwrap_or('?')).collect::<String>())
    }
    pub fn new_chars_int_int(chars: &Array<u16>, from: i32, count: i32) -> Str {
        Str::new_chars(&crate::Arrays::copy_of_range(chars, from, from + count))
    }
    pub fn chars(&self) -> crate::IntStream {
        crate::IntStream(self.str().encode_utf16().map(|c| c as i32).collect())
    }
    pub fn same(&self, other: &Str) -> bool {
        match (self, other) {
            (Str::Null, Str::Null) => true,
            (Str::Null, _) | (_, Str::Null) => false,
            _ => self.str() == other.str(),
        }
    }
    pub fn length(&self) -> i32 {
        let t = self.str();
        if t.is_ascii() { t.len() as i32 } else { t.chars().count() as i32 }
    }
    pub fn is_empty(&self) -> bool {
        self.str().is_empty()
    }
    pub fn char_at(&self, at: i32) -> u16 {
        let found = usize::try_from(at).ok().and_then(|i| if self.str().is_ascii() { self.str().as_bytes().get(i).map(|b| *b as char) } else { self.str().chars().nth(i) });
        found.unwrap_or_else(|| outside(at)) as u16
    }
    pub fn substring(&self, from: i32, to: i32) -> Str {
        if from < 0 || to < from || to > self.length() {
            outside(to);
        }
        Str::from(self.str().chars().skip(from as usize).take((to - from) as usize).collect::<String>())
    }
    pub fn substring_from(&self, from: i32) -> Str {
        self.substring(from, self.length())
    }
    pub fn equals_ignore_case(&self, other: &Str) -> bool {
        let t = self.str();
        !other.is_null() && t.to_lowercase() == other.str().to_lowercase()
    }
    pub fn to_lower_case(&self) -> Str {
        Str::from(self.str().to_lowercase())
    }
    pub fn to_upper_case(&self) -> Str {
        Str::from(self.str().to_uppercase())
    }
    pub fn trim(&self) -> Str {
        Str::from(self.str().trim_matches(|c| c <= ' '))
    }
    pub fn contains(&self, part: &Str) -> bool {
        self.str().contains(part.str())
    }
    pub fn starts_with(&self, part: &Str) -> bool {
        self.str().starts_with(part.str())
    }
    pub fn ends_with(&self, part: &Str) -> bool {
        self.str().ends_with(part.str())
    }
    pub fn index_of(&self, part: &Str) -> i32 {
        self.str().find(part.str()).map_or(-1, |at| self.str()[..at].chars().count() as i32)
    }
    pub fn index_of_from(&self, part: &Str, from: i32) -> i32 {
        let from = from.clamp(0, self.length());
        match self.substring_from(from).index_of(part) {
            -1 => -1,
            at => at + from,
        }
    }
    pub fn index_of_char(&self, c: i32) -> i32 {
        self.str().chars().position(|x| x as i32 == c).map_or(-1, |at| at as i32)
    }
    pub fn replace(&self, what: &Str, with: &Str) -> Str {
        Str::from(self.str().replace(what.str(), with.str()))
    }
    pub fn replace_char(&self, what: u16, with: u16) -> Str {
        Str::from(self.str().chars().map(|c| if c as u32 == what as u32 { char::from_u32(with as u32).unwrap_or('?') } else { c }).collect::<String>())
    }
    pub fn replace_all(&self, pattern: &Str, with: &Str) -> Str {
        Str::from(Pattern::new(pattern.str()).replace(self.str(), with.str(), usize::MAX))
    }
    pub fn replace_first(&self, pattern: &Str, with: &Str) -> Str {
        Str::from(Pattern::new(pattern.str()).replace(self.str(), with.str(), 1))
    }
    pub fn matches(&self, pattern: &Str) -> bool {
        let text: Vec<char> = self.str().chars().collect();
        Pattern::new(pattern.str()).at(&text, 0) == Some(text.len())
    }
    pub fn split(&self, pattern: &Str) -> Array<Str> {
        let text: Vec<char> = self.str().chars().collect();
        let pattern = Pattern::new(pattern.str());
        let (mut parts, mut start, mut at) = (Vec::new(), 0, 0);
        while at < text.len() {
            match pattern.at(&text, at) {
                Some(end) if end > at => {
                    // Nothing in front of the first match counts only if the match is not at the very start of nothing.
                    parts.push(text[start..at].iter().collect::<String>());
                    start = end;
                    at = end;
                }
                _ => at += 1,
            }
        }
        if parts.is_empty() {
            return Array::from_vec(vec![self.clone()]);
        }
        parts.push(text[start..].iter().collect());
        while parts.last().is_some_and(|p| p.is_empty()) {
            parts.pop();
        }
        Array::from_vec(parts.into_iter().map(Str::from).collect())
    }
    pub fn to_char_array(&self) -> Array<u16> {
        Array::from_vec(self.str().encode_utf16().collect())
    }
    /// One byte per character, as the client's font has them.
    pub fn get_bytes(&self) -> Array<i8> {
        Array::from_vec(self.str().chars().map(|c| if (c as u32) < 256 { c as u32 as u8 as i8 } else { b'?' as i8 }).collect())
    }
    /// As UTF-8, the only other charset that is ever asked for.
    pub fn get_bytes_in(&self, _: &Str) -> Array<i8> {
        Array::from_vec(self.str().bytes().map(|b| b as i8).collect())
    }
    pub fn compare_to(&self, other: &Str) -> i32 {
        for (a, b) in self.str().encode_utf16().zip(other.str().encode_utf16()) {
            if a != b {
                return a as i32 - b as i32;
            }
        }
        self.length() - other.length()
    }
    pub fn format(pattern: &Str, values: &Array<Object>) -> Str {
        let mut out = String::new();
        let mut chars = pattern.str().chars().peekable();
        let mut at = 0;
        while let Some(c) = chars.next() {
            if c != '%' {
                out.push(c);
                continue;
            }
            let mut how = String::new();
            while chars.peek().is_some_and(|c| !c.is_ascii_alphabetic() && *c != '%') {
                how.extend(chars.next());
            }
            let kind = chars.next().unwrap_or('%');
            if kind == '%' || kind == 'n' {
                out.push(if kind == 'n' { '\n' } else { '%' });
                continue;
            }
            let value = values.at(at);
            at += 1;
            let (flags, rest) = how.split_at(how.find(|c: char| !"-0,+ ".contains(c)).unwrap_or(how.len()));
            let (width, digits) = rest.split_once('.').map_or((rest, None), |(w, d)| (w, d.parse::<usize>().ok()));
            let mut text = match (&value, digits) {
                (Object::Double(v), Some(d)) => format!("{v:.d$}"),
                (Object::Float(v), Some(d)) => format!("{v:.d$}"),
                _ => value.text().str().to_string(),
            };
            if flags.contains(',') {
                text = grouped(&text);
            }
            let missing = width.parse::<usize>().unwrap_or(0).saturating_sub(text.chars().count());
            let fill = if flags.contains('0') { "0" } else { " " }.repeat(missing);
            out += &if flags.contains('-') { text + &fill } else { fill + &text };
        }
        Str::from(out)
    }
}

/// 1234567 as 1,234,567.
pub fn grouped(number: &str) -> String {
    let (sign, digits) = number.strip_prefix('-').map_or(("", number), |d| ("-", d));
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    format!("{sign}{out}")
}

impl Java for Str {
    fn null() -> Self {
        Str::Null
    }
    fn is_null(&self) -> bool {
        matches!(self, Str::Null)
    }
    fn equals(&self, other: &Self) -> bool {
        let t = self.str();
        !other.is_null() && t == other.str()
    }
    fn hash_code(&self) -> i32 {
        let (text, next) = (self.str(), |h: i32, c: i32| h.wrapping_mul(31).wrapping_add(c));
        if text.is_ascii() { text.bytes().fold(0, |h, c| next(h, c.into())) } else { text.encode_utf16().fold(0, |h, c| next(h, c.into())) }
    }
    fn text(&self) -> Str {
        self.clone()
    }
    fn obj(&self) -> Object {
        if self.is_null() { Object::Null } else { Object::Str(self.clone()) }
    }
    fn from_object(o: &Object) -> Option<Self> {
        match o {
            Object::Str(t) => Some(t.clone()),
            _ => None,
        }
    }
    fn order(&self, other: &Self) -> Ordering {
        self.compare_to(other).cmp(&0)
    }
}

/// What can be part of a text.
pub trait Text {
    fn put_text(&self, out: &mut String);
}

impl<T: Java> Text for T {
    fn put_text(&self, out: &mut String) {
        let text = if self.is_null() { Str::Null } else { self.text() };
        out.push_str(if text.is_null() { "null" } else { text.str() });
    }
}
impl Text for str {
    fn put_text(&self, out: &mut String) {
        out.push_str(self);
    }
}
impl Text for bool {
    fn put_text(&self, out: &mut String) {
        out.push_str(if *self { "true" } else { "false" });
    }
}
impl Text for u16 {
    fn put_text(&self, out: &mut String) {
        out.push(char::from_u32(*self as u32).unwrap_or('?'));
    }
}
macro_rules! whole {
    ($($type:ty)*) => {$(
        impl Text for $type {
            fn put_text(&self, out: &mut String) {
                out.push_str(&self.to_string());
            }
        }
    )*};
}
whole!(i8 i16 i32 i64);
macro_rules! real {
    ($($type:ty)*) => {$(
        impl Text for $type {
            fn put_text(&self, out: &mut String) {
                let size = self.abs();
                if self.is_nan() {
                    out.push_str("NaN");
                } else if size == 0.0 || (1e-3..1e7).contains(&size) {
                    out.push_str(&format!("{self:?}"));
                } else if self.is_infinite() {
                    out.push_str(if *self < 0.0 { "-Infinity" } else { "Infinity" });
                } else {
                    let text = format!("{self:E}");
                    let (digits, power) = text.split_once('E').unwrap_or((&text, "0"));
                    out.push_str(&format!("{digits}{}E{power}", if digits.contains('.') { "" } else { ".0" }));
                }
            }
        }
    )*};
}
real!(f32 f64);
/// Puts a text together from parts of any kind.
#[macro_export]
macro_rules! cat {
    ($($part:expr),* $(,)?) => {{
        let mut out = String::new();
        use $crate::Text as _;
        $((&$part).put_text(&mut out);)*
        $crate::Str::from(out)
    }};
}

#[derive(Clone, Default)]
pub struct StringBuilder(Rc<RefCell<String>>);
pub type StringBuffer = StringBuilder;

impl StringBuilder {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn new_int(_: i32) -> Self {
        Self::default()
    }
    pub fn new_string(text: &Str) -> Self {
        StringBuilder(Rc::new(RefCell::new(text.str().to_string())))
    }
    pub fn append<T: Text + ?Sized>(&self, value: &T) -> StringBuilder {
        value.put_text(&mut self.0.borrow_mut());
        self.clone()
    }
    pub fn insert<T: Text + ?Sized>(&self, at: i32, value: &T) -> StringBuilder {
        let mut now = self.0.borrow_mut();
        let byte = now.char_indices().nth(at as usize).map_or(now.len(), |(i, _)| i);
        let mut part = String::new();
        value.put_text(&mut part);
        now.insert_str(byte, &part);
        drop(now);
        self.clone()
    }
    pub fn length(&self) -> i32 {
        self.0.borrow().chars().count() as i32
    }
    pub fn char_at(&self, at: i32) -> u16 {
        self.text().char_at(at)
    }
    pub fn substring(&self, from: i32, to: i32) -> Str {
        self.text().substring(from, to)
    }
    pub fn text(&self) -> Str {
        Str::from(self.0.borrow().as_str())
    }
}

/// The few regular expressions that the original uses: characters, ".", sets, "|", "(?i)" and "(?<!x)".
pub struct Pattern {
    ways: Vec<Vec<(Atom, char)>>,
    any_case: bool,
}

enum Atom {
    Char(char),
    Any,
    Set(bool, Vec<Atom>),
    Range(char, char),
    Class(char),
    NotAfter(char),
    Again(Rc<Atom>),
}

impl Atom {
    fn fits(&self, c: char) -> bool {
        match self {
            Atom::Char(x) => *x == c,
            Atom::Any => c != '\n',
            Atom::Set(not, all) => all.iter().any(|a| a.fits(c)) != *not,
            Atom::Range(a, b) => (*a..=*b).contains(&c),
            Atom::Class('d') => c.is_ascii_digit(),
            Atom::Class('s') => " \t\n\r\x0b\x0c".contains(c),
            Atom::Class('w') => c.is_ascii_alphanumeric() || c == '_',
            Atom::Class(x) => *x == c,
            Atom::NotAfter(_) => false,
            Atom::Again(a) => a.fits(c),
        }
    }
}

/// A text to hold against a pattern.
pub struct Matcher(bool);
impl Matcher {
    pub fn matches(&self) -> bool {
        self.0
    }
}

impl Pattern {
    pub fn compile(text: &Str) -> Pattern {
        Pattern::new(text.str())
    }
    pub fn matcher(&self, text: &Str) -> Matcher {
        let text: Vec<char> = text.str().chars().collect();
        // The whole text has to match, so a shorter way through the pattern does not do.
        Matcher(self.ways.iter().any(|way| self.whole(way, &text)))
    }
    fn whole(&self, way: &[(Atom, char)], text: &[char]) -> bool {
        let Some(((atom, many), rest)) = way.split_first() else { return text.is_empty() };
        let (least, most) = match many {
            '*' => (0, usize::MAX),
            '+' => (1, usize::MAX),
            '?' => (0, 1),
            _ => (1, 1),
        };
        let mut count = 0;
        loop {
            if count >= least && self.whole(rest, &text[count..]) {
                return true;
            }
            if count >= most || count >= text.len() || !atom.fits(text[count]) {
                return false;
            }
            count += 1;
        }
    }
    pub fn new(text: &str) -> Pattern {
        let (any_case, text) = text.strip_prefix("(?i)").map_or((false, text), |t| (true, t));
        let mut ways = vec![Vec::new()];
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            let atom = match c {
                '|' => {
                    ways.push(Vec::new());
                    continue;
                }
                '.' => Atom::Any,
                '\\' => Atom::Class(chars.next().unwrap_or('\\')),
                '(' => {
                    let inside: String = chars.by_ref().take_while(|c| *c != ')').collect();
                    match inside.strip_prefix("?<!") {
                        Some(c) => Atom::NotAfter(c.chars().next().unwrap_or(' ')),
                        None => panic!("a pattern this does not know: {text}"),
                    }
                }
                '[' => {
                    let not = chars.next_if_eq(&'^').is_some();
                    let mut set = Vec::new();
                    while let Some(c) = chars.next() {
                        match c {
                            ']' => break,
                            '\\' => set.push(Atom::Class(chars.next().unwrap_or('\\'))),
                            c if chars.peek() == Some(&'-') => {
                                chars.next();
                                match chars.next_if(|c| *c != ']') {
                                    Some(to) => set.push(Atom::Range(c, to)),
                                    None => set.extend([Atom::Char(c), Atom::Char('-')]),
                                }
                            }
                            c => set.push(Atom::Char(c)),
                        }
                    }
                    Atom::Set(not, set)
                }
                c => Atom::Char(c),
            };
            if chars.next_if_eq(&'{').is_some() {
                // {2,4} is the atom twice and then twice perhaps.
                let count: String = chars.by_ref().take_while(|c| *c != '}').collect();
                let (least, most) = count.split_once(',').unwrap_or((&count, &count));
                let (least, most) = (least.parse().unwrap_or(0), most.parse().unwrap_or(0));
                let atom = Rc::new(atom);
                ways.last_mut().expect("a way").extend((0..most).map(|i| (Atom::Again(atom.clone()), if i < least { '1' } else { '?' })));
                continue;
            }
            let many = chars.next_if(|c| "*+?".contains(*c)).unwrap_or('1');
            ways.last_mut().expect("a way").push((atom, many));
        }
        Pattern { ways, any_case }
    }

    /// Where a match that starts here ends.
    pub fn at(&self, text: &[char], from: usize) -> Option<usize> {
        self.ways.iter().find_map(|way| self.follow(way, text, from))
    }

    fn follow(&self, way: &[(Atom, char)], text: &[char], at: usize) -> Option<usize> {
        let Some(((atom, many), rest)) = way.split_first() else { return Some(at) };
        if let Atom::NotAfter(c) = atom {
            return if at > 0 && text[at - 1] == *c { None } else { self.follow(rest, text, at) };
        }
        let fits = |i: usize| text.get(i).is_some_and(|c| atom.fits(*c) || self.any_case && (atom.fits(c.to_ascii_lowercase()) || atom.fits(c.to_ascii_uppercase())));
        let (least, most) = match many {
            '*' => (0, usize::MAX),
            '+' => (1, usize::MAX),
            '?' => (0, 1),
            _ => (1, 1),
        };
        let mut count = 0;
        while count < most && fits(at + count) {
            count += 1;
        }
        while count >= least {
            if let Some(end) = self.follow(rest, text, at + count) {
                return Some(end);
            }
            if count == 0 {
                break;
            }
            count -= 1;
        }
        None
    }

    fn replace(&self, text: &str, with: &str, most: usize) -> String {
        let text: Vec<char> = text.chars().collect();
        let (mut out, mut at, mut done) = (String::new(), 0, 0);
        while at < text.len() {
            match self.at(&text, at) {
                Some(end) if end > at && done < most => {
                    out.push_str(with);
                    at = end;
                    done += 1;
                }
                _ => {
                    out.push(text[at]);
                    at += 1;
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patterns() {
        let all = |t: &'static str, p: &'static str, w: &'static str| s(t).replace_all(&s(p), &s(w)).str().to_string();
        assert_eq!(all("@red@Hi ~123~you", "@...@|~...~", ""), "Hi you");
        assert_eq!(all("half full (4) wine-jug", "[-()]", ""), "half full 4 winejug");
        assert_eq!(all("a, b c!", "[^=,\\da-zA-Z\\s]|(?<!,)\\s", " "), "a, b c ");
        let mail = Pattern::new("[A-Z0-9a-z._%+-]+@[A-Za-z0-9.-]+\\.[A-Za-z]{2,4}");
        let is = |t: &'static str| mail.matcher(&s(t)).matches();
        assert_eq!((is("a.b@c.d.org"), is("a@b"), is("a@b.c"), is("a@b.travel"), is("a b@c.de")), (true, false, false, false, false));
        assert_eq!(s("Uncut Ruby").replace_first(&s("(?i)uncut "), &s("")).str(), "Ruby");
        let parts = s("3.4.").split(&s("\\."));
        assert_eq!((parts.len(), parts.at(1).str().to_string()), (2, "4".to_string()));
    }

    #[test]
    fn numbers_look_like_java() {
        assert_eq!(cat!(1.0, " ", 0.1f64 + 0.2, " ", 1e7, " ", 1.5e-5, " ", ch('x'), " ", 7).str(), "1.0 0.30000000000000004 1.0E7 1.5E-5 x 7");
        assert_eq!(Str::format(&s("%d%% of %s, %05.1f %,d"), &Array::from_vec(vec![5.obj(), s("x").obj(), 2.25.obj(), 1234567.obj()])).str(), "5% of x, 002.2 1,234,567");
    }
    use crate::Plain;
}
