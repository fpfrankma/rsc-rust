// Translated from com.openrsc.server.util.rsc.StringUtil by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub StringUtil(StringUtilFields): Obj, "com.openrsc.server.util.rsc.StringUtil" [] {
    }
    methods {
    }
}

impl StringUtil {
    #[allow(non_snake_case)]
    pub fn badwordsJag() -> &'static Field<Array<Str>> {
        Self::class_init();
        static_field!(Array<Str> = null())
    }
    #[allow(non_snake_case)]
    pub fn goodwordsJag() -> &'static Field<Array<Str>> {
        Self::class_init();
        static_field!(Array<Str> = null())
    }
    #[allow(non_snake_case)]
    pub fn characterLookupTable() -> &'static Field<Array<u16>> {
        Self::class_init();
        static_field!(Array<u16> = Array::<u16>::new(256))
    }
    fn class_init() {
        once! {
            for i in 0..256 {
                StringUtil::characterLookupTable().get().set(i, i as u16);
            }
        }
    }
    pub fn convert_to_title_case(text: &Str) -> Str {
        if text.is_null() || text.is_empty() {
            return text.clone();
        }
        let converted: StringBuilder = StringBuilder::new();
        let mut convert_next: bool = true;
        for mut ch_ in text.to_char_array().each() {
            if Character::is_space_char(ch_) {
                convert_next = true;
            } else if convert_next {
                ch_ = Character::to_title_case(ch_);
                convert_next = false;
            } else {
                ch_ = Character::to_lower_case(ch_);
            }
            converted.append(&ch_);
        }
        return converted.text();
    }
    pub fn compress_message(message_to_send: &Str) -> Array<i8> {
        let mut message_to_send = message_to_send.clone();
        let pm_message: Array<i8> = Array::<i8>::new(100);
        let character_dictionary: Array<u16> = arr!([ch(' '), ch('e'), ch('t'), ch('a'), ch('o'), ch('i'), ch('h'), ch('n'), ch('s'), ch('r'), ch('d'), ch('l'), ch('u'), ch('m'), ch('w'), ch('c'), ch('y'), ch('f'), ch('g'), ch('p'), ch('b'), ch('v'), ch('k'), ch('x'), ch('j'), ch('q'), ch('z'), ch('0'), ch('1'), ch('2'), ch('3'), ch('4'), ch('5'), ch('6'), ch('7'), ch('8'), ch('9'), ch(' '), ch('!'), ch('?'), ch('.'), ch(','), ch(':'), ch(';'), ch('('), ch(')'), ch('-'), ch('&'), ch('*'), ch('\\'), ch('\''), ch('@'), ch('#'), ch('+'), ch('='), 163_u16, ch('$'), ch('%'), ch('"'), ch('['), ch(']')]);
        if message_to_send.length() > 80 {
            message_to_send = message_to_send.substring(0, 80);
        }
        message_to_send = message_to_send.to_lower_case();
        let mut message_length: i32 = 0;
        let mut a_flag: i32 = -1;
        {
            let mut message_idx: i32 = 0;
            while message_idx < message_to_send.length() {
                let cur_char: u16 = message_to_send.char_at(message_idx);
                let mut char_idx: i32 = 0;
                {
                    let mut i: i32 = 0;
                    while i < character_dictionary.len() {
                        if (cur_char as i32) == (character_dictionary.at(i) as i32) {
                            char_idx = i;
                            break;
                        }
                        i += 1;
                    }
                }
                if char_idx > 12 {
                    char_idx += 195;
                }
                if a_flag == -1 {
                    if char_idx < 13 {
                        a_flag = char_idx;
                    } else {
                        pm_message.set({ let was = message_length; message_length += 1; was }, char_idx as i8);
                    }
                } else {
                    if char_idx < 13 {
                        pm_message.set({ let was = message_length; message_length += 1; was }, ((a_flag << 4) + char_idx) as i8);
                        a_flag = -1;
                    } else {
                        pm_message.set({ let was = message_length; message_length += 1; was }, ((a_flag << 4) + (char_idx >> 4)) as i8);
                        a_flag = char_idx & 15;
                    }
                }
                message_idx += 1;
            }
        }
        if a_flag != -1 {
            pm_message.set({ let was = message_length; message_length += 1; was }, (a_flag << 4) as i8);
        }
        return Arrays::copy_of(&pm_message, message_length);
    }
    pub fn decompress_message(data: &Array<i8>) -> Str {
        let mut formatted_length: i32 = 0;
        let mut a_flag: i32 = -1;
        let string_builder: Array<u16> = Array::<u16>::new(100);
        let character_dictionary: Array<u16> = arr!([ch(' '), ch('e'), ch('t'), ch('a'), ch('o'), ch('i'), ch('h'), ch('n'), ch('s'), ch('r'), ch('d'), ch('l'), ch('u'), ch('m'), ch('w'), ch('c'), ch('y'), ch('f'), ch('g'), ch('p'), ch('b'), ch('v'), ch('k'), ch('x'), ch('j'), ch('q'), ch('z'), ch('0'), ch('1'), ch('2'), ch('3'), ch('4'), ch('5'), ch('6'), ch('7'), ch('8'), ch('9'), ch(' '), ch('!'), ch('?'), ch('.'), ch(','), ch(':'), ch(';'), ch('('), ch(')'), ch('-'), ch('&'), ch('*'), ch('\\'), ch('\''), ch('@'), ch('#'), ch('+'), ch('='), 163_u16, ch('$'), ch('%'), ch('"'), ch('['), ch(']')]);
        for char_byte in data.each() {
            let character: i32 = (char_byte as i32) & 255;
            let mut char_idx: i32 = character >> 4 & 15;
            if a_flag == -1 {
                if char_idx < 13 {
                    string_builder.set({ let was = formatted_length; formatted_length += 1; was }, character_dictionary.at(char_idx));
                } else {
                    a_flag = char_idx;
                }
            } else {
                string_builder.set({ let was = formatted_length; formatted_length += 1; was }, character_dictionary.at((a_flag << 4) + char_idx - 195));
                a_flag = -1;
            }
            char_idx = character & 15;
            if a_flag == -1 {
                if char_idx < 13 {
                    string_builder.set({ let was = formatted_length; formatted_length += 1; was }, character_dictionary.at(char_idx));
                } else {
                    a_flag = char_idx;
                }
            } else {
                string_builder.set({ let was = formatted_length; formatted_length += 1; was }, character_dictionary.at((a_flag << 4) + char_idx - 195));
                a_flag = -1;
            }
        }
        let mut force_capital: bool = true;
        {
            let mut char_idx: i32 = 0;
            while char_idx < formatted_length {
                let ascii_char: u16 = string_builder.at(char_idx);
                if char_idx > 4 && (ascii_char as i32) == (ch('@') as i32) {
                    string_builder.set(char_idx, ch(' '));
                }
                if (ascii_char as i32) == (ch('%') as i32) {
                    string_builder.set(char_idx, ch(' '));
                }
                if force_capital && (ascii_char as i32) >= (ch('a') as i32) && (ascii_char as i32) <= (ch('z') as i32) {
                    string_builder.set(char_idx, ((string_builder.at(char_idx) as i32) - 32) as u16);
                    force_capital = false;
                }
                if (ascii_char as i32) == (ch('.') as i32) || (ascii_char as i32) == (ch('!') as i32) {
                    force_capital = true;
                }
                char_idx += 1;
            }
        }
        return Str::new_chars_int_int(&string_builder, 0, formatted_length);
    }
    pub fn load_jag_good_and_bad_words_from_disk() {
        let mut lines: List<Str> = null();
        let mut goodword_count: i32 = 0;
        let mut badword_count: i32 = 0;
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            lines = Files::read_all_lines(&Paths::get(&cat!(System::get_property(&s("user.dir")), File::separator, "conf", File::separator, "server", File::separator, "badwordsJag.txt"), &Array::<Str>::new(0)));
            StringUtil::badwordsJag().set(Array::<Str>::new(lines.size()));
            for mut line in lines.each() {
                line = StringUtil::rot13(&line.to_lower_case());
                StringUtil::badwordsJag().get().set({ let was = badword_count; badword_count += 1; was }, line.clone());
            }
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                if thrown.is_a("IOException") {
                    let e = thrown;
                    StringUtil::badwordsJag().set(Array::<Str>::new(0));
                } else { throw(thrown) }
            }
        }
        let result2: Result<Flow<()>, Throwable> = attempt(|| {
            lines = Files::read_all_lines(&Paths::get(&cat!(System::get_property(&s("user.dir")), File::separator, "conf", File::separator, "server", File::separator, "wordsJag.txt"), &Array::<Str>::new(0)));
            StringUtil::goodwordsJag().set(Array::<Str>::new(lines.size()));
            for mut line in lines.each() {
                line = StringUtil::rot13(&line.to_lower_case());
                StringUtil::goodwordsJag().get().set({ let was = goodword_count; goodword_count += 1; was }, line.clone());
            }
            Flow::Next
        });
        match result2 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                if thrown.is_a("IOException") {
                    let e = thrown;
                    StringUtil::goodwordsJag().set(Array::<Str>::new(0));
                } else { throw(thrown) }
            }
        }
    }
    pub fn rot13(word: &Str) -> Str {
        let sb: StringBuilder = StringBuilder::new();
        {
            let mut i: i32 = 0;
            while i < word.length() {
                let mut c: u16 = word.char_at(i);
                if (c as i32) >= (ch('a') as i32) && (c as i32) <= (ch('m') as i32) {
                    c = ((c as i32) + (13)) as u16;
                } else if (c as i32) >= (ch('A') as i32) && (c as i32) <= (ch('M') as i32) {
                    c = ((c as i32) + (13)) as u16;
                } else if (c as i32) >= (ch('n') as i32) && (c as i32) <= (ch('z') as i32) {
                    c = ((c as i32) - (13)) as u16;
                } else if (c as i32) >= (ch('N') as i32) && (c as i32) <= (ch('Z') as i32) {
                    c = ((c as i32) - (13)) as u16;
                }
                sb.append(&c);
                i += 1;
            }
        }
        return sb.text();
    }
}
