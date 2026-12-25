// Translated from com.openrsc.server.plugins.authentic.quests.members.FamilyCrest by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub FamilyCrest(FamilyCrestFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.FamilyCrest" [QuestInterface, TalkNpcTrigger, OpLocTrigger, OpBoundTrigger, UseNpcTrigger, KillNpcTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| FamilyCrest::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| FamilyCrest::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| FamilyCrest::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| FamilyCrest::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| FamilyCrest::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| FamilyCrest::of(this).block_talk_npc(player, npc);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| FamilyCrest::of(this).on_talk_npc(player, npc);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| FamilyCrest::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| FamilyCrest::of(this).on_op_bound(player, obj, click);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| FamilyCrest::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| FamilyCrest::of(this).on_op_loc(player, obj, command);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| FamilyCrest::of(this).block_use_npc(player, npc, item);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, npc, item| FamilyCrest::of(this).on_use_npc(player, npc, item);
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| FamilyCrest::of(this).block_kill_npc(player, npc);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| FamilyCrest::of(this).on_kill_npc(player, npc);
    }
}

impl FamilyCrest {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::FAMILY_CREST;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Family crest (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::FAMILY_CREST().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let reward: QuestReward = Quest::FAMILY_CREST().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            player.message(&s("Well done you have completed the family crest quest"));
        })
    }
    pub fn dimintheis_dialogue<'a>(player: &'a Player, npc: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if c_id == -1 {
                match player.get_quest_stage(ServerConstantsQuests::FAMILY_CREST) {
                    0 => {
                        RuneScript::npcsay(&arr!([s("Hello, my name is Dimintheis"), s("Of the noble family of Fitzharmon")])).await;
                        let menu: i32 = RuneScript::multi_2(false, &arr!([s("Why would a nobleman live in a little hut like this?"), s("You're rich then?, can I have some money?"), s("Hi, I am bold adventurer")])).await;
                        if menu == 0 {
                            RuneScript::say(&arr!([s("Why would a nobleman live in a little hut like this?")])).await;
                            RuneScript::npcsay(&arr!([s("The king has taken my estate from me"), s("Until I can show him my family crest")])).await;
                            let first: i32 = RuneScript::multi(&arr!([s("Why would he do that?"), s("So where is this crest?")])).await;
                            if first == 0 {
                                FamilyCrest::dimintheis_dialogue(player, npc, FamilyCrestDimintheis::TRADITION).await;
                            } else if first == 1 {
                                FamilyCrest::dimintheis_dialogue(player, npc, FamilyCrestDimintheis::THREE_SONS).await;
                            }
                        } else if menu == 1 {
                            RuneScript::say(&arr!([s("You're rich then?"), s("Can I have some money?")])).await;
                            RuneScript::npcsay(&arr!([s("Lousy beggar"), s("There's to many of your sort about these days"), s("If I gave money to each of you who asked"), s("I'd be living on the streets myself")])).await;
                        } else if menu == 2 {
                            RuneScript::say(&arr!([s("Hi, I am a bold adventurer")])).await;
                            RuneScript::npcsay(&arr!([s("An adventurer hmm?"), s("I may have an adventure for you"), s("I desperatly need my family crest returning to me")])).await;
                            let menu2: i32 = RuneScript::multi_2(false, &arr!([s("Why are you so desperate for it?"), s("So where is this crest?"), s("I'm not interested in that adventure right now")])).await;
                            if menu2 == 0 {
                                RuneScript::say(&arr!([s("Why are you desperate for it?")])).await;
                                FamilyCrest::dimintheis_dialogue(player, npc, FamilyCrestDimintheis::TRADITION).await;
                            } else if menu2 == 1 {
                                RuneScript::say(&arr!([s("so where is this crest?")])).await;
                                FamilyCrest::dimintheis_dialogue(player, npc, FamilyCrestDimintheis::THREE_SONS).await;
                            } else if menu2 == 2 {
                                RuneScript::say(&arr!([s("I'm not interested in that adventure right now")])).await;
                            }
                        }
                    }
                    1 => {
                        RuneScript::say(&arr!([s("Where did you say I could find Caleb?")])).await;
                        RuneScript::npcsay(&arr!([s("I heard word that my son Caleb is alive trying to earn his fortune"), s("As a great chef, far away in the lands beyond white wolf mountain")])).await;
                    }
                    2 | 3 | 4 | 5 | 6 | 7 | 8 => {
                        let mut gave_crest: bool = false;
                        if RuneScript::ifheld(ItemId::FAMILY_CREST.id(), 1) {
                            RuneScript::say(&arr!([s("I have retrieved your crest")])).await;
                            RuneScript::mes(&arr!([s("You give the crest to Dimintheis")]));
                            RuneScript::delay_1(3).await;
                            RuneScript::remove(ItemId::FAMILY_CREST.id(), 1);
                            gave_crest = true;
                        } else if RuneScript::ifheld(ItemId::CREST_FRAGMENT_ONE.id(), 1) && RuneScript::ifheld(ItemId::CREST_FRAGMENT_TWO.id(), 1) && RuneScript::ifheld(ItemId::CREST_FRAGMENT_THREE.id(), 1) {
                            RuneScript::say(&arr!([s("I have retrieved your crest")])).await;
                            RuneScript::mes(&arr!([s("You give the parts of the crest to Dimintheis")]));
                            RuneScript::remove(ItemId::CREST_FRAGMENT_ONE.id(), 1);
                            RuneScript::remove(ItemId::CREST_FRAGMENT_TWO.id(), 1);
                            RuneScript::remove(ItemId::CREST_FRAGMENT_THREE.id(), 1);
                            gave_crest = true;
                        }
                        if gave_crest {
                            player.get_cache().remove(&s("north_leverA"));
                            player.get_cache().remove(&s("south_lever"));
                            player.get_cache().remove(&s("north_leverB"));
                            RuneScript::npcsay(&arr!([s("Thankyou for your kindness"), s("I cannot express my gratitude enough"), s("You truly are a great hero")])).await;
                            player.send_quest_complete(ServerConstantsQuests::FAMILY_CREST).await;
                            RuneScript::npcsay(&arr!([s("How can I reward you I wonder?"), s("I suppose these gauntlets would make a good reward"), s("If you die you will always retain these gauntlets")])).await;
                            RuneScript::mes(&arr!([s("Dimintheis gives you a pair of gauntlets")]));
                            RuneScript::give(ItemId::STEEL_GAUNTLETS.id(), 1);
                            player.get_cache().set(&s("famcrest_gauntlets"), Gauntlets::STEEL.id());
                            RuneScript::npcsay(&arr!([s("These gautlets can be granted extra powers"), s("Take them to one of my boys, they can each do something to them"), s("Though they can only receive one of the three powers")])).await;
                            return;
                        }
                        RuneScript::npcsay(&arr!([s("How are you doing finding the crest")])).await;
                        RuneScript::say(&arr!([s("I don't have it yet")])).await;
                    }
                    -1 => {
                        RuneScript::npcsay(&arr!([s("Thankyou for saving our family honour"), s("We will never forget you")])).await;
                    }
                    _ => {}
                }
            }
            match c_id {
                FamilyCrestDimintheis::THREE_SONS => {
                    RuneScript::npcsay(&arr!([s("Well my 3 sons took it with them many years ago"), s("When they rode out to fight in the war"), s("Against the undead necromancer and his army"), s("I didn't hear from them for many years and mourned them dead"), s("However recently I heard word that my son Caleb is alive"), s("trying to earn his fortune"), s("As a great chef, far away in the lands beyond white wolf mountain")])).await;
                    let menu3: i32 = RuneScript::multi_2(false, &arr!([s("Ok I will help you"), s("I'm not interested in that adventure right now")])).await;
                    if menu3 == 0 {
                        RuneScript::say(&arr!([s("Ok, I will help you")])).await;
                        RuneScript::npcsay(&arr!([s("I thank you greatly"), s("If you find Caleb send him my love")])).await;
                        player.update_quest_stage(ServerConstantsQuests::FAMILY_CREST, 1);
                    } else if menu3 == 1 {
                        RuneScript::say(&arr!([s("I'm not interested in that adventure right now")])).await;
                    }
                }
                FamilyCrestDimintheis::TRADITION => {
                    RuneScript::npcsay(&arr!([s("We have this tradition in the Varrocian arostocracy"), s("Each noble family has an ancient crest"), s("This represents the honour and lineage of the family"), s("If you are to lose this crest, the family's estate is given to the crown"), s("until the crest is returned"), s("In times past when there was much infighting between the various families"), s("Capturing a family's crest meant you captured their land")])).await;
                    RuneScript::say(&arr!([s("so where is this crest?")])).await;
                    FamilyCrest::dimintheis_dialogue(player, npc, FamilyCrestDimintheis::THREE_SONS).await;
                }
                _ => {}
            }
        })
    }
    pub fn disenchant_gauntlets<'a>(player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let gold_cost: i32 = 200000;
            let drunk_dragons: i32 = 3;
            if player.get_carried_items().get_inventory().has_catalog_id(Gauntlets::get_by_id(Some(FamilyCrest::get_gauntlet_enchantment(player))).catalog_id()) && FamilyCrest::get_gauntlet_enchantment(player) != Gauntlets::STEEL.id() {
                let has_bought_drinks: bool = player.get_carried_items().get_inventory().count_id_2(ItemId::BLURBERRY_BARMAN_DRUNK_DRAGON.id(), &Optional::of(&Some(false))) >= drunk_dragons;
                let has_made_drinks: bool = player.get_carried_items().get_inventory().count_id_2(ItemId::DRUNK_DRAGON.id(), &Optional::of(&Some(false))) >= drunk_dragons;
                if (has_bought_drinks || has_made_drinks) && player.get_carried_items().get_inventory().count_id(ItemId::COINS.id()) >= gold_cost {
                    if RuneScript::multi(&arr!([s("You're welcome"), s("I've got your stuff, let's do this")])).await == 1 {
                        for i in 0..drunk_dragons {
                            RuneScript::mes(&arr!([s("You give a Drunk dragon to Dimintheis")]));
                            RuneScript::delay_1(3).await;
                            if has_bought_drinks {
                                player.get_carried_items().remove(&Item::new(ItemId::BLURBERRY_BARMAN_DRUNK_DRAGON.id()));
                            } else if has_made_drinks {
                                player.get_carried_items().remove(&Item::new(ItemId::DRUNK_DRAGON.id()));
                            }
                        }
                        RuneScript::mes(&arr!([cat!("You give ", gold_cost, " coins to Dimintheis")]));
                        RuneScript::delay_1(3).await;
                        player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), gold_cost));
                        RuneScript::mes(&arr!([s("You give your gauntlets to Dimintheis")]));
                        RuneScript::delay_1(3).await;
                        let mut item_to_remove: Item = player.get_carried_items().get_equipment().get(player.get_carried_items().get_equipment().search_equipment_for_item(Gauntlets::get_by_id(Some(FamilyCrest::get_gauntlet_enchantment(player))).catalog_id()));
                        if item_to_remove.is_null() {
                            item_to_remove = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(Gauntlets::get_by_id(Some(FamilyCrest::get_gauntlet_enchantment(player))).catalog_id(), &Optional::of(&Some(false))));
                        }
                        if item_to_remove.is_null() {
                            return;
                        }
                        player.get_carried_items().remove(&item_to_remove);
                        RuneScript::mes(&arr!([s("Dimintheis takes your gauntlets")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::mes(&arr!([s("He mutters some words that you don't understand")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::mes(&arr!([s("He hands you back a pair of steel gauntlets")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::give(Gauntlets::STEEL.catalog_id(), 1);
                        player.get_cache().set(&s("famcrest_gauntlets"), Gauntlets::STEEL.id());
                        RuneScript::npcsay(&arr!([s("It's done"), s("Just don't tell my kids about this")])).await;
                    }
                } else {
                    if RuneScript::multi(&arr!([s("You're welcome"), s("I may have made an error in judgement...")])).await == 1 {
                        RuneScript::npcsay(&arr!([s("How so?")])).await;
                        let mut choice: i32 = RuneScript::multi(&arr!([s("I should have sided with the demon"), s("While I love my enchanted gauntlets, I would like a different enchantment")])).await;
                        if choice == 0 {
                            RuneScript::npcsay(&arr!([s("Bit late for that now...")])).await;
                        } else if choice == 1 {
                            RuneScript::npcsay(&arr!([s("Alright I can disenchant your gauntlets"), s("If you do me a favor")])).await;
                            RuneScript::say(&arr!([s("I'm all ears")])).await;
                            RuneScript::npcsay(&arr!([cat!("I'm going to need ", drunk_dragons, " Drunk dragons and ", gold_cost, " coins")])).await;
                            choice = RuneScript::multi(&arr!([s("Sure no problem"), s("No way"), s("How am I supposed to get a dragon drunk?")])).await;
                            if choice == 2 {
                                RuneScript::npcsay(&arr!([s("You don't"), s("It's a fancy-schmancy cocktail made by the little folk that live in trees")])).await;
                                RuneScript::multi(&arr!([s("Sure I can do that"), s("That seems like too much effort, I'll pass")])).await;
                            }
                        }
                    }
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, npc: &Npc) -> bool {
        return npc.get_id() == NpcId::DIMINTHEIS.id() || npc.get_id() == NpcId::AVAN.id() || npc.get_id() == NpcId::JOHNATHON.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if !player.get_world().get_server().get_config().f().member_world.get() {
                self.free_player_dialogue(player, npc).await;
                return;
            }
            if npc.get_id() == NpcId::DIMINTHEIS.id() {
                FamilyCrest::dimintheis_dialogue(player, npc, -1).await;
            } else if npc.get_id() == NpcId::AVAN.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    -1 => {
                        RuneScript::npcsay(&arr!([s("I have heard word from my father"), s("Thankyou for helping to restore our family honour")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::STEEL_GAUNTLETS.id(), &Optional::of(&Some(false))) && FamilyCrest::get_gauntlet_enchantment(player) == Gauntlets::STEEL.id() {
                            RuneScript::say(&arr!([s("Your father said that you could improve these Gauntlets in some way for me")])).await;
                            RuneScript::npcsay(&arr!([s("Indeed I can"), s("In my quest to find the perfect gold I learned a lot"), s("I can make it so when you're wearing these")])).await;
                            RuneScript::npcsay(&arr!([s("You gain more experience when smithing gold")])).await;
                            let menu: i32 = RuneScript::multi_2(false, &arr!([s("That sounds good, improve them for me"), s("I think I'll check my other options with your brothers")])).await;
                            if menu == 0 {
                                RuneScript::say(&arr!([s("That sounds good, enchant them for me")])).await;
                                RuneScript::mes(&arr!([s("Avan takes out a little hammer")]));
                                RuneScript::delay_1(3).await;
                                RuneScript::mes(&arr!([s("He starts pounding on the gauntlets")]));
                                RuneScript::delay_1(3).await;
                                RuneScript::mes(&arr!([s("Avan hands the gauntlets to you")]));
                                RuneScript::delay_1(3).await;
                                let mut item_to_remove: Item = player.get_carried_items().get_equipment().get(player.get_carried_items().get_equipment().search_equipment_for_item(ItemId::STEEL_GAUNTLETS.id()));
                                if item_to_remove.is_null() {
                                    item_to_remove = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(ItemId::STEEL_GAUNTLETS.id(), &Optional::of(&Some(false))));
                                }
                                if item_to_remove.is_null() {
                                    return;
                                }
                                player.get_carried_items().remove(&item_to_remove);
                                player.get_carried_items().get_inventory().add(&Item::new(ItemId::GAUNTLETS_OF_GOLDSMITHING.id()));
                                player.get_cache().set(&s("famcrest_gauntlets"), Gauntlets::GOLDSMITHING.id());
                            } else if menu == 1 {
                                RuneScript::say(&arr!([s("I think I'll check my other options with your brothers")])).await;
                                RuneScript::npcsay(&arr!([s("Ok if you insist on getting help from the likes of them")])).await;
                            }
                        }
                    }
                    0 | 1 | 2 | 3 => {
                        RuneScript::npcsay(&arr!([s("Can't you see I'm busy?")])).await;
                    }
                    4 => {
                        let menu: i32 = RuneScript::multi_2(false, &arr!([s("Why are you hanging around in a scorpion pit?"), s("I'm looking for a man named Avan")])).await;
                        if menu == 0 {
                            RuneScript::say(&arr!([s("Why are you hanging about in a scorpion pit?")])).await;
                            RuneScript::npcsay(&arr!([s("It's a good place to find gold")])).await;
                        } else if menu == 1 {
                            RuneScript::say(&arr!([s("I'm looking for a man named Avan")])).await;
                            RuneScript::npcsay(&arr!([s("I'm called Avan yes")])).await;
                            RuneScript::say(&arr!([s("You have part of a crest"), s("I have been sent to fetch it")])).await;
                            RuneScript::npcsay(&arr!([s("Is one of my good for nothing brothers after it again?")])).await;
                            RuneScript::say(&arr!([s("no your father would like it back")])).await;
                            RuneScript::npcsay(&arr!([s("Oh Dad wants it this time"), s("Well I'll tell you what I'll do"), s("I'm trying to obtain the perfect jewellry"), s("There is a lady I am trying to impress"), s("What I want is a gold ring with a red stone in"), s("And a necklace to match"), s("Not just any gold mind you"), s("The gold in these rocks doesn't seem to be of the best quality"), s("I want as good a quality as you can get")])).await;
                            RuneScript::say(&arr!([s("Any ideas where I can find that?")])).await;
                            RuneScript::npcsay(&arr!([s("Well I have been looking for such gold for a while"), s("My latest lead was a dwarf named Boot"), s("Though he has gone back to his home in the mountain now")])).await;
                            RuneScript::say(&arr!([s("Ok I will try to get what you are after")])).await;
                            player.update_quest_stage_questinterface_int(&self.up(), 5);
                        }
                    }
                    5 => {
                        RuneScript::npcsay(&arr!([s("So how are you doing getting the jewellry?")])).await;
                        RuneScript::say(&arr!([s("I'm still after that perfect gold")])).await;
                        RuneScript::npcsay(&arr!([s("Well I have been looking for such gold for a while"), s("My latest lead was a dwarf named Boot"), s("Though he has gone back to his home in the mountain now")])).await;
                    }
                    6 => {
                        RuneScript::npcsay(&arr!([s("So how are you doing getting the jewellry?")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::RUBY_RING_FAMILYCREST.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::RUBY_NECKLACE_FAMILYCREST.id(), &Optional::of(&Some(false))) {
                            RuneScript::say(&arr!([s("I have it")])).await;
                            RuneScript::npcsay(&arr!([s("These are brilliant")])).await;
                            player.message(&s("You exchange the jewellry for a piece of crest"));
                            player.get_carried_items().remove(&Item::new(ItemId::RUBY_RING_FAMILYCREST.id()));
                            player.get_carried_items().remove(&Item::new(ItemId::RUBY_NECKLACE_FAMILYCREST.id()));
                            RuneScript::give(ItemId::CREST_FRAGMENT_TWO.id(), 1);
                            RuneScript::npcsay(&arr!([s("These are a fine piece of work"), s("Such marvelous gold to"), s("I suppose you will be after the last piece of crest now"), s("I heard my brother Johnathon is now a young mage"), s("He is hunting some demon in the wilderness"), s("But he's not doing a very good job of it"), s("He spends most his time recovering in an inn"), s("on the edge of the wilderness")])).await;
                            player.update_quest_stage_questinterface_int(&self.up(), 7);
                        } else {
                            RuneScript::say(&arr!([s("I have spoken to boot about the perfect gold"), s("I haven't bought you your jewellry yet though")])).await;
                            RuneScript::npcsay(&arr!([s("Remember I want a gold ring with a red stone in"), s("And a necklace to match")])).await;
                        }
                    }
                    7 => {
                        RuneScript::say(&arr!([s("Where did you say I could find Johnathon again?")])).await;
                        RuneScript::npcsay(&arr!([s("I heard my brother Johnathon is now a young mage"), s("He is hunting some demon in the wilderness"), s("But he's not doing a very good job of it"), s("He spends most his time recovering in an inn"), s("on the edge of the wilderness")])).await;
                    }
                    8 => {
                        RuneScript::npcsay(&arr!([s("How are you doing getting the rest of the crest?")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::FAMILY_CREST.id(), &Optional::of(&Some(false))) {
                            RuneScript::say(&arr!([s("I have found it")])).await;
                            RuneScript::npcsay(&arr!([s("Well done, take it to my father")])).await;
                        } else if !player.get_carried_items().has_catalog_id_2(ItemId::CREST_FRAGMENT_TWO.id(), &Optional::of(&Some(false))) {
                            let menu2: i32 = RuneScript::multi(&arr!([s("I am still working on it"), s("I have lost the piece you gave me")])).await;
                            if menu2 == 0 {
                                RuneScript::npcsay(&arr!([s("Well good luck in your quest")])).await;
                            } else if menu2 == 1 {
                                RuneScript::npcsay(&arr!([s("Ah well here is another one")])).await;
                                RuneScript::give(ItemId::CREST_FRAGMENT_TWO.id(), 1);
                            }
                        } else {
                            RuneScript::say(&arr!([s("I am still working on it")])).await;
                            RuneScript::npcsay(&arr!([s("Well good luck in your quest")])).await;
                        }
                    }
                    _ => {}
                }
            } else if npc.get_id() == NpcId::JOHNATHON.id() {
                if player.get_quest_stage_questinterface(&self.up()) >= 0 && player.get_quest_stage_questinterface(&self.up()) < 7 {
                    RuneScript::npcsay(&arr!([s("I am so very tired, leave me to rest")])).await;
                } else if player.get_quest_stage_questinterface(&self.up()) == 7 {
                    if player.get_cache().has_key(&s("johnathon_ill")) {
                        RuneScript::npcsay(&arr!([s("Arrgh what has that spider done to me"), s("I feel so ill, I can hardly think")])).await;
                        return;
                    }
                    RuneScript::say(&arr!([s("Greetings, are you Johnathon Fitzharmon?")])).await;
                    RuneScript::npcsay(&arr!([s("That is I")])).await;
                    RuneScript::say(&arr!([s("I seek your fragment of the Fitzharmon family quest")])).await;
                    RuneScript::npcsay(&arr!([s("The poison it is too much"), s("arrgh my head is all of a spin")])).await;
                    player.message(&s("Sweat is pouring down Johnathon's face"));
                    player.get_cache().store(&s("johnathon_ill"), Some(true));
                } else if player.get_quest_stage_questinterface(&self.up()) == 8 {
                    if player.get_carried_items().has_catalog_id_2(ItemId::CREST_FRAGMENT_THREE.id(), &Optional::of(&Some(false))) {
                        RuneScript::say(&arr!([s("I have your part of the crest now")])).await;
                        RuneScript::npcsay(&arr!([s("Well done take it to my father")])).await;
                        return;
                    }
                    RuneScript::npcsay(&arr!([s("I'm trying to kill the demon chronozon  that you mentioned")])).await;
                    let menu: i32 = RuneScript::multi(&arr!([s("So is this Chronozon hard to defeat?"), s("Where can I find Chronozon?"), s("Wish me luck")])).await;
                    if menu == 0 {
                        self.defeat(player, npc).await;
                    } else if menu == 1 {
                        self.find_(player, npc).await;
                    } else if menu == 2 {
                        RuneScript::npcsay(&arr!([s("Good luck")])).await;
                    }
                } else if player.get_quest_stage_questinterface(&self.up()) == -1 {
                    RuneScript::npcsay(&arr!([s("Hello again")])).await;
                    if player.get_carried_items().has_catalog_id_2(ItemId::STEEL_GAUNTLETS.id(), &Optional::of(&Some(false))) && FamilyCrest::get_gauntlet_enchantment(player) == Gauntlets::STEEL.id() {
                        RuneScript::say(&arr!([s("Your father tells me, you can improve these gauntlets a bit")])).await;
                        RuneScript::npcsay(&arr!([s("He would be right"), s("Though I didn't get good enough at the death spells to defeat chronozon"), s("I am pretty good at the chaos spells"), s("I can enchant your gauntlets so that your bolt spells are more effective")])).await;
                        let menu: i32 = RuneScript::multi(&arr!([s("That sounds good to me"), s("I shall see what options your brothers can offer me first")])).await;
                        if menu == 0 {
                            RuneScript::mes(&arr!([s("Johnathon waves his staff")]));
                            RuneScript::delay_1(3).await;
                            RuneScript::mes(&arr!([s("The gauntlets sparkle and shimmer")]));
                            RuneScript::delay_1(3).await;
                            let mut item_to_remove: Item = player.get_carried_items().get_equipment().get(player.get_carried_items().get_equipment().search_equipment_for_item(ItemId::STEEL_GAUNTLETS.id()));
                            if item_to_remove.is_null() {
                                item_to_remove = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(ItemId::STEEL_GAUNTLETS.id(), &Optional::of(&Some(false))));
                            }
                            if item_to_remove.is_null() {
                                return;
                            }
                            player.get_carried_items().remove(&item_to_remove);
                            player.get_carried_items().get_inventory().add(&Item::new(ItemId::GAUNTLETS_OF_CHAOS.id()));
                            player.get_cache().set(&s("famcrest_gauntlets"), Gauntlets::CHAOS.id());
                        } else if menu == 0 {
                            RuneScript::npcsay(&arr!([s("Boring crafting and cooking enhacements knowing them")])).await;
                        }
                    } else {
                        RuneScript::npcsay(&arr!([s("My family now considers you a hero")])).await;
                    }
                }
            }
        })
    }
    pub fn free_player_dialogue<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::DIMINTHEIS.id() {
                RuneScript::npcsay(&arr!([s("Hello traveller, can't talk now"), s("maybe you can come back later")])).await;
            } else if npc.get_id() == NpcId::JOHNATHON.id() {
                RuneScript::npcsay(&arr!([s("I am so very tired, leave me to rest")])).await;
            } else if npc.get_id() == NpcId::AVAN.id() {
                RuneScript::npcsay(&arr!([s("Can't you see I'm busy?")])).await;
            }
        })
    }
    pub fn get_gauntlet_enchantment(player: &Player) -> i32 {
        let result1: Result<Flow<i32>, Throwable> = attempt(|| {
            return Flow::Return(player.get_cache().get_int(&s("famcrest_gauntlets")));
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(Flow::Return(value)) => {
                return value;
            }
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let e = thrown;
                    return Gauntlets::STEEL.id();
                }
            }
        }
        unreachable!()
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return obj.get_id() == 88 && obj.get_x() == 509 && obj.get_y() == 3441 || obj.get_id() == 90 && obj.get_x() == 512 && obj.get_y() == 3441 || obj.get_id() == 91 || obj.get_id() == 92;
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            match obj.get_id() {
                88 => {
                    if player.get_cache().has_key(&s("north_leverA")) && player.get_cache().has_key(&s("south_lever")) && player.get_cache().get_boolean(&s("north_leverA")).unwrap() && player.get_cache().get_boolean(&s("south_lever")).unwrap() {
                        player.message(&s("The door swings open"));
                        player.message(&s("You go through the door"));
                        Functions::do_door(obj, player);
                    } else if player.get_cache().has_key(&s("north_leverA")) && player.get_cache().has_key(&s("north_leverB")) && player.get_cache().has_key(&s("south_lever")) && player.get_cache().get_boolean(&s("north_leverA")).unwrap() && player.get_cache().get_boolean(&s("north_leverB")).unwrap() && player.get_cache().get_boolean(&s("south_lever")).unwrap() {
                        player.message(&s("The door swings open"));
                        player.message(&s("You go through the door"));
                        Functions::do_door(obj, player);
                    } else {
                        player.message(&s("The door is locked"));
                    }
                }
                90 => {
                    if player.get_cache().has_key(&s("north_leverA")) && player.get_cache().has_key(&s("south_lever")) && player.get_cache().get_boolean(&s("north_leverA")).unwrap() && !player.get_cache().get_boolean(&s("south_lever")).unwrap() {
                        player.message(&s("The door swings open"));
                        player.message(&s("You go through the door"));
                        Functions::do_door(obj, player);
                    } else if player.get_cache().has_key(&s("north_leverA")) && player.get_cache().has_key(&s("north_leverB")) && player.get_cache().has_key(&s("south_lever")) && player.get_cache().get_boolean(&s("north_leverA")).unwrap() && player.get_cache().get_boolean(&s("north_leverB")).unwrap() && !player.get_cache().get_boolean(&s("south_lever")).unwrap() {
                        player.message(&s("The door swings open"));
                        player.message(&s("You go through the door"));
                        Functions::do_door(obj, player);
                    } else {
                        player.message(&s("The door is locked"));
                    }
                }
                91 => {
                    if player.get_cache().has_key(&s("north_leverA")) && player.get_cache().has_key(&s("north_leverB")) && player.get_cache().has_key(&s("south_lever")) && player.get_cache().get_boolean(&s("north_leverA")).unwrap() && player.get_cache().get_boolean(&s("north_leverB")).unwrap() && !player.get_cache().get_boolean(&s("south_lever")).unwrap() {
                        player.message(&s("The door swings open"));
                        player.message(&s("You go through the door"));
                        Functions::do_door(obj, player);
                    } else if player.get_quest_stage_questinterface(&self.up()) == -1 {
                        player.message(&s("The door swings open"));
                        player.message(&s("You go through the door"));
                        Functions::do_door(obj, player);
                    } else {
                        player.message(&s("The door is locked"));
                    }
                }
                92 => {
                    if player.get_cache().has_key(&s("north_leverA")) && (player.get_cache().has_key(&s("north_leverB")) || player.get_cache().has_key(&s("south_lever"))) && !player.get_cache().get_boolean(&s("north_leverA")).unwrap() && (player.get_cache().get_boolean(&s("south_lever")).unwrap() || player.get_cache().get_boolean(&s("north_leverB")).unwrap()) {
                        player.message(&s("The door swings open"));
                        player.message(&s("You go through the door"));
                        Functions::do_door(obj, player);
                    } else {
                        player.message(&s("The door is locked"));
                    }
                }
                _ => {}
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 316 || obj.get_id() == 317 || obj.get_id() == 318;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if command.equals_ignore_case(&s("pull")) && (obj.get_id() == 316 || obj.get_id() == 317 || obj.get_id() == 318) {
                self.do_lever(player, obj.get_id());
            } else if command.equals_ignore_case(&s("inspect")) && (obj.get_id() == 316 || obj.get_id() == 317 || obj.get_id() == 318) {
                self.inspect_lever(player, obj.get_id());
            }
        })
    }
    pub fn inspect_lever(&self, player: &Player, object_id: i32) {
        if player.get_quest_stage(ServerConstantsQuests::FAMILY_CREST) == -1 {
            player.message(&s("nothing interesting happens"));
            return;
        }
        let mut lever_name: Str = null();
        if object_id == 316 {
            lever_name = s("north_leverA");
        } else if object_id == 317 {
            lever_name = s("south_lever");
        } else if object_id == 318 {
            lever_name = s("north_leverB");
        }
        player.message(&cat!("The lever is ", if player.get_cache().has_key(&lever_name) && player.get_cache().get_boolean(&lever_name).unwrap() { s("down") } else { s("up") }));
    }
    pub fn do_lever(&self, player: &Player, object_id: i32) {
        if player.get_quest_stage(ServerConstantsQuests::FAMILY_CREST) == -1 {
            player.message(&s("nothing interesting happens"));
            return;
        }
        if !player.get_cache().has_key(&s("north_leverA")) {
            player.get_cache().store(&s("north_leverA"), Some(false));
            player.get_cache().store(&s("south_lever"), Some(false));
            player.get_cache().store(&s("north_leverB"), Some(false));
        }
        let mut lever_name: Str = null();
        if object_id == 316 {
            lever_name = s("north_leverA");
        } else if object_id == 317 {
            lever_name = s("south_lever");
        } else if object_id == 318 {
            lever_name = s("north_leverB");
        }
        player.get_cache().store(&lever_name, Some(!player.get_cache().get_boolean(&lever_name).unwrap()));
        player.message(&cat!("You pull the lever ", if player.get_cache().get_boolean(&lever_name).unwrap() { s("down") } else { s("up") }));
        player.message(&s("you hear a clunk"));
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return npc.get_id() == NpcId::JOHNATHON.id() && !item.get_noted() && DataConversions::in_array(&arr!([ItemId::FULL_CURE_POISON_POTION.id(), ItemId::TWO_CURE_POISON_POTION.id(), ItemId::ONE_CURE_POISON_POTION.id()]), item.get_catalog_id());
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::JOHNATHON.id() && !item.get_noted() && DataConversions::in_array(&arr!([ItemId::FULL_CURE_POISON_POTION.id(), ItemId::TWO_CURE_POISON_POTION.id(), ItemId::ONE_CURE_POISON_POTION.id()]), item.get_catalog_id()) {
                if player.get_quest_stage_questinterface(&self.up()) == 7 {
                    RuneScript::mes(&arr!([s("You feed your potion to Johnathon")]));
                    RuneScript::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                    player.update_quest_stage_questinterface_int(&self.up(), 8);
                    if player.get_cache().has_key(&s("johnathon_ill")) {
                        player.get_cache().remove(&s("johnathon_ill"));
                    }
                    RuneScript::npcsay(&arr!([s("Wow I'm feeling a lot better now"), s("Thankyou, what can I do for you?")])).await;
                    RuneScript::say(&arr!([s("I'm after your part of the fitzharmon family crest")])).await;
                    RuneScript::npcsay(&arr!([s("Ooh I don't think I have that anymore"), s("I have been trying to slay chronozon the blood demon"), s("and I think I dropped a lot of my things near him when he drove me away"), s("He will have it now")])).await;
                    let menu: i32 = RuneScript::multi(&arr!([s("So is this Chronozon hard to defeat?"), s("Where can I find Chronozon?"), s("So how did you end up getting poisoned")])).await;
                    if menu == 0 {
                        self.defeat(player, npc).await;
                    } else if menu == 1 {
                        self.find_(player, npc).await;
                    } else if menu == 2 {
                        self.poisoned(player, npc).await;
                    }
                } else {
                    player.message(&s("nothing interesting happens"));
                }
            }
        })
    }
    pub fn defeat<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            RuneScript::npcsay(&arr!([s("Well you will need to be a good mage"), s("And I don't seem to be able to manage it"), s("He will need to be hit by the 4 elemental spells of death"), s("Before he can be defeated")])).await;
            let menu: i32 = RuneScript::multi(&arr!([s("Where can I find Chronozon?"), s("So how did you end up getting poisoned"), s("I will be on my way now")])).await;
            if menu == 0 {
                self.find_(player, n).await;
            } else if menu == 1 {
                self.poisoned(player, n).await;
            }
        })
    }
    pub fn poisoned<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            RuneScript::npcsay(&arr!([s("There are spiders towards the entrance to Chronozon's cave"), s("I must have taken a nip from one of them")])).await;
            let menu2: i32 = RuneScript::multi(&arr!([s("So is this Chronozon hard to defeat?"), s("Where can I find Chronozon?"), s("I will be on my way now")])).await;
            if menu2 == 0 {
                self.defeat(player, n).await;
            } else if menu2 == 1 {
                self.find_(player, n).await;
            }
        })
    }
    pub fn find_<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            RuneScript::npcsay(&arr!([s("He is in the wilderness, somewhere below the obelisk of air")])).await;
            let menu: i32 = RuneScript::multi(&arr!([s("So is this Chronozon hard to defeat?"), s("So how did you end up getting poisoned"), s("I will be on my way now")])).await;
            if menu == 0 {
                self.defeat(player, n).await;
            } else if menu == 1 {
                self.poisoned(player, n).await;
            }
        })
    }
    pub fn block_kill_npc(&self, player: &Player, npc: &Npc) -> bool {
        return npc.get_id() == NpcId::CHRONOZON.id();
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::CHRONOZON.id() {
                let elementals: Array<Str> = arr!([s("wind"), s("water"), s("earth"), s("fire")]);
                let mut regenerate: bool = false;
                for s_ in elementals.each() {
                    if !player.get_attribute_2(&cat!("chronoz_", s_), &Some(false)).unwrap() {
                        regenerate = true;
                        break;
                    }
                }
                if regenerate {
                    npc.get_skills().set_level(Skill::HITS().get().id().unwrap(), npc.get_def().f().hits.get());
                    player.message(&s("Chronozon regenerates"));
                    Mob::f(npc).killed.set(false);
                } else {
                    player.get_world().register_item(&GroundItem::new_6(&player.get_world(), ItemId::ASHES.id(), npc.get_x(), npc.get_y(), 1, player));
                    if player.get_quest_stage_questinterface(&self.up()) == 8 {
                        player.get_world().register_item(&GroundItem::new_6(&player.get_world(), ItemId::CREST_FRAGMENT_THREE.id(), npc.get_x(), npc.get_y(), 1, player));
                    }
                    npc.remove();
                }
            }
        })
    }
}

class! {
    pub FamilyCrestDimintheis(FamilyCrestDimintheisFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.FamilyCrest$Dimintheis" [] {
        outer: FamilyCrest,
    }
    methods {
    }
}

impl FamilyCrestDimintheis {
    pub const THREE_SONS: i32 = 0;
    pub const TRADITION: i32 = 1;
    pub fn new(outer: &FamilyCrest) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
