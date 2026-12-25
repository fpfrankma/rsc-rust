// Translated from com.openrsc.server.constants.Minigames by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Minigames(MinigamesFields): Obj, "com.openrsc.server.constants.Minigames" [] {
        constants: Constants,
    }
    methods {
    }
}

impl Minigames {
    pub const ALFRED_GRIMHANDS_BARCRAWL: i32 = 0;
    pub const MAGE_ARENA: i32 = 1;
    pub const GNOME_BAR: i32 = 2;
    pub const GNOME_RESTAURANT: i32 = 3;
    pub const FISHING_TRAWLER: i32 = 4;
    pub const GNOME_BALL: i32 = 5;
    pub const KITTEN_CARE: i32 = 6;
    pub const MUMS_ASSISTANT: i32 = 7;
    pub const ESTERS_BUNNIES: i32 = 8;
    pub fn new(constants: &Constants) -> Self {
        let this = Self::create();
        this.init(constants);
        this
    }
    pub fn init(&self, constants: &Constants) {
        self.f().constants.set(constants.clone());
    }
}
