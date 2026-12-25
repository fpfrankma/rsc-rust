// Translated from com.openrsc.server.util.rsc.DataConversions by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DataConversions(DataConversionsFields): Obj, "com.openrsc.server.util.rsc.DataConversions" [] {
    }
    methods {
    }
}

impl DataConversions {
    pub const bcryptWorkFactor: i32 = 10;
    pub const bcryptTest: Str = s("$2y$10$");
    #[allow(non_snake_case)]
    pub fn characters() -> &'static Field<Array<u16>> {
        Self::class_init();
        static_field!(Array<u16> = arr!([ch(' '), ch('e'), ch('t'), ch('a'), ch('o'), ch('i'), ch('h'), ch('n'), ch('s'), ch('r'), ch('d'), ch('l'), ch('u'), ch('m'), ch('w'), ch('c'), ch('y'), ch('f'), ch('g'), ch('p'), ch('b'), ch('v'), ch('k'), ch('x'), ch('j'), ch('q'), ch('z'), ch('0'), ch('1'), ch('2'), ch('3'), ch('4'), ch('5'), ch('6'), ch('7'), ch('8'), ch('9'), ch(' '), ch('!'), ch('?'), ch('.'), ch(','), ch(':'), ch(';'), ch('('), ch(')'), ch('-'), ch('&'), ch('*'), ch('\\'), ch('\''), ch('@'), ch('#'), ch('+'), ch('='), 163_u16, ch('$'), ch('%'), ch('"'), ch('['), ch(']'), ch('{'), ch('}'), ch('~'), ch('A'), ch('B'), ch('C'), ch('D'), ch('E'), ch('F'), ch('G'), ch('H'), ch('I'), ch('J'), ch('K'), ch('L'), ch('M'), ch('N'), ch('O'), ch('P'), ch('Q'), ch('R'), ch('S'), ch('T'), ch('U'), ch('V'), ch('W'), ch('X'), ch('Y'), ch('Z'), ch('<'), ch('>'), ch('^'), ch('_'), ch('|'), ch('/')]))
    }
    #[allow(non_snake_case)]
    pub fn md5_static() -> &'static Field<MessageDigest> {
        Self::class_init();
        static_field!(MessageDigest = null())
    }
    #[allow(non_snake_case)]
    pub fn sha1_static() -> &'static Field<MessageDigest> {
        Self::class_init();
        static_field!(MessageDigest = null())
    }
    #[allow(non_snake_case)]
    pub fn sha512_static() -> &'static Field<MessageDigest> {
        Self::class_init();
        static_field!(MessageDigest = null())
    }
    #[allow(non_snake_case)]
    pub fn rand() -> &'static Field<Random> {
        Self::class_init();
        static_field!(Random = Random::new())
    }
    #[allow(non_snake_case)]
    pub fn secureRandom() -> &'static Field<SecureRandom> {
        Self::class_init();
        static_field!(SecureRandom = SecureRandom::new())
    }
    fn class_init() {
        once! {
            let result1: Result<Flow<()>, Throwable> = attempt(|| {
                DataConversions::md5_static().set(MessageDigest::get_instance(&s("MD5")));
                DataConversions::sha1_static().set(MessageDigest::get_instance(&s("SHA-1")));
                DataConversions::sha512_static().set(MessageDigest::get_instance(&s("SHA-512")));
                Flow::Next
            });
            match result1 {
                Ok(Flow::Next) => {}
                Ok(_) => unreachable!(),
                Err(thrown) => {
                    {
                        let e = thrown;
                    }
                }
            }
        }
    }
    pub fn quest_points_to_influence(number_points: i32, max_level: i32) -> i32 {
        return i32::min(i32::max(1, f64::floor((number_points as f64) * 0.75) as i32), max_level);
    }
    pub fn md5(s_: &Str) -> Str {
        {
            DataConversions::md5_static().get().reset();
            DataConversions::md5_static().get().update(&s_.get_bytes());
            return DataConversions::to_hex(&DataConversions::md5_static().get().digest());
        }
        unreachable!()
    }
    pub fn sha512(s_: &Str) -> Str {
        {
            DataConversions::sha512_static().get().reset();
            DataConversions::sha512_static().get().update(&s_.get_bytes());
            return DataConversions::to_hex(&DataConversions::sha512_static().get().digest()).to_lower_case();
        }
        unreachable!()
    }
    pub fn hash_password_compatibility(password: &Str, salt: &Str) -> Str {
        let do_compatibility: bool = !salt.is_null() && !salt.is_empty();
        return if do_compatibility { DataConversions::sha512(&cat!(salt, DataConversions::md5(password))) } else { password.clone() };
    }
    pub fn bcrypt_hash_password(password_plain_text: &Str) -> Str {
        return BCrypt::hashpw(password_plain_text, &BCrypt::gensalt(DataConversions::bcryptWorkFactor, &DataConversions::secureRandom().get()));
    }
    pub fn hash_password(password_plain_text: &Str, salt: &Str) -> Str {
        if password_plain_text.is_null() || password_plain_text.is_empty() {
            return null();
        }
        let password_compat_hashed: Str = DataConversions::hash_password_compatibility(password_plain_text, salt);
        return DataConversions::bcrypt_hash_password(&password_compat_hashed);
    }
    pub fn check_password(password_plain_text: &Str, salt: &Str, password_hashed: &Str) -> bool {
        if password_plain_text.is_null() || password_plain_text.is_empty() || password_hashed.is_null() || password_hashed.is_empty() {
            return false;
        }
        let plain_text_compat_hashed: Str = DataConversions::hash_password_compatibility(password_plain_text, salt);
        if DataConversions::password_needs_rehash(password_hashed) {
            return plain_text_compat_hashed.equals(password_hashed);
        }
        return BCrypt::checkpw(&plain_text_compat_hashed, password_hashed);
    }
    pub fn password_needs_rehash(password_hashed: &Str) -> bool {
        return password_hashed.length() < DataConversions::bcryptTest.length() || !password_hashed.substring(0, DataConversions::bcryptTest.length()).equals(&DataConversions::bcryptTest);
    }
    pub fn to_hex(bytes: &Array<i8>) -> Str {
        to_hex(bytes)
    }
    pub fn is_valid_email_address(email: &Str) -> bool {
        let stricter_filter: bool = true;
        let stricter_filter_string: Str = s("[A-Z0-9a-z._%+-]+@[A-Za-z0-9.-]+\\.[A-Za-z]{2,4}");
        let lax_string: Str = s(".+@.+\\.[A-Za-z]{2}[A-Za-z]*");
        let email_regex: Str = if stricter_filter { stricter_filter_string.clone() } else { lax_string.clone() };
        let p: Pattern = Pattern::compile(&email_regex);
        let m: Matcher = p.matcher(email);
        return m.matches();
    }
    pub fn update_if_empty(checked_s: &Str, other_s: &Str) -> Str {
        return if checked_s.is_null() || checked_s.length() < 2 { other_s.clone() } else { checked_s.clone() };
    }
    pub fn max_len_string(s_: &Str, len: i32, trim: bool) -> Str {
        let mut res: Str = s_.clone();
        if trim {
            res = s_.trim();
        }
        if res.length() > len {
            res = res.substring(0, len);
        }
        return res.clone();
    }
    pub fn get_days_since_time(time: Option<i64>) -> i32 {
        let now: i64 = Calendar::get_instance().get_time_in_millis() / 1000;
        return ((now - time.unwrap()) / 86400) as i32;
    }
    pub fn strip_bad_characters(value: &Str) -> Str {
        let s_: StringBuilder = StringBuilder::new();
        {
            let mut i: i32 = 0;
            while i < value.length() {
                if DataConversions::get_char_code(value.char_at(i)) > 0 {
                    s_.append(&value.char_at(i));
                } else {
                    s_.append(" ");
                }
                i += 1;
            }
        }
        return s_.text();
    }
    pub fn upper_case_all_first(value: &Str) -> Str {
        let array: Array<Option<u16>> = value.chars().map_to_obj(|c: i32| Some(c as u16)).to_array();
        let s_: StringBuilder = StringBuilder::new();
        let mut i: i32 = 0;
        while array.at(i).obj().equals(&s(" ").obj()) || !Character::is_letter(array.at(i).unwrap()) {
            s_.append(&Str::of(&array.at(i).unwrap()));
            i += 1;
            if s_.length() == array.len() {
                return s_.text();
            }
        }
        if !Character::is_upper_case(array.at(i).unwrap()) {
            s_.append(&Str::of(&Character::to_upper_case(array.at(i).unwrap())));
        } else {
            s_.append(&Str::of(&array.at(i).unwrap()));
        }
        i += 1;
        while i < array.len() {
            let c: Option<u16> = array.at(i - 1);
            if c.equals(&Some(ch('.'))) || c.equals(&Some(ch('!'))) || c.equals(&Some(ch('?'))) || (Character::is_whitespace(array.at(i - 1).unwrap()) || c.equals(&Some(ch('\''))) || c.equals(&Some(ch(':'))) || c.equals(&Some(ch('_'))) || c.equals(&Some(ch('#'))) || c.equals(&Some(ch('@'))) || c.equals(&Some(ch('-'))) || c.equals(&Some(ch('/'))) || c.equals(&Some(ch('\\'))) || c.equals(&Some(ch('|')))) && Character::is_upper_case(array.at(i).unwrap()) {
                s_.append(&Str::of(&Character::to_upper_case(array.at(i).unwrap())));
            } else {
                s_.append(&Str::of(&Character::to_lower_case(array.at(i).unwrap())));
            }
            i += 1;
        }
        return s_.text();
    }
    pub fn speak_tongues(common_tongue: &Str) -> Str {
        let vowels: Array<u16> = arr!([ch('a'), ch('e'), ch('i'), ch('o'), ch('u')]);
        let vowels_upper: Array<u16> = arr!([ch('A'), ch('E'), ch('I'), ch('O'), ch('U')]);
        let babble: Array<u16> = common_tongue.to_char_array();
        {
            let mut idx: i32 = 0;
            while idx < babble.len() {
                if (babble.at(idx) as i32) == (ch('@') as i32) {
                    idx += 5;
                    if idx >= babble.len() {
                        break;
                    }
                }
                if DataConversions::random(0, DataConversions::random(7, 13)) == 0 {
                    babble.set(idx, ch('\''));
                }
                match babble.at(idx) {
                    65 | 69 | 73 | 79 | 85 => {
                        babble.set(idx, vowels_upper.at(DataConversions::random(0, 4)));
                    }
                    97 | 101 | 105 | 111 | 117 => {
                        babble.set(idx, vowels.at(DataConversions::random(0, 4)));
                    }
                    _ => {
                        if (babble.at(idx) as i32) > (ch('A') as i32) && (babble.at(idx) as i32) <= (ch('Z') as i32) {
                            if DataConversions::random(0, 5) == 0 {
                                babble.set(idx, DataConversions::random(ch('A') as i32, ch('Z') as i32) as u16);
                            }
                        } else if (babble.at(idx) as i32) > (ch('a') as i32) && (babble.at(idx) as i32) <= (ch('z') as i32) {
                            if DataConversions::random(0, 5) == 0 {
                                babble.set(idx, DataConversions::random(ch('a') as i32, ch('z') as i32) as u16);
                            }
                        }
                    }
                }
                idx += 1;
            }
        }
        return Str::new_chars(&babble);
    }
    pub fn get_char_code(c: u16) -> i32 {
        {
            let mut x: i32 = 0;
            while x < DataConversions::characters().get().len() {
                if (c as i32) == (DataConversions::characters().get().at(x) as i32) {
                    return x;
                }
                x += 1;
            }
        }
        return 0;
    }
    pub fn get_mob_coord_offset(coord1: i32, coord2: i32) -> i8 {
        let mut offset: i8 = (coord1 - coord2) as i8;
        if (offset as i32) < 0 {
            offset = ((offset as i32) + (64)) as i8;
        }
        return offset;
    }
    pub fn get_mob_position_offsets(p1: &Point, p2: &Point) -> Array<i8> {
        let rv: Array<i8> = Array::<i8>::new(2);
        rv.set(0, DataConversions::get_mob_coord_offset(p1.get_x(), p2.get_x()));
        rv.set(1, DataConversions::get_mob_coord_offset(p1.get_y(), p2.get_y()));
        return rv.clone();
    }
    pub fn get_random() -> Random {
        return DataConversions::rand().get();
    }
    pub fn hash_to_username(l: i64) -> Str {
        let mut l = l;
        if l < 0_i64 {
            return s("invalid_name");
        }
        let s_: StringBuilder = StringBuilder::new();
        while l != 0_i64 {
            let i: i32 = (l % 37_i64) as i32;
            l /= 37_i64;
            if i == 0 {
                s_.insert(0, " ");
            } else if i < 27 {
                if l % 37_i64 == 0_i64 {
                    s_.insert(0, &((i + 65 - 1) as u16));
                } else {
                    s_.insert(0, &((i + 97 - 1) as u16));
                }
            } else {
                s_.insert(0, &((i + 48 - 27) as u16));
            }
        }
        return s_.text();
    }
    pub fn sanitize_username(username: &Str) -> Str {
        return username.replace_all(&s("[^=,\\da-zA-Z\\s]|(?<!,)\\s"), &s(" ")).trim();
    }
    pub fn in_array(haystack: &Array<i32>, needle: i32) -> bool {
        for option in haystack.each() {
            if needle == option {
                return true;
            }
        }
        return false;
    }
    pub fn random(low: i32, high: i32) -> i32 {
        return low + DataConversions::rand().get().below(high - low + 1);
    }
    pub fn round_up(val: f64) -> i32 {
        return Math::round(val + 0.5) as i32;
    }
    pub fn stream_to_buffer(in_: &BufferedInputStream) -> ByteBuffer {
        let buffer: Array<i8> = Array::<i8>::new(in_.available());
        in_.read(&buffer, 0, buffer.len());
        return ByteBuffer::wrap(&buffer);
    }
    pub fn username_to_hash(s_: &Str) -> i64 {
        let mut s_ = s_.clone();
        s_ = s_.to_lower_case();
        let mut s1: StringBuilder = StringBuilder::new();
        {
            let mut i: i32 = 0;
            while i < s_.length() {
                let c: u16 = s_.char_at(i);
                if (c as i32) >= (ch('a') as i32) && (c as i32) <= (ch('z') as i32) {
                    s1.append(&c);
                } else if (c as i32) >= (ch('0') as i32) && (c as i32) <= (ch('9') as i32) {
                    s1.append(&c);
                } else {
                    s1.append(&ch(' '));
                }
                i += 1;
            }
        }
        s1 = StringBuilder::new_string(&s1.text().trim());
        if s1.length() > 12 {
            s1 = StringBuilder::new_string(&s1.substring(0, 12));
        }
        let mut l: i64 = 0_i64;
        {
            let mut j: i32 = 0;
            while j < s1.length() {
                let c1: u16 = s1.char_at(j);
                l *= 37_i64;
                if (c1 as i32) >= (ch('a') as i32) && (c1 as i32) <= (ch('z') as i32) {
                    l += (1 + (c1 as i32) - 97) as i64;
                } else if (c1 as i32) >= (ch('0') as i32) && (c1 as i32) <= (ch('9') as i32) {
                    l += (27 + (c1 as i32) - 48) as i64;
                }
                j += 1;
            }
        }
        return l;
    }
    pub fn number_format(i: i32) -> Str {
        let number_format: NumberFormat = NumberFormat::get_number_instance(&Locale::US);
        return number_format.format(i as i64);
    }
}
