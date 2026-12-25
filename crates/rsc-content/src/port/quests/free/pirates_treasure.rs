// Translated from com.openrsc.server.plugins.authentic.quests.free.PiratesTreasure by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PiratesTreasure(PiratesTreasureFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.PiratesTreasure" [QuestInterface, TalkNpcTrigger, OpLocTrigger, UseLocTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| PiratesTreasure::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| PiratesTreasure::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| PiratesTreasure::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| PiratesTreasure::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| PiratesTreasure::of(this).handle_reward(player);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| PiratesTreasure::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| PiratesTreasure::of(this).on_use_loc(player, obj, item);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| PiratesTreasure::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| PiratesTreasure::of(this).on_talk_npc(player, n);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| PiratesTreasure::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| PiratesTreasure::of(this).on_op_loc(player, obj, command);
    }
}

impl PiratesTreasure {
    pub const HECTORS_CHEST_OPEN: i32 = 186;
    pub const HECTORS_CHEST_CLOSED: i32 = 187;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::PIRATES_TREASURE;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Pirate's treasure");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::PIRATES_TREASURE().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::give(player, ItemId::GOLD_RING.id(), 1);
            Functions::give(player, ItemId::EMERALD.id(), 1);
            Functions::give(player, ItemId::COINS.id(), 450);
            player.message(&s("Well done you have completed the pirate treasure quest"));
            let reward: QuestReward = Quest::PIRATES_TREASURE().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            player.update_quest_stage_questinterface_int(&self.up(), -1);
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return item.get_catalog_id() == ItemId::BANANA.id() && obj.get_id() == 182 || item.get_catalog_id() == ItemId::KARAMJA_RUM.id() && obj.get_id() == 182 || item.get_catalog_id() == ItemId::CHEST_KEY.id() && obj.get_id() == PiratesTreasure::HECTORS_CHEST_CLOSED || item.get_catalog_id() == ItemId::SPADE.id() && obj.get_id() == 188;
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::BANANA.id() && obj.get_id() == 182 && obj.get_y() == 711 {
                if player.get_cache().has_key(&s("bananas")) {
                    if player.get_cache().get_int(&s("bananas")) >= 10 {
                        player.message(&s("the crate is already full"));
                        return;
                    }
                    if player.get_carried_items().remove(item) > -1 {
                        player.message(&s("you put a banana in the crate"));
                        player.get_cache().set(&s("bananas"), player.get_cache().get_int(&s("bananas")) + 1);
                    }
                } else {
                    player.message(&s("I have no reason to do that"));
                }
            } else if item.get_catalog_id() == ItemId::KARAMJA_RUM.id() && obj.get_id() == 182 && player.get_quest_stage_questinterface(&self.up()) > 0 {
                if player.get_cache().has_key(&s("bananas")) {
                    if player.get_carried_items().remove(item) > -1 {
                        player.message(&s("You stash the rum in the crate"));
                        if !player.get_cache().has_key(&s("rum_in_crate")) {
                            player.get_cache().store(&s("rum_in_crate"), Some(true));
                        }
                    }
                }
            } else if item.get_catalog_id() == ItemId::CHEST_KEY.id() && obj.get_id() == PiratesTreasure::HECTORS_CHEST_CLOSED {
                player.message(&s("You unlock the chest"));
                player.get_world().replace_game_object(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), PiratesTreasure::HECTORS_CHEST_OPEN, obj.get_direction(), obj.get_type()));
                player.get_world().delayed_spawn_object(&obj.get_loc(), 3000);
                player.get_carried_items().remove(&Item::new(ItemId::CHEST_KEY.id()));
                Functions::mes(&arr!([s("All that is in the chest is a message")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("You take the message from the chest")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("It says dig just behind the south bench in the park")]));
                Functions::delay_1(3).await;
                player.update_quest_stage_questinterface_int(&self.up(), 3);
            } else if item.get_catalog_id() == ItemId::SPADE.id() && obj.get_id() == 188 {
                if player.get_quest_stage_questinterface(&self.up()) != 3 {
                    Functions::mes(&arr!([s("It seems a shame to dig up these nice flowers for no reason")]));
                    Functions::delay_1(3).await;
                    return;
                }
                let wyson: Npc = Functions::ifnearvisnpc(player, NpcId::WYSON_THE_GARDENER.id(), 20);
                let mut dig: bool = false;
                if !wyson.is_null() {
                    wyson.get_update_flags().set_chat_message(&ChatMessage::new_mob_string_mob(&wyson, &s("Hey leave off my flowers"), player));
                    Functions::delay_1(2).await;
                    wyson.set_chasing(player);
                    let start: i64 = System::current_time_millis();
                    while !player.in_combat() {
                        if System::current_time_millis() - start > 2000 {
                            dig = true;
                            break;
                        }
                        Functions::delay().await;
                    }
                } else {
                    dig = true;
                }
                if dig {
                    Functions::mes(&arr!([s("You dig a hole in the ground")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("You find a little bag of treasure")]));
                    Functions::delay_1(3).await;
                    player.send_quest_complete(self.get_quest_id()).await;
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::REDBEARD_FRANK.id() || n.get_id() == NpcId::LUTHAS.id();
    }
    pub fn frank_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            match player.get_quest_stage_questinterface(&self.up()) {
                0 => {
                    Functions::npcsay(player, n, &arr!([s("Arrrh Matey")])).await;
                    let choice: i32 = Functions::multi_3(player, n, &arr!([s("I'm in search of treasure"), s("Arrrh"), s("Do you want to trade?")])).await;
                    if choice == 0 {
                        Functions::npcsay(player, n, &arr!([s("Arrrh treasure you be after eh?"), s("Well I might be able to tell you where to find some."), s("For a price")])).await;
                        Functions::say_3(player, n, &arr!([s("What sort of price?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Well for example if you can get me a bottle of rum"), s("Not just any rum mind"), s("I'd like some rum brewed on Karamja island"), s("There's no rum like Karamja rum")])).await;
                        player.update_quest_stage_questinterface_int(&self.up(), 1);
                    } else if choice == 1 {
                        Functions::npcsay(player, n, &arr!([s("Arrrh")])).await;
                    } else if choice == 2 {
                        Functions::npcsay(player, n, &arr!([s("No, I've got nothing to trade")])).await;
                    }
                }
                1 => {
                    Functions::npcsay(player, n, &arr!([s("Arrrh Matey"), s("Have Ye brought some rum for yer old mate Frank")])).await;
                    if !player.get_carried_items().has_catalog_id(ItemId::KARAMJA_RUM.id()) {
                        Functions::say_3(player, n, &arr!([s("No not yet")])).await;
                        return;
                    }
                    Functions::say_3(player, n, &arr!([s("Yes I've got some")])).await;
                    player.get_carried_items().remove(&Item::new(ItemId::KARAMJA_RUM.id()));
                    Functions::mes(&arr!([s("Frank happily takes the rum")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, n, &arr!([s("Now a deals a deal, I'll tell ye about the treasure"), s("I used to serve under a pirate captain called One Eyed Hector"), s("Hector was a very succesful pirate and became very rich"), s("but about a year ago we were boarded by the Royal Asgarnian Navy"), s("Hector was killed along with many of the crew"), s("I was one of the few to escape"), s("And I escaped with this")])).await;
                    Functions::mes(&arr!([s("Frank hands you a key")]));
                    Functions::delay_1(3).await;
                    Functions::give(player, ItemId::CHEST_KEY.id(), 1);
                    player.update_quest_stage_questinterface_int(&self.up(), 2);
                    Functions::npcsay(player, n, &arr!([s("This is Hector's key"), s("I believe it opens his chest"), s("In his old room in the blue moon inn in Varrock"), s("With any luck his treasure will be in there")])).await;
                    let menu: i32 = Functions::multi_3(player, n, &arr!([s("Ok thanks, I'll go and get it"), s("So why didn't you ever get it?")])).await;
                    if menu == 1 {
                        Functions::npcsay(player, n, &arr!([s("I'm not allowed in the blue moon inn"), s("Apparently I'm a drunken trouble maker")])).await;
                    }
                }
                2 => {
                    Functions::npcsay(player, n, &arr!([s("Arrrh Matey")])).await;
                    if player.get_carried_items().has_catalog_id_2(ItemId::CHEST_KEY.id(), &Optional::<Option<bool>>::empty()) || player.get_bank().has_item_id(ItemId::CHEST_KEY.id()) {
                        Functions::npcsay(player, n, &arr!([s("Arrrh Matey")])).await;
                        let menu1: i32 = Functions::multi_3(player, n, &arr!([s("Arrrh"), s("Do you want to trade?")])).await;
                        if menu1 == 0 {
                            Functions::npcsay(player, n, &arr!([s("Arrrh")])).await;
                        } else if menu1 == 1 {
                            Functions::npcsay(player, n, &arr!([s("No I've got nothing to trade")])).await;
                        }
                    } else {
                        Functions::say_3(player, n, &arr!([s("I seem to have lost my chest key")])).await;
                        Functions::npcsay(player, n, &arr!([s("Arrr silly you"), s("Fortunatly I took the precaution to have another one made")])).await;
                        Functions::mes(&arr!([s("Frank hands you a chest key")]));
                        Functions::delay_1(3).await;
                        Functions::give(player, ItemId::CHEST_KEY.id(), 1);
                    }
                }
                3 | -1 => {
                    Functions::npcsay(player, n, &arr!([s("Arrrh Matey")])).await;
                    let menu2: i32 = Functions::multi_3(player, n, &arr!([s("Arrrh"), s("Do you want to trade?")])).await;
                    if menu2 == 0 {
                        Functions::npcsay(player, n, &arr!([s("Arrrh")])).await;
                    } else if menu2 == 1 {
                        Functions::npcsay(player, n, &arr!([s("No I've got nothing to trade")])).await;
                    }
                }
                _ => {}
            }
        })
    }
    pub fn luthas_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if c_id == -1 {
                if !player.get_cache().has_key(&s("bananas")) {
                    Functions::npcsay(player, n, &arr!([s("Hello I'm Luthas, I run the banana plantation here")])).await;
                    let choice: i32 = Functions::multi_3(player, n, &arr!([s("Could you offer me employment on your plantation?"), s("That customs officer is annoying isn't she?")])).await;
                    if choice == 0 {
                        Functions::npcsay(player, n, &arr!([s("Yes, I can sort something out"), s("Yes there's a crate outside ready for loading up on the ship"), s("If you could fill it up with bananas"), s("I'll pay you 30 gold")])).await;
                        player.get_cache().set(&s("bananas"), 0);
                    } else if choice == 1 {
                        self.luthas_dialogue(player, n, PiratesTreasureLuthas::ANNOYING).await;
                    }
                } else {
                    if player.get_cache().get_int(&s("bananas")) >= 10 {
                        Functions::say_3(player, n, &arr!([s("I've filled a crate with bananas")])).await;
                        Functions::npcsay(player, n, &arr!([s("Well done here is your payment")])).await;
                        player.message(&s("Luthas hands you 30 coins"));
                        player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::COINS.id(), 30));
                        if player.get_cache().has_key(&s("bananas")) {
                            player.get_cache().remove(&s("bananas"));
                        }
                        if player.get_cache().has_key(&s("rum_in_crate")) {
                            player.get_cache().remove(&s("rum_in_crate"));
                        }
                        if !player.get_cache().has_key(&s("rum_delivered")) {
                            player.get_cache().store(&s("rum_delivered"), Some(true));
                        }
                        let choice: i32 = Functions::multi_3(player, n, &arr!([s("Will you pay me for another crate full?"), s("Thankyou, I'll be on my way"), s("So where are these bananas going to be delivered to?"), s("That customs officer is annoying isn't she?")])).await;
                        if choice == 0 {
                            player.get_cache().set(&s("bananas"), 0);
                            Functions::npcsay(player, n, &arr!([s("Yes certainly"), s("If you go outside you should see the old crate has been loaded on to the ship"), s("and there is another empty crate in it's place")])).await;
                        } else if choice == 2 {
                            Functions::npcsay(player, n, &arr!([s("I sell them to Wydin who runs a grocery store in Port Sarim")])).await;
                        } else if choice == 3 {
                            self.luthas_dialogue(player, n, PiratesTreasureLuthas::ANNOYING).await;
                        }
                        return;
                    }
                    Functions::npcsay(player, n, &arr!([s("Have you completed your task yet?")])).await;
                    let choice: i32 = Functions::multi_3(player, n, &arr!([s("What did I have to do again?"), s("No, the crate isn't full yet")])).await;
                    if choice == 0 {
                        Functions::npcsay(player, n, &arr!([s("There's a crate outside ready for loading up on the ship"), s("If you could fill it up with bananas"), s("I'll pay you 30 gold")])).await;
                    } else if choice == 1 {
                        Functions::npcsay(player, n, &arr!([s("Well come back when it is")])).await;
                    }
                }
            }
            match c_id {
                PiratesTreasureLuthas::ANNOYING => {
                    Functions::npcsay(player, n, &arr!([s("Well I know her pretty well"), s("She doesn't cause me any trouble any more"), s("She doesn't even search my export crates any more"), s("She knows they only contain bananas")])).await;
                }
                _ => {}
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::LUTHAS.id() {
                self.luthas_dialogue(player, n, -1).await;
            } else if n.get_id() == NpcId::REDBEARD_FRANK.id() {
                self.frank_dialogue(player, n, -1).await;
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 182 || obj.get_id() == 185;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            match obj.get_id() {
                182 => {
                    let mut s_: Str = s("");
                    if player.get_cache().has_key(&s("bananas")) {
                        let b: i32 = player.get_cache().get_int(&s("bananas"));
                        if b == 0 {
                            s_ = s("The crate is completely empty");
                        } else if b < 10 {
                            s_ = s("the crate is partially full of bananas");
                        } else {
                            s_ = s("The crate is full of bananas");
                        }
                    } else {
                        s_ = s("The crate is completely empty");
                    }
                    player.message(&s_);
                }
                185 => {
                    if player.get_cache().has_key(&s("rum_delivered")) && player.get_cache().get_boolean(&s("rum_delivered")).unwrap() {
                        Functions::mes(&arr!([s("There are a lot of bananas in the crate")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You find your bottle of rum in amoungst the bananas")]));
                        Functions::delay_1(3).await;
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::KARAMJA_RUM.id()));
                        player.get_cache().remove(&s("rum_delivered"));
                    }
                    Functions::mes(&arr!([s("Do you want to take a banana?")]));
                    Functions::delay_1(3).await;
                    let wantabanana: i32 = Functions::multi(player, &arr!([s("Yes"), s("No")])).await;
                    if wantabanana == 0 {
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::BANANA.id()));
                        player.player_server_message(MessageType::QUEST, &s("you take a banana"));
                    }
                }
                _ => {}
            }
        })
    }
}

class! {
    pub PiratesTreasureLuthas(PiratesTreasureLuthasFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.PiratesTreasure$Luthas" [] {
        outer: PiratesTreasure,
    }
    methods {
    }
}

impl PiratesTreasureLuthas {
    pub const ANNOYING: i32 = 0;
    pub fn new(outer: &PiratesTreasure) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
