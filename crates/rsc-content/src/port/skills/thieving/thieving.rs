// Translated from com.openrsc.server.plugins.authentic.skills.thieving.Thieving by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Thieving(ThievingFields): Obj, "com.openrsc.server.plugins.authentic.skills.thieving.Thieving" [OpLocTrigger, OpNpcTrigger, OpBoundTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| Thieving::of(this).block_op_loc(player, obj, command);
        OP_NPC_TRIGGER_BLOCK_OP_NPC: fn(&Obj, &Player, &Npc, &Str) -> bool = |this, player, n, command| Thieving::of(this).block_op_npc(player, n, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| Thieving::of(this).on_op_loc(player, obj, command);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| Thieving::of(this).block_op_bound(player, obj, click);
        OP_NPC_TRIGGER_ON_OP_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Str) -> Later<'b, ()> = |this, player, n, command| Thieving::of(this).on_op_npc(player, n, command);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| Thieving::of(this).on_op_bound(player, obj, click);
    }
}

impl Thieving {
    pub const piece_of: Str = s("piece of ");
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn succeed_pick_lock_thieving(player: &Player, req_level: i32) -> bool {
        let effective_level: i32 = player.get_skills().get_level(Skill::THIEVING().get().id().unwrap()) + (if player.get_carried_items().has_catalog_id_2(ItemId::LOCKPICK.id(), &Optional::of(&Some(false))) { 10 } else { 0 });
        return Formulae::calc_gathering_successful_legacy(req_level, effective_level);
    }
    pub fn succeed_thieving(&self, player: &Player, req_level: i32) -> bool {
        return Formulae::calc_gathering_successful_legacy_3(req_level, player.get_skills().get_level(Skill::THIEVING().get().id().unwrap()), 40);
    }
    pub fn stall_thieving<'a>(&'a self, player: &'a Player, object: &'a GameObject, stall: ThievingStall) -> Later<'a, ()> {
        Box::pin(async move {
            let object_name: Str = object.get_game_object_def().get_name().to_lower_case();
            if stall.equals(&ThievingStall::BAKERS_STALL) {
                player.player_server_message(MessageType::QUEST, &cat!("You attempt to steal some cake from the ", object_name));
            } else if stall.equals(&ThievingStall::TEA_STALL) {
                let chance_player_caught: i32 = 60;
                let teaseller: Npc = Functions::ifnearvisnpc(player, stall.get_owner_id(), 8);
                let caught: bool = chance_player_caught > DataConversions::random(0, 100);
                if caught && !teaseller.is_null() {
                    Functions::npcsay(player, &teaseller, &arr!([s("Oi what do you think you are doing ?"), s("I'm not like those stallholders in Al Kharid"), s("No one steals from my stall..")])).await;
                    return;
                } else {
                    player.player_server_message(MessageType::QUEST, &s("You attempt to steal a cup of tea..."));
                }
            } else if stall.equals(&ThievingStall::GEMS_STALL) {
                player.player_server_message(MessageType::QUEST, &cat!("You attempt to steal gem from the ", object_name));
            } else {
                player.player_server_message(MessageType::QUEST, &cat!("You attempt to steal some ", object_name.replace_all(&s("stall"), &s("")).trim(), " from the ", object_name));
            }
            Functions::delay_1(3).await;
            let mut fail_noun: Str = if stall.equals(&ThievingStall::BAKERS_STALL) { s("cake") } else { object_name.replace_all(&s("stall"), &s("")).trim() };
            if !fail_noun.ends_with(&s("s")) {
                fail_noun = cat!(fail_noun, "s");
            }
            if player.get_skills().get_level(Skill::THIEVING().get().id().unwrap()) < stall.get_required_level() {
                player.message(&cat!("You are not a high enough level to steal the ", fail_noun));
                return;
            }
            let shopkeeper: Npc = Functions::ifnearvisnpc(player, stall.get_owner_id(), 8);
            let mut guard: Npc = null();
            if stall.equals(&ThievingStall::BAKERS_STALL) {
                guard = Functions::ifnearvisnpc(player, NpcId::GUARD_ARDOUGNE.id(), 5);
            } else if stall.equals(&ThievingStall::SILK_STALL) || stall.equals(&ThievingStall::FUR_STALL) {
                guard = Functions::ifnearvisnpc_player_int_ints(player, 5, &arr!([NpcId::KNIGHT.id(), NpcId::GUARD_ARDOUGNE.id()]));
            } else if stall.equals(&ThievingStall::SILVER_STALL) || stall.equals(&ThievingStall::SPICES_STALL) {
                guard = Functions::ifnearvisnpc_player_int_ints(player, 5, &arr!([NpcId::PALADIN.id(), NpcId::KNIGHT.id(), NpcId::GUARD_ARDOUGNE.id()]));
            } else if stall.equals(&ThievingStall::GEMS_STALL) {
                guard = Functions::ifnearvisnpc_player_int_ints(player, 5, &arr!([NpcId::HERO.id(), NpcId::PALADIN.id(), NpcId::KNIGHT.id(), NpcId::GUARD_ARDOUGNE.id()]));
            }
            if !shopkeeper.is_null() {
                if self.can_be_seen(&player.get_world(), shopkeeper.get_x(), shopkeeper.get_y(), player.get_x(), player.get_y()) {
                    Functions::npc_yell(player, &shopkeeper, &arr!([s("Hey thats mine")]));
                    if !player.get_cache().has_key(&cat!("stolenFrom", stall.get_owner_id())) {
                        player.get_cache().store(&cat!("stolenFrom", stall.get_owner_id()), Some(true));
                    }
                    return;
                }
            }
            if !guard.is_null() {
                if self.can_be_seen(&player.get_world(), guard.get_x(), guard.get_y(), player.get_x(), player.get_y()) {
                    Functions::npc_yell(player, &guard, &arr!([s("Hey! Get your hands off there!")]));
                    player.set_attribute(&cat!("stolenFrom", stall.get_owner_id()), &Object::from(true));
                    guard.set_chasing(player);
                    return;
                }
            }
            let random: i32 = DataConversions::random(1, 100);
            let mut selected_loot: Item = null();
            let mut cumm_chance: i32 = 0;
            for loot in stall.f().loot_table.get().each() {
                if cumm_chance + loot.get_chance() >= random {
                    selected_loot = Item::new_int_int(loot.get_id(), loot.get_amount());
                    break;
                }
                cumm_chance += loot.get_chance();
            }
            if selected_loot.is_null() {
                selected_loot = Item::new_int_int(stall.f().loot_table.get().get(0).get_id(), stall.f().loot_table.get().get(0).get_amount());
            }
            player.get_carried_items().get_inventory().add(&selected_loot);
            let loot: Str = if stall.equals(&ThievingStall::GEMS_STALL) { s("gem") } else { selected_loot.get_def(&player.get_world()).get_name().to_lower_case() };
            player.message(&cat!("You steal a ", stall.get_loot_prefix(), loot));
            let stall_xp: i32 = stall.get_xp();
            player.inc_exp(Skill::THIEVING().get().id().unwrap(), stall_xp, true);
            if stall.equals(&ThievingStall::BAKERS_STALL) {
                player.get_cache().put(&s("cakeStolen"), &Instant::now().get_epoch_second().obj());
            } else if stall.equals(&ThievingStall::SILK_STALL) {
                player.get_cache().put(&s("silkStolen"), &Instant::now().get_epoch_second().obj());
            } else if stall.equals(&ThievingStall::FUR_STALL) {
                player.get_cache().put(&s("furStolen"), &Instant::now().get_epoch_second().obj());
            } else if stall.equals(&ThievingStall::SILVER_STALL) {
                player.get_cache().put(&s("silverStolen"), &Instant::now().get_epoch_second().obj());
            } else if stall.equals(&ThievingStall::SPICES_STALL) {
                player.get_cache().put(&s("spiceStolen"), &Instant::now().get_epoch_second().obj());
            } else if stall.equals(&ThievingStall::GEMS_STALL) {
                player.get_cache().put(&s("gemStolen"), &Instant::now().get_epoch_second().obj());
            }
            object.get_world().replace_game_object(object, &GameObject::new_5(&player.get_world(), &object.get_location(), 341, object.get_direction(), object.get_type()));
            object.get_world().delayed_spawn_object(&object.get_loc(), stall.get_respawn_time());
        })
    }
    pub fn handle_chest_thieving<'a>(&'a self, player: &'a Player, obj: &'a GameObject) -> Later<'a, ()> {
        Box::pin(async move {
            let mut reqtemp: i32 = 1;
            let mut respawn_timetmep: i32 = 0;
            let mut loottemp: List<ThievingLootItem> = List::<ThievingLootItem>::new();
            let mut tele_loctemp: Point = null();
            let mut xptemp: i32 = 0;
            match obj.get_id() {
                334 => {
                    reqtemp = 13;
                    xptemp = 30;
                    respawn_timetmep = 10000;
                    loottemp.add(&ThievingLootItem::new(ItemId::COINS.id(), 10, 100));
                }
                335 => {
                    reqtemp = 28;
                    xptemp = 100;
                    respawn_timetmep = 25000;
                    loottemp = self.get_loot_as_list(&arr!([ThievingLootItem::new(ItemId::COINS.id(), 3, 100), ThievingLootItem::new(ItemId::NATURE_RUNE.id(), 1, 100)]));
                }
                336 => {
                    reqtemp = 43;
                    xptemp = 500;
                    respawn_timetmep = 100000;
                    loottemp.add(&ThievingLootItem::new(ItemId::COINS.id(), 50, 100));
                }
                337 => {
                    reqtemp = 59;
                    xptemp = 1000;
                    respawn_timetmep = 250000;
                    loottemp = self.get_loot_as_list(&arr!([ThievingLootItem::new(ItemId::COINS.id(), 500, 100), ThievingLootItem::new(ItemId::BLOOD_RUNE.id(), 2, 100)]));
                    tele_loctemp = Point::location(614, 568);
                }
                338 => {
                    reqtemp = 72;
                    xptemp = 2000;
                    respawn_timetmep = 500000;
                    loottemp = self.get_loot_as_list(&arr!([ThievingLootItem::new(ItemId::COINS.id(), 1000, 100), ThievingLootItem::new(ItemId::RAW_SHARK.id(), 1, 100), ThievingLootItem::new(ItemId::ADAMANTITE_ORE.id(), 1, 100), ThievingLootItem::new(ItemId::UNCUT_SAPPHIRE.id(), 1, 100)]));
                    tele_loctemp = Point::location(523, 606);
                }
                _ => {}
            }
            let req: i32 = reqtemp;
            let respawn_time: i32 = respawn_timetmep;
            let loot: List<ThievingLootItem> = loottemp.clone();
            let tele_loc: Point = tele_loctemp.clone();
            let xp: i32 = xptemp;
            player.message(&s("You search the chest for traps"));
            let make_chest_stuck: bool = false;
            let temp_chest: Shared<GameObject> = Shared::<GameObject>::new();
            if player.get_skills().get_level(Skill::THIEVING().get().id().unwrap()) < req {
                player.message(&s("You find nothing"));
                return;
            }
            if player.get_fatigue() >= 150000 {
                player.message(&s("You are too tired to thieve here"));
                return;
            }
            let check_obj: GameObject = player.get_view_area().get_game_object_3(obj.get_id(), obj.get_x(), obj.get_y());
            if check_obj.is_null() {
                player.message(&s("You find nothing"));
                return;
            }
            player.message(&s("You find a trap on the chest"));
            let mut chest_validation_event: SingleEvent = null();
            if !make_chest_stuck {
                let total_time: i32 = 640 * 8 + respawn_time;
                chest_validation_event = self.schedule_chest_validation(&player.get_world(), total_time, obj);
                temp_chest.set(&GameObject::new_5(&player.get_world(), &obj.get_location(), 340, obj.get_direction(), obj.get_type()));
                Functions::changeloc(obj, &temp_chest.get());
            }
            Functions::delay_1(2).await;
            player.message(&s("You disable the trap"));
            Functions::mes(&arr!([s("You open the chest")]));
            Functions::delay_1(3).await;
            if !make_chest_stuck && !temp_chest.get().is_null() {
                Functions::open_chest(&temp_chest.get());
            } else {
                Functions::changeloc_3(obj, respawn_time, 339);
            }
            let random: i32 = DataConversions::random(1, 100);
            Collections::sort(&loot);
            for l in loot.each() {
                if l.get_chance() >= random {
                    player.get_carried_items().get_inventory().add(&Item::new_int_int(l.get_id(), l.get_amount()));
                }
            }
            player.inc_exp(Skill::THIEVING().get().id().unwrap(), xp, true);
            Functions::mes(&arr!([s("You find treasure inside!")]));
            Functions::delay_1(3).await;
            if !make_chest_stuck {
                if !chest_validation_event.is_null() {
                    chest_validation_event.stop();
                }
                Functions::changeloc_3(obj, respawn_time, 340);
            }
            if !tele_loc.is_null() {
                Functions::mes(&arr!([s("suddenly a second magical trap triggers")]));
                Functions::delay_1(3).await;
                player.teleport_3(tele_loc.get_x(), tele_loc.get_y(), true);
            }
        })
    }
    pub fn schedule_chest_validation(&self, world: &World, total_spawn_time: i32, chest: &GameObject) -> SingleEvent {
        let new_chest: GameObject = GameObject::new_world_point_int_int_int_string(world, &Point::new(chest.get_loc().get_x(), chest.get_loc().get_y()), chest.get_id(), chest.get_direction(), chest.get_type(), &chest.get_owner());
        let chest_validation_event: SingleEvent = ThievingSingleEvent1::new(self, world, &new_chest, world, &null(), total_spawn_time, &s("Delayed chest validation")).up();
        world.get_server().get_game_event_handler().submit(&Runnable::new({ let world = world.clone(); let chest_validation_event = chest_validation_event.clone(); move || { world.get_server().get_game_event_handler().add(&chest_validation_event); } }), &s("Register chest validation"));
        return chest_validation_event.clone();
    }
    pub fn get_loot_as_list(&self, loot_item: &Array<ThievingLootItem>) -> List<ThievingLootItem> {
        let l: List<ThievingLootItem> = List::<ThievingLootItem>::new();
        for loot in loot_item.each() {
            l.add(&loot);
        }
        return l.clone();
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        let formatted_name: Str = obj.get_game_object_def().get_name().to_upper_case().replace_all(&s(" "), &s("_"));
        if formatted_name.contains(&s("STALL")) {
            if obj.get_game_object_def().get_name().equals_ignore_case(&s("empty stall")) {
                return false;
            }
            if !player.get_config().f().member_world.get() {
                player.message(&player.f().member_message.get());
                return false;
            }
            let stall: ThievingStall = ThievingStall::value_of(&formatted_name);
            if !stall.is_null() {
                return true;
            }
        } else if obj.get_id() >= 334 && obj.get_id() <= 339 {
            if !player.get_config().f().member_world.get() {
                player.message(&player.f().member_message.get());
                return false;
            }
            return true;
        } else if obj.get_id() == 340 {
            player.message(&s("It looks like this chest has already been looted"));
            return true;
        } else if obj.get_id() == 379 {
            return true;
        }
        return false;
    }
    pub fn block_op_npc(&self, player: &Player, n: &Npc, command: &Str) -> bool {
        if command.equals_ignore_case(&s("pickpocket")) {
            let mut pickpocket: ThievingPickpocket = null();
            let result1: Result<Flow<bool>, Throwable> = attempt(|| {
                pickpocket = ThievingPickpocket::value_of(&n.get_def().get_name().to_upper_case().replace(&s(" "), &s("_")));
                Flow::Next
            });
            match result1 {
                Ok(Flow::Next) => {}
                Ok(_) => unreachable!(),
                Err(thrown) => {
                    {
                        let e = thrown;
                    }
                }
            }
            if !pickpocket.is_null() {
                if !player.get_config().f().member_world.get() {
                    player.message(&player.f().member_message.get());
                    return false;
                }
                return true;
            } else if n.get_id() == NpcId::CIVILLIAN_PICKPOCKET.id() {
                player.message(&s("Nothing interesting happens"));
            } else {
                player.message(&s("You can't pickpocket that person, it has not been implemented yet"));
            }
        }
        return false;
    }
    pub fn do_pickpocket<'a>(&'a self, player: &'a Player, npc: &'a Npc, pickpocket: ThievingPickpocket) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.in_combat() {
                player.message(&s("I can't get close enough"));
                return;
            }
            if npc.get_id() == NpcId::WORKMAN_UNDERGROUND.id() {
                Functions::npcsay(player, npc, &arr!([s("Hey! trying to steal from me are you ?"), s("What do you think I am - stupid or something !?")])).await;
                Functions::say_3(player, npc, &arr!([s("Err...sorry")])).await;
                return;
            }
            let loot_table: List<ThievingLootItem> = List::<ThievingLootItem>::new_collection(&pickpocket.get_loot_table());
            let thieved_mob_name: Str = npc.get_def().get_name().to_lower_case();
            let thieved_mob_string: Str = if thieved_mob_name.contains(&s("gnome")) || thieved_mob_name.contains(&s("blurberry")) { s("gnome") } else { if thieved_mob_name.contains(&s("watchman")) { s("watchman") } else { thieved_mob_name.clone() } };
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_pickpocket(player, npc, pickpocket, &loot_table, &thieved_mob_string).await;
        })
    }
    pub fn batch_pickpocket<'a>(&'a self, player: &'a Player, npc: &'a Npc, pickpocket: ThievingPickpocket, loot_table: &'a List<ThievingLootItem>, thieved_mob_string: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.in_combat() {
                npc.set_busy(false);
                return;
            }
            if player.get_skills().get_level(Skill::THIEVING().get().id().unwrap()) < pickpocket.get_required_level() {
                player.player_server_message(MessageType::QUEST, &cat!("You need to be a level ", pickpocket.get_required_level(), " thief to pick the ", thieved_mob_string, "'s pocket"));
                npc.set_busy(false);
                return;
            }
            player.player_server_message(MessageType::QUEST, &cat!("You attempt to pick the ", thieved_mob_string, "'s pocket"));
            Functions::delay().await;
            let mut succeeded_pickpocket: bool = self.succeed_thieving(player, pickpocket.get_required_level());
            if SkillCapes::should_activate_3(player, ItemId::THIEVING_CAPE, succeeded_pickpocket) {
                succeeded_pickpocket = true;
                Functions::thinkbubble(&Item::new(ItemId::THIEVING_CAPE.id()));
                Functions::mes(&arr!([cat!("@mag@Your Thieving cape activates, and you successfully pick the ", thieved_mob_string, "'s pocket")]));
            }
            if succeeded_pickpocket {
                player.player_server_message(MessageType::QUEST, &cat!("You pick the ", thieved_mob_string, "'s pocket"));
                let mut selected_loot: Item = null();
                let mut total: i32 = 0;
                for loot in loot_table.each() {
                    total += loot.get_chance();
                }
                let hit: i32 = DataConversions::random(0, total);
                total = 0;
                for loot in loot_table.each() {
                    if loot.get_chance() >= 100 {
                        player.get_carried_items().get_inventory().add(&Item::new_int_int(loot.get_id(), loot.get_amount()));
                        continue;
                    }
                    if hit >= total && hit < total + loot.get_chance() {
                        if loot.get_id() == -1 {
                            player.player_server_message(MessageType::QUEST, &s("You find nothing to steal"));
                            npc.set_busy(false);
                            return;
                        }
                        selected_loot = Item::new_int_int(loot.get_id(), loot.get_amount());
                        break;
                    }
                    total += loot.get_chance();
                }
                if !selected_loot.is_null() {
                    player.get_carried_items().get_inventory().add(&selected_loot);
                }
                player.inc_exp(Skill::THIEVING().get().id().unwrap(), pickpocket.get_xp(), true);
            } else {
                player.player_server_message(MessageType::QUEST, &cat!("You fail to pick the ", thieved_mob_string, "'s pocket"));
                npc.get_update_flags().set_chat_message(&ChatMessage::new_mob_string_mob(npc, &pickpocket.f().shout_message.get(), player));
                Functions::delay().await;
                npc.start_combat(player);
                npc.set_busy(false);
                return;
            }
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                if !player.within_range_entity_int(npc, 1) {
                    player.message(&cat!("The ", thieved_mob_string, " has moved."));
                    npc.set_busy(false);
                    return;
                }
                Functions::delay_1(2).await;
                self.batch_pickpocket(player, npc, pickpocket, loot_table, thieved_mob_string).await;
            } else {
                npc.set_busy(false);
            }
        })
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            let formatted_name: Str = obj.get_game_object_def().get_name().to_upper_case().replace_all(&s(" "), &s("_"));
            if formatted_name.contains(&s("STALL")) {
                if obj.get_game_object_def().get_name().equals_ignore_case(&s("empty stall")) {
                    return;
                }
                let stall: ThievingStall = ThievingStall::value_of(&formatted_name);
                if !stall.is_null() {
                    self.stall_thieving(player, obj, stall).await;
                }
            } else if obj.get_id() >= 334 && obj.get_id() < 339 {
                if command.equals_ignore_case(&s("Open")) {
                    player.player_server_message(MessageType::QUEST, &s("You have activated a trap on the chest"));
                    player.damage(DataConversions::random(0, 8));
                } else {
                    self.handle_chest_thieving(player, obj).await;
                }
            } else if obj.get_id() == 339 {
                player.message(&s("You search the chest for traps"));
                player.message(&s("You find nothing"));
            } else if obj.get_id() == 379 {
                if command.equals_ignore_case(&s("Open")) {
                    player.player_server_message(MessageType::QUEST, &s("This chest is locked"));
                } else {
                    player.player_server_message(MessageType::QUEST, &s("you attempt to pick the lock"));
                    if player.get_skills().get_level(Skill::THIEVING().get().id().unwrap()) < 47 {
                        player.player_server_message(MessageType::QUEST, &s("You are not a high enough level to pick this lock"));
                        return;
                    }
                    if !player.get_carried_items().has_catalog_id_2(ItemId::LOCKPICK.id(), &Optional::of(&Some(false))) {
                        player.player_server_message(MessageType::QUEST, &s("You need a lockpick for this lock"));
                        return;
                    }
                    player.player_server_message(MessageType::QUEST, &s("You manage to pick the lock"));
                    Functions::open_chest(obj);
                    Functions::mes(&arr!([s("You open the chest")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("You find a treasure inside!")]));
                    Functions::delay_1(3).await;
                    player.inc_exp(Skill::THIEVING().get().id().unwrap(), 600, true);
                    Functions::give(player, ItemId::COINS.id(), 20);
                    Functions::give(player, ItemId::STEEL_ARROW_HEADS.id(), 5);
                    player.get_world().replace_game_object(obj, &GameObject::new_5(&player.get_world(), &obj.get_location(), 340, obj.get_direction(), obj.get_type()));
                    player.get_world().delayed_spawn_object(&obj.get_loc(), 150000);
                }
            }
        })
    }
    pub fn can_be_seen(&self, world: &World, from_x: i32, from_y: i32, target_x: i32, target_y: i32) -> bool {
        let mut from_x = from_x;
        let mut from_y = from_y;
        let mut count: i32 = 0;
        let mut stop: bool = false;
        while !stop {
            if ({ let was = count; count += 1; was }) > 10 {
                break;
            }
            if from_y < target_y {
                from_y += 1;
            }
            if from_y > target_y {
                from_y -= 1;
            }
            if from_x >= target_x {
                from_x -= 1;
            }
            if from_x <= target_x {
                from_x += 1;
            }
            if (world.get_tile_2(from_x, from_y).f().traversal_mask.get() as i32) & 64 != 0 {
                stop = true;
                return false;
            }
            if from_x == target_x && from_y == target_y {
                stop = true;
                return true;
            }
        }
        return true;
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        if obj.get_id() >= 93 && obj.get_id() <= 97 || (obj.get_id() >= 99) & (obj.get_id() <= 100) || obj.get_id() == 162 {
            if !player.get_config().f().member_world.get() {
                player.message(&player.f().member_message.get());
                return false;
            }
            return true;
        }
        return false;
    }
    pub fn handle_picklock<'a>(&'a self, obj: &'a GameObject, player: &'a Player, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            let mut req: i32 = 1;
            let mut exp: i32 = 0;
            let mut go_through: bool = false;
            let mut requires_lockpick: bool = false;
            match obj.get_id() {
                93 => {
                    req = 7;
                    exp = 15;
                    if player.get_y() <= 591 {
                        go_through = true;
                    }
                }
                94 => {
                    if obj.get_x() == 586 && obj.get_y() == 581 || obj.get_x() == 539 && obj.get_y() == 599 || obj.get_x() == 581 && obj.get_y() == 580 || obj.get_x() == 581 && obj.get_y() == 761 {
                        req = 16;
                        exp = 60;
                        if player.get_x() == 539 && player.get_y() >= 599 {
                            go_through = true;
                        } else if player.get_x() <= 585 && player.get_y() == 581 {
                            go_through = true;
                        } else if player.get_x() >= 581 && player.get_y() == 580 {
                            go_through = true;
                        } else if player.get_x() == 582 && player.get_y() >= 761 || player.get_x() == 581 && player.get_y() >= 762 {
                            go_through = true;
                        }
                    }
                }
                95 => {
                    req = 31;
                    exp = 100;
                    if player.get_x() <= 556 {
                        go_through = true;
                    }
                }
                96 => {
                    req = 46;
                    exp = 150;
                    if player.get_y() <= 555 {
                        go_through = true;
                    }
                }
                162 => {
                    req = 82;
                    exp = 200;
                    requires_lockpick = true;
                }
                100 => {
                    req = 32;
                    exp = 100;
                    requires_lockpick = true;
                    if player.get_y() >= 103 && player.get_y() <= 107 {
                        go_through = true;
                    }
                }
                99 => {
                    req = 39;
                    exp = 140;
                    requires_lockpick = true;
                    if player.get_x() >= 263 && player.get_x() <= 269 && player.get_y() == 104 || player.get_x() == 266 && player.get_y() >= 100 {
                        go_through = true;
                    }
                }
                97 => {
                    req = 61;
                    exp = 200;
                    if player.get_y() >= 1548 && player.get_x() == 609 {
                        go_through = true;
                    }
                }
                _ => {}
            }
            if click.unwrap() == 0 {
                if go_through {
                    player.message(&s("You go through the door"));
                    Functions::do_door(obj, player);
                } else {
                    player.message(&s("The door is locked"));
                }
            } else if click.unwrap() == 1 {
                if go_through {
                    player.message(&s("You have already unlocked the door"));
                    return;
                }
                let mut repeat: i32 = 1;
                Functions::startbatch(repeat);
                self.batch_picklock(player, obj, req, exp, go_through, requires_lockpick).await;
            }
        })
    }
    pub fn batch_picklock<'a>(&'a self, player: &'a Player, obj: &'a GameObject, req: i32, exp: i32, go_through: bool, requires_lockpick: bool) -> Later<'a, ()> {
        Box::pin(async move {
            player.player_server_message(MessageType::QUEST, &s("you attempt to pick the lock"));
            if Functions::get_current_level(player, Skill::THIEVING().get().id().unwrap()) < req {
                player.player_server_message(MessageType::QUEST, &s("You are not a high enough level to pick this lock"));
                return;
            }
            if !player.get_carried_items().has_catalog_id_2(ItemId::LOCKPICK.id(), &Optional::of(&Some(false))) && requires_lockpick {
                player.player_server_message(MessageType::QUEST, &s("You need a lockpick for this lock"));
                return;
            }
            if Thieving::succeed_pick_lock_thieving(player, req) && !go_through {
                player.player_server_message(MessageType::QUEST, &s("You manage to pick the lock"));
                Functions::do_door(obj, player);
                player.message(&s("You go through the door"));
                player.inc_exp(Skill::THIEVING().get().id().unwrap(), exp, true);
            } else {
                player.player_server_message(MessageType::QUEST, &s("You fail to pick the lock"));
                Functions::updatebatch();
                if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                    Functions::delay().await;
                    self.batch_picklock(player, obj, req, exp, go_through, requires_lockpick).await;
                }
            }
        })
    }
    pub fn on_op_npc<'a>(&'a self, player: &'a Player, n: &'a Npc, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if command.equals_ignore_case(&s("pickpocket")) {
                let npc: Npc = player.get_world().get_npc_5(n.get_id(), player.get_x() - 2, player.get_x() + 2, player.get_y() - 2, player.get_y() + 2);
                if npc.is_null() {
                    return;
                }
                let pickpocket: ThievingPickpocket = ThievingPickpocket::value_of(&n.get_def().get_name().to_upper_case().replace(&s(" "), &s("_")));
                self.do_pickpocket(player, n, pickpocket).await;
            }
        })
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            self.handle_picklock(obj, player, click).await;
        })
    }
}

java_enum! {
    pub ThievingStall(ThievingStallFields) "com.openrsc.server.plugins.authentic.skills.thieving.Thieving$Stall" [] {
        loot_table: List<ThievingLootItem>,
        loot_prefix: Str,
        xp: i32,
        required_level: i32,
        respawn_time: i32,
        owner_id: i32,
    }
    constants {
        TEA_STALL = 0 => |it| it.init(5, 64, NpcId::TEA_SELLER.id(), 5000, &s(""), &arr!([ThievingLootItem::new(ItemId::CUP_OF_TEA.id(), 1, 100)]));
        BAKERS_STALL = 1 => |it| it.init(5, 64, NpcId::BAKER.id(), 5000, &s(""), &arr!([ThievingLootItem::new(ItemId::CAKE.id(), 1, 100)]));
        SILK_STALL = 2 => |it| it.init(20, 96, NpcId::SILK_MERCHANT.id(), 8000, &Thieving::piece_of, &arr!([ThievingLootItem::new(ItemId::SILK.id(), 1, 100)]));
        FUR_STALL = 3 => |it| it.init(35, 144, NpcId::FUR_TRADER.id(), 15000, &Thieving::piece_of, &arr!([ThievingLootItem::new(ItemId::GREY_WOLF_FUR.id(), 1, 100)]));
        SILVER_STALL = 4 => |it| it.init(50, 216, NpcId::SILVER_MERCHANT.id(), 30000, &Thieving::piece_of, &arr!([ThievingLootItem::new(ItemId::SILVER.id(), 1, 100)]));
        SPICES_STALL = 5 => |it| it.init(65, 324, NpcId::SPICE_MERCHANT.id(), 80000, &s("pot of "), &arr!([ThievingLootItem::new(ItemId::SPICE.id(), 1, 100)]));
        GEMS_STALL = 6 => |it| it.init(75, 64, NpcId::GEM_MERCHANT.id(), 180000, &s(""), &arr!([ThievingLootItem::new(ItemId::UNCUT_SAPPHIRE.id(), 1, 65), ThievingLootItem::new(ItemId::UNCUT_EMERALD.id(), 1, 20), ThievingLootItem::new(ItemId::UNCUT_RUBY.id(), 1, 10), ThievingLootItem::new(ItemId::UNCUT_DIAMOND.id(), 1, 5)]));
    }
}

impl ThievingStall {
    pub fn init(&self, req: i32, xp: i32, owner_id: i32, respawn_time: i32, loot_prefix: &Str, loot: &Array<ThievingLootItem>) {
        self.set_xp(xp);
        self.set_respawn_time(respawn_time);
        self.set_required_level(req);
        self.f().owner_id.set(owner_id);
        self.set_loot_prefix(loot_prefix);
        self.f().loot_table.set(List::<ThievingLootItem>::new());
        for loot_item in loot.each() {
            self.f().loot_table.get().add(&loot_item);
        }
        Collections::sort(&self.f().loot_table.get());
    }
    pub fn get_required_level(&self) -> i32 {
        return self.f().required_level.get();
    }
    pub fn set_required_level(&self, required_level: i32) {
        self.f().required_level.set(required_level);
    }
    pub fn get_respawn_time(&self) -> i32 {
        return self.f().respawn_time.get();
    }
    pub fn set_respawn_time(&self, respawn_time: i32) {
        self.f().respawn_time.set(respawn_time);
    }
    pub fn get_xp(&self) -> i32 {
        return self.f().xp.get();
    }
    pub fn set_xp(&self, xp: i32) {
        self.f().xp.set(xp);
    }
    pub fn get_owner_id(&self) -> i32 {
        return self.f().owner_id.get();
    }
    pub fn get_loot_prefix(&self) -> Str {
        return self.f().loot_prefix.get();
    }
    pub fn set_loot_prefix(&self, loot_prefix: &Str) {
        self.f().loot_prefix.set(loot_prefix.clone());
    }
}

class! {
    pub ThievingLootItem(ThievingLootItemFields): Obj, "com.openrsc.server.plugins.authentic.skills.thieving.Thieving$LootItem" [] {
        id: i32,
        amount: i32,
        chance: i32,
    }
    methods {
        COMPARE_TO: fn(&Obj, &Obj) -> i32 = |this, other| ThievingLootItem::of(this).compare_to(ThievingLootItem::of(other));
    }
}

impl ThievingLootItem {
    pub fn new(id: i32, amount: i32, chance: i32) -> Self {
        let this = Self::create();
        this.init(id, amount, chance);
        this
    }
    pub fn init(&self, id: i32, amount: i32, chance: i32) {
        self.f().id.set(id);
        self.f().amount.set(amount);
        self.f().chance.set(chance);
    }
    pub fn get_chance(&self) -> i32 {
        return self.f().chance.get();
    }
    pub fn compare_to(&self, arg0: &ThievingLootItem) -> i32 {
        if self.get_chance() > arg0.get_chance() {
            return 1;
        } else {
            return -1;
        }
        unreachable!()
    }
    pub fn get_amount(&self) -> i32 {
        return self.f().amount.get();
    }
    pub fn get_id(&self) -> i32 {
        return self.f().id.get();
    }
}

class! {
    pub ThievingSingleEvent1(ThievingSingleEvent1Fields): SingleEvent, "com.openrsc.server.plugins.authentic.skills.thieving.Thieving$1" [] {
        outer: Thieving,
        c_world: World,
        c_new_chest: GameObject,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| ThievingSingleEvent1::of(this).action();
    }
}

impl ThievingSingleEvent1 {
    pub fn new(outer: &Thieving, c_world: &World, c_new_chest: &GameObject, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_world.set(c_world.clone());
        this.f().c_new_chest.set(c_new_chest.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        self.f().c_world.get().register_game_object(&self.f().c_new_chest.get());
    }
}

java_enum! {
    pub ThievingPickpocket(ThievingPickpocketFields) "com.openrsc.server.plugins.authentic.skills.thieving.Thieving$Pickpocket" [] {
        loot_table: List<ThievingLootItem>,
        xp: i32,
        required_level: i32,
        shout_message: Str,
    }
    constants {
        MAN = 0 => |it| it.init(1, 32, &s("Oi what do you think you're doing"), &arr!([ThievingLootItem::new(ItemId::COINS.id(), 3, 100)]));
        FARMER = 1 => |it| it.init(10, 58, &s("What do you think you're doing"), &arr!([ThievingLootItem::new(ItemId::COINS.id(), 9, 100)]));
        WARRIOR = 2 => |it| it.init(25, 104, &s("Hey what do you think you're doing"), &arr!([ThievingLootItem::new(ItemId::COINS.id(), 18, 100)]));
        WORKMAN = 3 => |it| it.init(25, 0, &s("Hey what do you think you're doing"), &arr!([ThievingLootItem::new(ItemId::COINS.id(), 10, 30), ThievingLootItem::new(ItemId::SPADE.id(), 1, 20), ThievingLootItem::new(ItemId::BUCKET.id(), 1, 18), ThievingLootItem::new(ItemId::ROPE.id(), 1, 16), ThievingLootItem::new(ItemId::SPECIMEN_BRUSH.id(), 1, 14), ThievingLootItem::new(ItemId::ROCK_SAMPLE_GREEN.id(), 1, 12), ThievingLootItem::new(ItemId::LEATHER_GLOVES.id(), 1, 10), ThievingLootItem::new(ItemId::NOTHING.id(), 0, 8)]));
        ROGUE = 4 => |it| it.init(32, 146, &s("Hey what do you think you're doing"), &arr!([ThievingLootItem::new(ItemId::COINS.id(), 25, 40), ThievingLootItem::new(ItemId::COINS.id(), 40, 30), ThievingLootItem::new(ItemId::WINE.id(), 1, 10), ThievingLootItem::new(ItemId::AIR_RUNE.id(), 8, 10), ThievingLootItem::new(ItemId::LOCKPICK.id(), 1, 10), ThievingLootItem::new(ItemId::POISONED_IRON_DAGGER.id(), 1, 3)]));
        GUARD = 5 => |it| it.init(40, 187, &s("Err what do you think you're doing"), &arr!([ThievingLootItem::new(ItemId::COINS.id(), 30, 100)]));
        KNIGHT = 6 => |it| it.init(55, 337, &s("Err what do you think you're doing"), &arr!([ThievingLootItem::new(ItemId::COINS.id(), 50, 100)]));
        YANILLE_WATCHMAN = 7 => |it| it.init(65, 550, &s("Oi you nasty little thief"), &arr!([ThievingLootItem::new(ItemId::COINS.id(), 60, 100), ThievingLootItem::new(ItemId::BREAD.id(), 1, 100)]));
        PALADIN = 8 => |it| it.init(70, 607, &s("Get your hands off my valuables"), &arr!([ThievingLootItem::new(ItemId::COINS.id(), 80, 100), ThievingLootItem::new(ItemId::CHAOS_RUNE.id(), 1, 100)]));
        GNOME_LOCAL = 9 => |it| it.init(75, 793, &s("Get your hands off my valuables human"), &arr!([ThievingLootItem::new(ItemId::COINS.id(), 200, 22), ThievingLootItem::new(ItemId::COINS.id(), 400, 18), ThievingLootItem::new(ItemId::GOLD.id(), 1, 10), ThievingLootItem::new(ItemId::EARTH_RUNE.id(), 1, 15), ThievingLootItem::new(ItemId::SWAMP_TOAD.id(), 1, 15), ThievingLootItem::new(ItemId::KING_WORM.id(), 1, 20)]));
        GNOME_CHILD = 10 => |it| it.init(75, 793, &s("Get your hands off my valuables human"), &arr!([ThievingLootItem::new(ItemId::COINS.id(), 200, 22), ThievingLootItem::new(ItemId::COINS.id(), 400, 18), ThievingLootItem::new(ItemId::GOLD.id(), 1, 10), ThievingLootItem::new(ItemId::EARTH_RUNE.id(), 1, 15), ThievingLootItem::new(ItemId::SWAMP_TOAD.id(), 1, 15), ThievingLootItem::new(ItemId::KING_WORM.id(), 1, 20)]));
        GNOME_TRAINER = 11 => |it| it.init(75, 793, &s("Get your hands off my valuables human"), &arr!([ThievingLootItem::new(ItemId::COINS.id(), 200, 22), ThievingLootItem::new(ItemId::COINS.id(), 400, 18), ThievingLootItem::new(ItemId::GOLD.id(), 1, 10), ThievingLootItem::new(ItemId::EARTH_RUNE.id(), 1, 15), ThievingLootItem::new(ItemId::SWAMP_TOAD.id(), 1, 15), ThievingLootItem::new(ItemId::KING_WORM.id(), 1, 20)]));
        GNOME_WAITER = 12 => |it| it.init(75, 793, &s("Get your hands off my valuables human"), &arr!([ThievingLootItem::new(ItemId::COINS.id(), 200, 22), ThievingLootItem::new(ItemId::COINS.id(), 400, 18), ThievingLootItem::new(ItemId::GOLD.id(), 1, 10), ThievingLootItem::new(ItemId::EARTH_RUNE.id(), 1, 15), ThievingLootItem::new(ItemId::SWAMP_TOAD.id(), 1, 15), ThievingLootItem::new(ItemId::KING_WORM.id(), 1, 20)]));
        BLURBERRY_BARMAN = 13 => |it| it.init(75, 793, &s("Get your hands off my valuables human"), &arr!([ThievingLootItem::new(ItemId::COINS.id(), 200, 22), ThievingLootItem::new(ItemId::COINS.id(), 400, 18), ThievingLootItem::new(ItemId::GOLD.id(), 1, 10), ThievingLootItem::new(ItemId::EARTH_RUNE.id(), 1, 15), ThievingLootItem::new(ItemId::SWAMP_TOAD.id(), 1, 15), ThievingLootItem::new(ItemId::KING_WORM.id(), 1, 20)]));
        HERO = 14 => |it| it.init(80, 1093, &s("Get your hands off my valuables"), &arr!([ThievingLootItem::new(ItemId::COINS.id(), 100, 25), ThievingLootItem::new(ItemId::COINS.id(), 200, 15), ThievingLootItem::new(ItemId::COINS.id(), 300, 10), ThievingLootItem::new(ItemId::FIRE_ORB.id(), 1, 10), ThievingLootItem::new(ItemId::WINE.id(), 1, 14), ThievingLootItem::new(ItemId::GOLD.id(), 1, 5), ThievingLootItem::new(ItemId::DEATH_RUNE.id(), 2, 10), ThievingLootItem::new(ItemId::BLOOD_RUNE.id(), 1, 5), ThievingLootItem::new(ItemId::DIAMOND.id(), 1, 1)]));
    }
}

impl ThievingPickpocket {
    pub fn init(&self, req: i32, xp: i32, shout_message: &Str, possible_loot: &Array<ThievingLootItem>) {
        self.f().xp.set(xp);
        self.f().required_level.set(req);
        self.f().shout_message.set(shout_message.clone());
        self.f().loot_table.set(List::<ThievingLootItem>::new());
        for loot_item in possible_loot.each() {
            self.f().loot_table.get().add(&loot_item);
        }
        Collections::sort(&self.f().loot_table.get());
    }
    pub fn get_required_level(&self) -> i32 {
        return self.f().required_level.get();
    }
    pub fn get_loot_table(&self) -> List<ThievingLootItem> {
        return self.f().loot_table.get();
    }
    pub fn get_xp(&self) -> i32 {
        return self.f().xp.get();
    }
}
