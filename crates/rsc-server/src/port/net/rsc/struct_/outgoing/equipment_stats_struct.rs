// Translated from com.openrsc.server.net.rsc.struct.outgoing.EquipmentStatsStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub EquipmentStatsStruct(EquipmentStatsStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.EquipmentStatsStruct" [] {
        armour_points: i32,
        weapon_aim_points: i32,
        weapon_power_points: i32,
        magic_points: i32,
        prayer_points: i32,
        hiding_points: i32,
    }
    methods {
    }
}

impl EquipmentStatsStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
