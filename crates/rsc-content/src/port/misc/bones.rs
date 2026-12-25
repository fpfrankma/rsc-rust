// Translated from com.openrsc.server.plugins.authentic.misc.Bones by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Bones(BonesFields): Obj, "com.openrsc.server.plugins.authentic.misc.Bones" [OpInvTrigger, UseInvTrigger] {
    }
    methods {
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| Bones::of(this).block_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| Bones::of(this).on_op_inv(player, inv_index, item, command);
        USE_INV_TRIGGER_ON_USE_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()> = |this, player, inv_index, item1, item2| Bones::of(this).on_use_inv(player, inv_index, item1, item2);
        USE_INV_TRIGGER_BLOCK_USE_INV: fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool = |this, player, inv_index, item1, item2| Bones::of(this).block_use_inv(player, inv_index, item1, item2);
    }
}

impl Bones {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return command.equals_ignore_case(&s("bury")) && item.get_catalog_id() != ItemId::RASHILIYA_CORPSE.id();
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::RASHILIYA_CORPSE.id() {
                return;
            }
            if command.equals_ignore_case(&s("bury")) {
                if item.get_noted() {
                    player.message(&s("You can't bury noted bones"));
                    return;
                }
                let mut bury_amount: i32 = 1;
                Functions::startbatch(bury_amount);
                self.bury_bones(player, item).await;
            }
        })
    }
    pub fn bury_bones<'a>(&'a self, player: &'a Player, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let to_remove: Item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(item.get_catalog_id(), &Optional::of(&Some(false))));
            if to_remove.is_null() {
                return;
            }
            player.player_server_message(MessageType::QUEST, &s("you dig a hole in the ground"));
            Functions::delay().await;
            player.player_server_message(MessageType::QUEST, &s("You bury the bones"));
            if player.get_carried_items().remove(&to_remove) != -1 {
                self.give_bones_experience(player, item);
            }
            if SkillCapes::should_activate(player, ItemId::PRAYER_CAPE) {
                self.prayer_cape(player, item);
            }
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                self.bury_bones(player, item).await;
            }
        })
    }
    pub fn give_bones_experience(&self, player: &Player, item: &Item) {
        self.give_bones_experience_3(player, item, false);
    }
    pub fn give_bones_experience_3(&self, player: &Player, item: &Item, bonecrusher: bool) {
        let mut prayer_skill_ids: Array<i32> = null();
        prayer_skill_ids = arr!([Skill::PRAYER().get().id().unwrap()]);
        let factor: i32 = 2;
        let mut skill_xp: i32 = 0;
        match ItemId::get_by_id(Some(item.get_catalog_id())).checked() {
            ItemId::BONES => {
                skill_xp = 2 * 15;
            }
            ItemId::BAT_BONES => {
                skill_xp = 2 * 18;
            }
            ItemId::BIG_BONES => {
                skill_xp = 2 * 50;
            }
            ItemId::DRAGON_BONES => {
                skill_xp = 2 * 240;
            }
            _ => {
                player.message(&s("Nothing interesting happens"));
            }
        }
        if skill_xp > 0 {
            for pray_skill_id in prayer_skill_ids.each() {
                let mut xp_to_give: i32 = skill_xp / factor;
                if bonecrusher {
                    xp_to_give /= 2;
                }
                player.inc_exp(pray_skill_id, xp_to_give, true);
            }
        }
    }
    pub fn prayer_cape(&self, player: &Player, bone: &Item) {
        let current_prayer_level: i32 = player.get_skills().get_level(Skill::PRAYER().get().id().unwrap());
        let max_prayer_level: i32 = player.get_skills().get_max_stat(Skill::PRAYER().get().id().unwrap());
        if current_prayer_level >= max_prayer_level {
            return;
        }
        let mut points_to_restore: i32 = 0;
        match ItemId::get_by_id(Some(bone.get_catalog_id())).checked() {
            ItemId::BONES | ItemId::BAT_BONES => {
                points_to_restore = 1;
            }
            ItemId::BIG_BONES => {
                points_to_restore = 2;
            }
            ItemId::DRAGON_BONES => {
                points_to_restore = 4;
            }
            _ => {}
        }
        if points_to_restore > 0 {
            Functions::mes(&arr!([cat!("@yel@Your prayer cape activates, restoring ", points_to_restore, " prayer points!")]));
            let mut new_prayer: i32 = current_prayer_level + points_to_restore;
            if new_prayer > max_prayer_level {
                new_prayer = max_prayer_level;
            }
            player.get_skills().set_level_3(Skill::PRAYER().get().id().unwrap(), new_prayer, true);
        }
    }
    pub fn on_use_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item1: &'a Item, item2: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let mut bones: Item = null();
            if item1.get_catalog_id() == ItemId::BONECRUSHER.id() {
                bones = item2.clone();
            } else {
                bones = item1.clone();
            }
            Functions::mes(&arr!([s("You place the bones into the bonecrusher")]));
            RuneScript::remove(bones.get_catalog_id(), 1);
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("The gods are angered by your sacrilege")]));
            self.give_bones_experience_3(player, &bones, true);
        })
    }
    pub fn block_use_inv(&self, player: &Player, inv_index: Option<i32>, item1: &Item, item2: &Item) -> bool {
        if item1.get_catalog_id() == ItemId::BONECRUSHER.id() {
            return item2.get_catalog_id() == ItemId::BONES.id() || item2.get_catalog_id() == ItemId::BAT_BONES.id() || item2.get_catalog_id() == ItemId::BIG_BONES.id() || item2.get_catalog_id() == ItemId::DRAGON_BONES.id();
        } else if item2.get_catalog_id() == ItemId::BONECRUSHER.id() {
            return item1.get_catalog_id() == ItemId::BONES.id() || item1.get_catalog_id() == ItemId::BAT_BONES.id() || item1.get_catalog_id() == ItemId::BIG_BONES.id() || item1.get_catalog_id() == ItemId::DRAGON_BONES.id();
        }
        return false;
    }
}
