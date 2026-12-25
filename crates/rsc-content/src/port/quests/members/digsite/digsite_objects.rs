// Translated from com.openrsc.server.plugins.authentic.quests.members.digsite.DigsiteObjects by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DigsiteObjects(DigsiteObjectsFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.digsite.DigsiteObjects" [OpLocTrigger, UseLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| DigsiteObjects::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| DigsiteObjects::of(this).on_op_loc(player, obj, command);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| DigsiteObjects::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| DigsiteObjects::of(this).on_use_loc(player, obj, item);
    }
}

impl DigsiteObjects {
    pub const HOUSE_EAST_CHEST_OPEN: i32 = 1105;
    pub const HOUSE_EAST_CHEST_CLOSED: i32 = 1104;
    pub const HOUSE_EAST_CUPBOARD_OPEN: i32 = 1078;
    pub const HOUSE_EAST_CUPBOARD_CLOSED: i32 = 1074;
    pub const HOUSE_WEST_CHESTS_OPEN: i32 = 17;
    pub const HOUSE_WEST_CHESTS_CLOSED: i32 = 18;
    pub const TENT_CHEST_OPEN: i32 = 1084;
    pub const TENT_CHEST_LOCKED: i32 = 1085;
    pub const HOUSE_BOOKCASE: i32 = 1090;
    pub const SPECIMEN_TRAY: i32 = 1052;
    pub const CLIMB_UP_ROPE_SMALL_CAVE: i32 = 1097;
    pub const CLIMB_UP_ROPE_BIG_CAVE: i32 = 1098;
    pub const BRICK: i32 = 1096;
    pub const X_BARREL: i32 = 1082;
    pub const X_BARREL_OPEN: i32 = 1083;
    #[allow(non_snake_case)]
    pub fn SIGNPOST() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([1060, 1061, 1062, 1063]))
    }
    #[allow(non_snake_case)]
    pub fn SACKS() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([1075, 1076]))
    }
    #[allow(non_snake_case)]
    pub fn BUSH() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([1072, 1073]))
    }
    #[allow(non_snake_case)]
    pub fn BURIED_SKELETON() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([1057, 1049]))
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return DataConversions::in_array(&arr!([DigsiteObjects::HOUSE_EAST_CHEST_OPEN, DigsiteObjects::HOUSE_EAST_CHEST_CLOSED, DigsiteObjects::HOUSE_EAST_CUPBOARD_OPEN, DigsiteObjects::HOUSE_EAST_CUPBOARD_CLOSED, DigsiteObjects::HOUSE_WEST_CHESTS_OPEN, DigsiteObjects::HOUSE_WEST_CHESTS_CLOSED, DigsiteObjects::TENT_CHEST_OPEN, DigsiteObjects::TENT_CHEST_LOCKED, DigsiteObjects::HOUSE_BOOKCASE, DigsiteObjects::SPECIMEN_TRAY, DigsiteObjects::CLIMB_UP_ROPE_SMALL_CAVE, DigsiteObjects::CLIMB_UP_ROPE_BIG_CAVE, DigsiteObjects::BRICK, DigsiteObjects::X_BARREL_OPEN]), obj.get_id()) || Functions::in_array(obj.get_id(), &DigsiteObjects::SIGNPOST().get()) || Functions::in_array(obj.get_id(), &DigsiteObjects::SACKS().get()) || Functions::in_array(obj.get_id(), &DigsiteObjects::BURIED_SKELETON().get()) || Functions::in_array(obj.get_id(), &DigsiteObjects::BUSH().get());
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == DigsiteObjects::X_BARREL_OPEN {
                player.message(&s("You search the barrel"));
                player.message(&s("The barrel has a foul-smelling liquid inside..."));
                Functions::say_3(player, &null(), &arr!([s("I can't pick this up with my bare hands!"), s("I'll need something to put it in")])).await;
            } else if obj.get_id() == DigsiteObjects::BRICK {
                Functions::say_3(player, &null(), &arr!([s("Hmmm, There's a room past these bricks"), s("If I could move them out of the way"), s("Then I could find out what's inside...")])).await;
            } else if obj.get_id() == DigsiteObjects::CLIMB_UP_ROPE_SMALL_CAVE || obj.get_id() == DigsiteObjects::CLIMB_UP_ROPE_BIG_CAVE {
                player.message(&s("You climb the ladder"));
                if obj.get_id() == DigsiteObjects::CLIMB_UP_ROPE_BIG_CAVE {
                    player.teleport(25, 515);
                } else if obj.get_id() == DigsiteObjects::CLIMB_UP_ROPE_SMALL_CAVE {
                    player.teleport(14, 506);
                }
            } else if obj.get_id() == DigsiteObjects::TENT_CHEST_LOCKED {
                player.message(&s("The chest is locked"));
            } else if obj.get_id() == DigsiteObjects::TENT_CHEST_OPEN {
                if command.equals_ignore_case(&s("Search")) {
                    Functions::mes(&arr!([s("You search the chest")]));
                    Functions::delay_1(3).await;
                    player.message(&s("You find some unusual powder inside..."));
                    Functions::give(player, ItemId::UNIDENTIFIED_POWDER.id(), 1);
                    player.get_world().register_game_object(&GameObject::new_5(&obj.get_world(), &obj.get_location(), DigsiteObjects::TENT_CHEST_LOCKED, obj.get_direction(), obj.get_type()));
                } else {
                    player.message(&s("Nothing interesting happens"));
                }
            } else if Functions::in_array(obj.get_id(), &DigsiteObjects::BUSH().get()) {
                player.message(&s("You search the bush"));
                if obj.get_id() == DigsiteObjects::BUSH().get().at(1) {
                    Functions::say_3(player, &null(), &arr!([s("Hey, something has been dropped here...")])).await;
                    player.message(&s("You find a rock sample!"));
                    Functions::give(player, ItemId::ROCK_SAMPLE_PURPLE.id(), 1);
                } else {
                    player.player_server_message(MessageType::QUEST, &s("You find nothing of interest"));
                }
            } else if obj.get_id() == DigsiteObjects::SPECIMEN_TRAY {
                if !player.get_carried_items().has_catalog_id_2(ItemId::SPECIMEN_JAR.id(), &Optional::of(&Some(false))) {
                    let mut workman_check: Npc = Functions::ifnearvisnpc(player, NpcId::WORKMAN.id(), 15);
                    if workman_check.is_null() {
                        workman_check = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::WORKMAN.id(), player.get_x(), player.get_y(), 30000);
                    }
                    Functions::npcsay(player, &workman_check, &arr!([s("Oi! what are you doing ?")])).await;
                    Functions::npc_walk_from_player(player, &workman_check);
                    let option: i32 = Functions::multi(player, &arr!([s("I am on an errand"), s("I am searching this tray")])).await;
                    if option == 0 {
                        Functions::npcsay(player, &workman_check, &arr!([s("Oh yeah? and whose errand is that then..."), s("Where is your specimen jar then?")])).await;
                        Functions::say_3(player, &workman_check, &arr!([s("Oh I dont have one")])).await;
                        Functions::npcsay(player, &workman_check, &arr!([s("And you reckon you have been sent on an errand..."), s("Without a specimen jar - no sorry I can't let you do that!")])).await;
                    } else if option == 1 {
                        Functions::npcsay(player, &workman_check, &arr!([s("Oh you are, are you ?"), s("Well, where's your specimen jar?")])).await;
                        Functions::say_3(player, &workman_check, &arr!([s("Ah, I don't have one...")])).await;
                        Functions::npcsay(player, &workman_check, &arr!([s("In that case how can you handle the specimens without it?"), s("As you should know, specimens are to be kept in sealed specimen jars"), s("To keep them safe and preserved..."), s("Next time bring it along!")])).await;
                    }
                    return;
                }
                let tray_items: Array<i32> = arr!([ItemId::NOTHING.id(), ItemId::BONES.id(), ItemId::CRACKED_ROCK_SAMPLE.id(), ItemId::IRON_DAGGER.id(), ItemId::BROKEN_ARROW.id(), ItemId::BROKEN_GLASS.id(), ItemId::CERAMIC_REMAINS.id(), ItemId::COINS.id(), ItemId::A_LUMP_OF_CHARCOAL.id()]);
                player.inc_exp(Skill::MINING().get().id().unwrap(), 4, true);
                Functions::mes(&arr!([s("You sift through the earth in the tray")]));
                Functions::delay_1(3).await;
                let randomize: i32 = DataConversions::random(0, tray_items.len() - 1);
                let chosen_item: i32 = tray_items.at(randomize);
                DigsiteDigAreas::do_digsite_item_messages(player, chosen_item);
                if chosen_item != ItemId::NOTHING.id() {
                    Functions::give(player, chosen_item, 1);
                }
            } else if Functions::in_array(obj.get_id(), &DigsiteObjects::SIGNPOST().get()) {
                if obj.get_id() == DigsiteObjects::SIGNPOST().get().at(0) {
                    player.message(&s("This site is for training purposes only"));
                } else if obj.get_id() == DigsiteObjects::SIGNPOST().get().at(1) {
                    player.message(&s("Level 1 digs only"));
                } else if obj.get_id() == DigsiteObjects::SIGNPOST().get().at(2) {
                    player.message(&s("Level 2 digs only"));
                } else if obj.get_id() == DigsiteObjects::SIGNPOST().get().at(3) {
                    player.message(&s("Level 3 digs only"));
                }
            } else if Functions::in_array(obj.get_id(), &DigsiteObjects::SACKS().get()) {
                if obj.get_id() == DigsiteObjects::SACKS().get().at(0) && Formulae::get_height_point(&obj.get_location()) == 3 {
                    Functions::say_3(player, &null(), &arr!([s("There is nothing under the sack!")])).await;
                    return;
                }
                player.player_server_message(MessageType::QUEST, &s("You search the sacks"));
                if obj.get_id() == DigsiteObjects::SACKS().get().at(0) || player.get_carried_items().has_catalog_id_2(ItemId::SPECIMEN_JAR.id(), &Optional::of(&Some(false))) {
                    player.player_server_message(MessageType::QUEST, &s("You find nothing of interest"));
                } else if obj.get_id() == DigsiteObjects::SACKS().get().at(1) && !player.get_carried_items().has_catalog_id_2(ItemId::SPECIMEN_JAR.id(), &Optional::of(&Some(false))) {
                    Functions::say_3(player, &null(), &arr!([s("Hey there's something under here")])).await;
                    player.message(&s("You find a specimen jar!"));
                    Functions::give(player, ItemId::SPECIMEN_JAR.id(), 1);
                }
            } else if Functions::in_array(obj.get_id(), &DigsiteObjects::BURIED_SKELETON().get()) {
                player.message(&s("You search the skeleton"));
                player.message(&s("You find nothing of interest"));
            } else if obj.get_id() == DigsiteObjects::HOUSE_EAST_CHEST_CLOSED {
                player.message(&s("You open the chest"));
                Functions::changeloc(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), DigsiteObjects::HOUSE_EAST_CHEST_OPEN, obj.get_direction(), obj.get_type()));
            } else if obj.get_id() == DigsiteObjects::HOUSE_EAST_CHEST_OPEN {
                if command.equals_ignore_case(&s("Search")) {
                    player.message(&s("You search the chest"));
                    player.message(&s("You find a rock sample"));
                    Functions::give(player, ItemId::CRACKED_ROCK_SAMPLE.id(), 1);
                    Functions::changeloc(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), DigsiteObjects::HOUSE_EAST_CHEST_CLOSED, obj.get_direction(), obj.get_type()));
                }
            } else if obj.get_id() == DigsiteObjects::HOUSE_BOOKCASE {
                player.message(&s("You search through the bookcase"));
                player.message(&s("You find a book on chemicals"));
                Functions::give(player, ItemId::BOOK_OF_EXPERIMENTAL_CHEMISTRY.id(), 1);
            } else if obj.get_id() == DigsiteObjects::HOUSE_EAST_CUPBOARD_CLOSED {
                Functions::open_cupboard(obj, player, DigsiteObjects::HOUSE_EAST_CUPBOARD_OPEN);
            } else if obj.get_id() == DigsiteObjects::HOUSE_EAST_CUPBOARD_OPEN {
                if command.equals_ignore_case(&s("search")) {
                    if !player.get_carried_items().has_catalog_id_2(ItemId::ROCK_PICK.id(), &Optional::of(&Some(false))) {
                        player.message(&s("You find a rock pick"));
                        Functions::give(player, ItemId::ROCK_PICK.id(), 1);
                    } else {
                        player.message(&s("You find nothing of interest"));
                    }
                    Functions::close_cupboard(obj, player, DigsiteObjects::HOUSE_EAST_CUPBOARD_CLOSED);
                }
            } else if obj.get_id() == DigsiteObjects::HOUSE_WEST_CHESTS_OPEN || obj.get_id() == DigsiteObjects::HOUSE_WEST_CHESTS_CLOSED {
                if command.equals_ignore_case(&s("Open")) {
                    player.message(&s("You open the chest"));
                    Functions::changeloc(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), DigsiteObjects::HOUSE_WEST_CHESTS_OPEN, obj.get_direction(), obj.get_type()));
                } else if command.equals_ignore_case(&s("Close")) {
                    player.message(&s("You close the chest"));
                    Functions::changeloc(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), DigsiteObjects::HOUSE_WEST_CHESTS_CLOSED, obj.get_direction(), obj.get_type()));
                } else if command.equals_ignore_case(&s("Search")) {
                    player.message(&s("You search the chest, but find nothing"));
                }
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == DigsiteObjects::TENT_CHEST_LOCKED && item.get_catalog_id() == ItemId::DIGSITE_CHEST_KEY.id() || obj.get_id() == DigsiteObjects::X_BARREL || obj.get_id() == DigsiteObjects::X_BARREL_OPEN || obj.get_id() == DigsiteObjects::BRICK || obj.get_id() == DigsiteObjects::SPECIMEN_TRAY || Functions::in_array(obj.get_id(), &DigsiteObjects::BURIED_SKELETON().get()) && item.get_catalog_id() == ItemId::TROWEL.id() || obj.get_id() == DigsiteObjects::BRICK && item.get_catalog_id() == ItemId::ROCK_PICK.id();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == DigsiteObjects::TENT_CHEST_LOCKED && item.get_catalog_id() == ItemId::DIGSITE_CHEST_KEY.id() {
                Functions::changeloc(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), DigsiteObjects::TENT_CHEST_OPEN, obj.get_direction(), obj.get_type()));
                player.message(&s("you use the key in the chest"));
                player.message(&s("you open the chest"));
                player.get_carried_items().remove(&Item::new(ItemId::DIGSITE_CHEST_KEY.id()));
                Functions::say_3(player, &null(), &arr!([s("Oops I dropped the key"), s("Never mind it's open now...")])).await;
            } else if obj.get_id() == DigsiteObjects::X_BARREL {
                match ItemId::get_by_id(Some(item.get_catalog_id())).checked() {
                    ItemId::BRONZE_PICKAXE => {
                        Functions::say_3(player, &null(), &arr!([s("I better not - it might break it to pieces!")])).await;
                    }
                    ItemId::ROCK_PICK => {
                        Functions::say_3(player, &null(), &arr!([s("The rockpick is too fat to fit in the gap...")])).await;
                    }
                    ItemId::SPADE => {
                        Functions::say_3(player, &null(), &arr!([s("The spade is far too big to fit")])).await;
                    }
                    ItemId::IRON_DAGGER => {
                        Functions::say_3(player, &null(), &arr!([s("The dagger's blade might break, I need something stronger")])).await;
                    }
                    ItemId::BROKEN_ARROW => {
                        Functions::say_3(player, &null(), &arr!([s("It nearly fits, just a little too thin")])).await;
                    }
                    ItemId::TROWEL => {
                        Functions::changeloc(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), DigsiteObjects::X_BARREL_OPEN, obj.get_direction(), obj.get_type()));
                        Functions::say_3(player, &null(), &arr!([s("Great, it's opened it!")])).await;
                    }
                    _ => {
                        player.message(&s("Nothing interesting happens"));
                    }
                }
            } else if obj.get_id() == DigsiteObjects::X_BARREL_OPEN {
                match ItemId::get_by_id(Some(item.get_catalog_id())).checked() {
                    ItemId::PANNING_TRAY => {
                        Functions::say_3(player, &null(), &arr!([s("Not the best idea i've had..."), s("It's likely to spill everywhere in that!")])).await;
                    }
                    ItemId::SPECIMEN_JAR => {
                        Functions::say_3(player, &null(), &arr!([s("Perhaps not, it might contaminate the samples")])).await;
                    }
                    ItemId::JUG => {
                        Functions::say_3(player, &null(), &arr!([s("I had better not, someone might want to drink from this!")])).await;
                    }
                    ItemId::VASE => {
                        Functions::say_3(player, &null(), &arr!([s("I'm not sure it's good for growing flowers!")])).await;
                    }
                    ItemId::EMPTY_VIAL => {
                        player.message(&s("You fill the vial with the liquid"));
                        player.message(&s("You close the barrel"));
                        player.get_carried_items().remove(&Item::new(ItemId::EMPTY_VIAL.id()));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::UNIDENTIFIED_LIQUID.id()));
                        Functions::changeloc(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), DigsiteObjects::X_BARREL, obj.get_direction(), obj.get_type()));
                        Functions::say_3(player, &null(), &arr!([s("I'm not sure what this stuff is"), s("I had better be very careful with it"), s("I had better not spill any I think...")])).await;
                    }
                    _ => {
                        player.message(&s("Nothing interesting happens"));
                    }
                }
            } else if obj.get_id() == DigsiteObjects::BRICK {
                match ItemId::get_by_id(Some(item.get_catalog_id())).checked() {
                    ItemId::EXPLOSIVE_COMPOUND => {
                        player.message(&s("You pour the compound over the bricks"));
                        player.get_carried_items().remove(&Item::new(ItemId::EXPLOSIVE_COMPOUND.id()));
                        Functions::say_3(player, &null(), &arr!([s("I need some way to ignite this compound...")])).await;
                        if !player.get_cache().has_key(&s("brick_ignite")) {
                            player.get_cache().store(&s("brick_ignite"), Some(true));
                        }
                    }
                    ItemId::TINDERBOX => {
                        if player.get_cache().has_key(&s("brick_ignite")) {
                            player.message(&s("You strike the tinderbox"));
                            player.message(&s("Fizz..."));
                            Functions::delay().await;
                            Functions::say_3(player, &null(), &arr!([s("Whoa! this is going to blow!\""), s("I'd better run!")])).await;
                            Functions::delay_1(3).await;
                            player.teleport(22, 3379);
                            player.update_quest_stage(ServerConstantsQuests::DIGSITE, 6);
                            player.get_cache().remove(&s("brick_ignite"));
                            Functions::mes(&arr!([s("\"Bang!!!\"")]));
                            Functions::delay_1(3).await;
                            Functions::say_3(player, &null(), &arr!([s("Wow that was a big explosion!"), s("...What's that noise I can hear ?"), s("...Sounds like bones moving or something")])).await;
                        } else {
                            Functions::say_3(player, &null(), &arr!([s("Now what am I trying to achieve here ?")])).await;
                        }
                    }
                    _ => {
                        player.message(&s("Nothing interesting happens"));
                    }
                }
            } else if obj.get_id() == DigsiteObjects::SPECIMEN_TRAY {
                match ItemId::get_by_id(Some(item.get_catalog_id())).checked() {
                    ItemId::TROWEL | ItemId::SPADE => {
                        let mut workman_check: Npc = Functions::ifnearvisnpc(player, NpcId::WORKMAN.id(), 15);
                        if workman_check.is_null() {
                            workman_check = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::WORKMAN.id(), player.get_x(), player.get_y(), 30000);
                        }
                        if item.get_catalog_id() == ItemId::TROWEL.id() {
                            Functions::npcsay(player, &workman_check, &arr!([s("Excuse me..."), s("No digging in the specimen trays please")])).await;
                        } else if item.get_catalog_id() == ItemId::SPADE.id() {
                            Functions::npcsay(player, &workman_check, &arr!([s("Oi! what do you think you are doing ?"), s("Don't you realize there are fragile specimens around here ?")])).await;
                        }
                    }
                    ItemId::SPECIMEN_JAR => {
                        Functions::say_3(player, &null(), &arr!([s("I'm not sure if this will be useful or not")])).await;
                        Functions::mes(&arr!([s("You scoop some earth with the jar")]));
                        Functions::delay_1(3).await;
                    }
                    _ => {
                        player.message(&s("Nothing interesting happens"));
                    }
                }
            } else if Functions::in_array(obj.get_id(), &DigsiteObjects::BURIED_SKELETON().get()) && item.get_catalog_id() == ItemId::TROWEL.id() {
                let mut workman_check: Npc = Functions::ifnearvisnpc(player, NpcId::WORKMAN.id(), 15);
                if workman_check.is_null() {
                    workman_check = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::WORKMAN.id(), player.get_x(), player.get_y(), 30000);
                }
                Functions::npcsay(player, &workman_check, &arr!([s("Hey! that's fragile!"), s("Stop poking it around with that trowel!")])).await;
                Functions::say_3(player, &workman_check, &arr!([s("Oh okay, sorry")])).await;
            } else if obj.get_id() == DigsiteObjects::BRICK && item.get_catalog_id() == ItemId::ROCK_PICK.id() {
                Functions::say_3(player, &null(), &arr!([s("That would be like cutting the lawn with nail scissors!"), s("It would take a year to chip away these rocks...")])).await;
            }
        })
    }
}
