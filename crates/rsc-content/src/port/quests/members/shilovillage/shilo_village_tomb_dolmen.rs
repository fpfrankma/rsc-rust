// Translated from com.openrsc.server.plugins.authentic.quests.members.shilovillage.ShiloVillageTombDolmen by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ShiloVillageTombDolmen(ShiloVillageTombDolmenFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.shilovillage.ShiloVillageTombDolmen" [QuestInterface, OpLocTrigger, UseLocTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| ShiloVillageTombDolmen::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| ShiloVillageTombDolmen::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| ShiloVillageTombDolmen::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| ShiloVillageTombDolmen::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| ShiloVillageTombDolmen::of(this).handle_reward(player);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| ShiloVillageTombDolmen::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| ShiloVillageTombDolmen::of(this).on_op_loc(player, obj, command);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| ShiloVillageTombDolmen::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| ShiloVillageTombDolmen::of(this).on_use_loc(player, obj, item);
    }
}

impl ShiloVillageTombDolmen {
    pub const TOMB_DOLMEN: i32 = 689;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::SHILO_VILLAGE;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Shilo village (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::SHILO_VILLAGE().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_cache().has_key(&s("obtained_shilo_info")) {
                player.get_cache().remove(&s("obtained_shilo_info"));
            }
            if player.get_cache().has_key(&s("coins_shilo_cave")) {
                player.get_cache().remove(&s("coins_shilo_cave"));
            }
            if player.get_cache().has_key(&s("can_chisel_bone")) {
                player.get_cache().remove(&s("can_chisel_bone"));
            }
            if player.get_cache().has_key(&s("tomb_door_shilo")) {
                player.get_cache().remove(&s("tomb_door_shilo"));
            }
            if player.get_cache().has_key(&s("SV_DIG_LIT")) {
                player.get_cache().remove(&s("SV_DIG_LIT"));
            }
            if player.get_cache().has_key(&s("SV_DIG_ROPE")) {
                player.get_cache().remove(&s("SV_DIG_ROPE"));
            }
            if player.get_cache().has_key(&s("SV_DIG_BUMP")) {
                player.get_cache().remove(&s("SV_DIG_BUMP"));
            }
            if player.get_cache().has_key(&s("dolmen_zombie")) {
                player.get_cache().remove(&s("dolmen_zombie"));
            }
            if player.get_cache().has_key(&s("dolmen_skeleton")) {
                player.get_cache().remove(&s("dolmen_skeleton"));
            }
            if player.get_cache().has_key(&s("dolmen_ghost")) {
                player.get_cache().remove(&s("dolmen_ghost"));
            }
            player.message(&s("Well Done!"));
            player.message(&s("You have completed the Shilo Village Quest."));
            player.message(&s("You gain some experience in crafting."));
            let reward: QuestReward = Quest::SHILO_VILLAGE().get().reward();
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == ShiloVillageTombDolmen::TOMB_DOLMEN;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == ShiloVillageTombDolmen::TOMB_DOLMEN {
                if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == -1 {
                    player.message(&s("You find nothing on the Dolmen."));
                    return;
                }
                if command.equals_ignore_case(&s("Look")) {
                    Functions::mes(&arr!([s("The Dolmen is intricately decorated with the family")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("symbol of two crossed palm trees .")]));
                    Functions::delay_1(3).await;
                    if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == 8 {
                        player.message(&s("There is nothing on the Dolmen."));
                        return;
                    }
                    if player.get_carried_items().has_catalog_id_2(ItemId::SWORD_POMMEL.id(), &Optional::<Option<bool>>::empty()) && player.get_carried_items().has_catalog_id_2(ItemId::LOCATING_CRYSTAL.id(), &Optional::<Option<bool>>::empty()) {
                        player.message(&s("There is nothing on the Dolmen."));
                    } else if player.get_carried_items().has_catalog_id_2(ItemId::SWORD_POMMEL.id(), &Optional::<Option<bool>>::empty()) || player.get_carried_items().has_catalog_id_2(ItemId::LOCATING_CRYSTAL.id(), &Optional::<Option<bool>>::empty()) {
                        player.message(&s("You can see an item on the Dolmen"));
                    } else {
                        player.message(&s("You can see that there are some items on the Dolmen."));
                    }
                } else if command.equals_ignore_case(&s("Search")) {
                    Functions::mes(&arr!([s("The Dolmen is intricately decorated with the symbol of")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("two crossed palm trees. It might be the family crest?")]));
                    Functions::delay_1(3).await;
                    if player.get_carried_items().has_catalog_id_2(ItemId::SWORD_POMMEL.id(), &Optional::<Option<bool>>::empty()) && player.get_carried_items().has_catalog_id_2(ItemId::LOCATING_CRYSTAL.id(), &Optional::<Option<bool>>::empty()) {
                        Functions::mes(&arr!([s("There is nothing on the Dolmen.")]));
                        Functions::delay_1(3).await;
                    } else if player.get_carried_items().has_catalog_id_2(ItemId::SWORD_POMMEL.id(), &Optional::<Option<bool>>::empty()) || player.get_carried_items().has_catalog_id_2(ItemId::LOCATING_CRYSTAL.id(), &Optional::<Option<bool>>::empty()) {
                        Functions::mes(&arr!([s("You can see an item on the Dolmen")]));
                        Functions::delay_1(3).await;
                    } else {
                        Functions::mes(&arr!([s("You can see that there are some items on the Dolmen.")]));
                        Functions::delay_1(3).await;
                    }
                    if !player.get_carried_items().has_catalog_id_2(ItemId::SWORD_POMMEL.id(), &Optional::<Option<bool>>::empty()) && !player.get_carried_items().has_catalog_id_2(ItemId::BONE_BEADS.id(), &Optional::<Option<bool>>::empty()) {
                        Functions::mes(&arr!([s("You find a rusty sword with an ivory pommel.")]));
                        Functions::delay_1(3).await;
                        player.message(&s("You take the pommel and place it into your inventory."));
                        Functions::give(player, ItemId::SWORD_POMMEL.id(), 1);
                        Functions::delay().await;
                    }
                    if !player.get_carried_items().has_catalog_id_2(ItemId::LOCATING_CRYSTAL.id(), &Optional::<Option<bool>>::empty()) {
                        Functions::mes(&arr!([s("You find a Crystal Sphere ")]));
                        Functions::delay_1(3).await;
                        Functions::give(player, ItemId::LOCATING_CRYSTAL.id(), 1);
                    }
                    Functions::mes(&arr!([s("You find some writing on the dolmen,")]));
                    Functions::delay_1(3).await;
                    if !player.get_carried_items().has_catalog_id_2(ItemId::BERVIRIUS_TOMB_NOTES.id(), &Optional::<Option<bool>>::empty()) && player.get_cache().has_key(&s("dropped_writing")) {
                        Functions::mes(&arr!([s("You would need some Papyrus and Charcoal")]));
                        Functions::delay_1(3).await;
                        player.message(&s("to take more notes from this Dolmen!"));
                    } else if !player.get_carried_items().has_catalog_id_2(ItemId::BERVIRIUS_TOMB_NOTES.id(), &Optional::<Option<bool>>::empty()) && !player.get_cache().has_key(&s("dropped_writing")) {
                        Functions::mes(&arr!([s("you grab some nearby scraps of delicate paper together ")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("and copy the text as best you can and collect")]));
                        Functions::delay_1(3).await;
                        player.message(&s("them together as a scroll"));
                        Functions::give(player, ItemId::BERVIRIUS_TOMB_NOTES.id(), 1);
                    }
                }
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == ShiloVillageTombDolmen::TOMB_DOLMEN;
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == ShiloVillageTombDolmen::TOMB_DOLMEN {
                match ItemId::get_by_id(Some(item.get_catalog_id())).checked() {
                    ItemId::PAPYRUS => {
                        if player.get_carried_items().has_catalog_id_2(ItemId::BERVIRIUS_TOMB_NOTES.id(), &Optional::of(&Some(false))) {
                            player.message(&s("You already have Bervirius Tomb Notes in your inventory."));
                        } else {
                            Functions::mes(&arr!([s("You try to take some new notes on the delicate papyrus.")]));
                            Functions::delay_1(3).await;
                            if !player.get_carried_items().has_catalog_id_2(ItemId::A_LUMP_OF_CHARCOAL.id(), &Optional::of(&Some(false))) {
                                player.message(&s("You need some charcoal to make notes."));
                                return;
                            }
                            Functions::mes(&arr!([s("You use the charcoal and the Papyrus to make some new notes.")]));
                            Functions::delay_1(3).await;
                            player.message(&s("You collect the notes together as a scroll."));
                            player.get_carried_items().remove(&Item::new(ItemId::PAPYRUS.id()));
                            player.get_carried_items().remove(&Item::new(ItemId::A_LUMP_OF_CHARCOAL.id()));
                            Functions::give(player, ItemId::BERVIRIUS_TOMB_NOTES.id(), 1);
                        }
                    }
                    ItemId::RASHILIYA_CORPSE => {
                        if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == 8 {
                            player.message(&s("You carefully place Rashiliyia's remains on the Dolmen."));
                            Functions::delay_1(2).await;
                            player.message(&s("You feel a strange vibration in the air."));
                            let rash: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::RASHILIYIA.id(), player.get_x(), player.get_y(), TimeUnit::SECONDS.to_millis(60) as i32);
                            if !rash.is_null() {
                                rash.teleport(rash.get_x() + 1, rash.get_y());
                                Functions::npcsay(player, &rash, &arr!([s("You have my gratitude for releasing my spirit."), s("I have suffered a vengeful and evil existence."), s("I was tricked by Zamorak. He returned my son to me as an undead Creature."), s("My hatred and bitterness corrupted me."), s("I tried too destroy all life...now I am released."), s("And am grateful to contemplate eternal rest...")])).await;
                                Functions::mes(&arr!([s("Without warning the spirit of Rashiliyia disapears.")]));
                                Functions::delay_1(3).await;
                                rash.remove();
                            }
                            player.get_carried_items().remove(&Item::new(ItemId::RASHILIYA_CORPSE.id()));
                            player.send_quest_complete(ServerConstantsQuests::SHILO_VILLAGE).await;
                        }
                    }
                    _ => {
                        player.message(&s("Nothing interesting happens"));
                    }
                }
            }
        })
    }
}
