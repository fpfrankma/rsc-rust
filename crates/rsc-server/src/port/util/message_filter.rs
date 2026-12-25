// Translated from com.openrsc.server.util.MessageFilter by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub MessageFilter(MessageFilterFields): Obj, "com.openrsc.server.util.MessageFilter" [] {
    }
    methods {
    }
}

impl MessageFilter {
    #[allow(non_snake_case)]
    pub fn badwords() -> &'static Field<List<Str>> {
        static_field!(List<Str> = List::<Str>::new())
    }
    #[allow(non_snake_case)]
    pub fn goodwords() -> &'static Field<List<Str>> {
        static_field!(List<Str> = List::<Str>::new())
    }
    #[allow(non_snake_case)]
    pub fn alertwords() -> &'static Field<List<Str>> {
        static_field!(List<Str> = List::<Str>::new())
    }
    pub fn load_good_and_bad_words_from_disk() -> Triple<Option<i32>, Option<i32>, Option<i32>> {
        let mut lines: List<Str> = Collections::empty_list();
        MessageFilter::badwords().set(List::<Str>::new());
        MessageFilter::goodwords().set(List::<Str>::new());
        MessageFilter::alertwords().set(List::<Str>::new());
        let mut goodword_count: i32 = 0;
        let mut badword_count: i32 = 0;
        let mut alertword_count: i32 = 0;
        let result1: Result<Flow<Triple<Option<i32>, Option<i32>, Option<i32>>>, Throwable> = attempt(|| {
            lines = Files::read_all_lines(&Paths::get(&s("badwords.txt"), &Array::<Str>::new(0)));
            for mut line in lines.each() {
                line = line.to_lower_case();
                if line.length() >= 3 {
                    MessageFilter::badwords().get().add(&line);
                    badword_count += 1;
                } else {
                }
            }
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                if thrown.is_a("IOException") {
                    let e = thrown;
                } else { throw(thrown) }
            }
        }
        let result2: Result<Flow<Triple<Option<i32>, Option<i32>, Option<i32>>>, Throwable> = attempt(|| {
            lines = Files::read_all_lines(&Paths::get(&s("goodwords.txt"), &Array::<Str>::new(0)));
            for mut line in lines.each() {
                line = line.to_lower_case();
                if line.length() >= 3 {
                    MessageFilter::goodwords().get().add(&line);
                    goodword_count += 1;
                } else {
                }
            }
            Flow::Next
        });
        match result2 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                if thrown.is_a("IOException") {
                    let e = thrown;
                } else { throw(thrown) }
            }
        }
        let result3: Result<Flow<Triple<Option<i32>, Option<i32>, Option<i32>>>, Throwable> = attempt(|| {
            lines = Files::read_all_lines(&Paths::get(&s("alertwords.txt"), &Array::<Str>::new(0)));
            for mut line in lines.each() {
                line = line.to_lower_case();
                if line.length() >= 3 {
                    MessageFilter::alertwords().get().add(&line);
                    alertword_count += 1;
                } else {
                }
            }
            Flow::Next
        });
        match result3 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                if thrown.is_a("IOException") {
                    let e = thrown;
                } else { throw(thrown) }
            }
        }
        MessageFilter::goodwords().get().sort(|s1: &Str, s2: &Str| s2.length() - s1.length());
        MessageFilter::badwords().get().sort(|s1: &Str, s2: &Str| s2.length() - s1.length());
        MessageFilter::alertwords().get().sort(|s1: &Str, s2: &Str| s2.length() - s1.length());
        return Triple::of(&Some(goodword_count), &Some(alertword_count), &Some(badword_count));
    }
    pub fn filter(sender: &Player, message: &Str, context: &Str) -> Str {
        let mut message = message.clone();
        if message.length() == 0 {
            return s("Cabbage");
        }
        let string_problems: List<Str> = List::<Str>::new();
        let original_message: Str = message.clone();
        let format_codes: Map<Option<i32>, Str> = Map::<Option<i32>, Str>::sorted();
        let result1: Result<Flow<Str>, Throwable> = attempt(|| {
            {
                let mut i: i32 = 0;
                while i < message.length() - 4 {
                    if (ch('@') as i32) == (message.char_at(i) as i32) && (ch('@') as i32) == (message.char_at(i + 4) as i32) || (ch('~') as i32) == (message.char_at(i) as i32) && (ch('~') as i32) == (message.char_at(i + 4) as i32) {
                        format_codes.put(&Some(i), &message.substring(i, i + 5));
                        i += 4;
                    }
                    i += 1;
                }
            }
            message = message.replace_all(&s("@...@|~...~"), &s(""));
            let mut message_lowercase: Str = message.to_lower_case();
            let alertwords_triggered: List<Str> = List::<Str>::new();
            for alertword in MessageFilter::alertwords().get().each() {
                let exact_match: bool = (alertword.char_at(0) as i32) == (ch('"') as i32) && (alertword.char_at(alertword.length() - 1) as i32) == (ch('"') as i32);
                if exact_match {
                    let alertword_exact: Str = alertword.substring(1, alertword.length() - 1);
                    {
                        let mut char_index: i32 = message_lowercase.index_of(&alertword_exact);
                        while char_index > -1 && char_index < message.length() {
                            let preceding_character_non_alphanumeric: bool = char_index < 1 || !message_lowercase.substring(char_index - 1, char_index).matches(&s("[a-z]"));
                            let proceeding_character_non_alphanumeric: bool = char_index + alertword_exact.length() >= message_lowercase.length() || !message_lowercase.substring(char_index + alertword_exact.length(), char_index + alertword_exact.length() + 1).matches(&s("[a-z]"));
                            if preceding_character_non_alphanumeric && proceeding_character_non_alphanumeric {
                                alertwords_triggered.add(&alertword);
                            }
                            char_index = message_lowercase.index_of_from(&alertword_exact, char_index + alertword_exact.length());
                        }
                    }
                } else {
                    if message_lowercase.contains(&alertword) {
                        alertwords_triggered.add(&alertword);
                    }
                }
            }
            if alertwords_triggered.size() > 0 {
            }
            let goodwords_replacements: Map<Option<i32>, Str> = Map::<Option<i32>, Str>::new();
            for goodword in MessageFilter::goodwords().get().each() {
                while message_lowercase.contains(&goodword) {
                    let goodword_index: i32 = message_lowercase.index_of(&goodword);
                    let original_goodword_user_capitalization: Str = message.substring(goodword_index, goodword_index + goodword.length());
                    goodwords_replacements.put(&Some(goodword_index), &original_goodword_user_capitalization);
                    message = message.replace_first(&original_goodword_user_capitalization, &MessageFilter::pad_asterisk(original_goodword_user_capitalization.length()));
                    message_lowercase = message.to_lower_case();
                }
            }
            for badword in MessageFilter::badwords().get().each() {
                while message_lowercase.contains(&badword) {
                    string_problems.add(&cat!("badword: ", badword));
                    let bad_index: i32 = message_lowercase.index_of(&badword);
                    let badword_length: i32 = badword.length();
                    message = MessageFilter::replace_at_index_with_asterisks(&message, bad_index, badword_length);
                    message_lowercase = message.to_lower_case();
                }
                if MessageFilter::alpha_numeric_message_contains(&message_lowercase, &badword) {
                    string_problems.add(&cat!("b a d w o r d: ", badword));
                }
            }
            let mut de1337ed_message: Str = MessageFilter::de1337(&message);
            if !de1337ed_message.equals_ignore_case(&message) {
                for goodword in MessageFilter::goodwords().get().each() {
                    de1337ed_message = de1337ed_message.replace_all(&goodword, &MessageFilter::pad_asterisk(goodword.length()));
                }
                for badword in MessageFilter::badwords().get().each() {
                    let de1337_badword: Str = MessageFilter::de1337(&badword);
                    let mut bad_index: i32 = de1337ed_message.index_of(&de1337_badword);
                    while bad_index != -1 {
                        string_problems.add(&cat!("1337 badword: ", badword));
                        let badword_length: i32 = badword.length();
                        message = MessageFilter::replace_at_index_with_asterisks(&message, bad_index, badword_length);
                        de1337ed_message = MessageFilter::de1337(&message);
                        bad_index = de1337ed_message.index_of(&de1337_badword);
                    }
                    if MessageFilter::alpha_numeric_message_contains(&MessageFilter::de1337(&message), &MessageFilter::de1337(&badword)) {
                        string_problems.add(&cat!("1 3 3 7   b a d w o r d: ", badword));
                    }
                }
            }
            for index in goodwords_replacements.key_set().each() {
                let index: i32 = index.unwrap();
                message = cat!(message.substring(0, index), goodwords_replacements.get(&Some(index)), message.substring_from(index + goodwords_replacements.get(&Some(index)).length()));
            }
            for pair in format_codes.entry_set().each() {
                let mut code: Str = pair.get_value();
                for badword in MessageFilter::badwords().get().each() {
                    if badword.length() > 5 {
                        continue;
                    }
                    if code.contains(&badword) || MessageFilter::de1337(&code).contains(&MessageFilter::de1337(&badword)) {
                        string_problems.add(&cat!("format code badword: ", badword));
                        if code.starts_with(&s("@")) {
                            code = s("@***@");
                        } else {
                            code = s("~***~");
                        }
                    }
                }
                message = MessageFilter::insert_at_position(&message, pair.get_key().unwrap(), &code);
            }
            if string_problems.size() > 0 {
            }
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let e = thrown;
                    let sw: StringWriter = StringWriter::new();
                    string_problems.add(&cat!("error filtering string: ", sw.text()));
                    return s("Cabbage");
                }
            }
        }
        return message.clone();
    }
    pub fn insert_at_position(message: &Str, index: i32, insert_me: &Str) -> Str {
        if index >= message.length() {
            return cat!(message, insert_me);
        }
        return cat!(message.substring(0, index), insert_me, message.substring_from(index));
    }
    pub fn alpha_numeric_message_contains(message_lowercase: &Str, search: &Str) -> bool {
        let mut message_lowercase = message_lowercase.clone();
        let mut search = search.clone();
        message_lowercase = message_lowercase.replace_all(&s("[^a-z0-9]"), &s(""));
        search = search.replace_all(&s("[^a-z0-9]"), &s(""));
        return message_lowercase.contains(&search);
    }
    pub fn replace_at_index_with_asterisks(message: &Str, index: i32, number_of_asterisks: i32) -> Str {
        return cat!(message.substring(0, index), MessageFilter::pad_asterisk(number_of_asterisks), message.substring_from(index + number_of_asterisks));
    }
    pub fn pad_asterisk(length: i32) -> Str {
        let sbpa: StringBuilder = StringBuilder::new();
        while sbpa.length() < length {
            sbpa.append(&ch('*'));
        }
        return sbpa.text();
    }
    pub fn de1337(message: &Str) -> Str {
        let mut message = message.clone();
        message = message.to_lower_case().replace_all(&s("13"), &s(" b")).replace_all(&s("\\(\\)"), &s("o ")).replace_all(&s("\\)\\("), &s("x ")).replace_all(&s("ph"), &s(" f")).replace_all(&s("vv"), &s("w ")).replace_all(&s("3"), &s("e")).replace_all(&s("7"), &s("t")).replace_all(&s("4"), &s("a")).replace_all(&s("@"), &s("a")).replace_all(&s("0"), &s("o")).replace_all(&s("y"), &s("i")).replace_all(&s("l"), &s("i")).replace_all(&s("j"), &s("i")).replace_all(&s("!"), &s("i")).replace_all(&s(":"), &s("i")).replace_all(&s(";"), &s("i")).replace_all(&s("5"), &s("s")).replace_all(&s("z"), &s("s")).replace_all(&s("\\$"), &s("s")).replace_all(&s("1"), &s("i")).replace_all(&s("\\("), &s("c")).replace_all(&s("v"), &s("u")).replace_all(&s("9"), &s("g")).replace_all(&s("6"), &s("g"));
        return message.clone();
    }
}
