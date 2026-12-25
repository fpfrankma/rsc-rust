// Translated from com.openrsc.server.plugins.authentic.quests.members.legendsquest.mechanism.LegendsQuestMapJungle by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LegendsQuestMapJungle(LegendsQuestMapJungleFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.mechanism.LegendsQuestMapJungle" [OpInvTrigger] {
    }
    methods {
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| LegendsQuestMapJungle::of(this).on_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| LegendsQuestMapJungle::of(this).block_op_inv(player, inv_index, item, command);
    }
}

impl LegendsQuestMapJungle {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn jungle_west_area(&self, player: &Player) -> bool {
        return player.get_location().in_bounds(432, 872, 477, 909);
    }
    pub fn jungle_middle_area(&self, player: &Player) -> bool {
        return player.get_location().in_bounds(384, 874, 431, 909);
    }
    pub fn jungle_east_area(&self, player: &Player) -> bool {
        return player.get_location().in_bounds(338, 875, 383, 909);
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::RADIMUS_SCROLLS_COMPLETE.id() {
                player.message(&s("The map of Kharazi Jungle is complete, Sir Radimus will be pleased."));
                let menu: i32 = Functions::multi(player, &arr!([s("Read Mission Briefing"), s("Close")])).await;
                if menu == 0 {
                    self.mission_breifing(player);
                } else if menu == 1 {
                    player.message(&s("You put the scrolls away."));
                }
            } else if item.get_catalog_id() == ItemId::RADIMUS_SCROLLS.id() {
                let mut can_map: bool = true;
                player.message(&s("You open and start to read the scrolls that Radimus gave you."));
                let menu: i32 = Functions::multi(player, &arr!([s("Read Mission Briefing"), s("Start Mapping Kharazi Jungle.")])).await;
                if menu == 0 {
                    self.mission_breifing(player);
                } else if menu == 1 {
                    if !self.jungle_west_area(player) && !self.jungle_middle_area(player) && !self.jungle_east_area(player) {
                        let rnd: i32 = DataConversions::random(0, 1);
                        if rnd == 0 {
                            Functions::mes(&arr!([s("You're not even in the Kharazi Jungle yet.")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("You need to get to the Southern end of Karamja ")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("before you can start mapping.")]));
                            Functions::delay_1(2).await;
                        } else {
                            Functions::mes(&arr!([s("You prepare to start mapping this area...")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("This doesn't look like the Kharazi Jungle! ")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("You need to go to the very southern end of the Island of Karamja !")]));
                            Functions::delay_1(2).await;
                        }
                        return;
                    }
                    Functions::mes(&arr!([s("You prepare to start mapping this area...")]));
                    Functions::delay_1(3).await;
                    if player.get_cache().has_key(&s("JUNGLE_EAST")) && self.jungle_east_area(player) {
                        Functions::mes(&arr!([s("You have already completed this part of the map.")]));
                        Functions::delay_1(2).await;
                        self.check_map_complete(player).await;
                        return;
                    }
                    if player.get_cache().has_key(&s("JUNGLE_MIDDLE")) && self.jungle_middle_area(player) {
                        Functions::mes(&arr!([s("You have already completed this part of the map.")]));
                        Functions::delay_1(2).await;
                        self.check_map_complete(player).await;
                        return;
                    }
                    if player.get_cache().has_key(&s("JUNGLE_WEST")) && self.jungle_west_area(player) {
                        Functions::mes(&arr!([s("You have already completed this part of the map.")]));
                        Functions::delay_1(2).await;
                        self.check_map_complete(player).await;
                        return;
                    }
                    if !player.get_carried_items().has_catalog_id_2(ItemId::PAPYRUS.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::A_LUMP_OF_CHARCOAL.id(), &Optional::of(&Some(false))) {
                        Functions::mes(&arr!([s("You'll need some papyrus and charcoal to complete this map.")]));
                        Functions::delay_1(2).await;
                        can_map = false;
                    } else if player.get_carried_items().has_catalog_id_2(ItemId::PAPYRUS.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::A_LUMP_OF_CHARCOAL.id(), &Optional::of(&Some(false))) {
                        Functions::mes(&arr!([s("You'll need some charcoal to complete this map.")]));
                        Functions::delay_1(2).await;
                        can_map = false;
                    } else if !player.get_carried_items().has_catalog_id_2(ItemId::PAPYRUS.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::A_LUMP_OF_CHARCOAL.id(), &Optional::of(&Some(false))) {
                        Functions::mes(&arr!([s("You'll need some additional Papyrus to complete this map.")]));
                        Functions::delay_1(2).await;
                        can_map = false;
                    }
                    if Functions::get_current_level(player, Skill::CRAFTING().get().id().unwrap()) < 50 {
                        player.message(&s("You need a crafting level of 50 to perform this task."));
                        return;
                    }
                    if can_map {
                        self.map_area(player).await;
                    }
                }
            }
        })
    }
    pub fn mission_breifing(&self, player: &Player) {
        ActionSender::send_box(player, &s("* Legends Guild Quest * % % % %1 : Map the Kharazi Jungle (Southern end of Karamja), there are three main areas that need to be mapped.% %2 : Try to meet up with the local friendly natives, some are not so friendly so be careful.% %3 : See if you can get a trophy or native jungle item from the natives to display in the Legends Guild. You may be given a task or test to earn this.% % %* Note - You may need to get help from other people near the jungle, for example, the local woodsmen may have some knowledge of the Jungle area."), true);
    }
    pub fn check_map_complete<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            if !player.get_cache().has_key(&s("JUNGLE_EAST")) {
                Functions::mes(&arr!([s("@red@You have yet to map the eastern part of the Kharazi Jungle")]));
                Functions::delay_1(2).await;
            } else {
                Functions::mes(&arr!([s("@gre@Eastern area of the Kharazi Jungle - *** Completed ***")]));
                Functions::delay_1(2).await;
            }
            if !player.get_cache().has_key(&s("JUNGLE_MIDDLE")) {
                Functions::mes(&arr!([s("@red@You have yet to map the mid - part of the Kharazi Jungle.")]));
                Functions::delay_1(2).await;
            } else {
                Functions::mes(&arr!([s("@gre@Middle area of the Kharazi Jungle- *** Completed ***")]));
                Functions::delay_1(2).await;
            }
            if !player.get_cache().has_key(&s("JUNGLE_WEST")) {
                Functions::mes(&arr!([s("@red@You have yet to map the Western part of the Kharazi Jungle.")]));
                Functions::delay_1(2).await;
            } else {
                Functions::mes(&arr!([s("@gre@Western part of the Kharazi Jungle- *** Completed ***")]));
                Functions::delay_1(2).await;
            }
        })
    }
    pub fn map_area<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let random: i32 = DataConversions::random(0, 100);
            if random <= 29 {
                player.get_carried_items().remove(&Item::new(ItemId::PAPYRUS.id()));
                Functions::mes(&arr!([s("You neatly add a new section to your map.")]));
                Functions::delay_1(2).await;
                if self.jungle_west_area(player) {
                    if !player.get_cache().has_key(&s("JUNGLE_WEST")) {
                        player.get_cache().store(&s("JUNGLE_WEST"), Some(true));
                    }
                }
                if self.jungle_middle_area(player) {
                    if !player.get_cache().has_key(&s("JUNGLE_MIDDLE")) {
                        player.get_cache().store(&s("JUNGLE_MIDDLE"), Some(true));
                    }
                }
                if self.jungle_east_area(player) {
                    if !player.get_cache().has_key(&s("JUNGLE_EAST")) {
                        player.get_cache().store(&s("JUNGLE_EAST"), Some(true));
                    }
                }
                if player.get_cache().has_key(&s("JUNGLE_EAST")) && player.get_cache().has_key(&s("JUNGLE_MIDDLE")) && player.get_cache().has_key(&s("JUNGLE_WEST")) {
                    Functions::mes(&arr!([s("Well done !")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("You have completed mapping the Kharazai jungle on the southern end of Karamja,")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("Grand Vizier Erkle will be pleased.")]));
                    Functions::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(ItemId::RADIMUS_SCROLLS.id()));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::RADIMUS_SCROLLS_COMPLETE.id()));
                    self.check_map_complete(player).await;
                    player.get_cache().remove(&s("JUNGLE_EAST"));
                    player.get_cache().remove(&s("JUNGLE_MIDDLE"));
                    player.get_cache().remove(&s("JUNGLE_WEST"));
                } else {
                    Functions::mes(&arr!([s("You still have some sections of the map to complete.")]));
                    Functions::delay_1(3).await;
                    self.check_map_complete(player).await;
                }
            } else if random <= 50 {
                player.message(&s("You fall over, landing on your charcoal and papyrus, destroying them both."));
                player.get_carried_items().remove(&Item::new(ItemId::PAPYRUS.id()));
                player.get_carried_items().remove(&Item::new(ItemId::A_LUMP_OF_CHARCOAL.id()));
            } else if random <= 70 {
                player.message(&s("You make a mess of the map, the paper is totally ruined."));
                player.get_carried_items().remove(&Item::new(ItemId::PAPYRUS.id()));
            } else if random <= 90 {
                player.message(&s("You snap your stick of charcoal."));
                player.get_carried_items().remove(&Item::new(ItemId::A_LUMP_OF_CHARCOAL.id()));
            } else if random <= 100 {
                player.message(&s("You make a mess of the map, but are able to rescue the paper."));
            }
        })
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return item.get_catalog_id() == ItemId::RADIMUS_SCROLLS.id() || item.get_catalog_id() == ItemId::RADIMUS_SCROLLS_COMPLETE.id();
    }
}
