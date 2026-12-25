// Translated from com.openrsc.server.net.rsc.handlers.PrayerHandler by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PrayerHandler(PrayerHandlerFields): Obj, "com.openrsc.server.net.rsc.handlers.PrayerHandler" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| PrayerHandler::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl PrayerHandler {
    pub fn activate_prayer(&self, prayers: &Prayers, prayer_id: i32) {
        if prayers.is_prayer_activated(prayer_id) {
            return;
        }
        match prayer_id {
            Prayers::THICK_SKIN => {
                self.deactivate_prayer(prayers, Prayers::ROCK_SKIN, false);
                self.deactivate_prayer(prayers, Prayers::STEEL_SKIN, false);
            }
            Prayers::BURST_OF_STRENGTH => {
                self.deactivate_prayer(prayers, Prayers::SUPERHUMAN_STRENGTH, false);
                self.deactivate_prayer(prayers, Prayers::ULTIMATE_STRENGTH, false);
            }
            Prayers::CLARITY_OF_THOUGHT => {
                self.deactivate_prayer(prayers, Prayers::IMPROVED_REFLEXES, false);
                self.deactivate_prayer(prayers, Prayers::INCREDIBLE_REFLEXES, false);
            }
            Prayers::ROCK_SKIN => {
                self.deactivate_prayer(prayers, Prayers::THICK_SKIN, false);
                self.deactivate_prayer(prayers, Prayers::STEEL_SKIN, false);
            }
            Prayers::SUPERHUMAN_STRENGTH => {
                self.deactivate_prayer(prayers, Prayers::BURST_OF_STRENGTH, false);
                self.deactivate_prayer(prayers, Prayers::ULTIMATE_STRENGTH, false);
            }
            Prayers::IMPROVED_REFLEXES => {
                self.deactivate_prayer(prayers, Prayers::CLARITY_OF_THOUGHT, false);
                self.deactivate_prayer(prayers, Prayers::INCREDIBLE_REFLEXES, false);
            }
            Prayers::STEEL_SKIN => {
                self.deactivate_prayer(prayers, Prayers::THICK_SKIN, false);
                self.deactivate_prayer(prayers, Prayers::ROCK_SKIN, false);
            }
            Prayers::ULTIMATE_STRENGTH => {
                self.deactivate_prayer(prayers, Prayers::BURST_OF_STRENGTH, false);
                self.deactivate_prayer(prayers, Prayers::SUPERHUMAN_STRENGTH, false);
            }
            Prayers::INCREDIBLE_REFLEXES => {
                self.deactivate_prayer(prayers, Prayers::CLARITY_OF_THOUGHT, false);
                self.deactivate_prayer(prayers, Prayers::IMPROVED_REFLEXES, false);
            }
            _ => {
            }
        }
        prayers.set_prayer(prayer_id, true);
    }
    pub fn deactivate_prayer(&self, prayers: &Prayers, prayer_id: i32, update_player: bool) {
        if !prayers.is_prayer_activated(prayer_id) {
            return;
        }
        prayers.set_prayer_3(prayer_id, false, update_player);
    }
    pub fn process_abstractstruct_player(&self, payload: &PrayerStruct, player: &Player) {
        let prayer_id: i32 = payload.f().prayer_id.get();
        if prayer_id < Prayers::THICK_SKIN || prayer_id > Prayers::PROTECT_FROM_MISSILES {
            player.set_suspicious_player(true, &Str::format(&s("prayerID < %d or prayerID > %d"), &arr!([Prayers::THICK_SKIN.obj(), Prayers::PROTECT_FROM_MISSILES.obj()])));
            return;
        }
        if player.get_duel().is_duel_active() && player.get_duel().get_duel_setting(2) {
            player.message(&s("Prayers cannot be used during this duel!"));
            return;
        }
        let opcode: OpcodeIn = payload.get_opcode().cast::<OpcodeIn>();
        if opcode == OpcodeIn::PRAYER_ACTIVATED {
            let prayer_def: PrayerDef = player.get_world().get_server().get_entity_handler().get_prayer_def(prayer_id);
            if player.get_skills().get_max_stat(Skill::PRAYER().get().id().unwrap()) < prayer_def.get_req_level() {
                player.message(&s("Your prayer ability is not high enough to use this prayer"));
                return;
            }
            if player.get_skills().get_level(Skill::PRAYER().get().id().unwrap()) <= 0 {
                player.message(&s("You have run out of prayer points. Return to a church to recharge"));
                return;
            }
            self.activate_prayer(&player.get_prayers(), prayer_id);
        } else if opcode == OpcodeIn::PRAYER_DEACTIVATED {
            self.deactivate_prayer(&player.get_prayers(), prayer_id, true);
        }
    }
}
