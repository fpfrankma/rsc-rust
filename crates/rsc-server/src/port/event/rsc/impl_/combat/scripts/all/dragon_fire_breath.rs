// Translated from com.openrsc.server.event.rsc.impl.combat.scripts.all.DragonFireBreath by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DragonFireBreath(DragonFireBreathFields): Obj, "com.openrsc.server.event.rsc.impl.combat.scripts.all.DragonFireBreath" [OnCombatStartScript] {
    }
    methods {
        ON_COMBAT_START_SCRIPT_EXECUTE_SCRIPT: fn(&Obj, &Mob, &Mob) = |this, attacker, victim| DragonFireBreath::of(this).execute_script(attacker, victim);
        ON_COMBAT_START_SCRIPT_SHOULD_EXECUTE: fn(&Obj, &Mob, &Mob) -> bool = |this, attacker, victim| DragonFireBreath::of(this).should_execute(attacker, victim);
    }
}

impl DragonFireBreath {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn execute_script(&self, attacker: &Mob, victim: &Mob) {
        let mut player: Player = null();
        let mut dragon: Npc = null();
        if attacker.is_npc() && victim.is_player() {
            player = victim.cast::<Player>();
            dragon = attacker.cast::<Npc>();
        } else if victim.is_npc() && attacker.is_player() {
            player = attacker.cast::<Player>();
            dragon = victim.cast::<Npc>();
        }
        if attacker.is_npc() || victim.get_id() == NpcId::DRAGON.id() || victim.get_id() == NpcId::KING_BLACK_DRAGON.id() {
            player.player_server_message(MessageType::QUEST, &s("The dragon breathes fire at you"));
            let mut max_hit: i32 = 65;
            let mut fire_damage: i32 = 0;
            if dragon.get_id() == NpcId::BABY_BLUE_DRAGON.id() {
                max_hit = f64::floor(((Functions::get_current_level(&player, Skill::HITS().get().id().unwrap()) * 10) as f64) / 100.0) as i32;
            } else if dragon.get_id() == NpcId::BLUE_DRAGON.id() {
                max_hit = 50;
            } else if dragon.get_id() == NpcId::RED_DRAGON.id() || dragon.get_id() == NpcId::BLACK_DRAGON.id() {
                max_hit = 55;
            }
            let mut reduction: f64 = 1.0;
            if player.get_carried_items().get_equipment().has_equipped(ItemId::ANTI_DRAGON_BREATH_SHIELD.id()) {
                reduction -= 0.8;
                player.player_server_message(MessageType::QUEST, &s("Your shield prevents some of the damage from the flames"));
            }
            if player.get_carried_items().get_equipment().has_equipped(ItemId::DRAGON_SCALE_MAIL.id()) || player.get_carried_items().get_equipment().has_equipped(ItemId::DRAGON_SCALE_MAIL_TOP.id()) {
                reduction -= 0.1;
                player.player_server_message(MessageType::QUEST, &s("Your scale mail prevents some of the damage from the flames"));
            }
            if player.get_carried_items().get_equipment().has_equipped(ItemId::DRAGON_PLATE_MAIL_BODY.id()) {
                reduction -= 0.15;
                player.player_server_message(MessageType::QUEST, &s("Your armour prevents some of the damage from the flames"));
            }
            if player.get_carried_items().get_equipment().has_equipped(ItemId::DRAGON_PLATE_MAIL_TOP.id()) {
                reduction -= 0.15;
                player.player_server_message(MessageType::QUEST, &s("Your armour prevents some of the damage from the flames"));
            }
            if player.get_carried_items().get_equipment().has_equipped(ItemId::DRAGON_KITE_SHIELD.id()) {
                reduction -= 0.6;
                player.player_server_message(MessageType::QUEST, &s("Your kite shield prevents some of the damage from the flames"));
            }
            if player.get_carried_items().get_equipment().has_equipped(ItemId::DEFENSE_CAPE.id()) {
                reduction -= 0.25;
                player.player_server_message(MessageType::QUEST, &s("@blu@Your Defense cape prevents some of the damage from the flames"));
            }
            reduction = (Math::round(reduction * 100.0) as f64) / 100.0;
            max_hit = f64::ceil((max_hit as f64) * reduction) as i32;
            let crit_value: f64 = 0.25;
            if player.is_ranging() && (dragon.get_id() == NpcId::DRAGON.id() || dragon.get_id() == NpcId::KING_BLACK_DRAGON.id()) {
                fire_damage = self.base_dependent_fire_damage(reduction, dragon.get_id(), &player);
            } else if reduction <= crit_value && (Functions::in_array_object_objects(&dragon.get_id().obj(), &arr!([NpcId::DRAGON.id().obj(), NpcId::BLUE_DRAGON.id().obj(), NpcId::RED_DRAGON.id().obj(), NpcId::BLACK_DRAGON.id().obj()])) || victim.get_id() == NpcId::KING_BLACK_DRAGON.id()) {
                fire_damage = self.base_dependent_fire_damage(reduction, dragon.get_id(), &player);
            } else if dragon.get_id() == NpcId::BABY_BLUE_DRAGON.id() {
                if reduction <= crit_value {
                    if Math::random() < reduction {
                        max_hit = DataConversions::random(1, max_hit);
                    } else {
                        max_hit = 0;
                    }
                }
                fire_damage = max_hit;
            } else {
                fire_damage = i32::min(Functions::get_current_level(&player, Skill::HITS().get().id().unwrap()), DataConversions::random(0, max_hit));
            }
            if fire_damage >= 25 || fire_damage >= 20 && Functions::get_max_level(&player, Skill::HITS().get().id().unwrap()) * 2 / 5 < 25 {
                player.message(&s("You are fried"));
            }
            player.damage(fire_damage);
            if dragon.get_id() == NpcId::KING_BLACK_DRAGON.id() && (player.is_ranging() || attacker.is_player()) {
                let new_level: i32 = Functions::get_current_level(&player, Skill::RANGED().get().id().unwrap()) - Formulae::get_levels_to_reduce_attack_kbd(&player);
                player.get_skills().set_level_4(Skill::RANGED().get().id().unwrap(), new_level, true, false);
            }
        }
    }
    pub fn base_dependent_fire_damage(&self, reduction: f64, npc_id: i32, player: &Player) -> i32 {
        let mut percentage: i32 = 0;
        if reduction == 1.0 {
            percentage = 20;
        } else if npc_id == NpcId::DRAGON.id() {
            percentage = 8 + ((10.0 * reduction) as i32);
        } else if npc_id == NpcId::KING_BLACK_DRAGON.id() {
            percentage = 3 + ((5.0 * reduction) as i32);
        } else if npc_id == NpcId::BLACK_DRAGON.id() {
            percentage = 8 + ((10.0 * reduction) as i32);
        } else if npc_id == NpcId::RED_DRAGON.id() {
            percentage = 2 + ((5.0 * reduction) as i32);
        } else if npc_id == NpcId::BLUE_DRAGON.id() {
            percentage = 4 + ((5.0 * reduction) as i32);
        } else {
            percentage = 0;
        }
        return f64::floor(((Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) * percentage) as f64) / 100.0) as i32;
    }
    pub fn should_execute(&self, attacker: &Mob, victim: &Mob) -> bool {
        let mut dragon: Npc = null();
        if attacker.is_npc() && victim.is_player() {
            dragon = attacker.cast::<Npc>();
        } else if victim.is_npc() && attacker.is_player() {
            dragon = victim.cast::<Npc>();
        }
        if dragon.is_null() {
            return false;
        }
        return dragon.get_def().get_name().to_lower_case().contains(&s("dragon")) || dragon.get_id() == NpcId::DRAGON.id();
    }
}
