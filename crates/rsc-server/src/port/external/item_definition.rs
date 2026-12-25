// Translated from com.openrsc.server.external.ItemDefinition by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemDefinition(ItemDefinitionFields): EntityDef, "com.openrsc.server.external.ItemDefinition" [] {
        command: Array<Str>,
        description: Str,
        name: Str,
        is_female_only: bool,
        is_members_only: bool,
        is_stackable: bool,
        is_untradable: bool,
        is_wearable: bool,
        appearance_id: i32,
        armour_bonus: i64,
        default_price: i32,
        id: i32,
        magic_bonus: i32,
        prayer_bonus: i32,
        required_level: i32,
        required_skill_index: i32,
        weapon_aim_bonus: i32,
        weapon_power_bonus: i32,
        wearable_id: i32,
        worn_item_index: i32,
        is_noteable: bool,
    }
    methods {
        ENTITY_DEF_GET_DESCRIPTION: fn(&Obj) -> Str = |this| ItemDefinition::of(this).get_description();
        ENTITY_DEF_GET_NAME: fn(&Obj) -> Str = |this| ItemDefinition::of(this).get_name();
    }
}

impl ItemDefinition {
    pub fn new(id: i32, name: &Str, description: &Str, command: &Array<Str>, is_female_only: bool, is_members_only: bool, is_stackable: bool, is_untradable: bool, is_wearable: bool, appearance_id: i32, wearable_id: i32, wear_slot: i32, required_level: i32, required_skill_id: i32, armour_bonus: i64, weapon_aim_bonus: i32, weapon_power_bonus: i32, magic_bonus: i32, prayer_bonus: i32, base_price: i32, is_noteable: bool) -> Self {
        let this = Self::create();
        this.init(id, name, description, command, is_female_only, is_members_only, is_stackable, is_untradable, is_wearable, appearance_id, wearable_id, wear_slot, required_level, required_skill_id, armour_bonus, weapon_aim_bonus, weapon_power_bonus, magic_bonus, prayer_bonus, base_price, is_noteable);
        this
    }
    pub fn init(&self, id: i32, name: &Str, description: &Str, command: &Array<Str>, is_female_only: bool, is_members_only: bool, is_stackable: bool, is_untradable: bool, is_wearable: bool, appearance_id: i32, wearable_id: i32, wear_slot: i32, required_level: i32, required_skill_id: i32, armour_bonus: i64, weapon_aim_bonus: i32, weapon_power_bonus: i32, magic_bonus: i32, prayer_bonus: i32, base_price: i32, is_noteable: bool) {
        EntityDef::init(self);
        self.f().id.set(id);
        self.f().name.set(name.clone());
        self.f().description.set(description.clone());
        self.f().command.set(command.clone());
        self.f().is_female_only.set(is_female_only);
        self.f().is_members_only.set(is_members_only);
        self.f().is_stackable.set(is_stackable);
        self.f().is_untradable.set(is_untradable);
        self.f().is_wearable.set(is_wearable);
        self.f().appearance_id.set(appearance_id);
        self.f().wearable_id.set(wearable_id);
        self.f().worn_item_index.set(wear_slot);
        self.f().required_level.set(required_level);
        self.f().required_skill_index.set(required_skill_id);
        self.f().armour_bonus.set(armour_bonus);
        self.f().weapon_aim_bonus.set(weapon_aim_bonus);
        self.f().weapon_power_bonus.set(weapon_power_bonus);
        self.f().magic_bonus.set(magic_bonus);
        self.f().prayer_bonus.set(prayer_bonus);
        self.f().default_price.set(base_price);
        self.f().is_noteable.set(is_noteable);
    }
    pub fn get_command(&self) -> Array<Str> {
        return self.f().command.get();
    }
    pub fn get_description(&self) -> Str {
        return self.f().description.get();
    }
    pub fn get_name(&self) -> Str {
        return self.f().name.get();
    }
    pub fn is_female_only(&self) -> bool {
        return self.f().is_female_only.get();
    }
    pub fn is_members_only(&self) -> bool {
        return self.f().is_members_only.get();
    }
    pub fn is_stackable(&self) -> bool {
        return self.f().is_stackable.get();
    }
    pub fn is_untradable(&self) -> bool {
        return self.f().is_untradable.get();
    }
    pub fn is_wieldable(&self) -> bool {
        return self.f().is_wearable.get();
    }
    pub fn get_appearance_id(&self) -> i32 {
        return self.f().appearance_id.get();
    }
    pub fn get_armour_bonus(&self) -> i64 {
        return self.f().armour_bonus.get();
    }
    pub fn get_default_price(&self) -> i32 {
        return self.f().default_price.get();
    }
    pub fn get_magic_bonus(&self) -> i32 {
        return self.f().magic_bonus.get();
    }
    pub fn get_prayer_bonus(&self) -> i32 {
        return self.f().prayer_bonus.get();
    }
    pub fn get_required_level(&self) -> i32 {
        return self.f().required_level.get();
    }
    pub fn get_required_skill_index(&self) -> i32 {
        return self.f().required_skill_index.get();
    }
    pub fn get_weapon_aim_bonus(&self) -> i32 {
        return self.f().weapon_aim_bonus.get();
    }
    pub fn get_weapon_power_bonus(&self) -> i32 {
        return self.f().weapon_power_bonus.get();
    }
    pub fn get_melee_bonus(&self) -> i64 {
        return self.f().armour_bonus.get() + (self.f().weapon_aim_bonus.get() as i64) + (self.f().weapon_aim_bonus.get() as i64);
    }
    pub fn get_wearable_id(&self) -> i32 {
        return self.f().wearable_id.get();
    }
    pub fn get_wield_position(&self) -> i32 {
        return self.f().worn_item_index.get();
    }
    pub fn is_noteable(&self) -> bool {
        return !self.f().is_stackable.get() && (!self.f().is_untradable.get() || self.f().is_noteable.get());
    }
    pub fn null_command(&self) {
        self.f().command.set(null());
    }
}
