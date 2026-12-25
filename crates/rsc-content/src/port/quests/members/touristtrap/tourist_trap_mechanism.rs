// Translated from com.openrsc.server.plugins.authentic.quests.members.touristtrap.Tourist_Trap_Mechanism by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub TouristTrapMechanism(TouristTrapMechanismFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.touristtrap.Tourist_Trap_Mechanism" [RemoveObjTrigger, UseNpcTrigger, OpLocTrigger, UseLocTrigger, UseInvTrigger, TakeObjTrigger, DropObjTrigger, TalkNpcTrigger] {
    }
    methods {
        REMOVE_OBJ_TRIGGER_BLOCK_REMOVE_OBJ: fn(&Obj, &Player, Option<i32>, &UnequipRequest) -> bool = |this, player, inv_index, request| TouristTrapMechanism::of(this).block_remove_obj(player, inv_index, request);
        REMOVE_OBJ_TRIGGER_ON_REMOVE_OBJ: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b UnequipRequest) -> Later<'b, ()> = |this, player, inv_index, request| TouristTrapMechanism::of(this).on_remove_obj(player, inv_index, request);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| TouristTrapMechanism::of(this).block_use_npc(player, npc, item);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, npc, item| TouristTrapMechanism::of(this).on_use_npc(player, npc, item);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| TouristTrapMechanism::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| TouristTrapMechanism::of(this).on_op_loc(player, obj, command);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| TouristTrapMechanism::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| TouristTrapMechanism::of(this).on_use_loc(player, obj, item);
        USE_INV_TRIGGER_BLOCK_USE_INV: fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool = |this, player, inv_index, item1, item2| TouristTrapMechanism::of(this).block_use_inv(player, inv_index, item1, item2);
        USE_INV_TRIGGER_ON_USE_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()> = |this, player, inv_index, item1, item2| TouristTrapMechanism::of(this).on_use_inv(player, inv_index, item1, item2);
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, item| TouristTrapMechanism::of(this).block_take_obj(player, item);
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, item| TouristTrapMechanism::of(this).on_take_obj(player, item);
        DROP_OBJ_TRIGGER_BLOCK_DROP_OBJ: fn(&Obj, &Player, Option<i32>, &Item, Option<bool>) -> bool = |this, player, inv_index, item, from_inventory| TouristTrapMechanism::of(this).block_drop_obj(player, inv_index, item, from_inventory);
        DROP_OBJ_TRIGGER_ON_DROP_OBJ: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, Option<bool>) -> Later<'b, ()> = |this, player, inv_index, item, from_inventory| TouristTrapMechanism::of(this).on_drop_obj(player, inv_index, item, from_inventory);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| TouristTrapMechanism::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| TouristTrapMechanism::of(this).on_talk_npc(player, n);
    }
}

impl TouristTrapMechanism {
    #[allow(non_snake_case)]
    pub fn MINING_CAVE() -> &'static Field<i32> {
        static_field!(i32 = 963)
    }
    #[allow(non_snake_case)]
    pub fn MINING_CART() -> &'static Field<i32> {
        static_field!(i32 = 976)
    }
    #[allow(non_snake_case)]
    pub fn MINING_CAVE_BACK() -> &'static Field<i32> {
        static_field!(i32 = 964)
    }
    #[allow(non_snake_case)]
    pub fn TRACK() -> &'static Field<i32> {
        static_field!(i32 = 974)
    }
    #[allow(non_snake_case)]
    pub fn MINING_BARREL() -> &'static Field<i32> {
        static_field!(i32 = 967)
    }
    #[allow(non_snake_case)]
    pub fn LIFT_PLATFORM() -> &'static Field<i32> {
        static_field!(i32 = 977)
    }
    #[allow(non_snake_case)]
    pub fn LIFT_UP() -> &'static Field<i32> {
        static_field!(i32 = 966)
    }
    #[allow(non_snake_case)]
    pub fn MINING_CART_ABOVE() -> &'static Field<i32> {
        static_field!(i32 = 1025)
    }
    #[allow(non_snake_case)]
    pub fn DISTURBED_SAND1() -> &'static Field<i32> {
        static_field!(i32 = 944)
    }
    #[allow(non_snake_case)]
    pub fn DISTURBED_SAND2() -> &'static Field<i32> {
        static_field!(i32 = 945)
    }
    #[allow(non_snake_case)]
    pub fn protoDartSmithRates() -> &'static Field<Array<f64>> {
        static_field!(Array<f64> = null())
    }
    #[allow(non_snake_case)]
    pub fn protoDartFletchRates() -> &'static Field<Array<f64>> {
        static_field!(Array<f64> = null())
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_remove_obj(&self, player: &Player, inv_index: Option<i32>, request: &UnequipRequest) -> bool {
        return (request.f().item.get().get_catalog_id() == ItemId::SLAVES_ROBE_BOTTOM.id() || request.f().item.get().get_catalog_id() == ItemId::SLAVES_ROBE_TOP.id()) && request.f().player.get().get_location().in_tourist_trap_cave() && request.f().player.get().get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) != -1;
    }
    pub fn on_remove_obj<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, request: &'a UnequipRequest) -> Later<'a, ()> {
        Box::pin(async move {
            let item: Item = request.f().item.get();
            let request_player: Player = request.f().player.get();
            if (item.get_catalog_id() == ItemId::SLAVES_ROBE_BOTTOM.id() || item.get_catalog_id() == ItemId::SLAVES_ROBE_TOP.id()) && request_player.get_location().in_tourist_trap_cave() && request_player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) != -1 {
                if !request_player.get_carried_items().get_equipment().unequip_item(&UnequipRequest::new_4(&request_player, &item, UnequipRequestRequestType::CHECK_IF_EQUIPMENT_TAB, Some(true))) {
                    return;
                }
                let n: Npc = Functions::ifnearvisnpc(&request_player, NpcId::MERCENARY.id(), 5);
                if !n.is_null() {
                    n.teleport(request_player.get_x(), request_player.get_y());
                    request_player.teleport(request_player.get_x(), request_player.get_y());
                    Functions::delay().await;
                    Functions::npcsay(&request_player, &n, &arr!([s("Oi! What are you doing down here?"), s("You're no slave!")])).await;
                    n.start_combat(&request_player);
                } else {
                    request_player.teleport(request_player.get_x(), request_player.get_y());
                    let new_npc: Npc = Functions::addnpc_world_int_int_int_int(&request_player.get_world(), NpcId::MERCENARY.id(), request_player.get_x(), request_player.get_y(), 30000);
                    Functions::delay().await;
                    Functions::npcsay(&request_player, &new_npc, &arr!([s("Oi! What are you doing down here?"), s("You're no slave!")])).await;
                    new_npc.start_combat(&request_player);
                }
            }
        })
    }
    pub fn is_pineapple_based(&self, item: &Item) -> bool {
        return !item.get_noted() && DataConversions::in_array(&arr!([ItemId::TENTI_PINEAPPLE.id(), ItemId::PINEAPPLE.id(), ItemId::FRESH_PINEAPPLE.id(), ItemId::PINEAPPLE_CHUNKS.id(), ItemId::PINEAPPLE_RING.id()]), item.get_catalog_id());
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return item.get_catalog_id() == ItemId::TECHNICAL_PLANS.id() && npc.get_id() == NpcId::BEDABIN_NOMAD_GUARD.id() || item.get_catalog_id() == ItemId::TECHNICAL_PLANS.id() && npc.get_id() == NpcId::AL_SHABIM.id() || self.is_pineapple_based(item) && npc.get_id() == NpcId::MERCENARY_ESCAPEGATES.id() || item.get_catalog_id() == ItemId::MINING_BARREL.id() && npc.get_id() == NpcId::ANA.id();
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::TECHNICAL_PLANS.id() && npc.get_id() == NpcId::BEDABIN_NOMAD_GUARD.id() {
                if player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) > 7 || player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) == -1 {
                    Functions::npcsay(player, npc, &arr!([s("Sorry, but you can't use the tent without permission."), s("But thanks for all your help with the Bedabin people."), s("And we'll take those plans off your hands as well!")])).await;
                } else if player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) == 6 || player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) == 7 {
                    Functions::npcsay(player, npc, &arr!([s("Ok, you can go in, Al Shabim has told me about you.")])).await;
                    player.teleport(171, 792);
                } else if player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) >= 0 {
                    Functions::npcsay(player, npc, &arr!([s("Hmm, those plans look interesting."), s("Go and show them to Al Shabim..."), s("I'm sure he'll be pleased to see them.")])).await;
                }
            } else if item.get_catalog_id() == ItemId::TECHNICAL_PLANS.id() && npc.get_id() == NpcId::AL_SHABIM.id() {
                TouristTrap::indirect_talkto_al_shabim(player, npc).await;
            } else if !item.get_noted() && self.is_pineapple_based(item) && npc.get_id() == NpcId::MERCENARY_ESCAPEGATES.id() {
                if item.get_catalog_id() == ItemId::TENTI_PINEAPPLE.id() {
                    player.get_carried_items().remove(&Item::new(ItemId::TENTI_PINEAPPLE.id()));
                    Functions::npcsay(player, npc, &arr!([s("Great! Just what I've been looking for!"), s("Mmmmmmm, delicious!!"), s("Oh, this is soo nice!"), s("Mmmmm, *SLURP*"), s("Yummmm....Oh yes, this is great.")])).await;
                    if player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) == 8 {
                        player.update_quest_stage(ServerConstantsQuests::TOURIST_TRAP, 9);
                    }
                } else {
                    Functions::npcsay(player, npc, &arr!([s("Oh great!")])).await;
                    Functions::mes(&arr!([s("The guard rolls his eyes in glee.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("and takes a bite of the pineapple.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("His face turns from pleasure to pain as he spits the mouthful of pineapple out.")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, npc, &arr!([s("Yeuch!"), s("That's awful! That's not Tenti pineapple,"), s("Get me some Tenti pineapple if you know what's good for you.")])).await;
                }
            } else if item.get_catalog_id() == ItemId::MINING_BARREL.id() && npc.get_id() == NpcId::ANA.id() {
                if player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) == -1 {
                    player.message(&s("You have already completed this quest."));
                    Functions::npcsay(player, npc, &arr!([s("I think you might have me confused with someone else.")])).await;
                    return;
                }
                if !player.get_carried_items().has_catalog_id_2(ItemId::ANA_IN_A_BARREL.id(), &Optional::of(&Some(false))) {
                    let is_first_time: bool = !player.get_cache().has_key(&s("tried_ana_barrel"));
                    if player.get_cache().has_key(&s("ana_lift")) || player.get_cache().has_key(&s("ana_cart")) || player.get_cache().has_key(&s("ana_in_cart")) {
                        Functions::mes(&arr!([s("Oh, here's Ana, the guards must have discovered her.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("And sent her back to the mines...")]));
                        Functions::delay_1(3).await;
                    }
                    if is_first_time {
                        Functions::npcsay(player, npc, &arr!([s("Hey, what do you think you're doing?"), s("Harumph!")])).await;
                    } else {
                        Functions::npcsay(player, npc, &arr!([s("Hey, what do you think you're doing?"), s("Leave me alone and let me get on with my work."), s("Else we'll both be in trouble."), s("Oh no, NOT AGAIN!"), s("Harumph!")])).await;
                    }
                    Functions::say_3(player, npc, &arr!([s("Shush...It's for your own good!")])).await;
                    Functions::mes(&arr!([s("You manage to squeeze Ana into the barrel,")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("despite her many complaints.")]));
                    Functions::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(ItemId::MINING_BARREL.id()));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::ANA_IN_A_BARREL.id()));
                    if !npc.is_null() {
                        npc.remove();
                    }
                    if is_first_time {
                        player.get_cache().store(&s("tried_ana_barrel"), Some(true));
                    }
                } else {
                    player.message(&s("You already have Ana in a barrel, you can't get two in there!"));
                }
            }
        })
    }
    pub fn make_dart_tip<'a>(&'a self, player: &'a Player, obj: &'a GameObject) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 1006 {
                if !player.get_carried_items().has_catalog_id_2(ItemId::TECHNICAL_PLANS.id(), &Optional::of(&Some(false))) {
                    Functions::mes(&arr!([s("This anvil is experimental...")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("You need detailed plans of the item you want to make in order to use it.")]));
                    return;
                }
                Functions::mes(&arr!([s("Do you want to follow the technical plans ?")]));
                let menu: i32 = Functions::multi(player, &arr!([s("Yes. I'd like to try."), s("No, not just yet.")])).await;
                if menu == 0 {
                    if !player.get_carried_items().has_catalog_id_2(ItemId::HAMMER.id(), &Optional::of(&Some(false))) {
                        player.message(&s("You need a hammer to work anything on the anvil."));
                        return;
                    }
                    if Functions::get_current_level(player, Skill::SMITHING().get().id().unwrap()) < 20 {
                        player.message(&s("You need level 20 in smithing before you can attempt this."));
                        return;
                    }
                    Functions::mes(&arr!([s("You begin experimenting in forging the weapon...")]));
                    Functions::delay_1(2).await;
                    player.get_carried_items().remove(&Item::new(ItemId::BRONZE_BAR.id()));
                    Functions::mes(&arr!([s("You follow the plans carefully.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("And after a long time of careful work.")]));
                    Functions::delay_1(2).await;
                    if TouristTrapMechanism::proto_dart_smith_successful(player.get_skills().get_level(Skill::SMITHING().get().id().unwrap())) {
                        Functions::mes(&arr!([s("You finally manage to forge a sharp, pointed...")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("... dart tip...")]));
                        Functions::delay_1(2).await;
                        if !player.get_carried_items().has_catalog_id_2(ItemId::PROTOTYPE_DART_TIP.id(), &Optional::of(&Some(false))) {
                            Functions::give(player, ItemId::PROTOTYPE_DART_TIP.id(), 1);
                        }
                        Functions::mes(&arr!([s("You study the technical plans even more...")]));
                        Functions::mes(&arr!([s("You need to attach feathers to the tip to complete the weapon.")]));
                    } else {
                        Functions::mes(&arr!([s("You waste the bronze bar through an unlucky accident.")]));
                    }
                } else if menu == 1 {
                    player.message(&s("You decide not follow the technical plans."));
                }
            }
        })
    }
    pub fn attach_feathers_to_prototype<'a>(&'a self, player: &'a Player, i: &'a Item, i2: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::compare_items_ids(i, i2, ItemId::FEATHER.id(), ItemId::PROTOTYPE_DART_TIP.id()) {
                if !Functions::ifheld_3(player, ItemId::FEATHER.id(), 10) {
                    player.message(&s("You need at least ten feathers to make this item."));
                    return;
                }
                if Functions::get_current_level(player, Skill::FLETCHING().get().id().unwrap()) < 10 {
                    player.message(&s("You need a fletching level of at least 10 to complete this."));
                    return;
                }
                Functions::mes(&arr!([s("You try to attach feathers to the bronze dart tip.")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("Following the plans is tricky, but you persevere.")]));
                Functions::delay_1(2).await;
                if player.get_carried_items().remove(&Item::new_int_int(ItemId::FEATHER.id(), 10)) == -1 {
                    return;
                }
                if TouristTrapMechanism::proto_dart_fletch_successful(player.get_skills().get_level(Skill::FLETCHING().get().id().unwrap())) {
                    Functions::mes(&arr!([s("You succesfully attach the feathers to the dart tip.")]));
                    Functions::delay_1(2).await;
                    if player.get_carried_items().remove(&Item::new(ItemId::PROTOTYPE_DART_TIP.id())) == -1 {
                        return;
                    }
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::PROTOTYPE_THROWING_DART.id()));
                    player.inc_exp(Skill::FLETCHING().get().id().unwrap(), Functions::get_max_level(player, Skill::FLETCHING().get().id().unwrap()) * 50, true);
                } else {
                    Functions::mes(&arr!([s("An unlucky accident causes you to waste the feathers.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("But you feel that you're close to making this item though.")]));
                }
            }
        })
    }
    pub fn get_into_cart_successful(&self, player: &Player) -> bool {
        let random: i32 = DataConversions::get_random().below(5);
        if random == 4 || random == 3 {
            return false;
        } else {
            return true;
        }
        unreachable!()
    }
    pub fn proto_dart_smith_successful(smithing_level: i32) -> bool {
        if TouristTrapMechanism::protoDartSmithRates().get().is_null() {
            TouristTrapMechanism::define_success_rates();
        }
        let success_rate: f64 = TouristTrapMechanism::protoDartSmithRates().get().at(smithing_level);
        let roll: f64 = Math::random();
        return success_rate > roll;
    }
    pub fn proto_dart_fletch_successful(fletching_level: i32) -> bool {
        if TouristTrapMechanism::protoDartFletchRates().get().is_null() {
            TouristTrapMechanism::define_success_rates();
        }
        let success_rate: f64 = TouristTrapMechanism::protoDartFletchRates().get().at(fletching_level);
        let roll: f64 = Math::random();
        return success_rate > roll;
    }
    pub fn define_success_rates() {
        let max_level_to_calc_for: i32 = 138;
        TouristTrapMechanism::protoDartSmithRates().set(Array::<f64>::new(max_level_to_calc_for));
        for level in 0..max_level_to_calc_for {
            if level >= 20 {
                TouristTrapMechanism::protoDartSmithRates().get().set(level, Formulae::interp(61.0, 245.0, level));
            }
        }
        TouristTrapMechanism::protoDartFletchRates().set(Array::<f64>::new(max_level_to_calc_for));
        for level in 0..max_level_to_calc_for {
            if level >= 10 {
                TouristTrapMechanism::protoDartFletchRates().get().set(level, Formulae::interp(61.0, 254.0, level));
            }
        }
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return Functions::in_array_object_objects(&obj.get_id().obj(), &arr!([TouristTrapMechanism::DISTURBED_SAND1().get().obj(), TouristTrapMechanism::DISTURBED_SAND2().get().obj(), Object::from(1006_i32), TouristTrapMechanism::MINING_CAVE().get().obj(), TouristTrapMechanism::MINING_CAVE_BACK().get().obj(), TouristTrapMechanism::MINING_CART().get().obj(), TouristTrapMechanism::MINING_BARREL().get().obj(), TouristTrapMechanism::TRACK().get().obj(), TouristTrapMechanism::LIFT_PLATFORM().get().obj(), TouristTrapMechanism::LIFT_UP().get().obj(), TouristTrapMechanism::MINING_CART_ABOVE().get().obj()]));
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == TouristTrapMechanism::DISTURBED_SAND1().get() {
                if command.equals(&s("look")) {
                    if player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) <= 0 {
                        Functions::mes(&arr!([s("You see some footsteps in the sand.")]));
                        Functions::delay_1(3).await;
                    } else {
                        Functions::mes(&arr!([s("This looks like some disturbed sand.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("footsteps seem to be heading of towards the south west.")]));
                        Functions::delay_1(3).await;
                    }
                } else if command.equals(&s("search")) {
                    if player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) <= 0 {
                        Functions::mes(&arr!([s("You just see some footsteps in the sand.")]));
                        Functions::delay_1(3).await;
                    } else {
                        Functions::mes(&arr!([s("You search the footsteps more closely.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You can see that there are five sets of footprints.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("One set of footprints seems lighter than the others.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("The four other footsteps were made by heavier people with boots.")]));
                        Functions::delay_1(3).await;
                    }
                }
            } else if obj.get_id() == TouristTrapMechanism::DISTURBED_SAND2().get() {
                if command.equals(&s("look")) {
                    if player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) <= 0 {
                        Functions::mes(&arr!([s("You just see some footsteps in the sand.")]));
                        Functions::delay_1(3).await;
                    } else {
                        Functions::mes(&arr!([s("You find footsteps heading south.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("And this time evidence of a struggle...")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("The footsteps head off due south.")]));
                        Functions::delay_1(3).await;
                    }
                } else if command.equals(&s("search")) {
                    if player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) <= 0 {
                        Functions::mes(&arr!([s("You just see some footsteps in the sand!")]));
                        Functions::delay_1(3).await;
                    } else {
                        Functions::mes(&arr!([s("You search the area thoroughly...")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You notice something colourful in the sand.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You dig around and find a piece of red silk scarf.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("It looks as if Ana has been this way!")]));
                        Functions::delay_1(3).await;
                    }
                }
            } else if obj.get_id() == 1006 {
                self.make_dart_tip(player, obj).await;
            } else if obj.get_id() == TouristTrapMechanism::MINING_CAVE_BACK().get() {
                if player.get_carried_items().has_catalog_id_2(ItemId::ANA_IN_A_BARREL.id(), &Optional::of(&Some(false))) {
                    self.fail_cave_ana_in_barrel(player, &null()).await;
                    return;
                }
                Functions::mes(&arr!([s("You walk into the dark of the cavern...")]));
                Functions::delay_1(3).await;
                player.message(&s("And emerge in a different part of this huge underground complex."));
                player.teleport(84, 3640);
            } else if obj.get_id() == TouristTrapMechanism::MINING_CAVE().get() {
                let n: Npc = Functions::ifnearvisnpc(player, NpcId::MERCENARY_ESCAPEGATES.id(), 10);
                if (!player.get_carried_items().get_equipment().has_equipped(ItemId::SLAVES_ROBE_BOTTOM.id()) || !player.get_carried_items().get_equipment().has_equipped(ItemId::SLAVES_ROBE_TOP.id())) && player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) != -1 {
                    player.message(&s("This guard looks as if he's been down here a while."));
                    Functions::npcsay(player, &n, &arr!([s("Hey, you're no slave!")])).await;
                    Functions::npcsay(player, &n, &arr!([s("What are you doing down here?")])).await;
                    n.set_chasing(player);
                    Functions::mes(&arr!([s("More guards rush to catch you.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("You are roughed up a bit by the guards as you're manhandlded to a cell.")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, &n, &arr!([s("Into the cell you go! I hope this teaches you a lesson.")])).await;
                    player.teleport(89, 801);
                    return;
                }
                if player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) >= 9 || player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) == -1 {
                    Functions::mes(&arr!([s("You walk into the dark of the cavern...")]));
                    Functions::delay_1(3).await;
                    player.message(&s("And emerge in a different part of this huge underground complex."));
                    player.teleport(76, 3640);
                    return;
                }
                player.message(&s("Two guards block your way further into the caves"));
                if !n.is_null() {
                    Functions::npcsay(player, &n, &arr!([s("Hey you, move away from there!")])).await;
                }
            } else if obj.get_id() == TouristTrapMechanism::MINING_CART().get() {
                if command.equals(&s("look")) {
                    if obj.get_x() == 62 && obj.get_y() == 3639 {
                        player.message(&s("This cart is being unloaded into this section of the mine."));
                        player.message(&s("Before being sent back for another load."));
                    } else {
                        player.message(&s("This mine cart is being loaded up with new rocks and stone."));
                        player.message(&s("It gets sent to a different section of the mine for unloading."));
                    }
                } else if command.equals(&s("search")) {
                    player.message(&s("You search the mine cart."));
                    if player.get_carried_items().has_catalog_id_2(ItemId::ANA_IN_A_BARREL.id(), &Optional::of(&Some(false))) {
                        player.message(&s("There isn't enough space for both you and Ana in the cart."));
                        return;
                    }
                    player.message(&s("There may be just enough space to squeeze yourself into the cart."));
                    player.message(&s("Would you like to try?"));
                    let menu: i32 = Functions::multi(player, &arr!([s("Yes, of course."), s("No Thanks, it looks pretty dangerous.")])).await;
                    if menu == 0 {
                        if self.get_into_cart_successful(player) {
                            player.message(&s("You succeed!"));
                            if obj.get_x() == 56 && obj.get_y() == 3631 {
                                player.teleport(62, 3640);
                            } else if obj.get_x() == 62 && obj.get_y() == 3639 {
                                player.teleport(55, 3632);
                            }
                        } else {
                            player.message(&s("You fail to fit yourself into the cart in time before it starts it's journey."));
                            player.message(&s("You fall and hurt yourself."));
                            player.damage(2);
                        }
                    } else if menu == 1 {
                        player.message(&s("You decide not to get into the dangerous looking mine cart."));
                    }
                }
            } else if obj.get_id() == TouristTrapMechanism::TRACK().get() {
                player.message(&s("You see that this track is too dangerous to cross."));
                player.message(&s("High speed carts are crossing the track most of the time."));
            } else if obj.get_id() == TouristTrapMechanism::MINING_BARREL().get() {
                if player.get_cache().has_key(&s("ana_is_up")) {
                    if player.get_carried_items().has_catalog_id_2(ItemId::MINING_BARREL.id(), &Optional::of(&Some(false))) {
                        player.message(&s("You can only manage one of these at a time."));
                        return;
                    }
                    Functions::mes(&arr!([s("You find the barrel with ana in it.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("@gre@Ana: Let me out of here, I feel sick!")]));
                    Functions::delay_1(3).await;
                    Functions::give(player, ItemId::ANA_IN_A_BARREL.id(), 1);
                    player.get_cache().remove(&s("ana_is_up"));
                    return;
                }
                if player.get_cache().has_key(&s("ana_cart")) {
                    if player.get_carried_items().has_catalog_id_2(ItemId::MINING_BARREL.id(), &Optional::of(&Some(false))) {
                        player.message(&s("You can only manage one of these at a time."));
                        return;
                    }
                    player.message(&s("You search the barrels and find the one with Ana in it."));
                    player.message(&s("@gre@Ana: Let me out!"));
                    Functions::give(player, ItemId::ANA_IN_A_BARREL.id(), 1);
                    player.get_cache().remove(&s("ana_cart"));
                    return;
                }
                if player.get_carried_items().has_catalog_id_2(ItemId::ANA_IN_A_BARREL.id(), &Optional::of(&Some(false))) {
                    player.message(&s("You cannot carry another barrel while you're carrying Ana."));
                    return;
                }
                if player.get_cache().has_key(&s("ana_lift")) {
                    player.message(&s("You search for Ana, but cannot find her."));
                }
                player.message(&s("This barrel is quite big, but you may be able to carry one. "));
                player.message(&s("Would you like to take one?"));
                let menu: i32 = Functions::multi(player, &arr!([s("Yeah, cool!"), s("No thanks.")])).await;
                if menu == 0 {
                    if player.get_carried_items().has_catalog_id_2(ItemId::MINING_BARREL.id(), &Optional::of(&Some(false))) {
                        player.message(&s("You can only manage one of these at a time."));
                    } else {
                        player.message(&s("You take the barrel, it's not that heavy, just awkward."));
                        Functions::give(player, ItemId::MINING_BARREL.id(), 1);
                    }
                } else if menu == 1 {
                    player.message(&s("You decide not to take the barrel."));
                }
            } else if obj.get_id() == TouristTrapMechanism::LIFT_PLATFORM().get() {
                let n: Npc = Functions::ifnearvisnpc(player, NpcId::MERCENARY_LIFTPLATFORM.id(), 5);
                if !n.is_null() {
                    if player.get_carried_items().has_catalog_id_2(ItemId::ANA_IN_A_BARREL.id(), &Optional::of(&Some(false))) {
                        self.ana_to_lift(player, &n).await;
                        return;
                    }
                    Functions::npcsay(player, &n, &arr!([s("Hey there, what do you want?")])).await;
                    let menu: i32 = Functions::multi_3(player, &n, &arr!([s("What is this thing?"), s("Can I use this?")])).await;
                    if menu == 0 {
                        self.repeat_lift_dialogue(player, &n, TouristTrapMechanismRepeatLift::THING).await;
                    } else if menu == 1 {
                        self.repeat_lift_dialogue(player, &n, TouristTrapMechanismRepeatLift::USETHIS).await;
                    }
                }
            } else if obj.get_id() == TouristTrapMechanism::LIFT_UP().get() {
                player.message(&s("You pull on the winch"));
                if player.get_cache().has_key(&s("ana_lift")) {
                    Functions::mes(&arr!([s("You see a barrel coming to the surface.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Before too long you haul it onto the side.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("The barrel seems quite heavy and you hear a muffled sound coming from inside.")]));
                    Functions::delay_1(3).await;
                    player.message(&s("@gre@Ana: Get me OUT OF HERE!"));
                    player.get_cache().remove(&s("ana_lift"));
                    if !player.get_cache().has_key(&s("ana_is_up")) {
                        player.get_cache().store(&s("ana_is_up"), Some(true));
                    }
                } else {
                    player.message(&s("You pull on the winch and a heavy barrel filled with stone comes to the surface."));
                }
            } else if obj.get_id() == TouristTrapMechanism::MINING_CART_ABOVE().get() {
                player.message(&s("You search the mine cart."));
                if player.get_carried_items().has_catalog_id_2(ItemId::ANA_IN_A_BARREL.id(), &Optional::of(&Some(false))) {
                    Functions::mes(&arr!([s("There should be enough space for Ana (in the barrel) to go on here.")]));
                    Functions::delay_1(3).await;
                }
                if player.get_cache().has_key(&s("ana_in_cart")) {
                    Functions::mes(&arr!([s("You can see the barrel with Ana in it on the cart already.")]));
                    Functions::delay_1(3).await;
                }
                Functions::mes(&arr!([s("There is space on the cart for you get on, would you like to try?")]));
                Functions::delay_1(3).await;
                let menu: i32 = Functions::multi(player, &arr!([s("Yes, I'll get on."), s("No, I've got other plans."), s("Attract mine cart drivers attention.")])).await;
                if menu == 0 {
                    player.message(&s("You decide to climb onto the cart."));
                    if player.get_cache().has_key(&s("ana_in_cart")) {
                        Functions::mes(&arr!([s("You hear Ana starting to bang on the barrel for her to be let out.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("@gre@Ana: Get me out of here, I'm suffocating!")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("@gre@Ana: It smells like dwarven underwear in here!")]));
                        Functions::delay_1(3).await;
                    }
                    player.teleport(86, 808);
                    if player.get_cache().has_key(&s("rescue")) {
                        Functions::mes(&arr!([s("As soon as you get on the cart, it starts to move.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("Before too long you are past the gates.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You jump off the cart taking Ana with you.")]));
                        Functions::delay_1(3).await;
                        player.teleport(106, 806);
                        player.get_cache().remove(&s("rescue"));
                        Functions::give(player, ItemId::ANA_IN_A_BARREL.id(), 1);
                    }
                } else if menu == 1 {
                    player.message(&s("You decide not to get onto the cart."));
                } else if menu == 2 {
                    let cart_driver: Npc = Functions::ifnearvisnpc(player, NpcId::MINING_CART_DRIVER.id(), 10);
                    if !cart_driver.is_null() {
                        Functions::npcsay(player, &cart_driver, &arr!([s("Ahem.")])).await;
                        if player.get_cache().has_key(&s("rescue")) {
                            Functions::npcsay(player, &cart_driver, &arr!([s("Hurry up, get in the cart or I'll go without you!")])).await;
                            return;
                        }
                        if player.get_cache().has_key(&s("ana_in_cart")) {
                            self.get_out_with_ana_in_cart(player, &cart_driver, -1).await;
                            return;
                        }
                        if player.get_carried_items().has_catalog_id_2(ItemId::ANA_IN_A_BARREL.id(), &Optional::of(&Some(false))) {
                            Functions::npcsay(player, &cart_driver, &arr!([s("What're you doing carrying that big barrel around?"), s("Put it in the back of the cart like all the others!")])).await;
                            return;
                        }
                        player.message(&s("The cart driver is busy loading the cart up ..."));
                    }
                }
            }
        })
    }
    pub fn get_out_with_ana_in_cart<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if c_id == -1 {
                Functions::mes(&arr!([s("The cart driver seems to be festidiously cleaning his cart.")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("It doesn't look as if he wants to be disturbed.")]));
                Functions::delay_1(3).await;
                let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Hello."), s("Nice cart."), s("Pssst...")])).await;
                if menu == 0 {
                    Functions::say_3(player, n, &arr!([s("Hello")])).await;
                    Functions::npcsay(player, n, &arr!([s("Can't you see I'm busy?"), s("Now get out of here!")])).await;
                    let get_go: i32 = Functions::multi_3(player, n, &arr!([s("Oh, ok, sorry."), s("Nice cart."), s("Pssst...")])).await;
                    if get_go == 0 {
                        self.get_out_with_ana_in_cart(player, n, TouristTrapMechanismCartDriver::OKSORRY).await;
                    } else if get_go == 1 {
                        self.get_out_with_ana_in_cart(player, n, TouristTrapMechanismCartDriver::NICECART).await;
                    } else if get_go == 2 {
                        self.get_out_with_ana_in_cart(player, n, TouristTrapMechanismCartDriver::PSSST).await;
                    }
                } else if menu == 1 {
                    Functions::say_3(player, n, &arr!([s("Nice cart.")])).await;
                    self.get_out_with_ana_in_cart(player, n, TouristTrapMechanismCartDriver::NICECART).await;
                } else if menu == 2 {
                    Functions::say_3(player, n, &arr!([s("Pssst...")])).await;
                    self.get_out_with_ana_in_cart(player, n, TouristTrapMechanismCartDriver::PSSST).await;
                }
            }
            match c_id {
                TouristTrapMechanismCartDriver::PSSST => {
                    Functions::mes(&arr!([s("The cart driver completely ignores you.")]));
                    Functions::delay_1(3).await;
                    let pst: i32 = Functions::multi_3(player, n, &arr!([s("Psssst..."), s("Psssssst..."), s("Pssssssssttt!!!")])).await;
                    if pst == 0 {
                        self.get_out_with_ana_in_cart(player, n, TouristTrapMechanismCartDriver::PSSST2).await;
                    } else if pst == 1 {
                        self.get_out_with_ana_in_cart(player, n, TouristTrapMechanismCartDriver::PSSST3).await;
                    } else if pst == 2 {
                        self.get_out_with_ana_in_cart(player, n, TouristTrapMechanismCartDriver::PSSSTFINAL).await;
                    }
                }
                TouristTrapMechanismCartDriver::PSSST2 => {
                    Functions::mes(&arr!([s("The driver completely ignores you.")]));
                    Functions::delay_1(3).await;
                    let m: i32 = Functions::multi_3(player, n, &arr!([s("Psssssst..."), s("Pssst..."), s("Pssssssssttt!!!")])).await;
                    if m == 0 {
                        self.get_out_with_ana_in_cart(player, n, TouristTrapMechanismCartDriver::PSSST3).await;
                    } else if m == 1 {
                        self.get_out_with_ana_in_cart(player, n, TouristTrapMechanismCartDriver::PSSST).await;
                    } else if m == 2 {
                        self.get_out_with_ana_in_cart(player, n, TouristTrapMechanismCartDriver::PSSSTFINAL).await;
                    }
                }
                TouristTrapMechanismCartDriver::PSSST3 => {
                    Functions::mes(&arr!([s("The driver completely ignores you.")]));
                    Functions::delay_1(3).await;
                    let me: i32 = Functions::multi_3(player, n, &arr!([s("Psssst..."), s("Pssst..."), s("Pssssssssttt!!!")])).await;
                    if me == 0 {
                        self.get_out_with_ana_in_cart(player, n, TouristTrapMechanismCartDriver::PSSST2).await;
                    } else if me == 1 {
                        self.get_out_with_ana_in_cart(player, n, TouristTrapMechanismCartDriver::PSSST).await;
                    } else if me == 2 {
                        self.get_out_with_ana_in_cart(player, n, TouristTrapMechanismCartDriver::PSSSTFINAL).await;
                    }
                }
                TouristTrapMechanismCartDriver::PSSSTFINAL => {
                    Functions::mes(&arr!([s("The cart driver turns around quickly to face you.")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, n, &arr!([s("What!"), s("Can't you see I'm busy?")])).await;
                    let shh: i32 = Functions::multi_3(player, n, &arr!([s("Oh, ok, sorry."), s("Shhshhh!")])).await;
                    if shh == 0 {
                        self.get_out_with_ana_in_cart(player, n, TouristTrapMechanismCartDriver::OKSORRY).await;
                    } else if shh == 1 {
                        Functions::npcsay(player, n, &arr!([s("Shush yourself!")])).await;
                        player.message(&s("The cart driver goes back to his work."));
                    }
                }
                TouristTrapMechanismCartDriver::OKSORRY => {
                    Functions::npcsay(player, n, &arr!([s("Look just leave me alone!")])).await;
                    player.message(&s("The cart driver goes back to his work."));
                }
                TouristTrapMechanismCartDriver::NICECART => {
                    Functions::mes(&arr!([s("The cart driver looks around at you and tries to weigh you up.")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, n, &arr!([s("Hmmm.")])).await;
                    Functions::mes(&arr!([s("He tuts to himself and starts checking the wheels.")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, n, &arr!([s("Tut !")])).await;
                    let tut: i32 = Functions::multi_3(player, n, &arr!([s("I wonder if you could help me?"), s("One wagon wheel says to the other,'I'll see you around'."), s("Can I help you at all?")])).await;
                    if tut == 0 {
                        self.get_out_with_ana_in_cart(player, n, TouristTrapMechanismCartDriver::WONDERIF).await;
                    } else if tut == 1 {
                        self.get_out_with_ana_in_cart(player, n, TouristTrapMechanismCartDriver::WAGON).await;
                    } else if tut == 2 {
                        self.get_out_with_ana_in_cart(player, n, TouristTrapMechanismCartDriver::HELPYOU).await;
                    }
                }
                TouristTrapMechanismCartDriver::WAGON => {
                    Functions::mes(&arr!([s("The cart driver smirks a little.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("He starts checking the steering on the cart.")]));
                    Functions::delay_1(3).await;
                    let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("'One good turn deserves another'"), s("Can you get me the heck out of here please?")])).await;
                    if menu == 0 {
                        Functions::say_3(player, n, &arr!([s("'One good turn deserves another.")])).await;
                        Functions::mes(&arr!([s("The cart driver smiles a bit and then turns to you.")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, n, &arr!([s("Are you trying to get me fired?")])).await;
                        let menu2: i32 = Functions::multi_3(player, n, &arr!([s("No"), s("Yes"), s("Fired...no, shot perhaps!")])).await;
                        if menu2 == 0 {
                            Functions::npcsay(player, n, &arr!([s("It certainly sounds like it, now leave me alone."), s("If you bug me again, I'm gonna call the guards.")])).await;
                            player.message(&s("The cart driver goes back to his work."));
                        } else if menu2 == 1 {
                            Functions::npcsay(player, n, &arr!([s("And why would you want to do a crazy thing like that for?"), s("I ought to teach you a lesson!")])).await;
                            self.driver_call_guards(player, n).await;
                        } else if menu2 == 2 {
                            Functions::npcsay(player, n, &arr!([s("Ha ha ha! You're funny!")])).await;
                            Functions::mes(&arr!([s("The cart driver checks that the guards aren't watching him.")]));
                            Functions::delay_1(3).await;
                            Functions::npcsay(player, n, &arr!([s("What're you in fer?")])).await;
                            let menu3: i32 = Functions::multi_3(player, n, &arr!([s("Oh, I'm not supposed to be here at all actually."), s("I'm in for murder, so you'd better get me out of here!"), s("In for a penny in for a pound.")])).await;
                            if menu3 == 0 {
                                Functions::npcsay(player, n, &arr!([s("Hmmm, interesting...let me guess."), s("You're completely innocent..."), s("like all the other inmates in here."), s("Ha ha ha!")])).await;
                                player.message(&s("The Cart driver goes back to his work."));
                            } else if menu3 == 1 {
                                Functions::npcsay(player, n, &arr!([s("Hmm, well, I wonder what the guards are gonna say about that!")])).await;
                                self.driver_call_guards(player, n).await;
                            } else if menu3 == 2 {
                                Functions::mes(&arr!([s("The cart driver laughs at your pun...")]));
                                Functions::delay_1(3).await;
                                Functions::npcsay(player, n, &arr!([s("Ha ha ha, oh Stoppit!")])).await;
                                Functions::mes(&arr!([s("The cart driver seems much happier now.")]));
                                Functions::delay_1(3).await;
                                Functions::npcsay(player, n, &arr!([s("What can I do for you anyway?")])).await;
                                let menu4: i32 = Functions::multi_4(player, n, false, &arr!([s("Can you smuggle me out on your cart?"), s("Can you smuggle my friend Ana out on your cart?"), s("Well, you see, it's like this...")])).await;
                                if menu4 == 0 {
                                    Functions::say_3(player, n, &arr!([s("Can you smuggle me out on your cart?")])).await;
                                    Functions::mes(&arr!([s("The cart driver points at a nearby guard.")]));
                                    Functions::delay_1(3).await;
                                    Functions::npcsay(player, n, &arr!([s("Ask that man over there if it's OK and I'll consider it!"), s("Ha ha ha!")])).await;
                                    player.message(&s("The cart driver goes back to his work, laughing to himself."));
                                } else if menu4 == 1 {
                                    Functions::say_3(player, n, &arr!([s("Can you smuggle my friend out on your cart?")])).await;
                                    Functions::npcsay(player, n, &arr!([s("As long as your friend is a barrel full of rocks."), s("I don't think it would be a problem at all!"), s("Ha ha ha!")])).await;
                                    player.message(&s("The cart driver goes back to his work, laughing to himself."));
                                } else if menu4 == 2 {
                                    Functions::say_3(player, n, &arr!([s("Well, you see, it's like this...")])).await;
                                    Functions::npcsay(player, n, &arr!([s("yeah!")])).await;
                                    let menu5: i32 = Functions::multi_3(player, n, &arr!([s("Prison riot in ten minutes, get your cart out of here!"), s("There's ten gold in it for you if you leave now - no questions asked.")])).await;
                                    if menu5 == 0 {
                                        player.message(&s("The cart driver seems visibly shaken..."));
                                        Functions::npcsay(player, n, &arr!([s("Oh, right..yes...yess, Ok...")])).await;
                                        Functions::mes(&arr!([s("The cart driver quickly starts preparing the cart.")]));
                                        Functions::delay_1(3).await;
                                        let menu6: i32 = Functions::multi_3(player, n, &arr!([s("Good luck!"), s("You can't leave me here, I'll get killed!")])).await;
                                        if menu6 == 0 {
                                            Functions::npcsay(player, n, &arr!([s("Yeah, you too!")])).await;
                                            Functions::mes(&arr!([s("The cart sets off at a hectic pace.")]));
                                            Functions::delay_1(3).await;
                                            Functions::mes(&arr!([s("The guards at the gate get suspiscious and search the cart.")]));
                                            Functions::delay_1(3).await;
                                            Functions::mes(&arr!([s("They find Ana in the Barrel and take her back into the mine.")]));
                                            Functions::delay_1(3).await;
                                            if player.get_cache().has_key(&s("ana_in_cart")) {
                                                player.get_cache().remove(&s("ana_in_cart"));
                                            }
                                        } else if menu6 == 1 {
                                            Functions::npcsay(player, n, &arr!([s("Oh, right...ok, you'd better jump in the cart then!"), s("Quickly!")])).await;
                                            if player.get_cache().has_key(&s("ana_in_cart")) {
                                                player.get_cache().remove(&s("ana_in_cart"));
                                                player.get_cache().store(&s("rescue"), Some(true));
                                            }
                                        }
                                    } else if menu5 == 1 {
                                        Functions::npcsay(player, n, &arr!([s("If you're going to bribe me, at least make it worth my while."), s("Now, let's say 100 Gold pieces should we?"), s("Ha ha ha!")])).await;
                                        let menu6: i32 = Functions::multi_4(player, n, false, &arr!([s("A hundred it is!"), s("Forget it!")])).await;
                                        if menu6 == 0 {
                                            Functions::say_3(player, n, &arr!([s("A hundred it is.")])).await;
                                            Functions::npcsay(player, n, &arr!([s("Great!")])).await;
                                            if Functions::ifheld_3(player, ItemId::COINS.id(), 100) {
                                                Functions::npcsay(player, n, &arr!([s("Ok, get in the back of the cart then!")])).await;
                                                player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 100));
                                                if player.get_cache().has_key(&s("ana_in_cart")) {
                                                    player.get_cache().remove(&s("ana_in_cart"));
                                                    player.get_cache().store(&s("rescue"), Some(true));
                                                }
                                            } else {
                                                Functions::npcsay(player, n, &arr!([s("You little cheat, trying to trick me!"), s("I'll show you!")])).await;
                                                self.driver_call_guards(player, n).await;
                                            }
                                        } else if menu6 == 1 {
                                            Functions::say_3(player, n, &arr!([s("Forget it!")])).await;
                                            Functions::npcsay(player, n, &arr!([s("Ok, fair enough!"), s("But don't bother me anymore.")])).await;
                                            player.message(&s("The cart driver goes back to work."));
                                        }
                                    }
                                }
                            }
                        }
                    } else if menu == 1 {
                        Functions::say_3(player, n, &arr!([s("Can you get me the heck out of here please?")])).await;
                        self.get_out_with_ana_in_cart(player, n, TouristTrapMechanismCartDriver::HECKOUT).await;
                    }
                }
                TouristTrapMechanismCartDriver::HELPYOU => {
                    Functions::npcsay(player, n, &arr!([s("I'm quite capable thanks..."), s("Now get lost before I call the guards.")])).await;
                    let help: i32 = Functions::multi_3(player, n, &arr!([s("Can you get me the heck out of here please?"), s("I could help, I know a lot about carts.")])).await;
                    if help == 0 {
                        self.get_out_with_ana_in_cart(player, n, TouristTrapMechanismCartDriver::HECKOUT).await;
                    } else if help == 1 {
                        Functions::npcsay(player, n, &arr!([s("Are you saying I don't know anything about carts?"), s("Why you cheeky little....")])).await;
                        Functions::mes(&arr!([s("The cart driver seems mortally offended...")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("his temper explodes as he shouts the guards.")]));
                        Functions::delay_1(3).await;
                        self.driver_call_guards(player, n).await;
                    }
                }
                TouristTrapMechanismCartDriver::WONDERIF => {
                    Functions::npcsay(player, n, &arr!([s("Sorry friend, I'm busy, go bug the guards,"), s("I'm sure they'll give ya the time of day.")])).await;
                    Functions::mes(&arr!([s("The cart driver chuckles to himself.")]));
                    Functions::delay_1(3).await;
                    let ok: i32 = Functions::multi_3(player, n, &arr!([s("Can I help you at all?"), s("Can you get me the heck out of here please?")])).await;
                    if ok == 0 {
                        self.get_out_with_ana_in_cart(player, n, TouristTrapMechanismCartDriver::HELPYOU).await;
                    } else if ok == 1 {
                        self.get_out_with_ana_in_cart(player, n, TouristTrapMechanismCartDriver::HECKOUT).await;
                    }
                }
                TouristTrapMechanismCartDriver::HECKOUT => {
                    Functions::npcsay(player, n, &arr!([s("No way, and if you bug me again, I'm gonna call the guards.")])).await;
                    Functions::mes(&arr!([s("The cart driver goes back to his work.")]));
                    Functions::delay_1(3).await;
                }
                _ => {}
            }
        })
    }
    pub fn driver_call_guards<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let succeed: i32 = DataConversions::random(0, 1);
            Functions::npcsay(player, n, &arr!([s("Guards! Guards!")])).await;
            if succeed == 0 {
                Functions::mes(&arr!([s("Some guards notice you and come over.")]));
                Functions::delay_1(3).await;
                let mut mercenary: Npc = Functions::ifnearvisnpc(player, NpcId::MERCENARY.id(), 15);
                if !mercenary.is_null() {
                    mercenary = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::MERCENARY.id(), player.get_x(), player.get_y(), 60000);
                    Functions::delay_1(2).await;
                }
                Functions::npcsay(player, &mercenary, &arr!([s("Oi, what are you two doing?")])).await;
                mercenary.start_combat(player);
                Functions::mes(&arr!([s("The Guards search you!")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("More guards rush to catch you.")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("You are roughed up a bit by the guards as you're manhandlded to a cell.")]));
                Functions::delay_1(3).await;
                Functions::npcsay(player, &mercenary, &arr!([s("Into the cell you go! I hope this teaches you a lesson.")])).await;
                player.teleport(89, 801);
            } else {
                Functions::mes(&arr!([s("You quickly slope away and hide from the guards.")]));
                Functions::delay_1(3).await;
            }
        })
    }
    pub fn repeat_lift_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            match c_id {
                TouristTrapMechanismRepeatLift::THING => {
                    Functions::npcsay(player, n, &arr!([s("It is quite clearly a lift."), s("Any fool can see that it's used to transport rock to the surface.")])).await;
                    let opt: i32 = Functions::multi_3(player, n, &arr!([s("Can I use this?"), s("Ok, thanks.")])).await;
                    if opt == 0 {
                        self.repeat_lift_dialogue(player, n, TouristTrapMechanismRepeatLift::USETHIS).await;
                    }
                }
                TouristTrapMechanismRepeatLift::USETHIS => {
                    Functions::npcsay(player, n, &arr!([s("Of course not, you'd be doing me out of a job."), s("Anyway, you haven't got any barrels that need to go to the surface."), s("Now, move along and get some work done before you get a good beating.")])).await;
                    let options: i32 = Functions::multi_4(player, n, false, &arr!([s("What is this thing?,"), s("Ok, thanks.")])).await;
                    if options == 0 {
                        Functions::say_3(player, n, &arr!([s("What is this thing?")])).await;
                        self.repeat_lift_dialogue(player, n, TouristTrapMechanismRepeatLift::THING).await;
                    } else if options == 1 {
                        Functions::say_3(player, n, &arr!([s("Ok, thanks.")])).await;
                    }
                }
                _ => {}
            }
        })
    }
    pub fn fail_cave_ana_in_barrel<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let mut n = n.clone();
            if player.get_carried_items().has_catalog_id_2(ItemId::ANA_IN_A_BARREL.id(), &Optional::of(&Some(false))) {
                n = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::MERCENARY.id(), player.get_x(), player.get_y(), 60000);
                Functions::delay().await;
                Functions::npcsay(player, &n, &arr!([s("Hey, where d'ya think you're going with that Barrel?")])).await;
                player.message(&s("A guard comes over and takes the barrel off you."));
                player.get_carried_items().remove(&Item::new(ItemId::ANA_IN_A_BARREL.id()));
                Functions::npcsay(player, &n, &arr!([s("'Cor! This barrel is really heavy!"), s("Have you been mining lead?"), s("Har, har har!")])).await;
                Functions::mes(&arr!([s("@gre@Ana: How rude! Why I ought to teach you a lesson.")]));
                Functions::delay_1(3).await;
                Functions::npcsay(player, &n, &arr!([s("What was that!")])).await;
                player.message(&s("The guards kick the barrel open.!"));
                let ana: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::ANA.id(), player.get_x(), player.get_y(), 30000);
                Functions::delay().await;
                Functions::npcsay(player, &ana, &arr!([s("How dare you say that I'm as heavy as lead?")])).await;
                player.message(&s("The guards drag Ana of and then throw you into a cell."));
                if !ana.is_null() {
                    ana.remove();
                }
                Functions::mes(&arr!([s("@yel@Guards: Into the cell you go!")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("@yel@I hope this teaches you a lesson.")]));
                Functions::delay_1(3).await;
                if !n.is_null() {
                    n.remove();
                }
                player.teleport(75, 3626);
            }
        })
    }
    pub fn ana_to_lift<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("The guard notices the barrel (with Ana in it) that you're carrying."));
            Functions::npcsay(player, n, &arr!([s("Hey, that Barrel looks heavy, do you need a hand?")])).await;
            let menu: i32 = Functions::multi_3(player, n, &arr!([s("Yes please."), s("No thanks, I can manage.")])).await;
            if menu == 0 {
                player.message(&s("The guard comes over and helps you. He takes one end of the barrel."));
                Functions::npcsay(player, n, &arr!([s("Blimey! This is heavy!")])).await;
                Functions::mes(&arr!([s("@gre@Ana in a barrel: Why you cheeky....!")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("The guard looks around suprised at Ana's outburst.")]));
                Functions::delay_1(3).await;
                Functions::npcsay(player, n, &arr!([s("What was that?")])).await;
                Functions::say_3(player, n, &arr!([s("Oh, it was nothing.")])).await;
                Functions::npcsay(player, n, &arr!([s("I could have sworn I heard something!")])).await;
                player.message(&s("@gre@Ana in a barrel: Yes you did you ignaramus."));
                Functions::npcsay(player, n, &arr!([s("What was that you said?")])).await;
                let opt: i32 = Functions::multi_3(player, n, &arr!([s("I said you were very gregarious!"), s("Oh, nothing.")])).await;
                if opt == 0 {
                    Functions::mes(&arr!([s("@gre@Ana in a barrel: You creep!")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, n, &arr!([s("Oh, right, how very nice of you to say so.")])).await;
                    player.message(&s("The guard seems flattered."));
                    Functions::npcsay(player, n, &arr!([s("Anyway, let's get this barrel up to the surface, plenty more work to you to do!")])).await;
                    player.message(&s("The guard places the barrel carefully on the lift platform."));
                    Functions::npcsay(player, n, &arr!([s("Oh, there's no one operating the lift up top, hope this barrel isn't urgent?"), s("You'd better get back to work!")])).await;
                    player.get_carried_items().remove(&Item::new(ItemId::ANA_IN_A_BARREL.id()));
                    if !player.get_cache().has_key(&s("ana_lift")) {
                        player.get_cache().store(&s("ana_lift"), Some(true));
                    }
                } else if opt == 1 {
                    Functions::npcsay(player, n, &arr!([s("I heard you say something, now spit it out!")])).await;
                }
            } else if menu == 1 {
                Functions::npcsay(player, n, &arr!([s("Ok, fair enough, I was only offering.")])).await;
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == 1006 && item.get_catalog_id() == ItemId::BRONZE_BAR.id() || obj.get_id() == TouristTrapMechanism::MINING_CART().get() && item.get_catalog_id() == ItemId::ANA_IN_A_BARREL.id() || obj.get_id() == TouristTrapMechanism::LIFT_PLATFORM().get() && item.get_catalog_id() == ItemId::ANA_IN_A_BARREL.id() || obj.get_id() == TouristTrapMechanism::MINING_CART_ABOVE().get() && item.get_catalog_id() == ItemId::ANA_IN_A_BARREL.id();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 1006 && item.get_catalog_id() == ItemId::BRONZE_BAR.id() {
                if player.get_carried_items().has_catalog_id_2(ItemId::PROTOTYPE_DART_TIP.id(), &Optional::of(&Some(false))) {
                    player.message(&s("You have already made the prototype dart tip."));
                    player.message(&s("You don't need to make another one."));
                } else if player.get_carried_items().has_catalog_id_2(ItemId::PROTOTYPE_THROWING_DART.id(), &Optional::of(&Some(false))) {
                    player.message(&s("You have already made the prototype dart."));
                    player.message(&s("You don't need to make another one."));
                } else {
                    self.make_dart_tip(player, obj).await;
                }
            } else if obj.get_id() == TouristTrapMechanism::MINING_CART().get() && item.get_catalog_id() == ItemId::ANA_IN_A_BARREL.id() {
                Functions::mes(&arr!([s("You carefully place Ana in the barrel into the mine cart.")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Soon the cart moves out of sight and then it returns.")]));
                Functions::delay_1(3).await;
                player.get_carried_items().remove(&Item::new(ItemId::ANA_IN_A_BARREL.id()));
                if !player.get_cache().has_key(&s("ana_cart")) {
                    player.get_cache().store(&s("ana_cart"), Some(true));
                }
            } else if obj.get_id() == TouristTrapMechanism::LIFT_PLATFORM().get() && item.get_catalog_id() == ItemId::ANA_IN_A_BARREL.id() {
                let n: Npc = Functions::ifnearvisnpc(player, NpcId::MERCENARY_LIFTPLATFORM.id(), 5);
                if !n.is_null() {
                    self.ana_to_lift(player, &n).await;
                }
            } else if obj.get_id() == TouristTrapMechanism::MINING_CART_ABOVE().get() && item.get_catalog_id() == ItemId::ANA_IN_A_BARREL.id() {
                Functions::mes(&arr!([s("You place Ana (In the barrel) carefully on the cart.")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("This was the last barrel to go on the cart,")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("but the cart driver doesn't seem to be in any rush to get going.")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("And the desert heat will soon get to Ana.")]));
                Functions::delay_1(3).await;
                player.get_carried_items().remove(&Item::new(ItemId::ANA_IN_A_BARREL.id()));
                if !player.get_cache().has_key(&s("ana_in_cart")) {
                    player.get_cache().store(&s("ana_in_cart"), Some(true));
                }
            }
        })
    }
    pub fn block_use_inv(&self, player: &Player, inv_index: Option<i32>, item1: &Item, item2: &Item) -> bool {
        return Functions::compare_items_ids(item1, item2, ItemId::FEATHER.id(), ItemId::PROTOTYPE_DART_TIP.id());
    }
    pub fn on_use_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item1: &'a Item, item2: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::compare_items_ids(item1, item2, ItemId::FEATHER.id(), ItemId::PROTOTYPE_DART_TIP.id()) {
                self.attach_feathers_to_prototype(player, item1, item2).await;
            }
        })
    }
    pub fn block_take_obj(&self, player: &Player, item: &GroundItem) -> bool {
        return item.get_id() == ItemId::ANA_IN_A_BARREL.id();
    }
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, item: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_id() == ItemId::ANA_IN_A_BARREL.id() {
                player.message(&s("@gre@Ana: Don't think for one minute ..."));
                player.message(&s("@gre@Ana: You can just come back and pick me up"));
                player.message(&s("Ana goes out running away"));
                player.get_world().unregister_item(item);
                return;
            }
        })
    }
    pub fn block_drop_obj(&self, player: &Player, inv_index: Option<i32>, item: &Item, from_inventory: Option<bool>) -> bool {
        return item.get_catalog_id() == ItemId::ANA_IN_A_BARREL.id();
    }
    pub fn on_drop_obj<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, from_inventory: Option<bool>) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::ANA_IN_A_BARREL.id() {
                if player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) == -1 {
                    player.get_carried_items().remove(&Item::new(ItemId::ANA_IN_A_BARREL.id()));
                    return;
                }
                player.message(&s("Are you sure you want to drop this?"));
                let menu: i32 = Functions::multi(player, &arr!([s("Yes, I'm sure."), s("Erm, no I've had second thoughts.")])).await;
                if menu == 0 {
                    if self.outside_camp(player) {
                        Functions::mes(&arr!([s("@gre@Ana: You can't drop me here!")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("@gre@Ana: I'll die in the desert on my own!")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("@gre@Ana: Take me back to the Shantay pass.")]));
                        Functions::delay_1(3).await;
                        return;
                    }
                    let mut diff_x: i32 = 0;
                    if player.get_x() >= 72 && player.get_x() <= 77 && (player.get_y() >= 3613 && player.get_y() <= 3631) {
                        diff_x = -8;
                    }
                    Functions::mes(&arr!([s("You drop the barrel to the floor and Ana gets out.")]));
                    Functions::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(ItemId::ANA_IN_A_BARREL.id()));
                    let ana: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::ANA.id(), player.get_x(), player.get_y(), 20000);
                    Functions::delay().await;
                    Functions::npcsay(player, &ana, &arr!([s("How dare you put me in that barrel you barbarian!")])).await;
                    Functions::mes(&arr!([s("Ana's outburst attracts the guards, they come running over.")]));
                    Functions::delay_1(3).await;
                    let mut guard: Npc = Functions::ifnearvisnpc(player, NpcId::MERCENARY.id(), 15);
                    if guard.is_null() || guard.in_combat() {
                        guard = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::MERCENARY.id(), player.get_x() + diff_x, player.get_y(), 30000);
                    }
                    Functions::delay().await;
                    Functions::npcsay(player, &guard, &arr!([s("Hey! What's going on here then?")])).await;
                    if diff_x == 0 {
                        guard.start_combat(player);
                    }
                    Functions::mes(&arr!([s("The guards drag Ana away and then throw you into a cell.")]));
                    Functions::delay_1(3).await;
                    player.teleport(75, 3626);
                } else if menu == 1 {
                    Functions::mes(&arr!([s("You think twice about dropping the barrel to the floor.")]));
                    Functions::delay_1(3).await;
                }
            }
        })
    }
    pub fn outside_camp(&self, player: &Player) -> bool {
        return player.get_y() < 795 || player.get_x() >= 92 && (player.get_y() >= 795 && player.get_y() <= 814) || player.get_x() <= 78 && (player.get_y() >= 795 && player.get_y() <= 814);
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::MINING_CART_DRIVER.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::MINING_CART_DRIVER.id() {
                if n.get_id() == NpcId::MINING_CART_DRIVER.id() {
                    if player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) == -1 {
                        Functions::npcsay(player, n, &arr!([s("Don't trouble me, can't you see I'm busy?")])).await;
                        return;
                    }
                    if player.get_cache().has_key(&s("rescue")) {
                        Functions::npcsay(player, n, &arr!([s("Hurry up, get in the cart or I'll go without you!")])).await;
                        return;
                    }
                    if player.get_cache().has_key(&s("ana_in_cart")) {
                        self.get_out_with_ana_in_cart(player, n, -1).await;
                        return;
                    }
                    if player.get_carried_items().has_catalog_id_2(ItemId::ANA_IN_A_BARREL.id(), &Optional::of(&Some(false))) {
                        Functions::npcsay(player, n, &arr!([s("What're you doing carrying that big barrel around?"), s("Put it in the back of the cart like all the others!")])).await;
                        return;
                    }
                    player.message(&s("The cart driver is busy loading the cart up ..."));
                }
            }
        })
    }
}

class! {
    pub TouristTrapMechanismRepeatLift(TouristTrapMechanismRepeatLiftFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.touristtrap.Tourist_Trap_Mechanism$RepeatLift" [] {
        outer: TouristTrapMechanism,
    }
    methods {
    }
}

impl TouristTrapMechanismRepeatLift {
    pub const USETHIS: i32 = 0;
    pub const THING: i32 = 1;
    pub fn new(outer: &TouristTrapMechanism) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}

class! {
    pub TouristTrapMechanismCartDriver(TouristTrapMechanismCartDriverFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.touristtrap.Tourist_Trap_Mechanism$CartDriver" [] {
        outer: TouristTrapMechanism,
    }
    methods {
    }
}

impl TouristTrapMechanismCartDriver {
    pub const PSSST: i32 = 0;
    pub const PSSST2: i32 = 1;
    pub const PSSST3: i32 = 2;
    pub const PSSSTFINAL: i32 = 3;
    pub const OKSORRY: i32 = 4;
    pub const NICECART: i32 = 5;
    pub const WAGON: i32 = 6;
    pub const HELPYOU: i32 = 7;
    pub const WONDERIF: i32 = 8;
    pub const HECKOUT: i32 = 9;
    pub fn new(outer: &TouristTrapMechanism) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
