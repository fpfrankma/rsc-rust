// Translated from com.openrsc.server.plugins.authentic.quests.members.ScorpionCatcher by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ScorpionCatcher(ScorpionCatcherFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.ScorpionCatcher" [QuestInterface, TalkNpcTrigger, UseNpcTrigger, UseBoundTrigger, OpBoundTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| ScorpionCatcher::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| ScorpionCatcher::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| ScorpionCatcher::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| ScorpionCatcher::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| ScorpionCatcher::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| ScorpionCatcher::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| ScorpionCatcher::of(this).on_talk_npc(player, n);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, n, i| ScorpionCatcher::of(this).block_use_npc(player, n, i);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, n, i| ScorpionCatcher::of(this).on_use_npc(player, n, i);
        USE_BOUND_TRIGGER_BLOCK_USE_BOUND: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| ScorpionCatcher::of(this).block_use_bound(player, obj, item);
        USE_BOUND_TRIGGER_ON_USE_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| ScorpionCatcher::of(this).on_use_bound(player, obj, item);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| ScorpionCatcher::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| ScorpionCatcher::of(this).on_op_bound(player, obj, click);
    }
}

impl ScorpionCatcher {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::SCORPION_CATCHER;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Scorpion catcher (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::SCORPION_CATCHER().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("Well done you have completed the scorpion catcher quest"));
            let reward: QuestReward = Quest::SCORPION_CATCHER().get().reward();
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::THORMAC_THE_SORCEROR.id() || n.get_id() == NpcId::SEER.id() || n.get_id() == NpcId::VELRAK_THE_EXPLORER.id();
    }
    pub fn seer_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if c_id == -1 {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | -1 => {
                        self.seer_dialogue(player, n, ScorpionCatcherSEERNPC::PRIMARY_DIALOGUE).await;
                    }
                    1 => {
                        Functions::npcsay(player, n, &arr!([s("Many greetings")])).await;
                        let first: i32 = Functions::multi_3(player, n, &arr!([s("I need to locate some scorpions"), s("Your friend Thormac sent me to speak to you"), s("I seek knowledge and power")])).await;
                        if first == 0 {
                            self.seer_dialogue(player, n, ScorpionCatcherSEERNPC::LOCATE_SCORPIONS).await;
                        } else if first == 1 {
                            Functions::npcsay(player, n, &arr!([s("What does the old fellow want")])).await;
                            Functions::say_3(player, n, &arr!([s("He's lost his valuable lesser kharid scorpions")])).await;
                            self.seer_dialogue(player, n, ScorpionCatcherSEERNPC::LOCATE_SCORPIONS).await;
                        } else if first == 2 {
                            Functions::npcsay(player, n, &arr!([s("Knowledge comes from experience, power comes from battleaxes")])).await;
                        }
                    }
                    2 => {
                        if !player.get_carried_items().has_catalog_id_2(ItemId::SCORPION_CAGE_ONE.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::SCORPION_CAGE_ONE_TWO.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::SCORPION_CAGE_ONE_TWO_THREE.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::SCORPION_CAGE_ONE_THREE.id(), &Optional::of(&Some(false))) {
                            if !player.get_carried_items().has_catalog_id_2(ItemId::SCORPION_CAGE_NONE.id(), &Optional::of(&Some(false))) {
                                Functions::say_3(player, n, &arr!([s("I need to locate some scorpions")])).await;
                                self.seer_dialogue(player, n, ScorpionCatcherSEERNPC::LOCATE_SCORPIONS).await;
                            } else {
                                Functions::npcsay(player, n, &arr!([s("Many greetings")])).await;
                                Functions::say_3(player, n, &arr!([s("Where did you say that scorpion was again?")])).await;
                                Functions::npcsay(player, n, &arr!([s("Let me look into my looking glass")])).await;
                                Functions::mes(&arr!([s("The seer produces a small mirror")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("The seer gazes into the mirror")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("The seer smoothes his hair with his hand")]));
                                Functions::delay_1(3).await;
                                Functions::npcsay(player, n, &arr!([s("I can see a scorpion that you seek"), s("It would appear to be near some  nasty looking spiders"), s("I can see two coffins there as well"), s("The scorpion seems to be going through some crack in the wall"), s("He's gone into some sort of secret room"), s("Well see if you can find that scorpion then"), s("And I'll try and get you some information on the others")])).await;
                            }
                        } else if !player.get_carried_items().has_catalog_id_2(ItemId::SCORPION_CAGE_TWO.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::SCORPION_CAGE_ONE_TWO.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::SCORPION_CAGE_TWO_THREE.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::SCORPION_CAGE_ONE_TWO_THREE.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("Hi I have retrieved the scorpion from near the spiders")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well I've checked my looking glass"), s("There seems to be a kharid scorpion in a village full of  axe wielding warriors"), s("One of the warriors there, dressed mainly in black has picked it up"), s("That's all I can tell you about that scorpion")])).await;
                        } else if !player.get_carried_items().has_catalog_id_2(ItemId::SCORPION_CAGE_THREE.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::SCORPION_CAGE_ONE_THREE.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::SCORPION_CAGE_TWO_THREE.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::SCORPION_CAGE_ONE_TWO_THREE.id(), &Optional::of(&Some(false))) {
                            Functions::npcsay(player, n, &arr!([s("Many greetings")])).await;
                            Functions::say_3(player, n, &arr!([s("I have retrieved a second scoprion")])).await;
                            Functions::npcsay(player, n, &arr!([s("That's lucky because I've got some information on the last scorpion for you"), s("It seems to be in some sort of upstairs room"), s("There seems to be some sort of brown clothing lying on the floor")])).await;
                        } else {
                            self.seer_dialogue(player, n, ScorpionCatcherSEERNPC::PRIMARY_DIALOGUE).await;
                        }
                    }
                    _ => {}
                }
            }
            match c_id {
                ScorpionCatcherSEERNPC::LOCATE_SCORPIONS => {
                    Functions::npcsay(player, n, &arr!([s("Well you have come to the right place"), s("I am a master of animal detection"), s("Do you need to locate any particular scorpion"), s("Scorpions are a creature somewhat in abundance")])).await;
                    Functions::say_3(player, n, &arr!([s("I'm looking for some lesser kharid scorpions"), s("They belong to Thormac the sorceror")])).await;
                    Functions::npcsay(player, n, &arr!([s("Let me look into my looking glass")])).await;
                    Functions::mes(&arr!([s("The seer produces a small mirror")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("The seer gazes into the mirror")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("The seer smoothes his hair with his hand")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, n, &arr!([s("I can see a scorpion that you seek"), s("It would appear to be near some  nasty looking spiders"), s("I can see two coffins there as well"), s("The scorpion seems to be going through some crack in the wall"), s("He's gone into some sort of secret room"), s("Well see if you can find that scorpion then"), s("And I'll try and get you some information on the others")])).await;
                    if player.get_quest_stage_questinterface(&self.up()) == 1 {
                        player.update_quest_stage(self.get_quest_id(), 2);
                    }
                }
                ScorpionCatcherSEERNPC::PRIMARY_DIALOGUE => {
                    if player.get_quest_stage_questinterface(&self.up()) != -1 {
                        Functions::npcsay(player, n, &arr!([s("Many greetings")])).await;
                    }
                    let menu: i32 = Functions::multi_3(player, n, &arr!([s("Many greetings"), s("I seek knowledge and power")])).await;
                    if menu == 1 {
                        Functions::npcsay(player, n, &arr!([s("Knowledge comes from experience, power comes from battleaxes")])).await;
                    }
                }
                _ => {}
            }
        })
    }
    pub fn velrak_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, choice: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let mut choice = choice;
            if choice == -1 {
                if player.get_carried_items().has_catalog_id_2(ItemId::DUSTY_KEY.id(), &Optional::of(&Some(false))) {
                    Functions::say_3(player, n, &arr!([s("Are you still here?")])).await;
                    Functions::npcsay(player, n, &arr!([s("Yes, I'm still plucking up courage"), s("To run out past those black knights")])).await;
                    return;
                }
                Functions::npcsay(player, n, &arr!([s("Thankyou for rescuing me"), s("It isn't comfy in this cell")])).await;
                choice = Functions::multi_3(player, n, &arr!([s("So do you know anywhere good to explore?"), s("Do I get a reward?")])).await;
                if choice > -1 {
                    self.velrak_dialogue(player, n, choice).await;
                }
            } else if choice == 0 {
                Functions::npcsay(player, n, &arr!([s("Well this dungeon was quite good to explore"), s("Till I got captured"), s("I got given a key to an inner part of this dungeon"), s("By a mysterious cloaked stranger"), s("It's rather to tough for me to get that far though"), s("I keep getting captured"), s("Would you like to give it a go")])).await;
                choice = Functions::multi_3(player, n, &arr!([s("Yes please"), s("No it's to dangerous for me too")])).await;
                if choice == 0 {
                    Functions::mes(&arr!([s("Velrak reaches inside his boot and passes you a key")]));
                    Functions::delay_1(3).await;
                    Functions::give(player, ItemId::DUSTY_KEY.id(), 1);
                }
            } else if choice == 1 {
                Functions::npcsay(player, n, &arr!([s("Well not really the black knights took all my stuff before throwing me in here")])).await;
            }
        })
    }
    pub fn thormac_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, choice: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let mut choice = choice;
            if choice == -1 {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::npcsay(player, n, &arr!([s("Hello I am Thormac the sorceror"), s("I don't suppose you could be of assistance to me?")])).await;
                        let first: i32 = Functions::multi_3(player, n, &arr!([s("What do you need assistance with?"), s("I'm a little busy")])).await;
                        if first == 0 {
                            self.thormac_dialogue(player, n, 0).await;
                        }
                    }
                    1 | 2 => {
                        Functions::npcsay(player, n, &arr!([s("How goes your quest?")])).await;
                        if !player.get_carried_items().has_catalog_id_2(ItemId::SCORPION_CAGE_NONE.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::SCORPION_CAGE_ONE_TWO_THREE.id(), &Optional::of(&Some(false))) {
                            let menu: i32 = Functions::multi_3(player, n, &arr!([s("I've lost my cage"), s("I've not caught all the scorpions yet")])).await;
                            if menu == 0 {
                                Functions::npcsay(player, n, &arr!([s("Ok here is another cage"), s("You're almost as bad at loosing things as me")])).await;
                                Functions::give(player, ItemId::SCORPION_CAGE_NONE.id(), 1);
                            } else if menu == 1 {
                                Functions::npcsay(player, n, &arr!([s("Well remember, go speak to the seers north of here if you need any help")])).await;
                            }
                        } else if player.get_carried_items().has_catalog_id_2(ItemId::SCORPION_CAGE_ONE_TWO_THREE.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("I have retrieved all your scorpions")])).await;
                            Functions::npcsay(player, n, &arr!([s("aha my little scorpions home at last")])).await;
                            player.get_carried_items().remove(&Item::new(ItemId::SCORPION_CAGE_ONE_TWO_THREE.id()));
                            player.send_quest_complete(ServerConstantsQuests::SCORPION_CATCHER).await;
                        } else {
                            Functions::say_3(player, n, &arr!([s("I've not caught all the scorpions yet")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well remember, go speak to the seers north of here if you need any help")])).await;
                        }
                    }
                    -1 => {
                        Functions::npcsay(player, n, &arr!([s("Thankyou for rescuing my scorpions")])).await;
                        let four: i32 = Functions::multi_3(player, n, &arr!([s("That's ok"), s("You said you'd enchant my battlestaff for me")])).await;
                        if four == 1 {
                            Functions::npcsay(player, n, &arr!([s("Yes it'll cost you 40000 coins for the materials needed mind you"), s("Which sort of staff did you want enchanting?")])).await;
                            let five: i32 = Functions::multi_4(player, n, false, &arr!([s("Battlestaff of fire"), s("battlestaff of water"), s("battlestaff of air"), s("battlestaff of earth"), s("I won't bother yet actually")])).await;
                            if five == 0 {
                                Functions::say_3(player, n, &arr!([s("battlestaff of fire please")])).await;
                                if !player.get_carried_items().has_catalog_id_2(ItemId::BATTLESTAFF_OF_FIRE.id(), &Optional::of(&Some(false))) {
                                    Functions::say_3(player, n, &arr!([s("I don't have a battlestaff of fire yet though")])).await;
                                    return;
                                }
                                if !Functions::ifheld_3(player, ItemId::COINS.id(), 40000) {
                                    Functions::say_3(player, n, &arr!([s("I'll just get the money for you")])).await;
                                    return;
                                }
                                if player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 40000)) != -1 && player.get_carried_items().remove(&Item::new(ItemId::BATTLESTAFF_OF_FIRE.id())) != -1 {
                                    Functions::give(player, ItemId::ENCHANTED_BATTLESTAFF_OF_FIRE.id(), 1);
                                    player.message(&s("Thormac enchants your staff"));
                                }
                            } else if five == 1 {
                                Functions::say_3(player, n, &arr!([s("battlestaff of water please")])).await;
                                if !player.get_carried_items().has_catalog_id_2(ItemId::BATTLESTAFF_OF_WATER.id(), &Optional::of(&Some(false))) {
                                    Functions::say_3(player, n, &arr!([s("I don't have a battlestaff of water yet though")])).await;
                                    return;
                                }
                                if !Functions::ifheld_3(player, ItemId::COINS.id(), 40000) {
                                    Functions::say_3(player, n, &arr!([s("I'll just get the money for you")])).await;
                                    return;
                                }
                                if player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 40000)) != -1 && player.get_carried_items().remove(&Item::new(ItemId::BATTLESTAFF_OF_WATER.id())) != -1 {
                                    Functions::give(player, ItemId::ENCHANTED_BATTLESTAFF_OF_WATER.id(), 1);
                                    player.message(&s("Thormac enchants your staff"));
                                }
                            } else if five == 2 {
                                Functions::say_3(player, n, &arr!([s("battlestaff of air please")])).await;
                                if !player.get_carried_items().has_catalog_id_2(ItemId::BATTLESTAFF_OF_AIR.id(), &Optional::of(&Some(false))) {
                                    Functions::say_3(player, n, &arr!([s("I don't have a battlestaff of air yet though")])).await;
                                    return;
                                }
                                if !Functions::ifheld_3(player, ItemId::COINS.id(), 40000) {
                                    Functions::say_3(player, n, &arr!([s("I'll just get the money for you")])).await;
                                    return;
                                }
                                if player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 40000)) != -1 && player.get_carried_items().remove(&Item::new(ItemId::BATTLESTAFF_OF_AIR.id())) != -1 {
                                    Functions::give(player, ItemId::ENCHANTED_BATTLESTAFF_OF_AIR.id(), 1);
                                    player.message(&s("Thormac enchants your staff"));
                                }
                            } else if five == 3 {
                                Functions::say_3(player, n, &arr!([s("battlestaff of earth please")])).await;
                                if !player.get_carried_items().has_catalog_id_2(ItemId::BATTLESTAFF_OF_EARTH.id(), &Optional::of(&Some(false))) {
                                    Functions::say_3(player, n, &arr!([s("I don't have a battlestaff of earth yet though")])).await;
                                    return;
                                }
                                if !Functions::ifheld_3(player, ItemId::COINS.id(), 40000) {
                                    Functions::say_3(player, n, &arr!([s("I'll just get the money for you")])).await;
                                    return;
                                }
                                if player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 40000)) != -1 && player.get_carried_items().remove(&Item::new(ItemId::BATTLESTAFF_OF_EARTH.id())) != -1 {
                                    Functions::give(player, ItemId::ENCHANTED_BATTLESTAFF_OF_EARTH.id(), 1);
                                    player.message(&s("Thormac enchants your staff"));
                                }
                            } else if five == 4 {
                                Functions::say_3(player, n, &arr!([s("I won't bother yet actually")])).await;
                            }
                        }
                    }
                    _ => {}
                }
            } else if choice == 0 {
                Functions::npcsay(player, n, &arr!([s("I've lost my pet scorpions"), s("They're lesser kharid scorpions, a very rare breed"), s("I left there cage door open"), s("now I don't know where they have gone"), s("There's 3 of them and they're quick little beasties"), s("They're all over runescape")])).await;
                choice = Functions::multi_3(player, n, &arr!([s("So how would I go about catching them then?"), s("What's in it for me?"), s("I'm not interested then")])).await;
                if choice == 0 {
                    self.thormac_dialogue(player, n, 1).await;
                } else if choice == 1 {
                    self.thormac_dialogue(player, n, 2).await;
                } else if choice == 2 {
                    Functions::npcsay(player, n, &arr!([s("Blast, I suppose I will have to have find someone else then")])).await;
                }
            } else if choice == 1 {
                if !player.get_carried_items().has_catalog_id_2(ItemId::SCORPION_CAGE_NONE.id(), &Optional::of(&Some(false))) {
                    Functions::npcsay(player, n, &arr!([s("Well I have a scorpion cage here"), s("Which you can use to catch them in")])).await;
                    Functions::give(player, ItemId::SCORPION_CAGE_NONE.id(), 1);
                    Functions::mes(&arr!([s("Thormac gives you a cage")]));
                    Functions::delay_1(3).await;
                } else {
                    Functions::npcsay(player, n, &arr!([s("Well you have that scorpion cage I gave you"), s("Which you can use to catch them in")])).await;
                }
                Functions::npcsay(player, n, &arr!([s("If you go up to the village of seers to the north of here"), s("One of them will be able to tell you where the scorpions are now")])).await;
                if player.get_quest_stage_questinterface(&self.up()) == 0 {
                    player.update_quest_stage(self.get_quest_id(), 1);
                }
                choice = Functions::multi_3(player, n, &arr!([s("What's in it for me?"), s("Ok I will do it then")])).await;
                if choice == 0 {
                    self.thormac_dialogue(player, n, 2).await;
                }
            } else if choice == 2 {
                Functions::npcsay(player, n, &arr!([s("Well I suppose I can aid you with my skills as a staff sorcerer"), s("Most the battlestaffs around here are pretty puny"), s("I can beef them up for you a bit")])).await;
                choice = Functions::multi_3(player, n, &arr!([s("So how would I go about catching them then?"), s("Ok I will do it then")])).await;
                if choice == 0 {
                    self.thormac_dialogue(player, n, 1).await;
                }
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::SEER.id() {
                self.seer_dialogue(player, n, -1).await;
            } else if n.get_id() == NpcId::VELRAK_THE_EXPLORER.id() {
                self.velrak_dialogue(player, n, -1).await;
            } else if n.get_id() == NpcId::THORMAC_THE_SORCEROR.id() {
                self.thormac_dialogue(player, n, -1).await;
            }
        })
    }
    pub fn block_use_npc(&self, player: &Player, n: &Npc, i: &Item) -> bool {
        let cage_id: i32 = i.get_catalog_id();
        if player.get_carried_items().get_inventory().count_id(cage_id) <= 0 {
            return false;
        }
        if n.get_id() == NpcId::KHARID_SCORPION_TAVERLEY.id() && cage_id != ItemId::SCORPION_CAGE_ONE.id() && cage_id != ItemId::SCORPION_CAGE_ONE_TWO.id() && cage_id != ItemId::SCORPION_CAGE_ONE_TWO_THREE.id() && cage_id != ItemId::SCORPION_CAGE_ONE_TWO_THREE.id() {
            return true;
        } else if n.get_id() == NpcId::KHARID_SCORPION_BARBARIAN.id() && cage_id != ItemId::SCORPION_CAGE_TWO.id() && cage_id != ItemId::SCORPION_CAGE_ONE_TWO.id() && cage_id != ItemId::SCORPION_CAGE_TWO_THREE.id() && cage_id != ItemId::SCORPION_CAGE_ONE_TWO_THREE.id() {
            return true;
        } else if n.get_id() == NpcId::KHARID_SCORPION_MONASTERY.id() && cage_id != ItemId::SCORPION_CAGE_THREE.id() && cage_id != ItemId::SCORPION_CAGE_ONE_TWO_THREE.id() && cage_id != ItemId::SCORPION_CAGE_TWO_THREE.id() && cage_id != ItemId::SCORPION_CAGE_ONE_TWO_THREE.id() {
            return true;
        }
        return false;
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, n: &'a Npc, i: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_quest_stage_questinterface(&self.up()) == 2 {
                let cages: List<Option<i32>> = List::<Option<i32>>::new_collection(&Arrays::as_list(&arr!([Some(ItemId::SCORPION_CAGE_NONE.id()), Some(ItemId::SCORPION_CAGE_ONE.id()), Some(ItemId::SCORPION_CAGE_TWO.id()), Some(ItemId::SCORPION_CAGE_THREE.id()), Some(ItemId::SCORPION_CAGE_ONE_TWO.id()), Some(ItemId::SCORPION_CAGE_ONE_THREE.id()), Some(ItemId::SCORPION_CAGE_TWO_THREE.id())])));
                let item_id: i32 = i.get_catalog_id();
                if !cages.contains(&Some(item_id)) {
                    player.message(&s("Nothing interesting happens"));
                    return;
                }
                let mut to_remove: i32 = ItemId::NOTHING.id();
                let mut to_add: i32 = ItemId::NOTHING.id();
                if n.get_id() == NpcId::KHARID_SCORPION_TAVERLEY.id() {
                    match ItemId::get_by_id(Some(item_id)).checked() {
                        ItemId::SCORPION_CAGE_NONE => {
                            to_remove = item_id;
                            to_add = ItemId::SCORPION_CAGE_ONE.id();
                        }
                        ItemId::SCORPION_CAGE_TWO => {
                            to_remove = item_id;
                            to_add = ItemId::SCORPION_CAGE_ONE_TWO.id();
                        }
                        ItemId::SCORPION_CAGE_THREE => {
                            to_remove = item_id;
                            to_add = ItemId::SCORPION_CAGE_ONE_THREE.id();
                        }
                        ItemId::SCORPION_CAGE_TWO_THREE => {
                            to_remove = item_id;
                            to_add = ItemId::SCORPION_CAGE_ONE_TWO_THREE.id();
                        }
                        _ => {
                        }
                    }
                } else if n.get_id() == NpcId::KHARID_SCORPION_BARBARIAN.id() {
                    match ItemId::get_by_id(Some(item_id)).checked() {
                        ItemId::SCORPION_CAGE_NONE => {
                            to_remove = item_id;
                            to_add = ItemId::SCORPION_CAGE_TWO.id();
                        }
                        ItemId::SCORPION_CAGE_ONE => {
                            to_remove = item_id;
                            to_add = ItemId::SCORPION_CAGE_ONE_TWO.id();
                        }
                        ItemId::SCORPION_CAGE_THREE => {
                            to_remove = item_id;
                            to_add = ItemId::SCORPION_CAGE_TWO_THREE.id();
                        }
                        ItemId::SCORPION_CAGE_ONE_THREE => {
                            to_remove = item_id;
                            to_add = ItemId::SCORPION_CAGE_ONE_TWO_THREE.id();
                        }
                        _ => {
                        }
                    }
                } else if n.get_id() == NpcId::KHARID_SCORPION_MONASTERY.id() {
                    match ItemId::get_by_id(Some(item_id)).checked() {
                        ItemId::SCORPION_CAGE_NONE => {
                            to_remove = item_id;
                            to_add = ItemId::SCORPION_CAGE_THREE.id();
                        }
                        ItemId::SCORPION_CAGE_ONE => {
                            to_remove = item_id;
                            to_add = ItemId::SCORPION_CAGE_ONE_THREE.id();
                        }
                        ItemId::SCORPION_CAGE_TWO => {
                            to_remove = item_id;
                            to_add = ItemId::SCORPION_CAGE_TWO_THREE.id();
                        }
                        ItemId::SCORPION_CAGE_ONE_TWO => {
                            to_remove = item_id;
                            to_add = ItemId::SCORPION_CAGE_ONE_TWO_THREE.id();
                        }
                        _ => {
                        }
                    }
                }
                player.message(&s("You catch a scorpion"));
                if to_remove > -1 {
                    player.get_carried_items().remove(&Item::new(to_remove));
                }
                if to_add > -1 {
                    Functions::give(player, to_add, 1);
                }
                Functions::delnpc(n, true);
            } else {
                player.message(&s("Talk to Seer before you attempt catching this scorpion"));
            }
        })
    }
    pub fn block_use_bound(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == 83 && obj.get_y() == 3428 && item.get_catalog_id() == ItemId::JAIL_KEYS.id() || obj.get_id() == 83 && obj.get_y() == 3425 && item.get_catalog_id() == ItemId::JAIL_KEYS.id() || obj.get_id() == 84 && obj.get_y() == 3353 && item.get_catalog_id() == ItemId::DUSTY_KEY.id();
    }
    pub fn on_use_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 83 && obj.get_y() == 3428 && item.get_catalog_id() == ItemId::JAIL_KEYS.id() {
                Functions::thinkbubble(item);
                Functions::do_door(obj, player);
            }
            if obj.get_id() == 83 && obj.get_y() == 3425 && item.get_catalog_id() == ItemId::JAIL_KEYS.id() {
                Functions::thinkbubble(item);
                Functions::do_door(obj, player);
            }
            if obj.get_id() == 84 && obj.get_y() == 3353 && item.get_catalog_id() == ItemId::DUSTY_KEY.id() {
                Functions::thinkbubble(item);
                Functions::do_door(obj, player);
            }
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return obj.get_id() == 87 && obj.get_y() == 3353;
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 87 && obj.get_y() == 3353 && player.get_quest_stage_questinterface(&self.up()) == 2 {
                Functions::do_door(obj, player);
                player.message(&s("You just went through a secret door"));
            }
        })
    }
}

class! {
    pub ScorpionCatcherSEERNPC(ScorpionCatcherSEERNPCFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.ScorpionCatcher$SEER_NPC" [] {
        outer: ScorpionCatcher,
    }
    methods {
    }
}

impl ScorpionCatcherSEERNPC {
    pub const LOCATE_SCORPIONS: i32 = 0;
    pub const PRIMARY_DIALOGUE: i32 = 1;
    pub fn new(outer: &ScorpionCatcher) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
