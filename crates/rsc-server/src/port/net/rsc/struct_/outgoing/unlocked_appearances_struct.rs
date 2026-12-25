// Translated from com.openrsc.server.net.rsc.struct.outgoing.UnlockedAppearancesStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub UnlockedAppearancesStruct(UnlockedAppearancesStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.UnlockedAppearancesStruct" [] {
        unlocked_hair_colours: Array<bool>,
        unlocked_top_colours: Array<bool>,
        unlocked_bottom_colours: Array<bool>,
        unlocked_skin_colours: Array<bool>,
        unlocked_hair_styles: Array<bool>,
        unlocked_body_types: Array<bool>,
    }
    methods {
    }
}

impl UnlockedAppearancesStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
