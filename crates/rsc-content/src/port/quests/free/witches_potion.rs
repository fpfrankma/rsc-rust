// Translated from com.openrsc.server.plugins.authentic.quests.free.WitchesPotion by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WitchesPotion(WitchesPotionFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.WitchesPotion" [QuestInterface, TalkNpcTrigger, OpLocTrigger, KillNpcTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| WitchesPotion::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| WitchesPotion::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| WitchesPotion::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| WitchesPotion::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| WitchesPotion::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| WitchesPotion::of(this).on_talk_npc(player, npc);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| WitchesPotion::of(this).on_op_loc(player, obj, command);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| WitchesPotion::of(this).block_talk_npc(player, n);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| WitchesPotion::of(this).block_op_loc(player, obj, command);
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| WitchesPotion::of(this).block_kill_npc(player, n);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| WitchesPotion::of(this).on_kill_npc(player, n);
    }
}

impl WitchesPotion {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::WITCHS_POTION;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Witch's potion");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::WITCHS_POTION().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("Well done you have completed the witches potion quest"));
            let reward: QuestReward = Quest::WITCHS_POTION().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
        })
    }
    pub fn hetty_dialogue<'a>(&'a self, player: &'a Player, npc: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if c_id == -1 {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        RuneScript::npcsay(&arr!([s("Greetings Traveller"), s("What could you want with an old woman like me?")])).await;
                        let choice: i32 = RuneScript::multi(&arr!([s("I am in search of a quest"), s("I've heard that you are a witch")])).await;
                        if choice == 0 {
                            RuneScript::npcsay(&arr!([s("Hmm maybe I can think of something for you"), s("Would you like to become more proficient in the dark arts?")])).await;
                            let choice2: i32 = RuneScript::multi_2(false, &arr!([s("Yes help me become one with my darker side"), s("No I have my principles and honour"), s("What you mean improve my magic?")])).await;
                            if choice2 == 0 {
                                RuneScript::say(&arr!([s("Yes help me become one with my darker side")])).await;
                                self.hetty_dialogue(player, npc, WitchesPotionHetty::SOUNDOFIT_ALRIGHT).await;
                            } else if choice2 == 1 {
                                RuneScript::say(&arr!([s("No, I have my principles and honour")])).await;
                                RuneScript::npcsay(&arr!([s("Suit yourself, but you're missing out")])).await;
                            } else if choice2 == 2 {
                                RuneScript::say(&arr!([s("What you mean improve my magic?")])).await;
                                RuneScript::npcsay(&arr!([s("Yes improve your magic"), s("Do you have no sense of drama?")])).await;
                                let choice4: i32 = RuneScript::multi(&arr!([s("Yes I'd like to improve my magic"), s("No I'm not interested"), s("Show me the mysteries of the dark arts")])).await;
                                if choice4 == 0 {
                                    player.message(&s("The witch sighs"));
                                    self.hetty_dialogue(player, npc, WitchesPotionHetty::SOUNDOFIT_ALRIGHT).await;
                                } else if choice4 == 1 {
                                    RuneScript::npcsay(&arr!([s("Many aren't to start off with"), s("But I think you'll be drawn back to this place")])).await;
                                } else if choice4 == 2 {
                                    self.hetty_dialogue(player, npc, WitchesPotionHetty::SOUNDOFIT_ALRIGHT).await;
                                }
                            }
                        } else if choice == 1 {
                            RuneScript::npcsay(&arr!([s("Yes it does seem to be getting fairly common knowledge"), s("I fear I may get a visit from the witch hunters of Falador before long")])).await;
                        }
                    }
                    1 => {
                        RuneScript::npcsay(&arr!([s("So have you found the things for the potion")])).await;
                        if player.get_carried_items().has_catalog_id(ItemId::RATS_TAIL.id()) && player.get_carried_items().has_catalog_id(ItemId::EYE_OF_NEWT.id()) && player.get_carried_items().has_catalog_id(ItemId::BURNTMEAT.id()) && player.get_carried_items().has_catalog_id(ItemId::ONION.id()) {
                            RuneScript::say(&arr!([s("Yes I have everthing")])).await;
                            RuneScript::npcsay(&arr!([s("Excellent, can I have them then?")])).await;
                            player.message(&s("You pass the ingredients to Hetty"));
                            player.get_carried_items().remove(&Item::new(ItemId::RATS_TAIL.id()));
                            player.get_carried_items().remove(&Item::new(ItemId::EYE_OF_NEWT.id()));
                            player.get_carried_items().remove(&Item::new(ItemId::BURNTMEAT.id()));
                            player.get_carried_items().remove(&Item::new(ItemId::ONION.id()));
                            RuneScript::mes(&arr!([s("Hetty put's all the ingredients in her cauldron")]));
                            RuneScript::delay_1(3).await;
                            RuneScript::mes(&arr!([s("Hetty closes her eyes and begins to chant")]));
                            RuneScript::delay_1(3).await;
                            RuneScript::npcsay(&arr!([s("Ok drink from the cauldron")])).await;
                            RuneScript::delay_1(3).await;
                            player.update_quest_stage(self.get_quest_id(), 2);
                        } else {
                            RuneScript::say(&arr!([s("No not yet")])).await;
                            RuneScript::npcsay(&arr!([s("Well remember you need to get"), s("An eye of newt, a rat's tail,some burnt meat and an onion")])).await;
                        }
                    }
                    2 => {
                        RuneScript::npcsay(&arr!([s("Greetings Traveller"), s("Well are you going to drink the potion or not?")])).await;
                    }
                    -1 => {
                        RuneScript::npcsay(&arr!([s("Greetings Traveller"), s("How's your magic coming along?")])).await;
                        RuneScript::say(&arr!([s("I'm practicing and slowly getting better")])).await;
                        RuneScript::npcsay(&arr!([s("good good")])).await;
                    }
                    _ => {}
                }
            }
            match c_id {
                WitchesPotionHetty::SOUNDOFIT_ALRIGHT => {
                    RuneScript::npcsay(&arr!([s("Ok I'm going to make a potion to help bring out your darker self"), s("So that you can perform acts of  dark magic with greater ease"), s("You will need certain ingredients")])).await;
                    RuneScript::say(&arr!([s("What do I need")])).await;
                    RuneScript::npcsay(&arr!([s("You need an eye of newt, a rat's tail, an onion and a piece of burnt meat")])).await;
                    player.update_quest_stage(self.get_quest_id(), 1);
                }
                _ => {}
            }
        })
    }
    pub fn mice_to_meet_you<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if !player.get_cache().has_key(&s("mice_to_meet_you")) || player.get_cache().has_key(&s("mice_to_meet_you")) && player.get_cache().get_int(&s("mice_to_meet_you")) == MiceQuestStates::NOT_STARTED {
                RuneScript::npcsay(&arr!([s("Greetings Traveller"), s("What could you want with an old woman like me?"), s("I'm afraid that I don't have much to offer you at the moment")])).await;
                if RuneScript::multi(&arr!([s("What's the matter?"), s("Alright, goodbye then")])).await != 0 {
                    return;
                }
                if player.get_quest_stage_questinterface(&self.up()) == -1 || player.get_quest_stage_questinterface(&self.up()) > 0 {
                    RuneScript::npcsay(&arr!([s("As you know, I am a witch")])).await;
                } else {
                    RuneScript::npcsay(&arr!([s("Believe it or not, I'm actually a witch")])).await;
                }
                RuneScript::npcsay(&arr!([s("But recently I haven't been able to do many witchy things"), s("Us witches are having a very hard time finding rats!")])).await;
                if RuneScript::multi(&arr!([s("Why do you need rats?"), s("Eek! Rats!?")])).await == -1 {
                    return;
                }
                RuneScript::npcsay(&arr!([s("My sisters and I use rat tails in many of our potions"), s("Without them, our potions might as well just be toad water!"), s("Recently, our supply of rats has evaporated!")])).await;
                let mut option: i32 = RuneScript::multi(&arr!([s("What's happened to them?"), s("That's too bad. Hope you figure it out")])).await;
                if option == 1 || option == -1 {
                    return;
                }
                RuneScript::npcsay(&arr!([s("Recently, Death has moved into Varrock")])).await;
                option = RuneScript::multi(&arr!([s("Death?!"), s("Ok")])).await;
                if option == -1 {
                    return;
                } else if option == 0 {
                    RuneScript::npcsay(&arr!([s("Yes, Death"), s("Thanatos"), s("The Grim Reaper"), s("La Muerte"), s("whatever you want to call him")])).await;
                }
                RuneScript::npcsay(&arr!([s("Ever since he moved to Varrock..."), s("...all the rodents have been dying off"), s("We're convinced that he's killing them all!")])).await;
                option = 10;
                while option != 3 {
                    option = RuneScript::multi(&arr!([s("Why has Death moved to Varrock?"), s("Why is Death killing all the rats?"), s("Are you sure Death is killing all the rats?"), s("Maybe I could help"), s("Good, I don't like rats")])).await;
                    if option == -1 {
                        return;
                    } else if option == 0 {
                        RuneScript::npcsay(&arr!([s("I have no idea"), s("But it's been horrible ever since")])).await;
                    } else if option == 1 {
                        RuneScript::npcsay(&arr!([s("I'm not sure"), s("I wonder if its to mess with us witches"), s("I don't think he's ever liked us very much")])).await;
                    } else if option == 2 {
                        RuneScript::npcsay(&arr!([s("Obviously we can't be completely sure yet"), s("But ever since he moved in rats have been dying off")])).await;
                    } else if option == 4 {
                        RuneScript::npcsay(&arr!([s("Fine!")])).await;
                        RuneScript::mes(&arr!([s("Hetty looks very upset")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::npcsay(&arr!([s("Then a curse be upon you!")])).await;
                        RuneScript::mes(&arr!([s("Hetty waves her arms menacingly, seemingly casting a spell!")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::mes(&arr!([s("After a few seconds, nothing interesting happens")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::npcsay(&arr!([s("Bat warts! This is why we need rat tails!")])).await;
                        return;
                    }
                }
                RuneScript::mes(&arr!([s("A grin spreads across Hetty's face")]));
                RuneScript::delay_1(3).await;
                RuneScript::npcsay(&arr!([s("Excellent"), s("If you would, I think you should start by heading to Varrock"), s("See if you can figure anything out there"), s("For whatever reason, Death has moved into the slums"), s("You should start there")])).await;
                RuneScript::setvar(&s("mice_to_meet_you"), MiceQuestStates::TALKED_TO_HETTY);
            } else {
                let miniquest_stage: i32 = player.get_cache().get_int(&s("mice_to_meet_you"));
                if !self.has_eak(player) && miniquest_stage >= 3 {
                    self.return_eak(player).await;
                }
                match miniquest_stage {
                    1 => {
                        RuneScript::npcsay(&arr!([s("Head on over to Varrock deary"), s("See what you can find out"), s("Come back if you find anything")])).await;
                    }
                    2 => {
                        RuneScript::npcsay(&arr!([s("Hello"), s("Did you find anything?")])).await;
                        let mut option: i32 = RuneScript::multi(&arr!([s("No, not yet"), s("Yes I did!")])).await;
                        if option == 0 {
                            RuneScript::npcsay(&arr!([s("Then what are you doing back here?"), s("Please go, and don't come back until you find something!")])).await;
                        } else if option == 1 {
                            RuneScript::say(&arr!([s("I found Death's house"), s("It seemed to have a very strange magic coming from it"), s("I also found this little mouse")])).await;
                            if !RuneScript::ifheld(ItemId::EAK_THE_MOUSE.id(), 1) {
                                RuneScript::say(&arr!([s("But I seem to have lost it on my way back")])).await;
                                RuneScript::mes(&arr!([s("Hetty looks quite exasperated")]));
                                RuneScript::delay_1(3).await;
                                RuneScript::npcsay(&arr!([s("Luckily for you..."), s("...it seems to have followed you back here")])).await;
                                RuneScript::mes(&arr!([s("Hetty picks up the mouse and hands it to you")]));
                                RuneScript::give(ItemId::EAK_THE_MOUSE.id(), 1);
                                RuneScript::delay_1(3).await;
                            }
                            loop {
                                option = RuneScript::multi(&arr!([s("Perhaps you could use its tail for your potion"), s("What do you think we should do with it?")])).await;
                                if option == -1 {
                                    return;
                                }
                                if option == 1 {
                                    break;
                                }
                                RuneScript::mes(&arr!([s("Hetty looks at the rodent")]));
                                RuneScript::delay_1(3).await;
                                RuneScript::npcsay(&arr!([s("Oh no!"), s("I couldn't use that!"), s("That's a mouse, not a rat"), s("Their tails are completely different!"), s("It would completely ruin my potion!")])).await;
                            }
                            RuneScript::mes(&arr!([s("Hetty thinks for a moment")]));
                            RuneScript::delay_1(3).await;
                            RuneScript::npcsay(&arr!([s("Hmm..."), s("I wonder..."), s("You said you found him outside the house?"), s("I wonder if there is something he could tell us about Death"), s("Poor dear, it looks half-dead")])).await;
                            if RuneScript::multi(&arr!([s("Too bad mice can't talk"), s("You're a witch, can't you talk to it?")])).await == -1 {
                                return;
                            }
                            RuneScript::npcsay(&arr!([s("I could enchant the mouse to talk"), s("All I'll need is some ashes"), s("If you could bring me some, we can ask this mouse what it knows"), s("Just one small pile should do")])).await;
                            RuneScript::setvar(&s("mice_to_meet_you"), MiceQuestStates::NEED_ASH_TO_ENCHANT);
                        }
                    }
                    3 => {
                        if !RuneScript::ifheld(ItemId::ASHES.id(), 1) {
                            RuneScript::npcsay(&arr!([s("Have you brought some ashes?")])).await;
                            RuneScript::say(&arr!([s("No, not yet")])).await;
                            RuneScript::npcsay(&arr!([s("Well please hurry")])).await;
                            return;
                        }
                        RuneScript::npcsay(&arr!([s("I see you have some ashes with you!"), s("If you could please hand them over, I can get started")])).await;
                        RuneScript::mes(&arr!([s("You hand the ashes over to Hetty")]));
                        RuneScript::remove(ItemId::ASHES.id(), 1);
                        RuneScript::delay_1(3).await;
                        RuneScript::mes(&arr!([s("She takes them and rubs them on the back of the mouse")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::mes(&arr!([s("The mouse sneezes")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::npcsay(&arr!([s("Jiggery pokery!"), s("Hocus pocus!"), s("Squiggly wiggly!")])).await;
                        RuneScript::mes(&arr!([s("There is a tiny puff of smoke")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::mes(&arr!([s("or perhaps ash")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::npcsay(&arr!([s("That should do it")])).await;
                        RuneScript::mes(&arr!([s("Hetty addresses the mouse")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::npcsay(&arr!([s("Hello, little mouse"), s("How do you do?")])).await;
                        RuneScript::mes(&arr!([s("The mouse looks at Hetty, and its whiskers twitch as it begins to talk")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::mes(&arr!([s("@yel@Little mouse: Hello!")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::mes(&arr!([s("@yel@Little mouse: My name is Eak!")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::mes(&arr!([s("Eak beams around at you and Hetty")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::npcsay(&arr!([s("Hello, Eak"), s("We were wondering you could could help us"), s("We need to find out about that house you were hanging around")])).await;
                        RuneScript::mes(&arr!([s("Eak looks a little sad")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::mes(&arr!([s("@yel@Eak the Mouse: Unfortunately I don't know anything")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::mes(&arr!([s("@yel@Eak the Mouse: I'd be happy to help, but...")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::mes(&arr!([s("@yel@Eak the Mouse: ...if I were to try to go inside the house...")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::mes(&arr!([s("@yel@Eak the Mouse: ...I'd die")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::mes(&arr!([s("Hetty thinks for a moment")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::npcsay(&arr!([s("I have an idea"), s("My sister, Betty might be able to help us"), s("She's been researching a way to protect rodents from Death's magic"), s("We just haven't found any left alive to test her magic on")])).await;
                        RuneScript::mes(&arr!([s("Hetty addresses you")]));
                        RuneScript::npcsay(&arr!([s("You should take Eak to my sister, Betty"), s("She runs a store in Port Sarim"), s("With her magical protection..."), s("Eak should be able to sneak into Death's house"), s("Maybe we can figure out why he's come and get rid of him"), s("Or find a way to convince him to stop killing rats"), s("Good luck")])).await;
                        RuneScript::setvar(&s("mice_to_meet_you"), MiceQuestStates::EAK_CAN_TALK);
                    }
                    4 | 5 | 6 => {
                        RuneScript::npcsay(&arr!([s("Have you been to see my sister yet?"), s("She should be able to protect Eak from Death's magic"), s("We need Eak to sneak into Death's house and find out what's going on")])).await;
                    }
                    -1 => {
                        RuneScript::npcsay(&arr!([s("Thank you for handling the Death problem"), s("I can see signs that rodents are starting to come back"), s("Give it a couple weeks and they should be all over"), s("By the way"), s("If you ever happen to lose Eak, just come back to me"), s("I should be able to find them for you")])).await;
                        RuneScript::npcsay(&arr!([s("Ask Eak if you need help"), s("They're pretty clever!"), s("Also, if you ever lose them, come back to me"), s("Eak will probably come back here")])).await;
                    }
                    _ => {
                        RuneScript::npcsay(&arr!([s("Ask Eak if you need help"), s("They're pretty clever!"), s("Also, if you ever lose them, come back to me"), s("Eak will probably come back here")])).await;
                    }
                }
            }
        })
    }
    pub fn has_eak(&self, player: &Player) -> bool {
        return RuneScript::ifheld(ItemId::EAK_THE_MOUSE.id(), 1) || player.get_bank().has_item_id(ItemId::EAK_THE_MOUSE.id());
    }
    pub fn return_eak<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            RuneScript::say(&arr!([s("I've lost Eak!")])).await;
            RuneScript::npcsay(&arr!([s("You fool"), s("Luckily they've come back here"), s("You need to keep a better eye on them")])).await;
            RuneScript::mes(&arr!([s("Hetty hands you Eak")]));
            RuneScript::give(ItemId::EAK_THE_MOUSE.id(), 1);
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::HETTY.id() {
                if player.get_cache().has_key(&s("mice_to_meet_you")) && !self.has_eak(player) {
                    self.return_eak(player).await;
                    return;
                }
                self.hetty_dialogue(player, npc, -1).await;
            }
        })
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if command.equals(&s("drink from")) && obj.get_id() == 147 && obj.get_x() == 316 && obj.get_y() == 666 {
                if player.get_quest_stage_questinterface(&self.up()) != 2 {
                    RuneScript::say(&arr!([s("I'd rather not"), s("It doesn't look very tasty")])).await;
                } else {
                    RuneScript::mes(&arr!([s("You drink from the cauldron")]));
                    RuneScript::delay_1(3).await;
                    RuneScript::mes(&arr!([s("You feel yourself imbued with power")]));
                    RuneScript::delay_1(3).await;
                    player.send_quest_complete(ServerConstantsQuests::WITCHS_POTION).await;
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::HETTY.id();
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 147 && command.equals(&s("drink from"));
    }
    pub fn block_kill_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::RAT_WITCHES_POTION.id();
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_quest_stage_questinterface(&self.up()) >= 1 {
                player.get_world().register_item(&GroundItem::new_6(&player.get_world(), ItemId::RATS_TAIL.id(), n.get_x(), n.get_y(), 1, player));
            }
        })
    }
}

class! {
    pub WitchesPotionHetty(WitchesPotionHettyFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.WitchesPotion$Hetty" [] {
        outer: WitchesPotion,
    }
    methods {
    }
}

impl WitchesPotionHetty {
    pub const SOUNDOFIT_ALRIGHT: i32 = 0;
    pub fn new(outer: &WitchesPotion) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
