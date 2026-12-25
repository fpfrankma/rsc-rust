// Translated from com.openrsc.server.plugins.authentic.minigames.kittencare.KittenIndicator by tools/translate. Do not edit.

use crate::prelude::*;

java_enum! {
    pub KittenIndicator(KittenIndicatorFields) "com.openrsc.server.plugins.authentic.minigames.kittencare.KittenIndicator" [] {
        signal: Optional<Str>,
        interpretation: Optional<Array<Str>>,
    }
    constants {
        KITTEN_NONE = 0 => |it| it.init(&Optional::<Str>::empty(), &Optional::<Array<Str>>::empty());
        KITTEN_LONELINESS_1 = 1 => |it| it.init(&Optional::of(&s("@yel@kitten: miaow!")), &Optional::<Array<Str>>::empty());
        KITTEN_LONELINESS_2 = 2 => |it| it.init(&Optional::of(&s("@yel@kitten: miaow!")), &Optional::of(&arr!([s("your kitten wants some attention")])));
        KITTEN_LONELINESS_3 = 3 => |it| it.init(&Optional::of(&s("@yel@kitten: miaaaaow!")), &Optional::of(&arr!([s("your kitten is feeling lonely")])));
        KITTEN_LONELINESS_4 = 4 => |it| it.init(&Optional::<Str>::empty(), &Optional::of(&arr!([s("your kitten has ran off"), s("your kitten was feeling lonely")])));
        KITTEN_HUNGER_1 = 5 => |it| it.init(&Optional::of(&s("you hear a purring")), &Optional::<Array<Str>>::empty());
        KITTEN_HUNGER_2 = 6 => |it| it.init(&Optional::of(&s("you hear a purring")), &Optional::of(&arr!([s("your kitten is hungry")])));
        KITTEN_HUNGER_3 = 7 => |it| it.init(&Optional::of(&s("you hear a loud meow")), &Optional::of(&arr!([s("your kitten is really hungry")])));
        KITTEN_HUNGER_4 = 8 => |it| it.init(&Optional::of(&s("your kitten has ran off to look for food")), &Optional::of(&arr!([s("to find some food")])));
    }
}

impl KittenIndicator {
    pub fn init(&self, signal: &Optional<Str>, interpretation: &Optional<Array<Str>>) {
        self.f().signal.set(signal.clone());
        self.f().interpretation.set(interpretation.clone());
    }
    pub fn get_signal(&self) -> Optional<Str> {
        return self.f().signal.get();
    }
    pub fn get_interpretation(&self) -> Optional<Array<Str>> {
        return self.f().interpretation.get();
    }
}
