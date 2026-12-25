// Translated from com.openrsc.server.content.SkillCapes by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SkillCapes(SkillCapesFields): Obj, "com.openrsc.server.content.SkillCapes" [] {
    }
    methods {
    }
}

impl SkillCapes {
    pub fn should_activate_3(player: &Player, cape: ItemId, parameter: bool) -> bool {
        return false;
    }
    pub fn should_activate(player: &Player, cape: ItemId) -> bool {
        return false;
    }
    pub fn should_activate_int(player: &Player, cape: ItemId) -> i32 {
        return -1;
    }
}
