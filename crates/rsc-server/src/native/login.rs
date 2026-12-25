//! Logging in and out, and the languages of messages.

use crate::prelude::*;
use rsc_proto::rsa::{Key, Number};
use std::cell::RefCell;
use std::rc::Rc;

class! {
    pub LoginExecutor(LoginExecutorFields): Obj, "com.openrsc.server.LoginExecutor" [] {
        server: Server,
        generic: List<LoginExecutorProcess>,
        logins: List<LoginExecutorProcess>,
        saves: List<LoginExecutorProcess>,
        running: bool,
        logins_this_tick: i32,
    }
    methods {
    }
}

impl LoginExecutor {
    pub fn new(server: &Server) -> Self {
        let this = Self::create();
        this.f().server.set(server.clone());
        this.f().generic.set(List::new());
        this.f().logins.set(List::new());
        this.f().saves.set(List::new());
        this
    }
    pub fn start(&self) {
        self.f().running.set(true);
    }
    pub fn is_running(&self) -> bool {
        self.f().running.get()
    }
    pub fn add(&self, request: &LoginExecutorProcess) -> bool {
        if !self.is_running() {
            return false;
        }
        let list = if request.is::<LoginRequest>() {
            self.f().logins.get()
        } else if request.is::<PlayerSaveRequest>() {
            self.f().saves.get()
        } else {
            self.f().generic.get()
        };
        !list.contains(request) && list.add(request)
    }
    pub fn run(&self) {
        let result = attempt(|| {
            for list in [self.f().saves.get(), self.f().generic.get()] {
                for request in list.all() {
                    request.process();
                    list.remove(&request);
                }
            }
            let list = self.f().logins.get();
            for request in list.all() {
                if self.f().logins_this_tick.get() < self.f().server.get().get_config().f().max_logins_per_server_per_tick.get() {
                    request.process();
                    self.f().logins_this_tick.add(1);
                }
                list.remove(&request);
            }
        });
        if let Err(e) = result {
            report("a login or logout", &e);
        }
    }
    pub fn reset_requests_this_tick(&self) {
        self.f().logins_this_tick.set(0);
    }
}

thread_local! {
    static KEY: RefCell<Option<Rc<Key>>> = const { RefCell::new(None) };
}

/// The key for what clients send in secret: logins and new passwords.
pub struct Crypto;
impl Crypto {
    pub fn set_key(key: Key) {
        KEY.set(Some(Rc::new(key)));
    }
    pub fn decrypt_rsa(data: &Array<i8>, offset: i32, length: i32) -> Array<i8> {
        let bytes: Vec<u8> = Arrays::copy_of_range(data, offset, offset + length).each().map(|b| b as u8).collect();
        let Some(key) = KEY.with_borrow(|k| k.clone()) else { throw_new("NullPointerException", "there is no key") };
        let out = key.apply(&bytes).unwrap_or_else(|| throw_new("ArithmeticException", "the key"));
        Array::from_vec(out.into_iter().map(|b| b as i8).collect())
    }
}

/// The slow part of BCrypt, on plain numbers.
struct Blowfish {
    p: [u32; 18],
    s: [[u32; 256]; 4],
}
/// The first words of these bytes, which repeat without end.
fn words_of(bytes: &[u8]) -> [u32; 18] {
    let mut bytes = bytes.iter().cycle();
    std::array::from_fn(|_| bytes.by_ref().take(4).fold(0, |n, b| n << 8 | u32::from(*b)))
}
impl Blowfish {
    fn mix(&self, l: &mut u32, r: &mut u32) {
        let f = |x: u32| {
            let [a, b, c, d] = x.to_be_bytes().map(usize::from);
            (self.s[0][a].wrapping_add(self.s[1][b]) ^ self.s[2][c]).wrapping_add(self.s[3][d])
        };
        *l ^= self.p[0];
        for i in (1..17).step_by(2) {
            *r ^= f(*l) ^ self.p[i];
            *l ^= f(*r) ^ self.p[i + 1];
        }
        (*l, *r) = (*r ^ self.p[17], *l);
    }
    /// The salt is 16 bytes, so its words repeat after four.
    fn key(&mut self, key: &[u32; 18], salt: Option<&[u32; 18]>) {
        self.p.iter_mut().zip(key).for_each(|(p, k)| *p ^= k);
        let (mut l, mut r) = (0, 0);
        for i in (0..18 + 4 * 256).step_by(2) {
            if let Some(salt) = salt {
                l ^= salt[i % 4];
                r ^= salt[i % 4 + 1];
            }
            self.mix(&mut l, &mut r);
            match i.checked_sub(18) {
                None => (self.p[i], self.p[i + 1]) = (l, r),
                Some(i) => (self.s[i / 256][i % 256], self.s[i / 256][i % 256 + 1]) = (l, r),
            }
        }
    }
}
pub fn crypt_raw(password: &Array<i8>, salt: &Array<i8>, log_rounds: i32, text: &Array<i32>) -> Array<i8> {
    if !(4..=30).contains(&log_rounds) || salt.len() != 16 {
        throw_new("IllegalArgumentException", "Bad number of rounds or salt length");
    }
    let bytes = |a: &Array<i8>| a.each().map(|b| b as u8).collect::<Vec<_>>();
    let words = |a: &Array<i32>| a.each().map(|n| n as u32).collect::<Vec<_>>();
    let (password, salt) = (words_of(&bytes(password)), words_of(&bytes(salt)));
    let (p, s) = (words(&BCrypt::P_orig().get()), words(&BCrypt::S_orig().get()));
    let mut fish = Blowfish { p: std::array::from_fn(|i| p[i]), s: std::array::from_fn(|t| std::array::from_fn(|i| s[t << 8 | i])) };
    fish.key(&password, Some(&salt));
    for _ in 0..1 << log_rounds {
        fish.key(&password, None);
        fish.key(&salt, None);
    }
    let mut text = words(text);
    for pair in text.chunks_exact_mut(2) {
        let (mut l, mut r) = (pair[0], pair[1]);
        (0..64).for_each(|_| fish.mix(&mut l, &mut r));
        (pair[0], pair[1]) = (l, r);
    }
    Array::from_vec(text.iter().flat_map(|n| n.to_be_bytes()).map(|b| b as i8).collect())
}

/// Messages by name, the special ones first.
type Bundle = Rc<Vec<Map<Str, Str>>>;

class! {
    pub I18NService(I18NServiceFields): Obj, "com.openrsc.server.util.languages.I18NService" [] {
        /// For a man, a woman, a woman without being called a man, and neither.
        authentic: Rc<[Bundle; 4]>,
        custom: Rc<[Bundle; 3]>,
    }
    methods {
    }
}

fn messages(server: &Server, name: &str) -> Map<Str, Str> {
    let map = Map::new();
    let file = cat!(server.get_config().f().config_dir.get(), "/languages/", name, ".properties");
    for line in Files::read_all_lines(&file).each() {
        let line = line.str().trim_start();
        if !line.is_empty() && !line.starts_with(['#', '!']) {
            let (key, text) = line.split_once(['=', ':']).unwrap_or((line, ""));
            map.put(&Str::from(key.trim_end()), &Str::from(text.trim_start()));
        }
    }
    map
}

impl I18NService {
    pub fn new(server: &Server) -> Self {
        let this = Self::create();
        let bundle = |of: &str, more: &str| -> Bundle {
            Rc::new(vec![messages(server, &format!("{of}Messages_en_UK_{more}")), messages(server, &format!("{of}Messages_en_UK"))])
        };
        this.f().authentic.set(Rc::new(["male", "female", "female_no_misgender", "gender_neutral"].map(|m| bundle("Authentic", m))));
        this.f().custom.set(Rc::new(["male", "female", "gender_neutral"].map(|m| bundle("Custom", m))));
        this
    }
    fn look(bundle: &Bundle, key: &Str) -> Option<Str> {
        bundle.iter().find_map(|m| m.find(key))
    }
    pub fn get_mez(&self, key: &Str, player: &Player) -> Str {
        let (authentic, custom) = (self.f().authentic.get(), self.f().custom.get());
        if !player.is_null() {
            let mut language = player.get_preferred_language();
            if language == PreferredLanguage::NONE_SET {
                language = if player.is_male() { PreferredLanguage::ENGLISH_UK_MALE } else { PreferredLanguage::ENGLISH_UK_FEMALE };
            }
            let (a, c) = match language {
                PreferredLanguage::ENGLISH_UK_MALE => (0, 0),
                PreferredLanguage::ENGLISH_UK_FEMALE => (1, 1),
                PreferredLanguage::ENGLISH_UK_FEMALE_FIXED => (2, 1),
                _ => (3, 2),
            };
            if let Some(text) = Self::look(&custom[c], key).or_else(|| Self::look(&authentic[a], key)) {
                return text;
            }
        }
        authentic[0][1].find(key).or_else(|| custom[0][1].find(key)).unwrap_or_else(|| cat!("0;Cabbage: ", key))
    }
    pub fn get_text_2(&self, key: &Str, player: &Player) -> Str {
        self.get_mez(key, player).substring_from(2).replace(&s("%USERNAME%"), &player.get_username()).replace(&s("&nbsp;"), &s(" "))
    }
}

/// The original has pictures of words made beforehand, but falls back to this one if there are none.
pub struct CaptchaGenerator;
#[allow(non_snake_case)]
impl CaptchaGenerator {
    pub fn usingPrerenderedSleepwords() -> &'static Field<bool> {
        static_field!(bool = false)
    }
    pub fn usingPrerenderedSleepwordsSpecial() -> &'static Field<bool> {
        static_field!(bool = false)
    }
    pub fn prerenderedSleepwords() -> &'static Field<List<PrerenderedSleepword>> {
        static_field!(List<PrerenderedSleepword> = List::new())
    }
    pub fn generate_captcha(player: &Player) -> Array<i8> {
        player.set_sleepword_string(&s("asleep"));
        Array::from_vec(ASLEEP.to_vec())
    }
}
