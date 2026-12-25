// Translated from com.openrsc.server.plugins.authentic.quests.members.watchtower.WatchTowerObstacles by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WatchTowerObstacles(WatchTowerObstaclesFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.watchtower.WatchTowerObstacles" [OpLocTrigger, OpBoundTrigger, UseNpcTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| WatchTowerObstacles::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| WatchTowerObstacles::of(this).on_op_loc(player, obj, command);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| WatchTowerObstacles::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| WatchTowerObstacles::of(this).on_op_bound(player, obj, click);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, npc, item| WatchTowerObstacles::of(this).on_use_npc(player, npc, item);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| WatchTowerObstacles::of(this).block_use_npc(player, npc, item);
    }
}

impl WatchTowerObstacles {
    pub const TOBAN_CHEST_OPEN: i32 = 979;
    pub const TOBAN_CHEST_CLOSED: i32 = 978;
    #[allow(non_snake_case)]
    pub fn TOWER_FIRST_FLOOR_LADDER() -> &'static Field<i32> {
        static_field!(i32 = 659)
    }
    #[allow(non_snake_case)]
    pub fn COMPLETED_QUEST_LADDER() -> &'static Field<i32> {
        static_field!(i32 = 1017)
    }
    #[allow(non_snake_case)]
    pub fn TOWER_SECOND_FLOOR_LADDER() -> &'static Field<i32> {
        static_field!(i32 = 1021)
    }
    #[allow(non_snake_case)]
    pub fn WATCHTOWER_LEVER() -> &'static Field<i32> {
        static_field!(i32 = 1014)
    }
    #[allow(non_snake_case)]
    pub fn WATCHTOWER_LEVER_DOWNPOSITION() -> &'static Field<i32> {
        static_field!(i32 = 1015)
    }
    #[allow(non_snake_case)]
    pub fn WRONG_BUSHES() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([960]))
    }
    #[allow(non_snake_case)]
    pub fn CORRECT_BUSHES() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([993, 961, 992, 991, 990]))
    }
    #[allow(non_snake_case)]
    pub fn TELEPORT_CAVES() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([970, 972, 950, 971, 949, 975]))
    }
    #[allow(non_snake_case)]
    pub fn CAVE_EXITS() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([188, 189, 190, 191, 187, 192]))
    }
    #[allow(non_snake_case)]
    pub fn TUNNEL_CAVE() -> &'static Field<i32> {
        static_field!(i32 = 998)
    }
    #[allow(non_snake_case)]
    pub fn ISLAND_LADDER() -> &'static Field<i32> {
        static_field!(i32 = 997)
    }
    #[allow(non_snake_case)]
    pub fn BATTLEMENT() -> &'static Field<i32> {
        static_field!(i32 = 201)
    }
    #[allow(non_snake_case)]
    pub fn SOUTH_WEST_BATTLEMENT() -> &'static Field<i32> {
        static_field!(i32 = 195)
    }
    #[allow(non_snake_case)]
    pub fn WRONG_STEAL_COUNTER() -> &'static Field<i32> {
        static_field!(i32 = 973)
    }
    #[allow(non_snake_case)]
    pub fn OGRE_CAVE_ENCLAVE() -> &'static Field<i32> {
        static_field!(i32 = 955)
    }
    #[allow(non_snake_case)]
    pub fn ROCK_CAKE_COUNTER() -> &'static Field<i32> {
        static_field!(i32 = 999)
    }
    #[allow(non_snake_case)]
    pub fn ROCK_CAKE_COUNTER_EMPTY() -> &'static Field<i32> {
        static_field!(i32 = 1034)
    }
    #[allow(non_snake_case)]
    pub fn CHEST_WEST() -> &'static Field<i32> {
        static_field!(i32 = 1003)
    }
    #[allow(non_snake_case)]
    pub fn ROCK_OVER() -> &'static Field<i32> {
        static_field!(i32 = 995)
    }
    #[allow(non_snake_case)]
    pub fn ROCK_BACK() -> &'static Field<i32> {
        static_field!(i32 = 996)
    }
    #[allow(non_snake_case)]
    pub fn CHEST_EAST() -> &'static Field<i32> {
        static_field!(i32 = 1001)
    }
    #[allow(non_snake_case)]
    pub fn DARK_PLACE_ROCKS() -> &'static Field<i32> {
        static_field!(i32 = 1007)
    }
    #[allow(non_snake_case)]
    pub fn DARK_PLACE_TELEPORT_ROCK() -> &'static Field<i32> {
        static_field!(i32 = 1008)
    }
    #[allow(non_snake_case)]
    pub fn YANILLE_HOLE() -> &'static Field<i32> {
        static_field!(i32 = 968)
    }
    #[allow(non_snake_case)]
    pub fn SKAVID_HOLE() -> &'static Field<i32> {
        static_field!(i32 = 969)
    }
    #[allow(non_snake_case)]
    pub fn OGRE_ENCLAVE_EXIT() -> &'static Field<i32> {
        static_field!(i32 = 1024)
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == WatchTowerObstacles::TOWER_FIRST_FLOOR_LADDER().get() || obj.get_id() == WatchTowerObstacles::COMPLETED_QUEST_LADDER().get() || obj.get_id() == WatchTowerObstacles::TOWER_SECOND_FLOOR_LADDER().get() || (obj.get_id() == WatchTowerObstacles::WATCHTOWER_LEVER().get() || obj.get_id() == WatchTowerObstacles::WATCHTOWER_LEVER_DOWNPOSITION().get()) || Functions::in_array(obj.get_id(), &WatchTowerObstacles::WRONG_BUSHES().get()) || Functions::in_array(obj.get_id(), &WatchTowerObstacles::CORRECT_BUSHES().get()) || Functions::in_array(obj.get_id(), &WatchTowerObstacles::TELEPORT_CAVES().get()) || (obj.get_id() == WatchTowerObstacles::TUNNEL_CAVE().get() || obj.get_id() == WatchTowerObstacles::TOBAN_CHEST_CLOSED || obj.get_id() == WatchTowerObstacles::ISLAND_LADDER().get()) || (obj.get_id() == WatchTowerObstacles::WRONG_STEAL_COUNTER().get() || obj.get_id() == WatchTowerObstacles::OGRE_CAVE_ENCLAVE().get() || obj.get_id() == WatchTowerObstacles::ROCK_CAKE_COUNTER().get() || obj.get_id() == WatchTowerObstacles::ROCK_CAKE_COUNTER_EMPTY().get()) || (obj.get_id() == WatchTowerObstacles::CHEST_WEST().get() || obj.get_id() == WatchTowerObstacles::CHEST_EAST().get()) || (obj.get_id() == WatchTowerObstacles::ROCK_OVER().get() || obj.get_id() == WatchTowerObstacles::ROCK_BACK().get()) || (obj.get_id() == WatchTowerObstacles::DARK_PLACE_ROCKS().get() || obj.get_id() == WatchTowerObstacles::DARK_PLACE_TELEPORT_ROCK().get()) || (obj.get_id() == WatchTowerObstacles::YANILLE_HOLE().get() || obj.get_id() == WatchTowerObstacles::SKAVID_HOLE().get()) || obj.get_id() == WatchTowerObstacles::OGRE_ENCLAVE_EXIT().get();
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == WatchTowerObstacles::COMPLETED_QUEST_LADDER().get() {
                player.teleport(636, 1684);
            } else if obj.get_id() == WatchTowerObstacles::TOWER_SECOND_FLOOR_LADDER().get() {
                if player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == -1 {
                    player.teleport(492, 3524);
                } else {
                    player.teleport(636, 2628);
                }
            } else if obj.get_id() == WatchTowerObstacles::TOWER_FIRST_FLOOR_LADDER().get() {
                let t_guard: Npc = Functions::ifnearvisnpc(player, NpcId::TOWER_GUARD.id(), 5);
                match player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) {
                    0 => {
                        if !t_guard.is_null() {
                            Functions::npcsay(player, &t_guard, &arr!([s("You can't go up there"), s("That's private that is")])).await;
                        }
                    }
                    1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | -1 => {
                        if !t_guard.is_null() {
                            Functions::npcsay(player, &t_guard, &arr!([s("It is the wizards helping hand"), s("Let 'em up")])).await;
                        }
                        let coords: Array<i32> = WatchTowerObstacles::coord_modifier(player, true, obj);
                        player.teleport_3(coords.at(0), coords.at(1), false);
                    }
                    _ => {}
                }
            } else if obj.get_id() == WatchTowerObstacles::OGRE_ENCLAVE_EXIT().get() {
                player.teleport(662, 788);
            } else if obj.get_id() == WatchTowerObstacles::WATCHTOWER_LEVER_DOWNPOSITION().get() {
                player.message(&s("The lever is stuck in the down position"));
            } else if obj.get_id() == WatchTowerObstacles::WATCHTOWER_LEVER().get() {
                Functions::changeloc(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), WatchTowerObstacles::WATCHTOWER_LEVER_DOWNPOSITION().get(), obj.get_direction(), obj.get_type()));
                Functions::addloc_3(&obj.get_world(), &obj.get_loc(), 2000);
                player.message(&s("You pull the lever"));
                if player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == 10 {
                    player.message(&s("The magic forcefield activates"));
                    player.teleport(492, 3521);
                    player.get_carried_items().remove(&Item::new(ItemId::POWERING_CRYSTAL1.id()));
                    player.get_carried_items().remove(&Item::new(ItemId::POWERING_CRYSTAL2.id()));
                    player.get_carried_items().remove(&Item::new(ItemId::POWERING_CRYSTAL3.id()));
                    player.get_carried_items().remove(&Item::new(ItemId::POWERING_CRYSTAL4.id()));
                    let wizard: Npc = Functions::ifnearvisnpc(player, NpcId::WATCHTOWER_WIZARD.id(), 6);
                    if !wizard.is_null() {
                        let reward: QuestReward = Quest::WATCHTOWER().get().reward();
                        Functions::inc_qp(player, Some(reward.get_quest_points()), true);
                        for xp_reward in reward.get_xp_rewards().each() {
                            Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
                        }
                        Functions::npcsay(player, &wizard, &arr!([s("Marvellous! it works!"), s("The town will now be safe"), s("Your help was invaluable"), s("Take this payment as a token of my gratitude...")])).await;
                        player.message(&s("The wizard gives you 5000 pieces of gold"));
                        Functions::give(player, ItemId::COINS.id(), 5000);
                        Functions::npcsay(player, &wizard, &arr!([s("Also, let me improve your magic level for you")])).await;
                        player.message(&s("The wizard lays his hands on you..."));
                        player.message(&s("You feel magic power increasing"));
                        Functions::npcsay(player, &wizard, &arr!([s("Here is a special item for you...")])).await;
                        Functions::give(player, ItemId::SPELL_SCROLL.id(), 1);
                        Functions::npcsay(player, &wizard, &arr!([s("It's a new spell"), s("Read the scroll and you will be able"), s("To teleport yourself to here magically...")])).await;
                        player.message(&s("Congratulations, you have finished the watchtower quest"));
                        player.send_quest_complete(ServerConstantsQuests::WATCHTOWER).await;
                    } else {
                        player.message(&s("Seems like the wizards were busy, please go back and complete again"));
                    }
                } else {
                    player.message(&s("It had no effect"));
                }
            } else if Functions::in_array(obj.get_id(), &WatchTowerObstacles::WRONG_BUSHES().get()) {
                if player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == 0 {
                    Functions::say_3(player, &null(), &arr!([s("I am not sure why I am searching this bush...")])).await;
                    return;
                }
                Functions::say_3(player, &null(), &arr!([s("Hmmm, nothing here")])).await;
            } else if Functions::in_array(obj.get_id(), &WatchTowerObstacles::CORRECT_BUSHES().get()) {
                if player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == 0 {
                    Functions::say_3(player, &null(), &arr!([s("I am not sure why I am searching this bush...")])).await;
                    return;
                }
                if obj.get_id() == WatchTowerObstacles::CORRECT_BUSHES().get().at(0) {
                    Functions::say_3(player, &null(), &arr!([s("Here's Some armour, it could be evidence...")])).await;
                    Functions::give(player, ItemId::ARMOUR.id(), 1);
                } else if obj.get_id() == WatchTowerObstacles::CORRECT_BUSHES().get().at(1) {
                    if !player.get_carried_items().has_catalog_id_2(ItemId::FINGERNAILS.id(), &Optional::<Option<bool>>::empty()) {
                        Functions::say_3(player, &null(), &arr!([s("What's this ?"), s("Disgusting! some fingernails"), s("They may be a clue though... I'd better take them")])).await;
                        Functions::give(player, ItemId::FINGERNAILS.id(), 1);
                    } else {
                        Functions::say_3(player, &null(), &arr!([s("I have already searched this place")])).await;
                    }
                } else if obj.get_id() == WatchTowerObstacles::CORRECT_BUSHES().get().at(2) {
                    if !player.get_carried_items().has_catalog_id_2(ItemId::WATCH_TOWER_EYE_PATCH.id(), &Optional::<Option<bool>>::empty()) {
                        Functions::say_3(player, &null(), &arr!([s("I've found an eyepatch, I better show this to the wizards")])).await;
                        Functions::give(player, ItemId::WATCH_TOWER_EYE_PATCH.id(), 1);
                    } else {
                        Functions::say_3(player, &null(), &arr!([s("I have already searched this place")])).await;
                    }
                } else if obj.get_id() == WatchTowerObstacles::CORRECT_BUSHES().get().at(3) {
                    if !player.get_carried_items().has_catalog_id_2(ItemId::ROBE.id(), &Optional::<Option<bool>>::empty()) {
                        Functions::say_3(player, &null(), &arr!([s("Aha! a robe")])).await;
                        Functions::give(player, ItemId::ROBE.id(), 1);
                        Functions::say_3(player, &null(), &arr!([s("This could be a clue...")])).await;
                    } else {
                        Functions::say_3(player, &null(), &arr!([s("I have already searched this place")])).await;
                    }
                } else if obj.get_id() == WatchTowerObstacles::CORRECT_BUSHES().get().at(4) {
                    Functions::say_3(player, &null(), &arr!([s("Aha a dagger")])).await;
                    Functions::give(player, ItemId::DAGGER.id(), 1);
                    Functions::say_3(player, &null(), &arr!([s("I wonder if this is evidence...")])).await;
                }
            } else if Functions::in_array(obj.get_id(), &WatchTowerObstacles::TELEPORT_CAVES().get()) {
                if player.get_carried_items().has_catalog_id_2(ItemId::SKAVID_MAP.id(), &Optional::of(&Some(false))) {
                    if player.get_carried_items().has_catalog_id_2(ItemId::LIT_CANDLE.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::LIT_BLACK_CANDLE.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::LIT_TORCH.id(), &Optional::of(&Some(false))) {
                        player.message(&s("You enter the cave"));
                        if obj.get_id() == WatchTowerObstacles::TELEPORT_CAVES().get().at(0) {
                            player.teleport(650, 3555);
                        } else if obj.get_id() == WatchTowerObstacles::TELEPORT_CAVES().get().at(1) {
                            player.teleport(626, 3564);
                        } else if obj.get_id() == WatchTowerObstacles::TELEPORT_CAVES().get().at(2) {
                            player.teleport(627, 3591);
                        } else if obj.get_id() == WatchTowerObstacles::TELEPORT_CAVES().get().at(3) {
                            player.teleport(638, 3564);
                        } else if obj.get_id() == WatchTowerObstacles::TELEPORT_CAVES().get().at(4) {
                            player.teleport(629, 3574);
                        } else if obj.get_id() == WatchTowerObstacles::TELEPORT_CAVES().get().at(5) {
                            player.teleport(647, 3596);
                        }
                    } else {
                        player.teleport(629, 3558);
                        Functions::say_3(player, &null(), &arr!([s("Oh my! It's dark!"), s("All I can see are lots of rocks on the floor"), s("I suppose I better search them for a way out")])).await;
                    }
                } else {
                    player.message(&s("There's no way I can find my way through without a map of some kind"));
                    if obj.get_id() == WatchTowerObstacles::TELEPORT_CAVES().get().at(0) || obj.get_id() == WatchTowerObstacles::TELEPORT_CAVES().get().at(4) {
                        player.teleport(629, 777);
                    } else if obj.get_id() == WatchTowerObstacles::TELEPORT_CAVES().get().at(1) {
                        player.teleport(624, 807);
                    } else if obj.get_id() == WatchTowerObstacles::TELEPORT_CAVES().get().at(2) {
                        player.teleport(648, 769);
                    } else if obj.get_id() == WatchTowerObstacles::TELEPORT_CAVES().get().at(3) {
                        player.teleport(631, 789);
                    } else if obj.get_id() == WatchTowerObstacles::TELEPORT_CAVES().get().at(5) {
                        player.teleport(638, 777);
                    }
                }
            } else if obj.get_id() == WatchTowerObstacles::TUNNEL_CAVE().get() {
                player.message(&s("You enter the cave"));
                player.teleport(605, 803);
                Functions::say_3(player, &null(), &arr!([s("Wow! that tunnel went a long way")])).await;
            } else if obj.get_id() == WatchTowerObstacles::TOBAN_CHEST_CLOSED {
                if player.get_carried_items().has_catalog_id_2(ItemId::KEY.id(), &Optional::of(&Some(false))) {
                    player.message(&s("You use the key Og gave you"));
                    player.get_carried_items().remove(&Item::new(ItemId::KEY.id()));
                    Functions::open_chest_3(obj, 2000, WatchTowerObstacles::TOBAN_CHEST_OPEN);
                    if player.get_carried_items().has_catalog_id_2(ItemId::STOLEN_GOLD.id(), &Optional::<Option<bool>>::empty()) {
                        Functions::mes(&arr!([s("You have already got the stolen gold")]));
                        Functions::delay_1(3).await;
                    } else {
                        player.message(&s("You find a stash of gold inside"));
                        Functions::mes(&arr!([s("You take the gold")]));
                        Functions::delay_1(3).await;
                        Functions::give(player, ItemId::STOLEN_GOLD.id(), 1);
                    }
                    player.message(&s("The chest springs shut"));
                } else {
                    player.message(&s("The chest is locked"));
                    Functions::say_3(player, &null(), &arr!([s("I think I need a key of some sort...")])).await;
                }
            } else if obj.get_id() == WatchTowerObstacles::ISLAND_LADDER().get() {
                player.message(&s("You climb down the ladder"));
                player.teleport(669, 826);
            } else if obj.get_id() == WatchTowerObstacles::WRONG_STEAL_COUNTER().get() {
                player.message(&s("You find nothing to steal"));
            } else if obj.get_id() == WatchTowerObstacles::OGRE_CAVE_ENCLAVE().get() {
                if player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == -1 {
                    player.message(&s("The ogres have blocked this entrance now"));
                    return;
                }
                let ogre_guard: Npc = Functions::ifnearvisnpc(player, NpcId::OGRE_GUARD_CAVE_ENTRANCE.id(), 5);
                if !ogre_guard.is_null() {
                    Functions::npcsay(player, &ogre_guard, &arr!([s("No you don't!")])).await;
                    ogre_guard.start_combat(player);
                } else {
                    player.message(&s("Nothing interesting happens"));
                }
            } else if obj.get_id() == WatchTowerObstacles::ROCK_CAKE_COUNTER().get() {
                let ogre_trader: Npc = Functions::ifnearvisnpc(player, NpcId::OGRE_TRADER_ROCKCAKE.id(), 5);
                if !ogre_trader.is_null() {
                    Functions::npcsay(player, &ogre_trader, &arr!([s("Grr! get your hands off those cakes")])).await;
                    ogre_trader.start_combat(player);
                } else {
                    if Functions::get_current_level(player, Skill::THIEVING().get().id().unwrap()) < 15 {
                        player.message(&s("You need a thieving level of 15 to steal from this stall"));
                        return;
                    }
                    player.message(&s("You cautiously grab a cake from the stall"));
                    Functions::give(player, ItemId::ROCK_CAKE.id(), 1);
                    player.inc_exp(Skill::THIEVING().get().id().unwrap(), 64, true);
                    Functions::changeloc(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), WatchTowerObstacles::ROCK_CAKE_COUNTER_EMPTY().get(), obj.get_direction(), obj.get_type()));
                    Functions::addloc_3(&obj.get_world(), &obj.get_loc(), 5000);
                }
            } else if obj.get_id() == WatchTowerObstacles::ROCK_CAKE_COUNTER_EMPTY().get() {
                player.message(&s("The stall is empty at the moment"));
            } else if obj.get_id() == WatchTowerObstacles::CHEST_WEST().get() {
                self.randomized_chest(player, obj).await;
            } else if obj.get_id() == WatchTowerObstacles::CHEST_EAST().get() {
                player.message(&s("You open the chest"));
                Functions::open_chest_3(obj, 2000, 1002);
                player.message(&s("Ahh! there is a poison spider inside"));
                player.message(&s("Someone's idea of a joke..."));
                let spider: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::POISON_SPIDER.id(), obj.get_x(), obj.get_y() + 1, 60000 * 5);
                spider.start_combat(player);
                Functions::delay_1(3).await;
                player.message(&s("The chest snaps shut"));
            } else if obj.get_id() == WatchTowerObstacles::ROCK_OVER().get() || obj.get_id() == WatchTowerObstacles::ROCK_BACK().get() {
                if command.equals_ignore_case(&s("look at")) {
                    player.message(&s("The bridge has collapsed"));
                    player.message(&s("It seems this rock is placed here to jump from"));
                } else if command.equals_ignore_case(&s("jump over")) {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 30 {
                        player.message(&s("You need agility level of 30 to attempt this jump"));
                        return;
                    }
                    if obj.get_id() == WatchTowerObstacles::ROCK_BACK().get() {
                        player.teleport(646, 805);
                        Functions::say_3(player, &null(), &arr!([s("I'm glad that was easier on the way back!")])).await;
                    } else {
                        let ogre_guard: Npc = Functions::ifnearvisnpc(player, NpcId::OGRE_GUARD_BRIDGE.id(), 5);
                        if !ogre_guard.is_null() {
                            Functions::npcsay(player, &ogre_guard, &arr!([s("Oi! Little thing, if you want to cross here"), s("You can pay me first - 20 gold pieces!")])).await;
                            Functions::say_3(player, &ogre_guard, &arr!([s("20 gold pieces to jump off a bridge!!?")])).await;
                            Functions::npcsay(player, &ogre_guard, &arr!([s("That's what I said, like it or lump it")])).await;
                            let menu: i32 = Functions::multi_3(player, &ogre_guard, &arr!([s("Okay i'll pay it"), s("Forget it, i'm not paying")])).await;
                            if menu == 0 {
                                Functions::npcsay(player, &ogre_guard, &arr!([s("A wise choice little thing")])).await;
                                if !Functions::ifheld_3(player, ItemId::COINS.id(), 20) {
                                    Functions::npcsay(player, &ogre_guard, &arr!([s("And where is your money ? Grrrr!"), s("Do you want to get hurt or something ?")])).await;
                                } else {
                                    player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 20));
                                    if player.get_fatigue() >= 150000 {
                                        player.message(&s("You are too tired to attempt this jump"));
                                        return;
                                    }
                                    player.message(&s("You daringly jump across the chasm"));
                                    player.teleport(647, 799);
                                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 50, true);
                                    Functions::say_3(player, &null(), &arr!([s("Phew! I just made it")])).await;
                                }
                            } else if menu == 1 {
                                Functions::npcsay(player, &ogre_guard, &arr!([s("In that case you're not crossing")])).await;
                                player.message(&s("The guard blocks your path"));
                            }
                        } else {
                            if player.get_fatigue() >= 150000 {
                                player.message(&s("You are too tired to attempt this jump"));
                                return;
                            }
                            player.message(&s("You daringly jump across the chasm"));
                            player.teleport(647, 799);
                            player.inc_exp(Skill::AGILITY().get().id().unwrap(), 50, true);
                            Functions::say_3(player, &null(), &arr!([s("Phew! I just made it")])).await;
                        }
                    }
                }
            } else if obj.get_id() == WatchTowerObstacles::DARK_PLACE_ROCKS().get() {
                player.message(&s("You search the rock"));
                player.message(&s("There's nothing here"));
            } else if obj.get_id() == WatchTowerObstacles::DARK_PLACE_TELEPORT_ROCK().get() {
                player.message(&s("You search the rock"));
                player.message(&s("You uncover a tunnel entrance"));
                player.teleport(638, 776);
                Functions::say_3(player, &null(), &arr!([s("Phew! At last i'm out..."), s("Next time I will take some light!")])).await;
            } else if obj.get_id() == WatchTowerObstacles::YANILLE_HOLE().get() {
                Functions::say_3(player, &null(), &arr!([s("I can't get through this way"), s("This hole must lead to somewhere...")])).await;
            } else if obj.get_id() == WatchTowerObstacles::SKAVID_HOLE().get() {
                if (player.get_fatigue() as f64) >= 0.95 * 150000.0 {
                    player.message(&s("You are too tired to enter this tunnel"));
                    return;
                }
                player.player_server_message(MessageType::QUEST, &s("You enter the tunnel"));
                player.message(&s("So that's how the skavids are getting into yanille!"));
                player.teleport(609, 742);
            }
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return obj.get_id() == WatchTowerObstacles::BATTLEMENT().get() || obj.get_id() == WatchTowerObstacles::SOUTH_WEST_BATTLEMENT().get() || Functions::in_array(obj.get_id(), &WatchTowerObstacles::CAVE_EXITS().get());
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::in_array(obj.get_id(), &WatchTowerObstacles::CAVE_EXITS().get()) {
                if obj.get_id() == WatchTowerObstacles::CAVE_EXITS().get().at(0) {
                    player.teleport(648, 769);
                } else if obj.get_id() == WatchTowerObstacles::CAVE_EXITS().get().at(1) {
                    player.teleport(638, 777);
                } else if obj.get_id() == WatchTowerObstacles::CAVE_EXITS().get().at(2) {
                    player.teleport(629, 777);
                } else if obj.get_id() == WatchTowerObstacles::CAVE_EXITS().get().at(3) {
                    player.teleport(631, 789);
                } else if obj.get_id() == WatchTowerObstacles::CAVE_EXITS().get().at(4) {
                    player.teleport(624, 807);
                } else if obj.get_id() == WatchTowerObstacles::CAVE_EXITS().get().at(5) {
                    player.teleport(645, 812);
                }
            } else if obj.get_id() == WatchTowerObstacles::BATTLEMENT().get() {
                Functions::say_3(player, &null(), &arr!([s("What's this ?"), s("The bridge is out - i'll need to find another way in"), s("I can see a ladder up there coming out of a hole"), s("Maybe I should check out some of these tunnels around here...")])).await;
            } else if obj.get_id() == WatchTowerObstacles::SOUTH_WEST_BATTLEMENT().get() {
                let ogre_guard: Npc = Functions::ifnearvisnpc(player, NpcId::OGRE_GUARD_BATTLEMENT.id(), 5);
                if player.get_x() <= 664 {
                    player.teleport(player.get_x() + 1, player.get_y());
                } else {
                    if player.get_cache().has_key(&s("has_ogre_gift")) || player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == -1 {
                        if !ogre_guard.is_null() {
                            Functions::npcsay(player, &ogre_guard, &arr!([s("It's that creature again"), s("This time we will let it go...")])).await;
                        }
                        player.teleport(player.get_x() - 1, player.get_y());
                        player.message(&s("You climb over the battlement"));
                    } else if player.get_cache().has_key(&s("get_ogre_gift")) {
                        if !ogre_guard.is_null() {
                            self.cake_check_guard(player, &ogre_guard).await;
                        }
                    } else {
                        if !ogre_guard.is_null() {
                            Functions::npcsay(player, &ogre_guard, &arr!([s("Oi! where do you think you are going ?"), s("You are for the cooking pot!")])).await;
                            let menu: i32 = Functions::multi_3(player, &ogre_guard, &arr!([s("But I am a friend to ogres..."), s("Not if I can help it")])).await;
                            if menu == 0 {
                                Functions::npcsay(player, &ogre_guard, &arr!([s("Prove it to us with a gift"), s("Get us something from the market")])).await;
                                Functions::say_3(player, &ogre_guard, &arr!([s("Like what ?")])).await;
                                Functions::npcsay(player, &ogre_guard, &arr!([s("Surprise us...")])).await;
                                player.get_cache().store(&s("get_ogre_gift"), Some(true));
                            } else if menu == 1 {
                                Functions::npcsay(player, &ogre_guard, &arr!([s("You can help by being tonight's dinner..."), s("Or you can go away, now what shall it be ?")])).await;
                                let sub_menu: i32 = Functions::multi_3(player, &ogre_guard, &arr!([s("Okay, okay i'm going"), s("I tire of ogres, prepare to die!")])).await;
                                if sub_menu == 0 {
                                    Functions::npcsay(player, &ogre_guard, &arr!([s("back to whence you came")])).await;
                                    player.teleport(635, 774);
                                } else if sub_menu == 1 {
                                    Functions::npcsay(player, &ogre_guard, &arr!([s("Grrrrr!")])).await;
                                    ogre_guard.start_combat(player);
                                }
                            }
                        }
                    }
                }
            }
        })
    }
    pub fn randomized_chest<'a>(&'a self, player: &'a Player, o: &'a GameObject) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("You open the chest"));
            Functions::open_chest_3(o, 2500, 1002);
            let random_chest_reward: Array<i32> = arr!([NpcId::POISON_SCORPION.id(), NpcId::POISON_SPIDER.id(), NpcId::CHAOS_DWARF.id(), NpcId::RAT_LVL8.id(), ItemId::ROTTEN_APPLES.id(), ItemId::BONES.id(), ItemId::EMERALD.id(), ItemId::BURNT_PIKE.id()]);
            let choosen_reward: i32 = (Math::random() * (random_chest_reward.len() as f64)) as i32;
            if choosen_reward == 0 {
                Functions::say_3(player, &null(), &arr!([s("Hey! a scorpion is in here!")])).await;
                let scorp: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::POISON_SCORPION.id(), o.get_x() - 1, o.get_y(), 60000 * 5);
                scorp.start_combat(player);
            } else if choosen_reward == 1 {
                Functions::say_3(player, &null(), &arr!([s("Oh no, not one of these spider things!")])).await;
                let spider: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::POISON_SPIDER.id(), o.get_x() - 1, o.get_y(), 60000 * 5);
                spider.start_combat(player);
            } else if choosen_reward == 2 {
                Functions::say_3(player, &null(), &arr!([s("How on earth did this dwarf get in here ?")])).await;
                let dwarf: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::CHAOS_DWARF.id(), o.get_x() - 1, o.get_y(), 60000 * 5);
                dwarf.start_combat(player);
            } else if choosen_reward == 3 {
                Functions::say_3(player, &null(), &arr!([s("Ugh! a dirty rat!")])).await;
                Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::RAT_LVL8.id(), o.get_x() - 1, o.get_y(), 60000 * 5);
            } else if choosen_reward == 4 {
                Functions::say_3(player, &null(), &arr!([s("Oh dear, I bet these apples taste disgusting")])).await;
                Functions::give(player, ItemId::ROTTEN_APPLES.id(), 1);
            } else if choosen_reward == 5 {
                Functions::say_3(player, &null(), &arr!([s("Oh great, some bones!")])).await;
                Functions::give(player, ItemId::BONES.id(), 1);
            } else if choosen_reward == 6 {
                Functions::say_3(player, &null(), &arr!([s("Wow, look at the size of this emerald!")])).await;
                Functions::give(player, ItemId::EMERALD.id(), 1);
            } else if choosen_reward == 7 {
                Functions::say_3(player, &null(), &arr!([s("Burnt fish - why did I bother ?")])).await;
                Functions::give(player, ItemId::BURNT_PIKE.id(), 1);
            }
            player.message(&s("The chest snaps shut"));
        })
    }
    pub fn coord_modifier(player: &Player, up: bool, object: &GameObject) -> Array<i32> {
        if object.get_game_object_def().get_height() <= 1 {
            return arr!([player.get_x(), Formulae::get_new_y(player.get_y(), up)]);
        }
        let coords: Array<i32> = arr!([object.get_x(), Formulae::get_new_y(object.get_y(), up)]);
        match object.get_direction() {
            0 => {
                coords.sub(1, if up { -object.get_game_object_def().get_height() } else { 1 });
            }
            2 => {
                coords.sub(0, if up { -object.get_game_object_def().get_height() } else { 1 });
            }
            4 => {
                coords.add(1, if up { -1 } else { object.get_game_object_def().get_height() });
            }
            6 => {
                coords.add(0, if up { -1 } else { object.get_game_object_def().get_height() });
            }
            _ => {}
        }
        return coords.clone();
    }
    pub fn cake_check_guard<'a>(&'a self, player: &'a Player, ogre_guard: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, ogre_guard, &arr!([s("Stop creature!... Oh its you"), s("Well what have you got for us then ?")])).await;
            if player.get_carried_items().has_catalog_id_2(ItemId::ROCK_CAKE.id(), &Optional::of(&Some(false))) {
                Functions::say_3(player, ogre_guard, &arr!([s("How about this ?")])).await;
                player.message(&s("You give the guard a rock cake"));
                player.get_carried_items().remove(&Item::new(ItemId::ROCK_CAKE.id()));
                Functions::npcsay(player, ogre_guard, &arr!([s("Well well, looks at this"), s("My favourite, rock cake!"), s("Okay we will let it through")])).await;
                player.teleport(663, 812);
                player.message(&s("You climb over the battlement"));
                player.get_cache().remove(&s("get_ogre_gift"));
                player.get_cache().store(&s("has_ogre_gift"), Some(true));
            } else {
                Functions::say_3(player, ogre_guard, &arr!([s("I didn't bring anything")])).await;
                Functions::npcsay(player, ogre_guard, &arr!([s("Didn't bring anything!"), s("In that case shove off!")])).await;
                player.message(&s("The guard pushes you out of the city"));
                player.teleport(635, 774);
            }
        })
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::OGRE_GUARD_BATTLEMENT.id() {
                match ItemId::get_by_id(Some(item.get_catalog_id())).checked() {
                    ItemId::OGRE_RELIC => {
                        Functions::npcsay(player, npc, &arr!([s("It's a relic, what of it ?")])).await;
                        Functions::say_3(player, npc, &arr!([s("Ow!")])).await;
                        player.player_server_message(MessageType::QUEST, &s("The guard gives you a smack around the head"));
                        Functions::npcsay(player, npc, &arr!([s("Bring me something good next time!")])).await;
                    }
                    ItemId::ROCK_CAKE => {
                        let ogre_guard: Npc = Functions::ifnearvisnpc(player, NpcId::OGRE_GUARD_BATTLEMENT.id(), 5);
                        if player.get_cache().has_key(&s("get_ogre_gift")) {
                            self.cake_check_guard(player, &ogre_guard).await;
                        } else {
                            Functions::say_3(player, npc, &arr!([s("Why am I giving this cake to this ogre ???")])).await;
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return npc.get_id() == NpcId::OGRE_GUARD_BATTLEMENT.id() && !item.get_noted();
    }
}
