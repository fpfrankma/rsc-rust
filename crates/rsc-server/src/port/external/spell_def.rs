// Translated from com.openrsc.server.external.SpellDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SpellDef(SpellDefFields): EntityDef, "com.openrsc.server.external.SpellDef" [] {
        exp: i32,
        req_level: i32,
        required_runes: Map<Option<i32>, Option<i32>>,
        type_: i32,
        members: bool,
    }
    methods {
    }
}

impl SpellDef {
    pub fn get_exp(&self) -> i32 {
        return self.f().exp.get();
    }
    pub fn get_req_level(&self) -> i32 {
        return self.f().req_level.get();
    }
    pub fn get_runes_required(&self) -> Set<Entry<Option<i32>, Option<i32>>> {
        return self.f().required_runes.get().entry_set();
    }
    pub fn get_spell_type(&self) -> i32 {
        return self.f().type_.get();
    }
    pub fn is_members(&self) -> bool {
        return self.f().members.get();
    }
}
