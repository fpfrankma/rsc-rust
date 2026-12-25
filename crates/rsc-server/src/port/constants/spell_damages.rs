// Translated from com.openrsc.server.constants.SpellDamages by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SpellDamages(SpellDamagesFields): Obj, "com.openrsc.server.constants.SpellDamages" [] {
        divided_magic_projectiles: Map<Spells, List<Pair<EntityEntityType, Option<f64>>>>,
        f2p_only_magic_projectiles: Map<Spells, List<Pair<EntityEntityType, Option<f64>>>>,
        modern_magic_projectiles: Map<Spells, List<Pair<EntityEntityType, Option<f64>>>>,
    }
    methods {
    }
}

impl SpellDamages {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().divided_magic_projectiles.set({
            let it = Map::<Spells, List<Pair<EntityEntityType, Option<f64>>>>::new();
            it.put(&Spells::CHILL_BOLT, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(3.0)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(6.0)));
                it
            }));
            it.put(&Spells::SHOCK_BOLT, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(3.5)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(7.0)));
                it
            }));
            it.put(&Spells::WIND_BOLT_R, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(4.0)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(8.0)));
                it
            }));
            it.put(&Spells::ELEMENTAL_BOLT, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(5.0)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(10.0)));
                it
            }));
            it
        });
        self.f().f2p_only_magic_projectiles.set({
            let it = Map::<Spells, List<Pair<EntityEntityType, Option<f64>>>>::new();
            it.put(&Spells::WIND_STRIKE, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(1.0)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(2.0)));
                it
            }));
            it.put(&Spells::WATER_STRIKE, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(2.0)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(3.0)));
                it
            }));
            it.put(&Spells::EARTH_STRIKE, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(3.0)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(4.0)));
                it
            }));
            it.put(&Spells::FIRE_STRIKE, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(4.0)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(5.0)));
                it
            }));
            it.put(&Spells::WIND_BOLT, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(4.5)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(6.0)));
                it
            }));
            it.put(&Spells::WATER_BOLT, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(5.0)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(7.0)));
                it
            }));
            it.put(&Spells::EARTH_BOLT, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(5.5)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(8.0)));
                it
            }));
            it.put(&Spells::FIRE_BOLT, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(6.0)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(9.0)));
                it
            }));
            it.put(&Spells::WIND_BLAST, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(6.5)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(10.0)));
                it
            }));
            it.put(&Spells::WATER_BLAST, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(7.0)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(11.0)));
                it
            }));
            it.put(&Spells::EARTH_BLAST, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(7.5)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(12.0)));
                it
            }));
            it.put(&Spells::FIRE_BLAST, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(8.0)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(13.0)));
                it
            }));
            it
        });
        self.f().modern_magic_projectiles.set({
            let it = Map::<Spells, List<Pair<EntityEntityType, Option<f64>>>>::new();
            it.put(&Spells::WIND_STRIKE, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(1.0)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(1.0)));
                it
            }));
            it.put(&Spells::WATER_STRIKE, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(2.0)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(2.0)));
                it
            }));
            it.put(&Spells::EARTH_STRIKE, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(3.0)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(3.0)));
                it
            }));
            it.put(&Spells::FIRE_STRIKE, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(4.0)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(4.0)));
                it
            }));
            it.put(&Spells::WIND_BOLT, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(4.5)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(4.5)));
                it
            }));
            it.put(&Spells::WATER_BOLT, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(5.0)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(5.0)));
                it
            }));
            it.put(&Spells::EARTH_BOLT, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(5.5)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(5.5)));
                it
            }));
            it.put(&Spells::FIRE_BOLT, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(6.0)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(6.0)));
                it
            }));
            it.put(&Spells::WIND_BLAST, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(6.5)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(6.5)));
                it
            }));
            it.put(&Spells::WATER_BLAST, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(7.0)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(7.0)));
                it
            }));
            it.put(&Spells::EARTH_BLAST, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(7.5)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(7.5)));
                it
            }));
            it.put(&Spells::FIRE_BLAST, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(8.0)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(8.0)));
                it
            }));
            it.put(&Spells::WIND_WAVE, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(8.5)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(8.5)));
                it
            }));
            it.put(&Spells::WATER_WAVE, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(9.0)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(9.0)));
                it
            }));
            it.put(&Spells::EARTH_WAVE, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(9.5)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(9.5)));
                it
            }));
            it.put(&Spells::FIRE_WAVE, &({
                let it = List::<Pair<EntityEntityType, Option<f64>>>::new();
                it.add(&Pair::of(&EntityEntityType::PLAYER, &Some(10.0)));
                it.add(&Pair::of(&EntityEntityType::NPC, &Some(10.0)));
                it
            }));
            it
        });
    }
    pub fn get_spell_damage_3(&self, spell: Spells, entity_type: EntityEntityType, magic_type: SpellDamagesMagicType) -> f64 {
        let mut damage: f64 = -1.0;
        match magic_type.checked() {
            SpellDamagesMagicType::GOODEVILMAGIC => {
                if self.f().divided_magic_projectiles.get().contains_key(&spell) {
                    damage = self.get_spell_damage(entity_type, &self.f().divided_magic_projectiles.get().get(&spell)).unwrap();
                }
            }
            SpellDamagesMagicType::F2PONLYMAGIC => {
                if self.f().f2p_only_magic_projectiles.get().contains_key(&spell) {
                    damage = self.get_spell_damage(entity_type, &self.f().f2p_only_magic_projectiles.get().get(&spell)).unwrap();
                }
            }
            SpellDamagesMagicType::MODERNMAGIC => {
                if self.f().modern_magic_projectiles.get().contains_key(&spell) {
                    damage = self.get_spell_damage(entity_type, &self.f().modern_magic_projectiles.get().get(&spell)).unwrap();
                }
            }
            _ => {}
        }
        return damage;
    }
    pub fn get_spell_damage(&self, entity_type: EntityEntityType, from_spell_damages: &List<Pair<EntityEntityType, Option<f64>>>) -> Option<f64> {
        let mut damage: f64 = 0.0;
        for spell_damage in from_spell_damages.each() {
            if spell_damage.get_key() == entity_type {
                damage = spell_damage.get_value().unwrap();
                break;
            }
        }
        return Some(damage);
    }
}

java_enum! {
    pub SpellDamagesMagicType(SpellDamagesMagicTypeFields) "com.openrsc.server.constants.SpellDamages$MagicType" [] {
    }
    constants {
        GOODEVILMAGIC = 0 => |it| it.init();
        F2PONLYMAGIC = 1 => |it| it.init();
        MODERNMAGIC = 2 => |it| it.init();
    }
}

impl SpellDamagesMagicType {
    pub fn init(&self) {
    }
}
