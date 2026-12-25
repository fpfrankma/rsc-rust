// Translated from com.openrsc.server.plugins.authentic.quests.free.ErnestTheChicken by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ErnestTheChicken(ErnestTheChickenFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.ErnestTheChicken" [QuestInterface, UseBoundTrigger, UseInvTrigger, OpBoundTrigger, TalkNpcTrigger, OpLocTrigger, UseLocTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| ErnestTheChicken::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| ErnestTheChicken::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| ErnestTheChicken::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| ErnestTheChicken::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| ErnestTheChicken::of(this).handle_reward(player);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| ErnestTheChicken::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| ErnestTheChicken::of(this).on_use_loc(player, obj, item);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| ErnestTheChicken::of(this).block_talk_npc(player, n);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| ErnestTheChicken::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| ErnestTheChicken::of(this).on_op_loc(player, obj, command);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| ErnestTheChicken::of(this).on_talk_npc(player, n);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| ErnestTheChicken::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| ErnestTheChicken::of(this).on_op_bound(player, obj, click);
        USE_INV_TRIGGER_BLOCK_USE_INV: fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool = |this, player, inv_index, item1, item2| ErnestTheChicken::of(this).block_use_inv(player, inv_index, item1, item2);
        USE_INV_TRIGGER_ON_USE_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()> = |this, player, inv_index, item1, item2| ErnestTheChicken::of(this).on_use_inv(player, inv_index, item1, item2);
        USE_BOUND_TRIGGER_BLOCK_USE_BOUND: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| ErnestTheChicken::of(this).block_use_bound(player, obj, item);
        USE_BOUND_TRIGGER_ON_USE_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| ErnestTheChicken::of(this).on_use_bound(player, obj, item);
    }
}

impl ErnestTheChicken {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::ERNEST_THE_CHICKEN;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Ernest the chicken");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::ERNEST_THE_CHICKEN().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::COINS.id(), 300));
            player.message(&s("Well done. You have completed the Ernest the chicken quest"));
            let reward: QuestReward = Quest::ERNEST_THE_CHICKEN().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == ErnestTheChickenQuestObjects::FOUNTAIN && item.get_catalog_id() == ItemId::POISONED_FISH_FOOD.id() || obj.get_id() == ErnestTheChickenQuestObjects::FOUNTAIN && item.get_catalog_id() == ItemId::FISH_FOOD.id() || obj.get_id() == ErnestTheChickenQuestObjects::COMPOST && item.get_catalog_id() == ItemId::SPADE.id();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == ErnestTheChickenQuestObjects::FOUNTAIN && item.get_catalog_id() == ItemId::POISONED_FISH_FOOD.id() {
                Functions::mes(&arr!([s("You pour the poisoned fish food into the fountain")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("You see the pirhanas eating the food")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("The pirhanas drop dead and float to the surface")]));
                Functions::delay_1(3).await;
                player.get_carried_items().remove(&Item::new(ItemId::POISONED_FISH_FOOD.id()));
                if !player.get_cache().has_key(&s("poisoned_fountain")) {
                    player.get_cache().store(&s("poisoned_fountain"), Some(true));
                }
            } else if obj.get_id() == ErnestTheChickenQuestObjects::FOUNTAIN && item.get_catalog_id() == ItemId::FISH_FOOD.id() {
                Functions::mes(&arr!([s("You pour the fish food into the fountain")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("You see the pirhanas eating the food")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("The pirhanas seem hungrier than ever")]));
                Functions::delay_1(3).await;
                player.get_carried_items().remove(&Item::new(ItemId::FISH_FOOD.id()));
            } else if obj.get_id() == ErnestTheChickenQuestObjects::FOUNTAIN {
                Functions::mes(&arr!([s("Nothing interesting happens")]));
                Functions::delay_1(3).await;
            }
            if obj.get_id() == ErnestTheChickenQuestObjects::COMPOST && item.get_catalog_id() == ItemId::SPADE.id() {
                if !player.get_carried_items().has_catalog_id_2(ItemId::CLOSET_KEY.id(), &Optional::<Option<bool>>::empty()) && player.get_quest_stage_questinterface(&self.up()) > 0 {
                    Functions::mes(&arr!([s("You dig through the compost heap")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("You find a small key")]));
                    Functions::delay_1(3).await;
                    Functions::give(player, ItemId::CLOSET_KEY.id(), 1);
                } else {
                    Functions::mes(&arr!([s("You dig through the compost heap")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("You find nothing of interest")]));
                    Functions::delay_1(3).await;
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::VERONICA.id() || n.get_id() == NpcId::PROFESSOR_ODDENSTEIN.id();
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        match obj.get_id() {
            36 => {
                return true;
            }
            ErnestTheChickenQuestObjects::LEVERA | ErnestTheChickenQuestObjects::LEVERB | ErnestTheChickenQuestObjects::LEVERC | ErnestTheChickenQuestObjects::LEVERD | ErnestTheChickenQuestObjects::LEVERE | ErnestTheChickenQuestObjects::LEVERF => {
                return true;
            }
            _ => {}
        }
        return obj.get_id() == ErnestTheChickenQuestObjects::FOUNTAIN || obj.get_id() == ErnestTheChickenQuestObjects::COMPOST || obj.get_id() == ErnestTheChickenQuestObjects::LADDER;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            match obj.get_id() {
                ErnestTheChickenQuestObjects::LADDER => {
                    if player.get_cache().has_key(&s("LeverA")) || player.get_cache().has_key(&s("LeverB")) || player.get_cache().has_key(&s("LeverC")) || player.get_cache().has_key(&s("LeverD")) || player.get_cache().has_key(&s("LeverE")) || player.get_cache().has_key(&s("LeverF")) {
                        player.get_cache().remove(&s("LeverA"));
                        player.get_cache().remove(&s("LeverB"));
                        player.get_cache().remove(&s("LeverC"));
                        player.get_cache().remove(&s("LeverD"));
                        player.get_cache().remove(&s("LeverE"));
                        player.get_cache().remove(&s("LeverF"));
                    }
                    player.message(&s("You climb up the ladder"));
                    player.teleport_3(223, 554, false);
                }
                ErnestTheChickenQuestObjects::FOUNTAIN => {
                    if player.get_cache().has_key(&s("poisoned_fountain")) {
                        if !player.get_carried_items().has_catalog_id_2(ItemId::PRESSURE_GAUGE.id(), &Optional::<Option<bool>>::empty()) {
                            Functions::say_3(player, &null(), &arr!([s("There seems to be a pressure gauge in here"), s("There are also some dead fish")])).await;
                            player.message(&s("you get the pressure gauge from the fountain"));
                            Functions::give(player, ItemId::PRESSURE_GAUGE.id(), 1);
                        } else {
                            player.message(&s("It's full of dead fish"));
                        }
                    } else {
                        Functions::say_3(player, &null(), &arr!([s("There seems to be a pressure gauge in here"), s("There are a lot of Pirhanas in there though"), s("I can't get the gauge out")])).await;
                    }
                }
                ErnestTheChickenQuestObjects::COMPOST => {
                    player.message(&s("I'm not looking through that with my hands"));
                }
                ErnestTheChickenQuestObjects::LEVERA | ErnestTheChickenQuestObjects::LEVERB | ErnestTheChickenQuestObjects::LEVERC | ErnestTheChickenQuestObjects::LEVERD | ErnestTheChickenQuestObjects::LEVERE | ErnestTheChickenQuestObjects::LEVERF => {
                    if command.equals_ignore_case(&s("pull")) {
                        self.do_lever(player, obj.get_id());
                    } else if command.equals_ignore_case(&s("inspect")) {
                        self.inspect_lever(player, obj.get_id());
                    }
                }
                _ => {}
            }
        })
    }
    pub fn inspect_lever(&self, player: &Player, object_id: i32) {
        let mut lever_name: Str = null();
        if object_id == ErnestTheChickenQuestObjects::LEVERA {
            lever_name = s("LeverA");
        } else if object_id == ErnestTheChickenQuestObjects::LEVERB {
            lever_name = s("LeverB");
        } else if object_id == ErnestTheChickenQuestObjects::LEVERC {
            lever_name = s("LeverC");
        } else if object_id == ErnestTheChickenQuestObjects::LEVERD {
            lever_name = s("LeverD");
        } else if object_id == ErnestTheChickenQuestObjects::LEVERE {
            lever_name = s("LeverE");
        } else if object_id == ErnestTheChickenQuestObjects::LEVERF {
            lever_name = s("LeverF");
        }
        player.message(&cat!("The lever is ", if player.get_cache().get_boolean(&lever_name).unwrap() { s("down") } else { s("up") }));
    }
    pub fn do_lever(&self, player: &Player, object_id: i32) {
        if !player.get_cache().has_key(&s("LeverA")) {
            player.get_cache().store(&s("LeverA"), Some(false));
            player.get_cache().store(&s("LeverB"), Some(false));
            player.get_cache().store(&s("LeverC"), Some(false));
            player.get_cache().store(&s("LeverD"), Some(false));
            player.get_cache().store(&s("LeverE"), Some(false));
            player.get_cache().store(&s("LeverF"), Some(false));
        }
        let mut lever_name: Str = null();
        if object_id == ErnestTheChickenQuestObjects::LEVERA {
            lever_name = s("LeverA");
        } else if object_id == ErnestTheChickenQuestObjects::LEVERB {
            lever_name = s("LeverB");
        } else if object_id == ErnestTheChickenQuestObjects::LEVERC {
            lever_name = s("LeverC");
        } else if object_id == ErnestTheChickenQuestObjects::LEVERD {
            lever_name = s("LeverD");
        } else if object_id == ErnestTheChickenQuestObjects::LEVERE {
            lever_name = s("LeverE");
        } else if object_id == ErnestTheChickenQuestObjects::LEVERF {
            lever_name = s("LeverF");
        }
        player.get_cache().store(&lever_name, Some(!player.get_cache().get_boolean(&lever_name).unwrap()));
        player.message(&cat!("You pull ", self.name_to_msg(&lever_name), " ", if player.get_cache().get_boolean(&lever_name).unwrap() { s("down") } else { s("up") }));
        player.message(&s("you hear a clunk"));
    }
    pub fn name_to_msg(&self, lever_name: &Str) -> Str {
        let length: i32 = lever_name.length();
        return cat!(lever_name.substring(0, length - 1).to_lower_case(), " ", lever_name.substring_from(length - 1));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            match NpcId::get_by_id(Some(n.get_id())).checked() {
                NpcId::VERONICA => {
                    self.veronica_dialogue(player, n, -1).await;
                }
                NpcId::PROFESSOR_ODDENSTEIN => {
                    self.oddenstein_dialogue(player, n, -1).await;
                }
                _ => {
                }
            }
        })
    }
    pub fn oddenstein_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if c_id == -1 {
                match player.get_quest_stage_questinterface(&self.up()) {
                    -1 | 0 => {
                        let choices: List<Str> = List::<Str>::new();
                        choices.add(&s("What does this machine do?"));
                        choices.add(&s("Is this your house?"));
                        Functions::npcsay(player, n, &arr!([s("Be careful in here"), s("Lots of dangerous equipment in here")])).await;
                        let choice: i32 = Functions::multi_3(player, n, &choices.to_array()).await;
                        if choice == 0 {
                            self.oddenstein_dialogue(player, n, ErnestTheChickenOddenstein::MACHINE).await;
                        } else if choice == 1 {
                            self.oddenstein_dialogue(player, n, ErnestTheChickenOddenstein::HOUSE).await;
                        } else if choice == 2 {
                        }
                    }
                    1 => {
                        let s1_menu: i32 = Functions::multi_4(player, n, false, &arr!([s("I'm looking for a guy called Ernest"), s("What do this machine do?"), s("Is this your house?")])).await;
                        if s1_menu == 0 {
                            Functions::say_3(player, n, &arr!([s("I'm looking for a guy called Ernest")])).await;
                            self.oddenstein_dialogue(player, n, ErnestTheChickenOddenstein::LOOKING_FOR_ERNEST).await;
                        } else if s1_menu == 1 {
                            Functions::say_3(player, n, &arr!([s("What does this machine do?")])).await;
                            self.oddenstein_dialogue(player, n, ErnestTheChickenOddenstein::MACHINE).await;
                        } else if s1_menu == 2 {
                            Functions::say_3(player, n, &arr!([s("Is this your house?")])).await;
                            self.oddenstein_dialogue(player, n, ErnestTheChickenOddenstein::HOUSE).await;
                        }
                    }
                    2 => {
                        Functions::npcsay(player, n, &arr!([s("Have you found anything yet?")])).await;
                        if !player.get_carried_items().has_catalog_id_2(ItemId::RUBBER_TUBE.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::PRESSURE_GAUGE.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::OIL_CAN.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("I'm afraid I don't have any yet!")])).await;
                            Functions::npcsay(player, n, &arr!([s("I need a rubber tube, a pressure gauge and a can of oil"), s("Then your friend can stop being a chicken")])).await;
                        } else if player.get_carried_items().has_catalog_id_2(ItemId::RUBBER_TUBE.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::PRESSURE_GAUGE.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::OIL_CAN.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("I have everything")])).await;
                            Functions::npcsay(player, n, &arr!([s("Give em here then")])).await;
                            Functions::mes(&arr!([s("You give a rubber tube, a pressure gauge and a can of oil to the Professer")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("Oddenstein starts up the machine")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("The machine hums and shakes")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("Suddenly a ray shoots out of the machine at the chicken")]));
                            Functions::delay_1(3).await;
                            let chicken: Npc = Functions::ifnearvisnpc(player, NpcId::ERNEST_CHICKEN.id(), 20);
                            if !chicken.is_null() {
                                player.get_carried_items().remove(&Item::new(ItemId::RUBBER_TUBE.id()));
                                player.get_carried_items().remove(&Item::new(ItemId::PRESSURE_GAUGE.id()));
                                player.get_carried_items().remove(&Item::new(ItemId::OIL_CAN.id()));
                                let ernest: Npc = Functions::changenpc(&chicken, NpcId::ERNEST.id(), true);
                                self.delayed_change_ernest(player, &ernest);
                                Functions::npcsay(player, &ernest, &arr!([s("Thank you sir"), s("It was dreadfully irritating being a chicken"), s("How can I ever thank you?")])).await;
                                Functions::say_3(player, &ernest, &arr!([s("Well a cash reward is always nice")])).await;
                                Functions::npcsay(player, &ernest, &arr!([s("Of course, of course")])).await;
                                Functions::mes(&arr!([s("Ernest hands you 300 coins")]));
                                Functions::delay_1(3).await;
                                player.send_quest_complete(self.get_quest_id()).await;
                            }
                        } else {
                            Functions::say_3(player, n, &arr!([s("I have found some of the things you need:")])).await;
                            if player.get_carried_items().has_catalog_id(ItemId::OIL_CAN.id()) {
                                Functions::say_3(player, n, &arr!([s("I have a can of oil")])).await;
                            }
                            if player.get_carried_items().has_catalog_id(ItemId::PRESSURE_GAUGE.id()) {
                                Functions::say_3(player, n, &arr!([s("I have a pressure gauge")])).await;
                            }
                            if player.get_carried_items().has_catalog_id(ItemId::RUBBER_TUBE.id()) {
                                Functions::say_3(player, n, &arr!([s("I have a rubber tube")])).await;
                            }
                            Functions::npcsay(player, n, &arr!([s("Well that's a start"), s("You still need to find")])).await;
                            if !player.get_carried_items().has_catalog_id(ItemId::OIL_CAN.id()) {
                                Functions::npcsay(player, n, &arr!([s("A can of oil")])).await;
                            }
                            if !player.get_carried_items().has_catalog_id(ItemId::RUBBER_TUBE.id()) {
                                Functions::npcsay(player, n, &arr!([s("A rubber tube")])).await;
                            }
                            if !player.get_carried_items().has_catalog_id(ItemId::PRESSURE_GAUGE.id()) {
                                Functions::npcsay(player, n, &arr!([s("A Pressure Gauge")])).await;
                            }
                            Functions::say_3(player, n, &arr!([s("Ok I'll try and find them")])).await;
                        }
                    }
                    _ => {}
                }
                return;
            }
            match c_id {
                ErnestTheChickenOddenstein::HOUSE => {
                    Functions::npcsay(player, n, &arr!([s("No, I'm just one of the tenants"), s("It belongs to the count"), s("Who lives in the basement")])).await;
                }
                ErnestTheChickenOddenstein::MACHINE => {
                    Functions::npcsay(player, n, &arr!([s("Nothing at the moment"), s("As it's broken"), s("It's meant to be a transmutation machine"), s("It has also spent time as a time travel machine"), s("And a dramatic lightning generator"), s("And a thing for generating monsters")])).await;
                }
                ErnestTheChickenOddenstein::LOOKING_FOR_ERNEST => {
                    Functions::npcsay(player, n, &arr!([s("Ah Ernest, top notch bloke"), s("He's helping me with my experiments")])).await;
                    Functions::say_3(player, n, &arr!([s("So you know where he is then?")])).await;
                    Functions::npcsay(player, n, &arr!([s("He's that chicken over there")])).await;
                    Functions::say_3(player, n, &arr!([s("Ernest is a chicken?"), s("Are you sure?")])).await;
                    Functions::npcsay(player, n, &arr!([s("Oh he isn't normally a chicken"), s("Or at least he wasn't"), s("Until he helped me test my pouletmorph machine"), s("It was originally going to be called a transmutation machine"), s("But after testing Pouletmorph seems more appropriate")])).await;
                    let choices: i32 = Functions::multi_3(player, n, &arr!([s("I'm glad Veronica didn't actually get engaged to a chicken"), s("Change him back this instant")])).await;
                    if choices == 0 {
                        Functions::npcsay(player, n, &arr!([s("Who's Veronica?")])).await;
                        Functions::say_3(player, n, &arr!([s("Ernest's fiancee"), s("She probably doesn't want to marry a chicken")])).await;
                        Functions::npcsay(player, n, &arr!([s("Ooh I dunno"), s("She could have free eggs for breakfast")])).await;
                        Functions::say_3(player, n, &arr!([s("I think you'd better change him back")])).await;
                        self.oddenstein_dialogue(player, n, ErnestTheChickenOddenstein::CHANGEBACK).await;
                    } else if choices == 1 {
                        self.oddenstein_dialogue(player, n, ErnestTheChickenOddenstein::CHANGEBACK).await;
                    }
                }
                ErnestTheChickenOddenstein::CHANGEBACK => {
                    Functions::npcsay(player, n, &arr!([s("Um it's not so easy"), s("My machine is broken"), s("And the house gremlins"), s("Have run off with some vital bits")])).await;
                    Functions::say_3(player, n, &arr!([s("Well I can look out for them")])).await;
                    Functions::npcsay(player, n, &arr!([s("That would be a help"), s("They'll be somewhere in the manor house or its grounds"), s("The gremlins never go further than the entrance gate"), s("I'm missing the pressure gauge and a rubber tube"), s("They've also taken my oil can"), s("Which I'm going to need to get this thing started again")])).await;
                    player.update_quest_stage_questinterface_int(&self.up(), 2);
                }
                _ => {}
            }
        })
    }
    pub fn delayed_change_ernest(&self, player: &Player, n: &Npc) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            player.get_world().get_server().get_game_event_handler().add(&ErnestTheChickenSingleEvent1::new(self, n, &player.get_world(), &null(), 640 * 98, &s("Ernest Chicken Delayed Change Ernest"), DuplicationStrategy::ALLOW_MULTIPLE));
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
    }
    pub fn veronica_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, i: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if i == -1 {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::npcsay(player, n, &arr!([s("Can you please help me?"), s("I'm in a terrible spot of trouble")])).await;
                        let choice: i32 = Functions::multi_4(player, n, false, &arr!([s("Aha, sounds like a quest. I'll help"), s("No, I'm looking for something to kill")])).await;
                        if choice == 0 {
                            Functions::say_3(player, n, &arr!([s("Aha, sounds like a quest"), s("I'll help")])).await;
                            Functions::npcsay(player, n, &arr!([s("Yes yes I suppose it is a quest"), s("My fiance Ernest and I came upon this house here"), s("Seeing as we were a little lost"), s("Ernest decided to go in and ask for directions"), s("That was an hour ago"), s("That house looks very spooky"), s("Can you go and see if you can find him for me?")])).await;
                            Functions::say_3(player, n, &arr!([s("Ok, I'll see what I can do")])).await;
                            Functions::npcsay(player, n, &arr!([s("Thank you, thank you"), s("I'm very grateful")])).await;
                            player.update_quest_stage_questinterface_int(&self.up(), 1);
                        } else if choice == 1 {
                            Functions::say_3(player, n, &arr!([s("No, I'm looking for something to kill")])).await;
                            Functions::npcsay(player, n, &arr!([s("Oooh you violent person you")])).await;
                        }
                    }
                    1 => {
                        Functions::npcsay(player, n, &arr!([s("Have you found my sweetheart yet?")])).await;
                        Functions::say_3(player, n, &arr!([s("No, not yet")])).await;
                    }
                    2 => {
                        Functions::npcsay(player, n, &arr!([s("Have you found my sweetheart yet?")])).await;
                        Functions::say_3(player, n, &arr!([s("Yes, he's a chicken")])).await;
                        Functions::npcsay(player, n, &arr!([s("I know he's not exactly brave"), s("But I think you're being a little harsh")])).await;
                        Functions::say_3(player, n, &arr!([s("No no he's been turned into an actual chicken"), s("By a mad scientist")])).await;
                        Functions::mes(&arr!([s("Veronica lets out an ear piecing shreek")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, n, &arr!([s("Eeeeek"), s("My poor darling"), s("Why must these things happen to us?")])).await;
                        Functions::say_3(player, n, &arr!([s("Well I'm doing my best to turn him back")])).await;
                        Functions::npcsay(player, n, &arr!([s("Well be quick"), s("I'm sure being a chicken can't be good for him")])).await;
                    }
                    -1 => {
                        Functions::npcsay(player, n, &arr!([s("Thank you for rescuing Ernest")])).await;
                        Functions::say_3(player, n, &arr!([s("Where is he now?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Oh he went off to talk to some green warty guy"), s("I'm sure he'll be back soon")])).await;
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        if obj.get_id() >= 25 && obj.get_id() <= 29 {
            return true;
        }
        if obj.get_id() >= 31 && obj.get_id() <= 36 {
            return true;
        }
        if obj.get_id() == 30 && obj.get_x() == 226 && obj.get_y() == 3378 {
            return true;
        }
        return false;
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            let c: Cache = player.get_cache();
            match obj.get_id() {
                35 => {
                    if player.get_x() == 211 && player.get_y() == 545 && !player.get_carried_items().has_catalog_id_2(ItemId::CLOSET_KEY.id(), &Optional::of(&Some(false))) {
                        Functions::do_door(obj, player);
                        player.message(&s("You go through the door"));
                    } else {
                        player.message(&s("The door is locked"));
                    }
                }
                36 => {
                    if player.get_y() >= 553 {
                        Functions::do_door(obj, player);
                        Functions::delay_1(5).await;
                        player.message(&s("The door slams behind you!"));
                    } else {
                        player.message(&s("The door won't open"));
                    }
                }
                29 => {
                    if c.has_key(&s("LeverA")) && c.has_key(&s("LeverB")) && c.has_key(&s("LeverC")) && c.has_key(&s("LeverD")) && c.has_key(&s("LeverE")) && c.has_key(&s("LeverF")) && !c.get_boolean(&s("LeverA")).unwrap() && !c.get_boolean(&s("LeverB")).unwrap() && c.get_boolean(&s("LeverC")).unwrap() && c.get_boolean(&s("LeverD")).unwrap() && !c.get_boolean(&s("LeverE")).unwrap() && c.get_boolean(&s("LeverF")).unwrap() {
                        Functions::do_door(obj, player);
                    } else {
                        player.message(&s("The door is locked"));
                    }
                }
                28 => {
                    if c.has_key(&s("LeverD")) && c.get_boolean(&s("LeverD")).unwrap() {
                        Functions::do_door(obj, player);
                    } else {
                        player.message(&s("The door is locked"));
                    }
                }
                25 => {
                    if c.has_key(&s("LeverA")) && c.has_key(&s("LeverB")) && c.has_key(&s("LeverC")) && c.has_key(&s("LeverD")) && c.has_key(&s("LeverE")) && c.has_key(&s("LeverF")) && !c.get_boolean(&s("LeverA")).unwrap() && !c.get_boolean(&s("LeverB")).unwrap() && !c.get_boolean(&s("LeverC")).unwrap() && c.get_boolean(&s("LeverD")).unwrap() && c.get_boolean(&s("LeverE")).unwrap() && c.get_boolean(&s("LeverF")).unwrap() {
                        Functions::do_door(obj, player);
                    } else if c.has_key(&s("LeverA")) && c.has_key(&s("LeverB")) && c.has_key(&s("LeverC")) && c.has_key(&s("LeverD")) && c.has_key(&s("LeverE")) && c.has_key(&s("LeverF")) && !c.get_boolean(&s("LeverA")).unwrap() && !c.get_boolean(&s("LeverB")).unwrap() && c.get_boolean(&s("LeverC")).unwrap() && c.get_boolean(&s("LeverD")).unwrap() && c.get_boolean(&s("LeverE")).unwrap() && c.get_boolean(&s("LeverF")).unwrap() {
                        Functions::do_door(obj, player);
                    } else {
                        player.message(&s("The door is locked"));
                    }
                }
                26 => {
                    if c.has_key(&s("LeverF")) && c.has_key(&s("LeverD")) && c.has_key(&s("LeverB")) && c.get_boolean(&s("LeverF")).unwrap() && c.get_boolean(&s("LeverD")).unwrap() && !c.get_boolean(&s("LeverB")).unwrap() {
                        Functions::do_door(obj, player);
                    } else {
                        player.message(&s("The door is locked"));
                    }
                }
                27 => {
                    if c.has_key(&s("LeverA")) && c.has_key(&s("LeverB")) && c.has_key(&s("LeverD")) && c.get_boolean(&s("LeverA")).unwrap() && c.get_boolean(&s("LeverB")).unwrap() && c.get_boolean(&s("LeverD")).unwrap() {
                        Functions::do_door(obj, player);
                    } else {
                        player.message(&s("The door is locked"));
                    }
                }
                31 => {
                    if c.has_key(&s("LeverD")) && c.has_key(&s("LeverB")) && c.has_key(&s("LeverF")) && c.get_boolean(&s("LeverD")).unwrap() && !c.get_boolean(&s("LeverB")).unwrap() && !c.get_boolean(&s("LeverF")).unwrap() {
                        Functions::do_door(obj, player);
                    } else {
                        player.message(&s("The door is locked"));
                    }
                }
                32 => {
                    if c.has_key(&s("LeverA")) && c.has_key(&s("LeverB")) && c.has_key(&s("LeverC")) && c.has_key(&s("LeverD")) && c.has_key(&s("LeverE")) && c.has_key(&s("LeverF")) && c.get_boolean(&s("LeverA")).unwrap() && c.get_boolean(&s("LeverB")).unwrap() && !c.get_boolean(&s("LeverC")).unwrap() && !c.get_boolean(&s("LeverD")).unwrap() && !c.get_boolean(&s("LeverE")).unwrap() && !c.get_boolean(&s("LeverF")).unwrap() {
                        Functions::do_door(obj, player);
                    } else {
                        player.message(&s("The door is locked"));
                    }
                }
                33 => {
                    if c.has_key(&s("LeverC")) && c.has_key(&s("LeverD")) && !c.get_boolean(&s("LeverC")).unwrap() && c.get_boolean(&s("LeverD")).unwrap() {
                        Functions::do_door(obj, player);
                    } else if c.has_key(&s("LeverA")) && c.has_key(&s("LeverB")) && c.has_key(&s("LeverC")) && c.has_key(&s("LeverD")) && c.has_key(&s("LeverE")) && c.has_key(&s("LeverF")) && !c.get_boolean(&s("LeverA")).unwrap() && !c.get_boolean(&s("LeverB")).unwrap() && c.get_boolean(&s("LeverC")).unwrap() && c.get_boolean(&s("LeverD")).unwrap() && !c.get_boolean(&s("LeverE")).unwrap() && c.get_boolean(&s("LeverF")).unwrap() {
                        Functions::do_door(obj, player);
                    } else {
                        player.message(&s("The door is locked"));
                    }
                }
                _ => {}
            }
            if obj.get_id() == 30 && obj.get_x() == 226 && obj.get_y() == 3378 {
                if c.has_key(&s("LeverF")) && c.has_key(&s("LeverE")) && c.get_boolean(&s("LeverF")).unwrap() && !c.get_boolean(&s("LeverE")).unwrap() {
                    Functions::do_door(obj, player);
                } else {
                    player.message(&s("The door is locked"));
                }
            }
        })
    }
    pub fn block_use_inv(&self, player: &Player, inv_index: Option<i32>, item1: &Item, item2: &Item) -> bool {
        return Functions::compare_items_ids(item1, item2, ItemId::FISH_FOOD.id(), ItemId::POISON.id());
    }
    pub fn on_use_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item1: &'a Item, item2: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::compare_items_ids(item1, item2, ItemId::FISH_FOOD.id(), ItemId::POISON.id()) {
                player.get_carried_items().remove(&Item::new(ItemId::FISH_FOOD.id()));
                player.get_carried_items().remove(&Item::new(ItemId::POISON.id()));
                Functions::give(player, ItemId::POISONED_FISH_FOOD.id(), 1);
                player.message(&s("You poison the fish food"));
            }
        })
    }
    pub fn block_use_bound(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return item.get_catalog_id() == ItemId::CLOSET_KEY.id() && obj.get_id() == 35;
    }
    pub fn on_use_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::CLOSET_KEY.id() && obj.get_id() == 35 {
                Functions::do_door(obj, player);
                player.message(&s("You unlock the door"));
                player.message(&s("You go through the door"));
                Functions::thinkbubble(item);
            }
        })
    }
}

class! {
    pub ErnestTheChickenQuestObjects(ErnestTheChickenQuestObjectsFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.ErnestTheChicken$QuestObjects" [] {
        outer: ErnestTheChicken,
    }
    methods {
    }
}

impl ErnestTheChickenQuestObjects {
    pub const LADDER: i32 = 130;
    pub const FOUNTAIN: i32 = 86;
    pub const COMPOST: i32 = 134;
    pub const LEVERA: i32 = 124;
    pub const LEVERB: i32 = 125;
    pub const LEVERC: i32 = 126;
    pub const LEVERD: i32 = 127;
    pub const LEVERE: i32 = 128;
    pub const LEVERF: i32 = 129;
    pub fn new(outer: &ErnestTheChicken) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}

class! {
    pub ErnestTheChickenOddenstein(ErnestTheChickenOddensteinFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.ErnestTheChicken$Oddenstein" [] {
        outer: ErnestTheChicken,
    }
    methods {
    }
}

impl ErnestTheChickenOddenstein {
    pub const HOUSE: i32 = 0;
    pub const MACHINE: i32 = 1;
    pub const LOOKING_FOR_ERNEST: i32 = 2;
    pub const ENGAGED: i32 = 3;
    pub const CHANGEBACK: i32 = 4;
    pub fn new(outer: &ErnestTheChicken) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}

class! {
    pub ErnestTheChickenSingleEvent1(ErnestTheChickenSingleEvent1Fields): SingleEvent, "com.openrsc.server.plugins.authentic.quests.free.ErnestTheChicken$1" [] {
        outer: ErnestTheChicken,
        c_n: Npc,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| ErnestTheChickenSingleEvent1::of(this).action();
    }
}

impl ErnestTheChickenSingleEvent1 {
    pub fn new(outer: &ErnestTheChicken, c_n: &Npc, world: &World, owner: &Player, delay: i32, descriptor: &Str, duplication_strategy: DuplicationStrategy) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_n.set(c_n.clone());
        this.init(world, owner, delay, descriptor, duplication_strategy);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str, duplication_strategy: DuplicationStrategy) {
        SingleEvent::init_5(self, world, owner, delay, descriptor, duplication_strategy);
    }
    pub fn action(&self) {
        Functions::changenpc(&self.f().c_n.get(), NpcId::ERNEST_CHICKEN.id(), true);
    }
}
