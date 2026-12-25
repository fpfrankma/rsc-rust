// Translated from com.openrsc.server.plugins.authentic.quests.members.digsite.DigsiteDigAreas by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DigsiteDigAreas(DigsiteDigAreasFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.digsite.DigsiteDigAreas" [OpLocTrigger, UseLocTrigger, OpInvTrigger] {
        training_area_items: Array<i32>,
        digsite_level1_items: Array<i32>,
        digsite_level2_items: Array<i32>,
        digsite_level3_items: Array<i32>,
    }
    methods {
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| DigsiteDigAreas::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| DigsiteDigAreas::of(this).on_use_loc(player, obj, item);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| DigsiteDigAreas::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| DigsiteDigAreas::of(this).on_op_loc(player, obj, command);
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| DigsiteDigAreas::of(this).block_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| DigsiteDigAreas::of(this).on_op_inv(player, inv_index, item, command);
    }
}

impl DigsiteDigAreas {
    #[allow(non_snake_case)]
    pub fn SOIL() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([1065, 1066, 1067]))
    }
    #[allow(non_snake_case)]
    pub fn ROCK() -> &'static Field<i32> {
        static_field!(i32 = 1059)
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().training_area_items.set(arr!([ItemId::NOTHING.id(), ItemId::NOTHING_INTEREST.id(), ItemId::VASE.id(), ItemId::BROKEN_ARROW.id(), ItemId::COINS.id(), ItemId::CRACKED_ROCK_SAMPLE.id(), ItemId::A_LUMP_OF_CHARCOAL.id()]));
        self.f().digsite_level1_items.set(arr!([ItemId::NOTHING.id(), ItemId::BONES.id(), ItemId::OPAL.id(), ItemId::OLD_BOOT.id(), ItemId::OLD_TOOTH.id(), ItemId::BROKEN_GLASS.id(), ItemId::COPPER_ORE.id(), ItemId::ROTTEN_APPLES.id(), ItemId::BUTTONS.id(), ItemId::RUSTY_SWORD.id(), ItemId::VASE.id()]));
        self.f().digsite_level2_items.set(arr!([ItemId::NOTHING.id(), ItemId::BONES.id(), ItemId::PURPLEDYE.id(), ItemId::POT.id(), ItemId::CLAY.id(), ItemId::BROKEN_GLASS_DIGSITE_LVL_2.id(), ItemId::RATS_TAIL.id(), ItemId::BROKEN_STAFF.id(), ItemId::DAMAGED_ARMOUR_2.id(), ItemId::JUG.id(), ItemId::OLD_BOOT.id()]));
        self.f().digsite_level3_items.set(arr!([ItemId::NOTHING.id(), ItemId::BONES.id(), ItemId::DAMAGED_ARMOUR_1.id(), ItemId::BROKEN_STAFF.id(), ItemId::TALISMAN_OF_ZAROS.id(), ItemId::BROKEN_ARROW.id(), ItemId::BRONZE_SPEAR.id(), ItemId::PIE_DISH.id(), ItemId::BUTTONS.id(), ItemId::OLD_TOOTH.id(), ItemId::COINS.id(), ItemId::NEEDLE.id(), ItemId::CLAY.id(), ItemId::IRON_THROWING_KNIFE.id(), ItemId::MEDIUM_BLACK_HELMET.id(), ItemId::CERAMIC_REMAINS.id(), ItemId::BELT_BUCKLE.id(), ItemId::OLD_BOOT.id(), ItemId::PURPLEDYE.id()]));
    }
    pub fn get_level3_digsite(player: &Player) -> bool {
        return player.get_location().in_bounds(10, 495, 14, 499) || player.get_location().in_bounds(23, 518, 28, 524);
    }
    pub fn do_digsite_item_messages(player: &Player, item: i32) {
        if item == ItemId::NOTHING.id() {
            player.message(&s("You find nothing"));
        } else if item == ItemId::NOTHING_INTEREST.id() {
            player.message(&s("You find nothing of interest"));
        } else if item == ItemId::BONES.id() {
            player.message(&s("You find some bones"));
        } else if item == ItemId::PURPLEDYE.id() {
            player.message(&s("You find some purple dye"));
        } else if item == ItemId::POT.id() {
            player.message(&s("You find an old pot"));
        } else if item == ItemId::CLAY.id() {
            player.message(&s("You find some clay"));
        } else if item == ItemId::BROKEN_GLASS.id() || item == ItemId::BROKEN_GLASS_DIGSITE_LVL_2.id() {
            player.message(&s("You find some broken glass"));
        } else if item == ItemId::RATS_TAIL.id() {
            player.message(&s("You find a rat's tail"));
        } else if item == ItemId::BROKEN_STAFF.id() {
            player.message(&s("You find a broken staff"));
        } else if item == ItemId::DAMAGED_ARMOUR_1.id() || item == ItemId::DAMAGED_ARMOUR_2.id() {
            player.message(&s("You find some old armour"));
        } else if item == ItemId::JUG.id() {
            player.message(&s("You find an old jug"));
        } else if item == ItemId::OLD_BOOT.id() {
            player.message(&s("You find an old boot"));
        } else if item == ItemId::VASE.id() {
            player.message(&s("You find an old vase"));
        } else if item == ItemId::COINS.id() {
            if DigsiteDigAreas::get_level3_digsite(player) {
                player.message(&s("You find some coins"));
            } else {
                player.message(&s("You find a coin"));
            }
        } else if item == ItemId::CRACKED_ROCK_SAMPLE.id() {
            player.message(&s("You find a broken rock sample"));
        } else if item == ItemId::A_LUMP_OF_CHARCOAL.id() {
            player.message(&s("You find some charcoal"));
        } else if item == ItemId::BROKEN_ARROW.id() {
            player.message(&s("You find a broken arrow"));
        } else if item == ItemId::OPAL.id() {
            player.message(&s("You find an opal"));
        } else if item == ItemId::OLD_TOOTH.id() {
            player.message(&s("You find an old tooth"));
        } else if item == ItemId::COPPER_ORE.id() {
            player.message(&s("You find some copper ore"));
        } else if item == ItemId::ROTTEN_APPLES.id() {
            player.message(&s("You find a rotten apple"));
        } else if item == ItemId::BUTTONS.id() {
            player.message(&s("You find some buttons"));
        } else if item == ItemId::RUSTY_SWORD.id() {
            player.message(&s("You find a rusty sword"));
        } else if item == ItemId::TALISMAN_OF_ZAROS.id() {
            player.message(&s("You find a strange talisman"));
        } else if item == ItemId::BRONZE_SPEAR.id() {
            player.message(&s("You find a bronze spear"));
        } else if item == ItemId::PIE_DISH.id() {
            player.message(&s("You find a pie dish"));
        } else if item == ItemId::NEEDLE.id() {
            player.message(&s("You find a needle"));
        } else if item == ItemId::IRON_THROWING_KNIFE.id() {
            player.message(&s("You find a throwing knife"));
        } else if item == ItemId::MEDIUM_BLACK_HELMET.id() {
            player.message(&s("You find an black helmet"));
        } else if item == ItemId::CERAMIC_REMAINS.id() {
            player.message(&s("You find some old pottery"));
        } else if item == ItemId::BELT_BUCKLE.id() {
            player.message(&s("You find a belt buckle"));
        } else if item == ItemId::IRON_DAGGER.id() {
            player.message(&s("You find a dagger"));
        }
    }
    pub fn get_training_areas(&self, player: &Player) -> bool {
        return player.get_location().in_bounds(13, 526, 17, 529) || player.get_location().in_bounds(24, 526, 27, 529);
    }
    pub fn get_level2_digsite(&self, player: &Player) -> bool {
        return player.get_location().in_bounds(24, 514, 26, 516) || player.get_location().in_bounds(14, 506, 15, 509) || player.get_location().in_bounds(20, 505, 27, 509);
    }
    pub fn get_level1_digsite(&self, player: &Player) -> bool {
        return player.get_location().in_bounds(19, 516, 21, 526) || player.get_location().in_bounds(13, 516, 17, 524);
    }
    pub fn get_digsite(&self, player: &Player) -> bool {
        return player.get_location().in_bounds(5, 492, 42, 545);
    }
    pub fn do_spade<'a>(&'a self, player: &'a Player, item: &'a Item, obj: &'a GameObject) -> Later<'a, ()> {
        Box::pin(async move {
            let workman_check: Npc = Functions::ifnearvisnpc(player, NpcId::WORKMAN.id(), 15);
            if !workman_check.is_null() {
                let workman: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::WORKMAN.id(), player.get_x(), player.get_y(), 30000);
                if item.get_catalog_id() == ItemId::SPADE.id() && !item.get_def(&player.get_world()).get_command().is_null() && item.get_def(&player.get_world()).get_command().at(0).equals_ignore_case(&s("Dig")) && obj.is_null() {
                    if !workman.is_null() {
                        Functions::npcsay(player, &workman, &arr!([s("Oi! what do you think you are doing ?")])).await;
                        Functions::npc_walk_from_player(player, &workman);
                        Functions::npcsay(player, &workman, &arr!([s("Don't you realize there are fragile specimens around here ?")])).await;
                        workman.remove();
                    }
                } else if item.get_catalog_id() == ItemId::SPADE.id() && Functions::in_array(obj.get_id(), &DigsiteDigAreas::SOIL().get()) && !obj.is_null() {
                    if !workman.is_null() {
                        Functions::npcsay(player, &workman, &arr!([s("Oi! dont use that spade!")])).await;
                        Functions::npc_walk_from_player(player, &workman);
                        Functions::npcsay(player, &workman, &arr!([s("What are you trying to do, destroy everything of value ?")])).await;
                        workman.remove();
                    }
                }
            }
        })
    }
    pub fn rock_pick_on_site<'a>(&'a self, player: &'a Player, item: &'a Item, obj: &'a GameObject) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::ROCK_PICK.id() && Functions::in_array(obj.get_id(), &DigsiteDigAreas::SOIL().get()) {
                if !self.get_level2_digsite(player) {
                    let workman: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::WORKMAN.id(), player.get_x(), player.get_y(), 30000);
                    if !workman.is_null() {
                        Functions::npcsay(player, &workman, &arr!([s("No no, rockpicks should only be used")])).await;
                        Functions::npc_walk_from_player(player, &workman);
                        Functions::npcsay(player, &workman, &arr!([s("To dig in a level 2 site...")])).await;
                        workman.remove();
                    }
                    return;
                }
                if player.get_quest_stage(ServerConstantsQuests::DIGSITE) < 4 && self.get_level2_digsite(player) {
                    let workman: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::WORKMAN.id(), player.get_x(), player.get_y(), 30000);
                    if !workman.is_null() {
                        Functions::npcsay(player, &workman, &arr!([s("Sorry, you haven't passed level 2 earth sciences exam")])).await;
                        Functions::npc_walk_from_player(player, &workman);
                        Functions::npcsay(player, &workman, &arr!([s("I can't let you dig here")])).await;
                        workman.remove();
                    }
                    return;
                }
                if player.get_quest_stage(ServerConstantsQuests::DIGSITE) >= 4 && self.get_level2_digsite(player) {
                    if player.get_fatigue() >= 150000 {
                        player.message(&s("You are too tired to do any more digging"));
                        return;
                    }
                    Functions::thinkbubble(&Item::new(ItemId::ROCK_PICK.id()));
                    player.inc_exp(Skill::MINING().get().id().unwrap(), 70, true);
                    Functions::mes(&arr!([s("You dig through the earth")]));
                    Functions::delay_1(3).await;
                    let randomize: i32 = DataConversions::random(0, self.f().digsite_level2_items.get().len() - 1);
                    let selected_item: i32 = self.f().digsite_level2_items.get().at(randomize);
                    DigsiteDigAreas::do_digsite_item_messages(player, selected_item);
                    if selected_item != -1 {
                        Functions::give(player, selected_item, 1);
                    }
                }
            }
        })
    }
    pub fn trowel_on_site<'a>(&'a self, player: &'a Player, item: &'a Item, obj: &'a GameObject) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::TROWEL.id() && Functions::in_array(obj.get_id(), &DigsiteDigAreas::SOIL().get()) {
                if self.get_training_areas(player) {
                    Functions::thinkbubble(&Item::new(ItemId::TROWEL.id()));
                    player.inc_exp(Skill::MINING().get().id().unwrap(), 50, true);
                    Functions::mes(&arr!([s("You dig with the trowel...")]));
                    Functions::delay_1(3).await;
                    let randomize: i32 = DataConversions::random(0, self.f().training_area_items.get().len() - 1);
                    let selected_item: i32 = self.f().training_area_items.get().at(randomize);
                    DigsiteDigAreas::do_digsite_item_messages(player, selected_item);
                    if selected_item != -1 || selected_item != -2 {
                        Functions::give(player, selected_item, 1);
                    }
                }
                if self.get_level1_digsite(player) {
                    if !player.get_carried_items().get_equipment().has_equipped(ItemId::LEATHER_GLOVES.id()) && !player.get_carried_items().get_equipment().has_equipped(ItemId::ICE_GLOVES.id()) && !player.get_carried_items().get_equipment().has_equipped(ItemId::KLANKS_GAUNTLETS.id()) && !player.get_carried_items().get_equipment().has_equipped(ItemId::STEEL_GAUNTLETS.id()) && !player.get_carried_items().get_equipment().has_equipped(ItemId::GAUNTLETS_OF_CHAOS.id()) && !player.get_carried_items().get_equipment().has_equipped(ItemId::GAUNTLETS_OF_COOKING.id()) && !player.get_carried_items().get_equipment().has_equipped(ItemId::GAUNTLETS_OF_GOLDSMITHING.id()) {
                        let workman: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::WORKMAN.id(), player.get_x(), player.get_y(), 30000);
                        if !workman.is_null() {
                            Functions::npcsay(player, &workman, &arr!([s("Hey, where are your gloves ?")])).await;
                            Functions::npc_walk_from_player(player, &workman);
                            Functions::say_3(player, &workman, &arr!([s("Err...I haven't got any")])).await;
                            Functions::npcsay(player, &workman, &arr!([s("Well get some and put them on first!")])).await;
                            workman.remove();
                        }
                        return;
                    }
                    if !player.get_carried_items().get_equipment().has_equipped(ItemId::BOOTS.id()) {
                        let workman: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::WORKMAN.id(), player.get_x(), player.get_y(), 30000);
                        if !workman.is_null() {
                            Functions::npcsay(player, &workman, &arr!([s("Oi, no boots!")])).await;
                            Functions::npc_walk_from_player(player, &workman);
                            Functions::npcsay(player, &workman, &arr!([s("No boots no digging!")])).await;
                            workman.remove();
                        }
                        return;
                    }
                    if player.get_fatigue() >= 150000 {
                        player.message(&s("You are too tired to do any more digging"));
                        return;
                    }
                    Functions::thinkbubble(&Item::new(ItemId::TROWEL.id()));
                    player.inc_exp(Skill::MINING().get().id().unwrap(), 60, true);
                    Functions::mes(&arr!([s("You dig through the earth")]));
                    Functions::delay_1(3).await;
                    let randomize: i32 = DataConversions::random(0, self.f().digsite_level1_items.get().len() - 1);
                    let selected_item: i32 = self.f().digsite_level1_items.get().at(randomize);
                    DigsiteDigAreas::do_digsite_item_messages(player, selected_item);
                    if selected_item != -1 {
                        Functions::give(player, selected_item, 1);
                    }
                }
                if self.get_level2_digsite(player) {
                    let workman: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::WORKMAN.id(), player.get_x(), player.get_y(), 30000);
                    if !workman.is_null() {
                        Functions::npcsay(player, &workman, &arr!([s("Sorry, you must use a rockpick")])).await;
                        Functions::npc_walk_from_player(player, &workman);
                        Functions::npcsay(player, &workman, &arr!([s("To dig in a level 2 site...")])).await;
                        workman.remove();
                    } else {
                        player.message(&s("No rockpicks should only be used in a level 2 site..."));
                    }
                }
                if DigsiteDigAreas::get_level3_digsite(player) {
                    if !player.get_carried_items().has_catalog_id_2(ItemId::SPECIMEN_JAR.id(), &Optional::of(&Some(false))) {
                        let workman: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::WORKMAN.id(), player.get_x(), player.get_y(), 30000);
                        if !workman.is_null() {
                            Functions::npcsay(player, &workman, &arr!([s("Ahem! I don't see your sample jar")])).await;
                            Functions::npc_walk_from_player(player, &workman);
                            Functions::npcsay(player, &workman, &arr!([s("You must carry one to be able to dig here...")])).await;
                            Functions::say_3(player, &workman, &arr!([s("Oh, okay")])).await;
                            workman.remove();
                        } else {
                            player.message(&s("You need a sample jar to dig here"));
                        }
                        return;
                    }
                    if !player.get_carried_items().has_catalog_id_2(ItemId::SPECIMEN_BRUSH.id(), &Optional::of(&Some(false))) {
                        let workman: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::WORKMAN.id(), player.get_x(), player.get_y(), 30000);
                        if !workman.is_null() {
                            Functions::npcsay(player, &workman, &arr!([s("Wait just a minute!")])).await;
                            Functions::npc_walk_from_player(player, &workman);
                            Functions::npcsay(player, &workman, &arr!([s("I can't let you dig here"), s("Unless you have a specimen brush with you"), s("Rules is rules!")])).await;
                            workman.remove();
                        } else {
                            player.message(&s("you can't dig here unless you have a specimen brush with you"));
                        }
                        return;
                    }
                    if player.get_quest_stage(ServerConstantsQuests::DIGSITE) < 5 {
                        let workman: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::WORKMAN.id(), player.get_x(), player.get_y(), 30000);
                        if !workman.is_null() {
                            Functions::npcsay(player, &workman, &arr!([s("Sorry, you haven't passed level 3 earth sciences exam")])).await;
                            Functions::npc_walk_from_player(player, &workman);
                            Functions::npcsay(player, &workman, &arr!([s("I can't let you dig here")])).await;
                            workman.remove();
                        }
                        return;
                    }
                    Functions::thinkbubble(&Item::new(ItemId::TROWEL.id()));
                    player.inc_exp(Skill::MINING().get().id().unwrap(), 80, true);
                    Functions::mes(&arr!([s("You dig through the earth")]));
                    Functions::delay_1(3).await;
                    let randomize: i32 = DataConversions::random(0, self.f().digsite_level3_items.get().len() - 1);
                    let selected_item: i32 = self.f().digsite_level3_items.get().at(randomize);
                    DigsiteDigAreas::do_digsite_item_messages(player, selected_item);
                    if selected_item != -1 {
                        if selected_item == ItemId::COINS.id() {
                            Functions::give(player, ItemId::COINS.id(), if DataConversions::random(0, 1) == 1 { 5 } else { 10 });
                        } else {
                            Functions::give(player, selected_item, 1);
                        }
                    }
                }
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return Functions::in_array(obj.get_id(), &DigsiteDigAreas::SOIL().get()) || obj.get_id() == DigsiteDigAreas::ROCK().get() && item.get_catalog_id() == ItemId::ROCK_PICK.id();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::in_array(obj.get_id(), &DigsiteDigAreas::SOIL().get()) {
                match ItemId::get_by_id(Some(item.get_catalog_id())).checked() {
                    ItemId::TROWEL => {
                        self.trowel_on_site(player, item, obj).await;
                    }
                    ItemId::SPADE => {
                        self.do_spade(player, item, obj).await;
                    }
                    ItemId::ROCK_PICK => {
                        self.rock_pick_on_site(player, item, obj).await;
                    }
                    ItemId::PANNING_TRAY => {
                        Functions::say_3(player, &null(), &arr!([s("No I'd better not - it may damage the tray...")])).await;
                    }
                    _ => {
                        player.message(&s("Nothing interesting happens"));
                    }
                }
            }
            if obj.get_id() == DigsiteDigAreas::ROCK().get() && item.get_catalog_id() == ItemId::ROCK_PICK.id() {
                player.message(&s("You chip at the rock with the rockpick"));
                player.message(&s("You take the pieces of cracked rock"));
                Functions::give(player, ItemId::CRACKED_ROCK_SAMPLE.id(), 1);
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return Functions::in_array(obj.get_id(), &DigsiteDigAreas::SOIL().get());
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::in_array(obj.get_id(), &DigsiteDigAreas::SOIL().get()) {
                player.player_server_message(MessageType::QUEST, &s("You examine the patch of soil"));
                player.message(&s("You see nothing on the surface"));
                Functions::say_3(player, &null(), &arr!([s("I think I need something to dig with")])).await;
            }
        })
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return item.get_catalog_id() == ItemId::SPADE.id() && self.get_digsite(player);
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::SPADE.id() && self.get_digsite(player) {
                self.do_spade(player, item, &null()).await;
            }
        })
    }
}
