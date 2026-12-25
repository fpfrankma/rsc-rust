// Translated from com.openrsc.server.util.languages.PreferredLanguage by tools/translate. Do not edit.

use crate::prelude::*;

java_enum! {
    pub PreferredLanguage(PreferredLanguageFields) "com.openrsc.server.util.languages.PreferredLanguage" [] {
        locale_name: Str,
    }
    constants {
        NONE_SET = 0 => |it| it.init(&s("None"));
        ENGLISH_UK_MALE = 1 => |it| it.init(&s("en_UK_male"));
        ENGLISH_UK_FEMALE = 2 => |it| it.init(&s("en_UK_female"));
        ENGLISH_UK_FEMALE_FIXED = 3 => |it| it.init(&s("en_UK_female_no_misgender"));
        ENGLISH_UK_GENDER_NEUTRAL = 4 => |it| it.init(&s("en_UK_gender_neutral"));
        ENGLISH_UK_FIXED_GRAMMAR_MALE = 5 => |it| it.init(&s("en_UK_male_proper"));
        ENGLISH_UK_FIXED_GRAMMAR_FEMALE = 6 => |it| it.init(&s("en_UK_female_proper"));
        ENGLISH_UK_FIXED_GRAMMAR_FEMALE_FIXED = 7 => |it| it.init(&s("en_UK_female_no_misgender_proper"));
        ENGLISH_UK_FIXED_GRAMMAR_GENDER_NEUTRAL = 8 => |it| it.init(&s("en_UK_gender_neutral_proper"));
    }
}

impl PreferredLanguage {
    #[allow(non_snake_case)]
    pub fn byLocale() -> &'static Field<Map<Str, PreferredLanguage>> {
        Self::class_init();
        static_field!(Map<Str, PreferredLanguage> = Map::<Str, PreferredLanguage>::new())
    }
    fn class_init() {
        once! {
            for lang in PreferredLanguage::values().each() {
                if !PreferredLanguage::byLocale().get().put(&lang.get_locale_name(), &lang).is_null() {
                    throw(Throwable::new("IllegalArgumentException", &cat!("duplicate locale: ", lang.get_locale_name()).obj().text()));
                }
            }
        }
    }
    pub fn init(&self, locale_name: &Str) {
        self.f().locale_name.set(locale_name.clone());
    }
    pub fn get_locale_name(&self) -> Str {
        return self.f().locale_name.get();
    }
    pub fn get_by_locale_name(locale_name: &Str) -> PreferredLanguage {
        return PreferredLanguage::byLocale().get().get_or_default(locale_name, &PreferredLanguage::NONE_SET);
    }
}
