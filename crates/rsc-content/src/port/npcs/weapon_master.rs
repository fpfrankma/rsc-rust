// Translated from com.openrsc.server.plugins.authentic.npcs.WeaponMaster by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WeaponMaster(WeaponMasterFields): Obj, "com.openrsc.server.plugins.authentic.npcs.WeaponMaster" [TalkNpcTrigger, TakeObjTrigger, AttackNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| WeaponMaster::of(this).block_talk_npc(player, n);
        ATTACK_NPC_TRIGGER_ON_ATTACK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, affectedmob| WeaponMaster::of(this).on_attack_npc(player, affectedmob);
        ATTACK_NPC_TRIGGER_BLOCK_ATTACK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| WeaponMaster::of(this).block_attack_npc(player, n);
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, i| WeaponMaster::of(this).block_take_obj(player, i);
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, i| WeaponMaster::of(this).on_take_obj(player, i);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| WeaponMaster::of(this).on_talk_npc(player, n);
    }
}

impl WeaponMaster {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::WEAPONSMASTER.id();
    }
    pub fn on_attack_npc<'a>(&'a self, player: &'a Player, affectedmob: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if ShieldOfArrav::is_phoenix_gang(player) {
                Functions::say_3(player, affectedmob, &arr!([s("Nope, I'm not going to attack a fellow gang member")])).await;
                return;
            } else {
                player.start_combat(affectedmob);
            }
        })
    }
    pub fn block_attack_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::WEAPONSMASTER.id();
    }
    pub fn block_take_obj(&self, player: &Player, i: &GroundItem) -> bool {
        return (i.get_x() == 107 || i.get_x() == 105) && i.get_y() == 1476 && i.get_id() == ItemId::PHOENIX_CROSSBOW.id();
    }
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, i: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            if (i.get_x() == 107 || i.get_x() == 105) && i.get_y() == 1476 && i.get_id() == ItemId::PHOENIX_CROSSBOW.id() {
                let weapon_master: Npc = Functions::ifnearvisnpc(player, NpcId::WEAPONSMASTER.id(), 20);
                if weapon_master.is_null() {
                    player.get_world().unregister_item(i);
                    Functions::give(player, ItemId::PHOENIX_CROSSBOW.id(), 1);
                    if player.get_cache().has_key(&s("arrav_mission")) && player.get_cache().get_int(&s("arrav_mission")) & 1 == ShieldOfArrav::BLACKARM_MISSION {
                        player.get_cache().set(&s("arrav_gang"), ShieldOfArrav::BLACK_ARM);
                        player.update_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV, 4);
                        player.get_cache().remove(&s("arrav_mission"));
                        player.get_cache().remove(&s("spoken_tramp"));
                    }
                } else if !player.get_cache().has_key(&s("arrav_gang")) || ShieldOfArrav::is_black_arm_gang(player) {
                    Functions::npcsay(player, &weapon_master, &arr!([s("Hey thief!")])).await;
                    weapon_master.set_chasing(player);
                } else if ShieldOfArrav::is_phoenix_gang(player) {
                    Functions::npcsay(player, &weapon_master, &arr!([s("Hey, that's Straven's"), s("He won't like you messing with that")])).await;
                }
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if !player.get_cache().has_key(&s("arrav_gang")) || ShieldOfArrav::is_black_arm_gang(player) {
                Functions::say_3(player, n, &arr!([s("Hello")])).await;
                Functions::npcsay(player, n, &arr!([s("Hey I don't know you"), s("You're not meant to be here")])).await;
                n.set_chasing(player);
            } else if ShieldOfArrav::is_phoenix_gang(player) {
                Functions::npcsay(player, n, &arr!([s("Hello Fellow phoenix"), s("What are you after?")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("I'm after a weapon or two"), s("I'm looking for treasure")])).await;
                if menu == 0 {
                    Functions::npcsay(player, n, &arr!([s("Sure have a look around")])).await;
                } else if menu == 1 {
                    Functions::npcsay(player, n, &arr!([s("We've not got any up here"), s("Go mug someone somewhere"), s("If you want some treasure")])).await;
                }
            }
        })
    }
}
