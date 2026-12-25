// Translated from com.openrsc.server.net.rsc.struct.outgoing.StatInfoStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub StatInfoStruct(StatInfoStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.StatInfoStruct" [] {
        current_attack: i32,
        max_attack: i32,
        experience_attack: i32,
        current_defense: i32,
        max_defense: i32,
        experience_defense: i32,
        current_strength: i32,
        max_strength: i32,
        experience_strength: i32,
        current_hits: i32,
        max_hits: i32,
        experience_hits: i32,
        current_ranged: i32,
        max_ranged: i32,
        experience_ranged: i32,
        current_influence: i32,
        max_influence: i32,
        experience_influence: i32,
        current_pray_good: i32,
        max_pray_good: i32,
        experience_pray_good: i32,
        current_pray_evil: i32,
        max_pray_evil: i32,
        experience_pray_evil: i32,
        current_prayer: i32,
        max_prayer: i32,
        experience_prayer: i32,
        current_good_magic: i32,
        max_good_magic: i32,
        experience_good_magic: i32,
        current_evil_magic: i32,
        max_evil_magic: i32,
        experience_evil_magic: i32,
        current_magic: i32,
        max_magic: i32,
        experience_magic: i32,
        current_cooking: i32,
        max_cooking: i32,
        experience_cooking: i32,
        current_woodcutting: i32,
        max_woodcutting: i32,
        experience_woodcutting: i32,
        current_tailoring: i32,
        max_tailoring: i32,
        experience_tailoring: i32,
        current_fletching: i32,
        max_fletching: i32,
        experience_fletching: i32,
        current_fishing: i32,
        max_fishing: i32,
        experience_fishing: i32,
        current_firemaking: i32,
        max_firemaking: i32,
        experience_firemaking: i32,
        current_crafting: i32,
        max_crafting: i32,
        experience_crafting: i32,
        current_smithing: i32,
        max_smithing: i32,
        experience_smithing: i32,
        current_mining: i32,
        max_mining: i32,
        experience_mining: i32,
        current_herblaw: i32,
        max_herblaw: i32,
        experience_herblaw: i32,
        current_agility: i32,
        max_agility: i32,
        experience_agility: i32,
        current_thieving: i32,
        max_thieving: i32,
        experience_thieving: i32,
        current_runecrafting: i32,
        max_runecrafting: i32,
        experience_runecrafting: i32,
        current_harvesting: i32,
        max_harvesting: i32,
        experience_harvesting: i32,
        quest_points: i32,
        computed_influence: i32,
        computed_experience_influence: i32,
        use_influence: bool,
        has_pray_drain: bool,
    }
    methods {
    }
}

impl StatInfoStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
        self.f().current_attack.set(1);
        self.f().max_attack.set(1);
        self.f().current_defense.set(1);
        self.f().max_defense.set(1);
        self.f().current_strength.set(1);
        self.f().max_strength.set(1);
        self.f().current_hits.set(1);
        self.f().max_hits.set(1);
        self.f().current_ranged.set(1);
        self.f().max_ranged.set(1);
        self.f().current_influence.set(1);
        self.f().max_influence.set(1);
        self.f().current_pray_good.set(1);
        self.f().max_pray_good.set(1);
        self.f().current_pray_evil.set(1);
        self.f().max_pray_evil.set(1);
        self.f().current_prayer.set(1);
        self.f().max_prayer.set(1);
        self.f().current_good_magic.set(1);
        self.f().max_good_magic.set(1);
        self.f().current_evil_magic.set(1);
        self.f().max_evil_magic.set(1);
        self.f().current_magic.set(1);
        self.f().max_magic.set(1);
        self.f().current_cooking.set(1);
        self.f().max_cooking.set(1);
        self.f().current_woodcutting.set(1);
        self.f().max_woodcutting.set(1);
        self.f().current_tailoring.set(1);
        self.f().max_tailoring.set(1);
        self.f().current_fletching.set(1);
        self.f().max_fletching.set(1);
        self.f().current_fishing.set(1);
        self.f().max_fishing.set(1);
        self.f().current_firemaking.set(1);
        self.f().max_firemaking.set(1);
        self.f().current_crafting.set(1);
        self.f().max_crafting.set(1);
        self.f().current_smithing.set(1);
        self.f().max_smithing.set(1);
        self.f().current_mining.set(1);
        self.f().max_mining.set(1);
        self.f().current_herblaw.set(1);
        self.f().max_herblaw.set(1);
        self.f().current_agility.set(1);
        self.f().max_agility.set(1);
        self.f().current_thieving.set(1);
        self.f().max_thieving.set(1);
        self.f().current_runecrafting.set(1);
        self.f().max_runecrafting.set(1);
        self.f().current_harvesting.set(1);
        self.f().max_harvesting.set(1);
        self.f().computed_influence.set(1);
        self.f().use_influence.set(false);
        self.f().has_pray_drain.set(false);
    }
    pub fn get_current_prayer(&self) -> i32 {
        let min: i32 = i32::min(self.f().current_prayer.get(), i32::min(self.f().current_pray_good.get(), self.f().current_pray_evil.get()));
        let max: i32 = i32::max(self.f().current_prayer.get(), i32::max(self.f().current_pray_good.get(), self.f().current_pray_evil.get()));
        return if !self.f().has_pray_drain.get() || min > 0 { max } else { 0 };
    }
    pub fn get_current_magic(&self) -> i32 {
        return i32::max(self.f().current_magic.get(), i32::max(self.f().current_good_magic.get(), self.f().current_evil_magic.get()));
    }
    pub fn get_max_prayer(&self) -> i32 {
        return i32::max(self.f().max_prayer.get(), i32::max(self.f().max_pray_good.get(), self.f().max_pray_evil.get()));
    }
    pub fn get_max_magic(&self) -> i32 {
        return i32::max(self.f().max_magic.get(), i32::max(self.f().max_good_magic.get(), self.f().max_evil_magic.get()));
    }
    pub fn get_experience_prayer(&self) -> i32 {
        return MathUtil::max_unsigned(self.f().experience_prayer.get(), MathUtil::max_unsigned(self.f().experience_pray_good.get(), self.f().experience_pray_evil.get()));
    }
    pub fn get_experience_magic(&self) -> i32 {
        return MathUtil::max_unsigned(self.f().experience_magic.get(), MathUtil::max_unsigned(self.f().experience_good_magic.get(), self.f().experience_evil_magic.get()));
    }
}
