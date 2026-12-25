// Translated from com.openrsc.server.plugins.authentic.quests.members.Jungle_Potion by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub JunglePotion(JunglePotionFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.Jungle_Potion" [QuestInterface, OpLocTrigger, TalkNpcTrigger, OpBoundTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| JunglePotion::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| JunglePotion::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| JunglePotion::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| JunglePotion::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| JunglePotion::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| JunglePotion::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| JunglePotion::of(this).on_talk_npc(player, n);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| JunglePotion::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| JunglePotion::of(this).on_op_loc(player, obj, command);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| JunglePotion::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| JunglePotion::of(this).on_op_bound(player, obj, click);
    }
}

impl JunglePotion {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::JUNGLE_POTION;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Jungle potion (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::JUNGLE_POTION().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("You gain experience in Herblaw !"));
            let reward: QuestReward = Quest::JUNGLE_POTION().get().reward();
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            player.get_cache().store(&s("jungle_completed"), Some(true));
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::TRUFITUS.id();
    }
    pub fn trufitus_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, path: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let mut s_opt: i32 = -1;
            if path == 0 {
                Functions::npcsay(player, n, &arr!([s("My people are afraid to stay in the village."), s("They have returned to the jungle"), s("I need to commune with the gods"), s("to see what fate befalls us"), s("you could help me by collecting"), s("some herbs that I need.")])).await;
                s_opt = Functions::multi_4(player, n, false, &arr!([s("Me, how can I help?"), s("I am very sorry, but I don't have time for that at the moment.")])).await;
            } else if path == 1 {
                Functions::npcsay(player, n, &arr!([s("My people are afraid to stay in the village"), s("They have returned to the jungle"), s("I need to commune with my gods"), s("to see what fate befalls us"), s("You may be able to help with this")])).await;
                s_opt = Functions::multi_4(player, n, false, &arr!([s("Me! How can I help?"), s("I am sorry, but I don't have time for that.")])).await;
            }
            if s_opt == 0 {
                Functions::say_3(player, n, &arr!([s("Me, how can I help?")])).await;
                Functions::npcsay(player, n, &arr!([s("I need to make a special brew"), s("A potion that helps me to commune with the gods."), s("For this potion, I need very"), s("special herbs that are only found in"), s("deep jungle"), s("I can guide you only so far as the"), s("herbs are not easy to find"), s("With some luck, you will find each herb in turn"), s("and bring it to me. I will give you"), s("details of where to find the next herb. "), s("In return I will give you training in Herblaw")])).await;
                let opts: i32 = Functions::multi_4(player, n, false, &arr!([s("Hmm, sounds difficult, I don't know if I am ready for the challenge"), s("It sounds like just the challenge for me!")])).await;
                if opts == 0 {
                    Functions::say_3(player, n, &arr!([s("Hmm, sounds difficult, I don't know if I am ready for the challenge")])).await;
                    Functions::npcsay(player, n, &arr!([s("Very well then Bwana"), s("maybe you will return to me invigorated"), s("and ready to take up the challenge one day ?")])).await;
                } else if opts == 1 {
                    Functions::say_3(player, n, &arr!([s("It sounds like just the challenge for me."), s("And it would make a nice break from killing things !")])).await;
                    Functions::npcsay(player, n, &arr!([s("That is excellent then Bwana!"), s("The first herb you need to gather is called"), s("'Snake Weed'"), s("It grows near vines in an area to the south west"), s("where the ground turns soft and water kisses your feet.")])).await;
                    Functions::set_quest_stage(player, &self.up(), 1);
                    player.get_cache().store(&s("got_snake_weed"), Some(false));
                }
            } else if s_opt == 1 {
                Functions::say_3(player, n, &arr!([s("I am very sorry, but I don't have time for that.")])).await;
                Functions::npcsay(player, n, &arr!([s("Very well then Bwana"), s("may your journeys bring you much joy"), s("maybe you will pass this way again and"), s("you will then take up my proposal"), s("but for now, farewell !")])).await;
            }
        })
    }
    pub fn trufitis_chat<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::TRUFITUS.id() {
                if c_id == -1 {
                    match player.get_quest_stage_questinterface(&self.up()) {
                        0 => {
                            Functions::npcsay(player, n, &arr!([s("Greetings Bwana,"), s("I am Trufitus Shakaya of the"), s("Taie Bwo Wannai Village. "), s("Welcome to our humble settlement.")])).await;
                            let opt: i32 = Functions::multi_4(player, n, false, &arr!([s("What does Bwana mean?"), s("Taie Bwo Wannai? What does that mean?"), s("It's a nice village, where is everyone?")])).await;
                            if opt == 0 {
                                Functions::say_3(player, n, &arr!([s("What does Bwana mean?")])).await;
                                Functions::npcsay(player, n, &arr!([s("Gracious sir, it means 'friend'"), s("And friends come in peace"), s("I assume that you come in peace?")])).await;
                                let s_: i32 = Functions::multi_4(player, n, false, &arr!([s("Yes, of course I do."), s("What does a warrior like me know about peace?")])).await;
                                if s_ == 0 {
                                    Functions::say_3(player, n, &arr!([s("Yes, of course I do!")])).await;
                                    Functions::npcsay(player, n, &arr!([s("Well, that is good news"), s("as I may have a proposition for you")])).await;
                                    let s1: i32 = Functions::multi_3(player, n, &arr!([s("A proposition eh, sounds interesting!"), s("I am sorry, but I am very busy")])).await;
                                    if s1 == 0 {
                                        Functions::npcsay(player, n, &arr!([s("I hoped that you would think so.")])).await;
                                        self.trufitus_dialogue(player, n, 0).await;
                                    } else if s1 == 1 {
                                        Functions::npcsay(player, n, &arr!([s("Very well then"), s("may your journeys bring you much joy"), s("maybe you will pass this way again"), s("and you will then take up my proposal,"), s("but for now"), s("fare thee well")])).await;
                                    }
                                } else if s_ == 1 {
                                    Functions::say_3(player, n, &arr!([s("What does a warrior like me know about peace?")])).await;
                                    Functions::npcsay(player, n, &arr!([s("When you grow weary of violence"), s("and seek a more enlightened path"), s("please pay me a visit"), s("as I may have a proposal for you"), s("Now I need to attend to the plight"), s("of my people, please excuse me")])).await;
                                }
                            } else if opt == 1 {
                                Functions::say_3(player, n, &arr!([s("Taie Bwo Wannai? What does that mean?")])).await;
                                Functions::npcsay(player, n, &arr!([s("It means 'small clearing in the jungle'"), s("But now it is the name of our village.")])).await;
                                let ss: i32 = Functions::multi_4(player, n, false, &arr!([s("It's a nice village, where is everyone?"), s("I am sorry, but I am very busy")])).await;
                                if ss == 0 {
                                    Functions::say_3(player, n, &arr!([s("It seems like a nice village, where is everyone?")])).await;
                                    self.trufitus_dialogue(player, n, 1).await;
                                } else if ss == 1 {
                                    Functions::say_3(player, n, &arr!([s("I am sorry, but I am very busy")])).await;
                                    Functions::npcsay(player, n, &arr!([s("Very well then"), s("may your journeys bring you much joy"), s("maybe you will pass this way again"), s("and you will then take up my proposal,"), s("but for now"), s("fare thee well")])).await;
                                }
                            } else if opt == 2 {
                                Functions::say_3(player, n, &arr!([s("It seems like a nice village, where is everyone?")])).await;
                                self.trufitus_dialogue(player, n, 1).await;
                            }
                        }
                        1 => {
                            player.get_cache().store(&s("got_snake_weed"), Some(false));
                            Functions::npcsay(player, n, &arr!([s("Hello Bwana, do you have the Snake Weed?")])).await;
                            let option: i32 = Functions::multi_4(player, n, false, &arr!([s("Of course!"), s("Not yet, sorry, what's the clue again?")])).await;
                            if option == 0 {
                                Functions::say_3(player, n, &arr!([s("Of Course!")])).await;
                                if !player.get_carried_items().has_catalog_id_2(ItemId::SNAKE_WEED.id(), &Optional::of(&Some(false))) {
                                    Functions::npcsay(player, n, &arr!([s("Please don't try to deceive me!"), s("I really need that Snake Weed if I am to make this potion")])).await;
                                } else {
                                    Functions::npcsay(player, n, &arr!([s("Great, you have the 'Snake Weed'"), s("Ok, the next herb is called, 'Ardrigal'"), s("it is related to the palm and grows"), s("to the East in its brother's shady profusion.")])).await;
                                    player.message(&s("You give the Snake Weed to Trufitus"));
                                    player.get_carried_items().remove(&Item::new(ItemId::SNAKE_WEED.id()));
                                    Functions::npcsay(player, n, &arr!([s("Many thanks for the 'Snake Weed'")])).await;
                                    Functions::set_quest_stage(player, &self.up(), 2);
                                    player.get_cache().store(&s("got_ardigal"), Some(false));
                                    player.get_cache().remove(&s("got_snake_weed"));
                                }
                            } else if option == 1 {
                                Functions::say_3(player, n, &arr!([s("Not yet, sorry, what's the clue again?")])).await;
                                Functions::npcsay(player, n, &arr!([s("It is related to the palm and grows"), s("well to the north in its brother's shady profusion."), s("I really need that Snake Weed if I am to make this potion")])).await;
                            }
                        }
                        2 => {
                            player.get_cache().store(&s("got_ardigal"), Some(false));
                            Functions::npcsay(player, n, &arr!([s("Hello again, have you been able to get the Ardrigal ?")])).await;
                            let o: i32 = Functions::multi_4(player, n, false, &arr!([s("Of course!"), s("Not yet, sorry.")])).await;
                            if o == 0 {
                                Functions::say_3(player, n, &arr!([s("Of Course!")])).await;
                                if player.get_carried_items().has_catalog_id_2(ItemId::ARDRIGAL.id(), &Optional::of(&Some(false))) {
                                    Functions::npcsay(player, n, &arr!([s("Ah, I see you have found the 'Ardrigal'"), s("you are doing well Bwana, the next"), s("herb is called, 'Sito Foil' and grows best"), s("where the ground has been blackened"), s("by the living flame.")])).await;
                                    Functions::mes(&arr!([s("You give the Ardrigal to Trufitus")]));
                                    Functions::delay_1(3).await;
                                    player.get_carried_items().remove(&Item::new(ItemId::ARDRIGAL.id()));
                                    Functions::set_quest_stage(player, &self.up(), 3);
                                    player.get_cache().store(&s("got_sito_foil"), Some(false));
                                    player.get_cache().remove(&s("got_ardigal"));
                                } else {
                                    Functions::npcsay(player, n, &arr!([s("Please don't try to deceive me!"), s("I still require Ardrigal,"), s("this potion will remain incomplete without it.")])).await;
                                }
                            } else if o == 1 {
                                Functions::say_3(player, n, &arr!([s("Not yet, sorry.")])).await;
                                Functions::npcsay(player, n, &arr!([s("I still require Ardrigal,"), s("this potion will remain incomplete without it.")])).await;
                            }
                        }
                        3 => {
                            player.get_cache().store(&s("got_sito_foil"), Some(false));
                            Functions::npcsay(player, n, &arr!([s("Greetings Bwana"), s("have you been successful in getting Sito Foil?")])).await;
                            let os: i32 = Functions::multi_4(player, n, false, &arr!([s("Of course!"), s("Not yet, sorry.")])).await;
                            if os == 0 {
                                Functions::say_3(player, n, &arr!([s("Of Course!")])).await;
                                if player.get_carried_items().has_catalog_id_2(ItemId::SITO_FOIL.id(), &Optional::of(&Some(false))) {
                                    Functions::npcsay(player, n, &arr!([s("Well done Bwana, just two more herbs"), s("to collect. The next herb is called, 'Volencia Moss'"), s("And it clings to rocks for it's existence"), s("It is difficult to see, so you must search for it well.")])).await;
                                    Functions::mes(&arr!([s("You give the Sito Foil to Trufitus")]));
                                    Functions::delay_1(3).await;
                                    player.get_carried_items().remove(&Item::new(ItemId::SITO_FOIL.id()));
                                    Functions::set_quest_stage(player, &self.up(), 4);
                                    player.get_cache().store(&s("got_volencia_moss"), Some(false));
                                    player.get_cache().remove(&s("got_sito_foil"));
                                } else {
                                    Functions::npcsay(player, n, &arr!([s("Please don't try to deceive me!"), s("I still require Sito Foil, every herb is vital.")])).await;
                                }
                            } else if os == 1 {
                                Functions::say_3(player, n, &arr!([s("Not yet, sorry.")])).await;
                                Functions::npcsay(player, n, &arr!([s("I still require Sito Foil, every herb is vital.")])).await;
                            }
                        }
                        4 => {
                            player.get_cache().store(&s("got_volencia_moss"), Some(false));
                            Functions::npcsay(player, n, &arr!([s("Greetings Bwana"), s("Do you have the 'Volencia Moss' ?")])).await;
                            let oo: i32 = Functions::multi_4(player, n, false, &arr!([s("Of course!"), s("Not yet, sorry.")])).await;
                            if oo == 0 {
                                Functions::say_3(player, n, &arr!([s("Of Course!")])).await;
                                if !player.get_carried_items().has_catalog_id_2(ItemId::VOLENCIA_MOSS.id(), &Optional::of(&Some(false))) {
                                    Functions::npcsay(player, n, &arr!([s("Please don't try to deceive me!"), s("I know it is difficult to find, but I do need Volencia Moss"), s("After that herb, you only have one more to find.")])).await;
                                } else {
                                    Functions::npcsay(player, n, &arr!([s("Ah, Volencia Moss, beautiful!"), s("One final herb and the potion will"), s("be complete. This is the most difficult to"), s("find as it inhabits the darkness of the"), s("underground. It is called 'Rogues Purse'"), s("And is found in the darkest place on the Island"), s("A secret entrance to the caverns is set into"), s("The Northern cliffs of this land"), s("Take care Bwana as it may be very dangerous")])).await;
                                    Functions::mes(&arr!([s("You give the Volencia Moss to Trufitus")]));
                                    Functions::delay_1(3).await;
                                    player.get_carried_items().remove(&Item::new(ItemId::VOLENCIA_MOSS.id()));
                                    Functions::set_quest_stage(player, &self.up(), 5);
                                    player.get_cache().store(&s("got_rogues_purse"), Some(false));
                                    player.get_cache().remove(&s("got_volencia_moss"));
                                }
                            } else if oo == 1 {
                                Functions::say_3(player, n, &arr!([s("Not yet, sorry.")])).await;
                                Functions::npcsay(player, n, &arr!([s("I know it is difficult to find, but I do need Volencia Moss"), s("After that herb, you only have one more to find.")])).await;
                            }
                        }
                        5 => {
                            player.get_cache().store(&s("got_rogues_purse"), Some(false));
                            Functions::npcsay(player, n, &arr!([s("Have you found 'Rogues Purse' ?")])).await;
                            let ol: i32 = Functions::multi_3(player, n, &arr!([s("Yes Sir, indeedy I do!"), s("Not yet, sorry.")])).await;
                            if ol == 0 {
                                if !player.get_carried_items().has_catalog_id_2(ItemId::ROGUES_PURSE.id(), &Optional::of(&Some(false))) {
                                    Functions::npcsay(player, n, &arr!([s("Please don't try to deceive me!"), s("Rogues Purse is the last herb"), s("for the potion and possibly the most"), s("difficult to find but I do need it.")])).await;
                                } else {
                                    Functions::npcsay(player, n, &arr!([s("Most excellent Bwana!"), s("You have returned all the herbs to me"), s("and I can now finish the preparations"), s("for the potion and thankfully divine with the gods."), s("Many blessings on you!"), s("I must now prepare"), s("please excuse me while I make"), s("the arrangements")])).await;
                                    player.message(&s("You give the Rogues Purse to Trufitus"));
                                    player.get_carried_items().remove(&Item::new(ItemId::ROGUES_PURSE.id()));
                                    player.message(&s("Trufitus shows you some techniques in Herblaw"));
                                    Functions::complete_quest(player, &self.up()).await;
                                    player.get_cache().remove(&s("got_rogues_purse"));
                                }
                            } else if ol == 1 {
                                Functions::npcsay(player, n, &arr!([s("Rogues Purse is the last herb"), s("for the potion and possibly the most"), s("difficult to find but I do need it.")])).await;
                            }
                        }
                        -1 => {
                            if player.get_cache().has_key(&s("jungle_completed")) {
                                Functions::npcsay(player, n, &arr!([s("My greatest respects Bwana"), s("I have communed with the gods"), s("and the future looks good for my people"), s("We are happy now that the gods are not angry with us"), s("With some blessings we will be safe here.")])).await;
                                player.get_cache().remove(&s("jungle_completed"));
                                return;
                            }
                            if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == -1 {
                                let conv: i32 = DataConversions::get_random().below(3);
                                if conv == 0 {
                                    Functions::say_3(player, n, &arr!([s("Greetings")])).await;
                                    Functions::npcsay(player, n, &arr!([s("Hello Bwana."), s("I conclude that you have been succesful."), s("Mosol sent word that the village is clearing of Zombies."), s("You have done us all a great dead!"), s("Why not go and visit him and have a look around Shilo"), s("village. You may find some interesting things there!")])).await;
                                } else if conv == 1 {
                                    Functions::say_3(player, n, &arr!([s("Hello!")])).await;
                                    Functions::npcsay(player, n, &arr!([s("Hello again Bwana.!"), s("Well Done again for helping to defeat Rashiliyia."), s("Hopefully things will return to normal around here now.")])).await;
                                } else if conv == 2 {
                                    Functions::say_3(player, n, &arr!([s("Hello Bwana!")])).await;
                                    Functions::npcsay(player, n, &arr!([s("Greetings!"), s("I hope things are going well for you now."), s("I have no new information since last we spoke."), s("Needless to say, that if something does come up"), s("I will certainly get in touch directly.")])).await;
                                }
                            } else if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == 1 || player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == 2 {
                                Functions::say_3(player, n, &arr!([s("Greetings.")])).await;
                                Functions::npcsay(player, n, &arr!([s("Greetings Bwana!"), s("You look like you have some serious news...")])).await;
                                Functions::say_3(player, n, &arr!([s("Well, I think I may have."), s("I have just spoken to Mosol Rei and he says that "), s("Rashiliyia has returned...")])).await;
                                Functions::npcsay(player, n, &arr!([s("Oh dear, it is more serious than I imagined.")])).await;
                                let menu: i32 = Functions::multi_3(player, n, &arr!([s("How are you anyway my friend?"), s("What do you know about Rashiliyia?"), s("What do you know about Mosol Rei?")])).await;
                                if menu == 0 {
                                    Functions::npcsay(player, n, &arr!([s("I'm very well thanks.")])).await;
                                    let sub_menu: i32 = Functions::multi_3(player, n, &arr!([s("What do you know about Rashiliyia?"), s("What do you know about Mosol Rei?")])).await;
                                    if sub_menu == 0 {
                                        self.trufitis_chat(player, n, JunglePotionTrufitus::WHAT_DO_YOU_KNOW_ABOUT_RASHILIYIA).await;
                                    } else if sub_menu == 1 {
                                        self.trufitis_chat(player, n, JunglePotionTrufitus::WHAT_DO_YOU_KNOW_ABOUT_MOSEL_REI).await;
                                    }
                                } else if menu == 1 {
                                    self.trufitis_chat(player, n, JunglePotionTrufitus::WHAT_DO_YOU_KNOW_ABOUT_RASHILIYIA).await;
                                } else if menu == 2 {
                                    self.trufitis_chat(player, n, JunglePotionTrufitus::WHAT_DO_YOU_KNOW_ABOUT_MOSEL_REI).await;
                                }
                            } else if Functions::at_quest_stages(player, ServerConstantsQuests::SHILO_VILLAGE, &arr!([3, 4, 5])) {
                                Functions::say_3(player, n, &arr!([s("Greetings...")])).await;
                                Functions::npcsay(player, n, &arr!([s("Greetings Bwana, you have been away!"), s("The situation with Rashiliyia is worsening!"), s("I pray that you have some good news for me.")])).await;
                                Functions::say_3(player, n, &arr!([s("I think I found the temple of Ah Za Rhoon.")])).await;
                                let mut menu: i32 = 0;
                                if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == 4 || player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == 5 {
                                    menu = Functions::multi_3(player, n, &arr!([s("I have some items that I need help with."), s("I need some help with the Temple of Ah Za Rhoon."), s("I have just buried Zadimus's corpse.")])).await;
                                } else {
                                    menu = Functions::multi_3(player, n, &arr!([s("I have some items that I need help with."), s("I need some help with the Temple of Ah Za Rhoon.")])).await;
                                }
                                if menu == 0 {
                                    self.trufitis_chat(player, n, JunglePotionTrufitus::SHOW_ME_TEMPLE_ITEMS).await;
                                } else if menu == 1 {
                                    Functions::npcsay(player, n, &arr!([s("If you have found the temple, you should search it"), s("thoroughly and see if there are any clues about"), s("Rashiliyia.")])).await;
                                    self.trufitis_chat(player, n, JunglePotionTrufitus::SHOW_ME_TEMPLE_ITEMS).await;
                                } else if menu == 2 && (player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == 4 || player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == 5) {
                                    Functions::npcsay(player, n, &arr!([s("Something seems different about you. You look like "), s("you have seen a ghost?")])).await;
                                    Functions::say_3(player, n, &arr!([s("It just so happens that I have!")])).await;
                                    Functions::npcsay(player, n, &arr!([s("Oh! So you managed to bury Zadimus's Corpse?")])).await;
                                    Functions::say_3(player, n, &arr!([s("Yes, it was pretty grisly!")])).await;
                                    let m: i32 = Functions::multi_4(player, n, false, &arr!([s("The spirit said something about keys and kin?"), s("The spirit rambled on about some nonsense.")])).await;
                                    if m == 0 {
                                        Functions::say_3(player, n, &arr!([s(" \"The spirit said something about keys and kin?\"")])).await;
                                        self.trufitis_chat(player, n, JunglePotionTrufitus::KEYS_AND_KIN).await;
                                    } else if m == 1 {
                                        Functions::say_3(player, n, &arr!([s("The spirit rambled on about some nonsense.")])).await;
                                        Functions::npcsay(player, n, &arr!([s("Oh, so it most likely was not very important then?")])).await;
                                    }
                                }
                            } else if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == 6 {
                                let mut chat: i32 = 0;
                                Functions::say_3(player, n, &arr!([s("Greetings...")])).await;
                                if !player.get_cache().has_key(&s("read_tomb_notes")) {
                                    Functions::npcsay(player, n, &arr!([s("Greetings Bwana, did you find Rashiliyias Tomb?")])).await;
                                    Functions::say_3(player, n, &arr!([s("Yes, I think so.")])).await;
                                    chat = Functions::multi_4(player, n, false, &arr!([s("I think I found Bervirius Tomb"), s("I have some items that I need help with."), s("I need some help with the Temple of Ah Za Rhoon.")])).await;
                                    if chat == 0 {
                                        Functions::say_3(player, n, &arr!([s("I think I found Bervirius Tomb.")])).await;
                                        Functions::npcsay(player, n, &arr!([s("Congratulations Bwana,"), s("but perhaps you need to make a thorough"), s("examination of the Ah Za Rhoon temple first?"), s("Show me any items you have found though."), s("I may be able to help.")])).await;
                                    } else if chat == 1 {
                                        Functions::say_3(player, n, &arr!([s("I have some items that I need help with.")])).await;
                                        self.trufitis_chat(player, n, JunglePotionTrufitus::SHOW_ME_TEMPLE_ITEMS).await;
                                    } else if chat == 2 {
                                        Functions::say_3(player, n, &arr!([s("I need some help with the Temple of Ah Za Rhoon.")])).await;
                                        self.trufitis_chat(player, n, JunglePotionTrufitus::HELP_WITH_AH_ZA_RHOON_TEMPLE).await;
                                    }
                                } else {
                                    Functions::npcsay(player, n, &arr!([s("Greetings Bwana, did you find the tomb of Bervirius?")])).await;
                                    chat = Functions::multi_3(player, n, &arr!([s("Yes, I found his tomb."), s("No, I didn't find a thing."), s("I actually need help with something else.")])).await;
                                    if chat == 0 {
                                        Functions::npcsay(player, n, &arr!([s("That is truly great news Bwana!"), s("You are certainly very resourceful."), s("If you have found any items that you need help with"), s("please let me see them and I will help as much as I can.")])).await;
                                        let ex5: i32 = Functions::multi_3(player, n, &arr!([s("I actually need help with something else."), s("I didn't find anything in the tomb.")])).await;
                                        if ex5 == 0 {
                                            self.trufitis_chat(player, n, JunglePotionTrufitus::ACTUALLY_NEED_HELP_WITH_SOMETHING_ELSE).await;
                                        } else if ex5 == 1 {
                                            self.trufitis_chat(player, n, JunglePotionTrufitus::DIDNT_FIND_ANYTHING_IN_THE_TOMB).await;
                                        }
                                    } else if chat == 1 {
                                        Functions::npcsay(player, n, &arr!([s("That is a shame Bwana, we really do need to act against"), s("Rashiliyia soon if we are ever to stand a chance of defeating her.")])).await;
                                        let chat2: i32 = Functions::multi_3(player, n, &arr!([s("Actually I did find the tomb, I was just joking."), s("I actually need help with something else."), s("I didn't find anything in the tomb.")])).await;
                                        if chat2 == 0 {
                                            Functions::npcsay(player, n, &arr!([s("Well, Bwana, this is no laughing matter."), s("We need to take this very seriously and act now!"), s("If you have found any items at the tomb that you need help "), s("with please let me see them and I will help as much as I can.")])).await;
                                            let ex4: i32 = Functions::multi_3(player, n, &arr!([s("I didn't find anything in the tomb."), s("I actually need help with something else.")])).await;
                                            if ex4 == 0 {
                                                self.trufitis_chat(player, n, JunglePotionTrufitus::DIDNT_FIND_ANYTHING_IN_THE_TOMB).await;
                                            } else if ex4 == 1 {
                                                self.trufitis_chat(player, n, JunglePotionTrufitus::ACTUALLY_NEED_HELP_WITH_SOMETHING_ELSE).await;
                                            }
                                        } else if chat2 == 1 {
                                            self.trufitis_chat(player, n, JunglePotionTrufitus::ACTUALLY_NEED_HELP_WITH_SOMETHING_ELSE).await;
                                        } else if chat2 == 2 {
                                            self.trufitis_chat(player, n, JunglePotionTrufitus::DIDNT_FIND_ANYTHING_IN_THE_TOMB).await;
                                        }
                                    } else if chat == 2 {
                                        self.trufitis_chat(player, n, JunglePotionTrufitus::ACTUALLY_NEED_HELP_WITH_SOMETHING_ELSE).await;
                                    }
                                }
                            } else if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == 7 {
                                Functions::npcsay(player, n, &arr!([s("You may want to start looking for Rashiliyia's Tomb."), s("Do you need extra help with locating it?")])).await;
                                let off: i32 = Functions::multi_3(player, n, &arr!([s("Yes please."), s("No thanks, I've got a good idea where it is."), s("I actually need help with something else.")])).await;
                                if off == 0 {
                                    Functions::npcsay(player, n, &arr!([s("You may like to start checking North of Ah Za Rhoon."), s("There must be some clue as to what to look for when locating"), s("the tomb. Was there anything else at the tomb of Bervirius?")])).await;
                                    let off2: i32 = Functions::multi_3(player, n, &arr!([s("Just a Dolmen with some symbols on it."), s("Nothing that was significant.")])).await;
                                    if off2 == 0 {
                                        Functions::npcsay(player, n, &arr!([s("Well, what symbols were they, perhaps that will"), s("give a clue to the location?")])).await;
                                    } else if off2 == 1 {
                                        Functions::npcsay(player, n, &arr!([s("Oh, perhaps you should take another look at them?"), s("Any scrap of information might be useful.")])).await;
                                    }
                                } else if off == 1 {
                                    Functions::npcsay(player, n, &arr!([s("Well, that is very good Bwana,"), s("perhaps you should locate it already?")])).await;
                                } else if off == 2 {
                                    self.trufitis_chat(player, n, JunglePotionTrufitus::ACTUALLY_NEED_HELP_WITH_SOMETHING_ELSE).await;
                                }
                            } else if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == 8 {
                                if player.get_cache().has_key(&s("dolmen_zombie")) && player.get_cache().has_key(&s("dolmen_skeleton")) && player.get_cache().has_key(&s("dolmen_ghost")) {
                                    Functions::say_3(player, n, &arr!([s("Hello")])).await;
                                    Functions::npcsay(player, n, &arr!([s("Greetings again Bwana."), s("I hope that you have managed to locate Rashiliyias Tomb."), s("Again, if you found any interesting items, please show"), s("them to me.")])).await;
                                    let new_menu2: i32 = Functions::multi_3(player, n, &arr!([s("What should I do now?"), s("Thanks!")])).await;
                                    if new_menu2 == 0 {
                                        player.message(&s("Trufitus scratches his head."));
                                        Functions::npcsay(player, n, &arr!([s("Well Bwana, if you have Rashiliyias remains,"), s("you need to find a way to put her spirit to rest."), s("Perhaps there was a clue with one of the artifacts"), s("that you have?"), s("Why not have a look through the artifacts that you have "), s("found and see if there is something clue that might help?"), s("If you do not have her remains, "), s("you will need to find them.")])).await;
                                    } else if new_menu2 == 1 {
                                        Functions::npcsay(player, n, &arr!([s("You're more than welcome Bwana!"), s("Good luck for the rest of your quest.")])).await;
                                    }
                                    return;
                                } else if player.get_cache().has_key(&s("rashiliya_corpse")) {
                                    Functions::say_3(player, n, &arr!([s("Hello...")])).await;
                                    Functions::npcsay(player, n, &arr!([s("Greetings Bwana, I sense that something dreadful has happened."), s("Mosol Rei has sent word to me to say that the village is over"), s("run with Zombies. Tell me, did you find Rashiliyias Tomb?")])).await;
                                    let opt_d: i32 = Functions::multi_3(player, n, &arr!([s("Yes, I found the tomb."), s("I found Rashiliyias remains but I dropped them."), s("I found nothing.")])).await;
                                    if opt_d == 0 {
                                        Functions::npcsay(player, n, &arr!([s("And what happened then?")])).await;
                                        let subopt: i32 = Functions::multi_3(player, n, &arr!([s("I found Rashiliyias remains but I dropped them."), s("I found nothing.")])).await;
                                        if subopt == 0 {
                                            self.trufitis_chat(player, n, JunglePotionTrufitus::DROPED_RASHILIYIA).await;
                                        } else if subopt == 1 {
                                            self.trufitis_chat(player, n, JunglePotionTrufitus::FOUND_NOTHING).await;
                                        }
                                    } else if opt_d == 1 {
                                        self.trufitis_chat(player, n, JunglePotionTrufitus::DROPED_RASHILIYIA).await;
                                    } else if opt_d == 2 {
                                        self.trufitis_chat(player, n, JunglePotionTrufitus::FOUND_NOTHING).await;
                                    }
                                    return;
                                }
                                Functions::say_3(player, n, &arr!([s("Hello again..")])).await;
                                Functions::npcsay(player, n, &arr!([s("And greetings to you Bwana!"), s("Have you found anything new Bwana?")])).await;
                                let tomb: i32 = Functions::multi_3(player, n, &arr!([s("Nope, I haven't found anything."), s("Yes, I've found Rashiliyia's Tomb!"), s("I get choked when I go into Rashiliyias Tomb.")])).await;
                                if tomb == 0 {
                                    Functions::npcsay(player, n, &arr!([s("Well, that is a pity? Perhaps you should keep on looking?")])).await;
                                } else if tomb == 1 {
                                    Functions::npcsay(player, n, &arr!([s("Very good Bwana, this is very good!"), s("Did you find her remains?")])).await;
                                    let new_menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Yes, In fact I did!"), s("Nope, I haven't found them yet.")])).await;
                                    if new_menu == 0 {
                                        Functions::say_3(player, n, &arr!([s("Yes, In fact I did!")])).await;
                                        Functions::npcsay(player, n, &arr!([s("This is truly great Bwana."), s("If you need help with the remains, "), s("please show them to me.")])).await;
                                    } else if new_menu == 1 {
                                        Functions::say_3(player, n, &arr!([s("No, I haven't found them yet.")])).await;
                                        Functions::npcsay(player, n, &arr!([s("You really need to find the remains before we"), s("can hope to defeat her and remove her influence from"), s("Shilo village.")])).await;
                                    }
                                } else if tomb == 2 {
                                    Functions::npcsay(player, n, &arr!([s("Maybe you have missed something, a special clue?"), s("It might be worth searching the temple of Ah Za Rhoon again."), s("Or go back to Bervirius Tomb"), s("for a more thorough search.")])).await;
                                }
                            } else {
                                Functions::npcsay(player, n, &arr!([s("Greetings once again Bwana,"), s("I have no more news since we last spoke.")])).await;
                            }
                        }
                        _ => {}
                    }
                }
            }
            match c_id {
                JunglePotionTrufitus::DROPED_RASHILIYIA => {
                    Functions::mes(&arr!([s("Trufitus looks at you in amazement...")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, n, &arr!([s("I am truly speechless bwana."), s("How could you have been so careless."), s("You will need to get into her tomb again."), s("To see if you can reclaim her remains once more"), s("Wait...I hear a voice....")])).await;
                    let mut zadimus: Npc = Functions::ifnearvisnpc(player, NpcId::ZADIMUS.id(), 10);
                    if zadimus.is_null() {
                        zadimus = Functions::addnpc(&player.get_world(), NpcId::ZADIMUS.id(), player.get_x(), player.get_y());
                        Functions::npcsay(player, &zadimus, &arr!([s("Rashiliyia has returned to her tomb and her power grows"), s("you must gain entry to her resting place and"), s("sanctify her remains in the manner of her son."), s("Remember, 'I am the key, but only kin may approach her.'")])).await;
                        Functions::mes(&arr!([s("The apparition fades into nothingness.")]));
                        Functions::delay_1(3).await;
                        if !player.get_carried_items().has_catalog_id(ItemId::BONE_SHARD.id()) {
                            Functions::mes(&arr!([s("A shard of bone appears on the ground in front of you.")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("You take the bone shard and place it into your inventory.")]));
                            Functions::delay_1(3).await;
                            Functions::give(player, ItemId::BONE_SHARD.id(), 1);
                        }
                        zadimus.remove();
                    }
                }
                JunglePotionTrufitus::FOUND_NOTHING => {
                    Functions::npcsay(player, n, &arr!([s("You really should try to find the tomb."), s("It is our only chance if we hope to defeat Rashiliyia!")])).await;
                }
                JunglePotionTrufitus::DIDNT_FIND_ANYTHING_IN_THE_TOMB => {
                    Functions::npcsay(player, n, &arr!([s("Maybe you need to look around a little more."), s("There must be some small detail at least that can help us")])).await;
                    let chat3: i32 = Functions::multi_3(player, n, &arr!([s("I have some items that I need some help with."), s("I actually need help with something else.")])).await;
                    if chat3 == 0 {
                        self.trufitis_chat(player, n, JunglePotionTrufitus::SHOW_ME_TEMPLE_ITEMS2).await;
                    } else if chat3 == 1 {
                        self.trufitis_chat(player, n, JunglePotionTrufitus::ACTUALLY_NEED_HELP_WITH_SOMETHING_ELSE).await;
                    }
                }
                JunglePotionTrufitus::HELP_WITH_ZADIMUS => {
                    Functions::npcsay(player, n, &arr!([s("All I know is that Zadimus was a high priest of Zamorak,"), s("Rashiliyia loved him but he did not return her affections."), s("When she become a more powerful sorceress, she attacked the"), s("Ah Za Rhoon temple to Zamorak that Zadimus built and "), s("reduced it to rubble. What his fate was, I do not know. "), s("If you find anything relating to him at the temple of "), s("Ah Za Rhoon, please let me see it.")])).await;
                    let ex: i32 = Functions::multi_3(player, n, &arr!([s("Is there any sacred ground around here?"), s("I need help with Bervirius."), s("I need help with Rashliyia."), s("I need some help with the Temple of Ah Za Rhoon."), s("Ok, thanks!")])).await;
                    if ex == 0 {
                        Functions::npcsay(player, n, &arr!([s("The ground in the centre of the village is very sacred to us"), s("Maybe you could try there ?")])).await;
                    } else if ex == 1 {
                        self.trufitis_chat(player, n, JunglePotionTrufitus::HELP_WITH_BERVIRIUS).await;
                    } else if ex == 2 {
                        self.trufitis_chat(player, n, JunglePotionTrufitus::HELP_WITH_RASH).await;
                    } else if ex == 3 {
                        self.trufitis_chat(player, n, JunglePotionTrufitus::HELP_WITH_AH_ZA_RHOON_TEMPLE).await;
                    } else if ex == 4 {
                        Functions::npcsay(player, n, &arr!([s("You're quite welcome Bwana.")])).await;
                    }
                }
                JunglePotionTrufitus::HELP_WITH_AH_ZA_RHOON_TEMPLE => {
                    Functions::npcsay(player, n, &arr!([s("If you have found the temple, you should search it"), s("thoroughly and see if there are any clues about"), s("Rashiliyia.")])).await;
                    let ex3: i32 = Functions::multi_4(player, n, false, &arr!([s("I need help with Rashlilia."), s("I need help with Zadimus."), s("I have some items that I need help with."), s("I need help with Bervirius."), s("Ok, thanks!")])).await;
                    if ex3 == 0 {
                        Functions::say_3(player, n, &arr!([s("I need help with Rashliyia.")])).await;
                        self.trufitis_chat(player, n, JunglePotionTrufitus::HELP_WITH_RASH).await;
                    } else if ex3 == 1 {
                        Functions::say_3(player, n, &arr!([s("I need help with Zadimus.")])).await;
                        self.trufitis_chat(player, n, JunglePotionTrufitus::HELP_WITH_ZADIMUS).await;
                    } else if ex3 == 2 {
                        Functions::say_3(player, n, &arr!([s("I have some items that I need help with.")])).await;
                        self.trufitis_chat(player, n, JunglePotionTrufitus::SHOW_ME_TEMPLE_ITEMS).await;
                    } else if ex3 == 3 {
                        Functions::say_3(player, n, &arr!([s("I need help with Bervirius.")])).await;
                        self.trufitis_chat(player, n, JunglePotionTrufitus::HELP_WITH_BERVIRIUS).await;
                    } else if ex3 == 4 {
                        Functions::say_3(player, n, &arr!([s("Ok, thanks!")])).await;
                        Functions::npcsay(player, n, &arr!([s("You're quite welcome Bwana.")])).await;
                    }
                }
                JunglePotionTrufitus::HELP_WITH_BERVIRIUS => {
                    Functions::npcsay(player, n, &arr!([s("Bervirius is the Son of Rashiliyia."), s("His tomb may hold some clues as to how"), s("Rashiliyia may be defeated.")])).await;
                    let ex2: i32 = Functions::multi_3(player, n, &arr!([s("I need help with Zadimus."), s("I have some items that I need help with."), s("I need help with Rashliyia."), s("I need some help with the Temple of Ah Za Rhoon."), s("Ok, thanks!")])).await;
                    if ex2 == 0 {
                        self.trufitis_chat(player, n, JunglePotionTrufitus::HELP_WITH_ZADIMUS).await;
                    } else if ex2 == 1 {
                        self.trufitis_chat(player, n, JunglePotionTrufitus::SHOW_ME_TEMPLE_ITEMS).await;
                    } else if ex2 == 2 {
                        self.trufitis_chat(player, n, JunglePotionTrufitus::HELP_WITH_RASH).await;
                    } else if ex2 == 3 {
                        self.trufitis_chat(player, n, JunglePotionTrufitus::HELP_WITH_AH_ZA_RHOON_TEMPLE).await;
                    } else if ex2 == 4 {
                        Functions::npcsay(player, n, &arr!([s("You're quite welcome Bwana.")])).await;
                    }
                }
                JunglePotionTrufitus::HELP_WITH_RASH => {
                    Functions::npcsay(player, n, &arr!([s("We need to find Rashiliyia's resting place "), s("and learn how to put her spirit to rest. "), s("You may find some clues to her resting place"), s("in Ah Za Rhoon or Bervirius Tomb.")])).await;
                    let b: i32 = Functions::multi_3(player, n, &arr!([s("I need help with Zadimus."), s("I have some items that I need help with."), s("I need help with Bervirius."), s("I need some help with the Temple of Ah Za Rhoon."), s("Ok, thanks!")])).await;
                    if b == 0 {
                        self.trufitis_chat(player, n, JunglePotionTrufitus::HELP_WITH_ZADIMUS).await;
                    } else if b == 1 {
                        self.trufitis_chat(player, n, JunglePotionTrufitus::SHOW_ME_TEMPLE_ITEMS).await;
                    } else if b == 2 {
                        self.trufitis_chat(player, n, JunglePotionTrufitus::HELP_WITH_BERVIRIUS).await;
                    } else if b == 3 {
                        self.trufitis_chat(player, n, JunglePotionTrufitus::HELP_WITH_AH_ZA_RHOON_TEMPLE).await;
                    } else if b == 4 {
                        Functions::npcsay(player, n, &arr!([s("You're quite welcome Bwana.")])).await;
                    }
                }
                JunglePotionTrufitus::ACTUALLY_NEED_HELP_WITH_SOMETHING_ELSE => {
                    Functions::npcsay(player, n, &arr!([s("What could I possibly help you with Bwana?")])).await;
                    let c: i32 = Functions::multi_4(player, n, false, &arr!([s("I need help with Rashiliyia."), s("I need help with Zadimus."), s("I have some items that I need help with."), s("I need help with Bervirius."), s("Ok, thanks!")])).await;
                    if c == 0 {
                        Functions::say_3(player, n, &arr!([s("I need help with Rashliyia.")])).await;
                        self.trufitis_chat(player, n, JunglePotionTrufitus::HELP_WITH_RASH).await;
                    } else if c == 1 {
                        Functions::say_3(player, n, &arr!([s("I need help with Zadimus.")])).await;
                        self.trufitis_chat(player, n, JunglePotionTrufitus::HELP_WITH_ZADIMUS).await;
                    } else if c == 2 {
                        Functions::say_3(player, n, &arr!([s("I have some items that I need help with.")])).await;
                        self.trufitis_chat(player, n, JunglePotionTrufitus::SHOW_ME_TEMPLE_ITEMS).await;
                    } else if c == 3 {
                        Functions::say_3(player, n, &arr!([s("I need help with Bervirius.")])).await;
                        self.trufitis_chat(player, n, JunglePotionTrufitus::HELP_WITH_BERVIRIUS).await;
                    } else if c == 4 {
                        Functions::say_3(player, n, &arr!([s("Ok, thanks!")])).await;
                        Functions::npcsay(player, n, &arr!([s("You're quite welcome Bwana.")])).await;
                    }
                }
                JunglePotionTrufitus::WHAT_DO_YOU_KNOW_ABOUT_MOSEL_REI => {
                    Functions::npcsay(player, n, &arr!([s("I know he is a brave warrior, he lives in a village south of here."), s("Your journeys have taken you far!")])).await;
                    let opt: i32 = Functions::multi_3(player, n, &arr!([s("What do you know about Rashiliyia?"), s("Do you trust him?")])).await;
                    if opt == 0 {
                        self.trufitis_chat(player, n, JunglePotionTrufitus::WHAT_DO_YOU_KNOW_ABOUT_RASHILIYIA).await;
                    } else if opt == 1 {
                        Functions::npcsay(player, n, &arr!([s("He is a little headstrong, but for the right reasons."), s("I think he is generally to be trusted.")])).await;
                        let opt2: i32 = Functions::multi_3(player, n, &arr!([s("What do you know about Rashiliyia?"), s("Mosol Rei said something about a legend?")])).await;
                        if opt2 == 0 {
                            self.trufitis_chat(player, n, JunglePotionTrufitus::WHAT_DO_YOU_KNOW_ABOUT_RASHILIYIA).await;
                        } else if opt2 == 1 {
                            self.trufitis_chat(player, n, JunglePotionTrufitus::SOMETHING_ABOUT_A_LEGEND).await;
                        }
                    }
                }
                JunglePotionTrufitus::WHAT_DO_YOU_KNOW_ABOUT_RASHILIYIA => {
                    Functions::npcsay(player, n, &arr!([s("Hmmm, it's been a long time since I heard that name."), s("She is the Queen of the Undead."), s("and a more fearsome enemy you will be unlikely to find."), s("I fear that you bring me news that she has returned to plague us once again?"), s("Alas I know of no weakness that she has.")])).await;
                    let opt3: i32 = Functions::multi_3(player, n, &arr!([s("So there is nothing we can do?"), s("Should I start to evacuate the island?"), s("Mosol Rei said something about a legend?")])).await;
                    if opt3 == 0 {
                        Functions::npcsay(player, n, &arr!([s("Not that I can think of")])).await;
                        let opt8: i32 = Functions::multi_3(player, n, &arr!([s("Oh, ok!"), s("Should I start to evacuate the Island?")])).await;
                        if opt8 == 0 {
                            self.trufitis_chat(player, n, JunglePotionTrufitus::OH_OK).await;
                        } else if opt8 == 1 {
                            self.trufitis_chat(player, n, JunglePotionTrufitus::EVACUATE_ISLAND).await;
                        }
                    } else if opt3 == 1 {
                        self.trufitis_chat(player, n, JunglePotionTrufitus::EVACUATE_ISLAND).await;
                    } else if opt3 == 2 {
                        self.trufitis_chat(player, n, JunglePotionTrufitus::SOMETHING_ABOUT_A_LEGEND).await;
                    }
                }
                JunglePotionTrufitus::SOMETHING_ABOUT_A_LEGEND => {
                    Functions::npcsay(player, n, &arr!([s("Ah, yes, there is a legend, but it is lost in the midst of antiquity..."), s("The last place to hold any details regarding this mystery"), s("was in the temple of Ah-Za_Rhoon"), s("And that has long since vanished, it crumbled into dust.")])).await;
                    let opt4: i32 = Functions::multi_3(player, n, &arr!([s("Why was it called Ah Za Rhoon?"), s("Do you know anything more about the temple?")])).await;
                    if opt4 == 0 {
                        self.trufitis_chat(player, n, JunglePotionTrufitus::AH_ZA_RHOON).await;
                    } else if opt4 == 1 {
                        self.trufitis_chat(player, n, JunglePotionTrufitus::MORE_ABOUT_THE_TEMPLE).await;
                    }
                }
                JunglePotionTrufitus::MORE_ABOUT_THE_TEMPLE => {
                    Functions::npcsay(player, n, &arr!([s("Not much"), s("I would say that is about it..."), s("Even the great priest Zadimus who built the temple did not survive."), s("Some say that Rashiliyia caused the temple to colapse."), s("She was angry at Zadimus for not returning her affections."), s("She was a great sorceress even before they met.")])).await;
                    let opt6: i32 = Functions::multi_3(player, n, &arr!([s("Tell me more"), s("Are there any traps there?")])).await;
                    if opt6 == 0 {
                        Functions::npcsay(player, n, &arr!([s("I don't know anymore."), s("You're very demanding aren't you!")])).await;
                    } else if opt6 == 1 {
                        Functions::npcsay(player, n, &arr!([s("How am I supposed to know?"), s("Alot of what I know is most probably wrong"), s("But some of it seems right to me."), s("Excuse me but I must get back to my studies.")])).await;
                    }
                }
                JunglePotionTrufitus::EVACUATE_ISLAND => {
                    Functions::npcsay(player, n, &arr!([s("Yes, that may be a good idea"), s("Many people could die!"), s("If only there was a way to defeat her!")])).await;
                    let opt7: i32 = Functions::multi_3(player, n, &arr!([s("Mosol Rei said something about a legend?"), s("Will you pack your things now?")])).await;
                    if opt7 == 0 {
                        self.trufitis_chat(player, n, JunglePotionTrufitus::SOMETHING_ABOUT_A_LEGEND).await;
                    } else if opt7 == 1 {
                        Functions::npcsay(player, n, &arr!([s("I will wait and see what will happen."), s("Maybe she does not have the power to strike too far from her resting place?"), s("But there are many things that I need to do now")])).await;
                        let opt9: i32 = Functions::multi_3(player, n, &arr!([s("Is her resting place important?"), s("Oh, ok!")])).await;
                        if opt9 == 0 {
                            self.trufitis_chat(player, n, JunglePotionTrufitus::RESTING_PLACE).await;
                        } else if opt9 == 1 {
                            self.trufitis_chat(player, n, JunglePotionTrufitus::OH_OK).await;
                        }
                    }
                }
                JunglePotionTrufitus::THANKS_FOR_THE_INFORMATION => {
                    Functions::npcsay(player, n, &arr!([s("What information?")])).await;
                    Functions::mes(&arr!([s("Trufitus looks at you blankly, then wanders off.")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, n, &arr!([s("Hmmm, well, you are welcome bwana.")])).await;
                }
                JunglePotionTrufitus::AH_ZA_RHOON => {
                    Functions::npcsay(player, n, &arr!([s("It is from an ancient language."), s("The direct translation is..."), s("'Magnificence floating on water'"), s("But my research makes me believe that the temple was built on land"), s("And most likely between large bodies of water, for example large lakes."), s("However, many people have searched for the temple, and have failed."), s("I would hate to see you waste your time on a pointless search like that.")])).await;
                    if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == 1 {
                        player.update_quest_stage(ServerConstantsQuests::SHILO_VILLAGE, 2);
                    }
                    let opt5: i32 = Functions::multi_3(player, n, &arr!([s("Thanks for the information!"), s("Do you know anything more about the temple?")])).await;
                    if opt5 == 0 {
                        self.trufitis_chat(player, n, JunglePotionTrufitus::THANKS_FOR_THE_INFORMATION).await;
                    } else if opt5 == 1 {
                        self.trufitis_chat(player, n, JunglePotionTrufitus::MORE_ABOUT_THE_TEMPLE).await;
                    }
                }
                JunglePotionTrufitus::OH_OK => {
                    Functions::npcsay(player, n, &arr!([s("Yes, it's a bit sad really, I liked that village.")])).await;
                    Functions::mes(&arr!([s("Trufitus seems deeply touched...")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, n, &arr!([s("Well, I hope you will excuse me, but I need to get back to my studies.")])).await;
                }
                JunglePotionTrufitus::WEAKNESS => {
                    Functions::npcsay(player, n, &arr!([s("I am not sure, but the legend about her certainly is long"), s("It's a pity that the temple of Ah Za Rhoon has crumbled"), s("as there my be some clues that could help us to defeat her."), s("Usually, the largest problem is locating her resting place.")])).await;
                    let opt12: i32 = Functions::multi_3(player, n, &arr!([s("Why was it called Ah Za Rhoon?"), s("Is her resting place important?")])).await;
                    if opt12 == 0 {
                        self.trufitis_chat(player, n, JunglePotionTrufitus::AH_ZA_RHOON).await;
                    } else if opt12 == 1 {
                        self.trufitis_chat(player, n, JunglePotionTrufitus::RESTING_PLACE).await;
                    }
                }
                JunglePotionTrufitus::RESTING_PLACE => {
                    Functions::npcsay(player, n, &arr!([s("Only a few people ever reported seeing a ghost like wraith"), s("It only ever appeared in the place where her bones were laid to rest"), s("Of course, she only has to get one of her minions to move the bones"), s("And she has a new land to unleash her undead plague.")])).await;
                    let opt10: i32 = Functions::multi_3(player, n, &arr!([s("What are minions?"), s("What are onions?")])).await;
                    if opt10 == 0 {
                        Functions::npcsay(player, n, &arr!([s("Minions are the fiendish undead creatures that she controls."), s("She has very few living worshippers, but they need to be dealt with at some point"), s("Usually a strong creature of some sort will be guarding her remains"), s("And of course, she is a very powerful spell caster herself "), s("Not to be tackled lightly")])).await;
                        let opt13: i32 = Functions::multi_3(player, n, &arr!([s("Thanks for the information!"), s("Does she have any weaknesses?")])).await;
                        if opt13 == 0 {
                            self.trufitis_chat(player, n, JunglePotionTrufitus::THANKS_FOR_THE_INFORMATION).await;
                        } else if opt13 == 1 {
                            self.trufitis_chat(player, n, JunglePotionTrufitus::WEAKNESS).await;
                        }
                    } else if opt10 == 1 {
                        Functions::mes(&arr!([s("Trufitus looks at you blankly")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, n, &arr!([s("Surely you mean Minions?")])).await;
                        Functions::say_3(player, n, &arr!([s("Yes of course, I mean Minions, what made you think I said Onions?")])).await;
                        Functions::mes(&arr!([s("Trufitus frowns at you but continues about...minions...")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, n, &arr!([s("Minions are the fiendish undead creatures that Rashiliyia controls."), s("She has very few living worshippers, but they need to be dealt with at some point"), s("Usually a strong creature of some sort will be guarding the bones"), s("And it is not to be tackled lightly")])).await;
                        let opt11: i32 = Functions::multi_3(player, n, &arr!([s("Thanks for the information!"), s("Does she have any weaknesses?")])).await;
                        if opt11 == 0 {
                            self.trufitis_chat(player, n, JunglePotionTrufitus::THANKS_FOR_THE_INFORMATION).await;
                        } else if opt11 == 1 {
                            self.trufitis_chat(player, n, JunglePotionTrufitus::WEAKNESS).await;
                        }
                    }
                }
                JunglePotionTrufitus::SHOW_ME_TEMPLE_ITEMS2 => {
                    self.show_me_items_dialogue(player, n, 1).await;
                }
                JunglePotionTrufitus::SHOW_ME_TEMPLE_ITEMS => {
                    self.show_me_items_dialogue(player, n, 0).await;
                }
                JunglePotionTrufitus::KEYS_AND_KIN => {
                    Functions::npcsay(player, n, &arr!([s("Hmmm, maybe it's a clue of some kind?"), s("Well, Rashiliyias only kin, Bervirius, is entombed"), s("on a small island which lies to the South West."), s("I will do some research into this as well."), s("But I think we must take this clue literally"), s("and get some item that belonged to Bervirius"), s("as it may be the only way to approach Rashiliyia.")])).await;
                    if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == 4 {
                        player.update_quest_stage(ServerConstantsQuests::SHILO_VILLAGE, 5);
                    }
                }
                _ => {}
            }
        })
    }
    pub fn show_me_items_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, path: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if path == 0 {
                Functions::npcsay(player, n, &arr!([s("Well, just let me see the item and I'll help as much as I can.")])).await;
            } else if path == 1 {
                Functions::npcsay(player, n, &arr!([s("Well, just show me the items and I'll help as much as I can.")])).await;
            }
            if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) >= 6 {
                let opt_temp: i32 = Functions::multi_3(player, n, &arr!([s("I need help with Zadimus."), s("I need help with Bervirius."), s("I need help with Rashliyia."), s("I need some help with the Temple of Ah Za Rhoon."), s("Ok, thanks!")])).await;
                if opt_temp == 0 {
                    self.trufitis_chat(player, n, JunglePotionTrufitus::HELP_WITH_BERVIRIUS).await;
                } else if opt_temp == 1 {
                    self.trufitis_chat(player, n, JunglePotionTrufitus::HELP_WITH_RASH).await;
                } else if opt_temp == 2 {
                    self.trufitis_chat(player, n, JunglePotionTrufitus::HELP_WITH_AH_ZA_RHOON_TEMPLE).await;
                } else if opt_temp == 3 {
                    Functions::npcsay(player, n, &arr!([s("You're quite welcome Bwana.")])).await;
                }
                return;
            }
            if !player.get_bank().has_item_id(ItemId::STONE_PLAQUE.id()) && !player.get_carried_items().has_catalog_id(ItemId::STONE_PLAQUE.id()) {
                Functions::npcsay(player, n, &arr!([s("Look for something that can identify the place."), s("Leave no stone unturned.")])).await;
            } else {
                Functions::npcsay(player, n, &arr!([s("We need to identify that the place you have found"), s("is indeed Ah Za Rhoon.")])).await;
            }
            if !player.get_cache().has_key(&s("obtained_shilo_info")) {
                Functions::npcsay(player, n, &arr!([s("Look for details of Rashiliyias Kin, these may be well hidden."), s("There is a legend about Rashiliyia, look for it in the temple."), s("Look for something relating to Zadimus at the temple."), s("And best of luck!")])).await;
            } else {
                Functions::npcsay(player, n, &arr!([s("Any scrolls or information about Rashiliyias Kin would be helpful"), s("Have you got any items concerning Rashiliyia?"), s("If so, please show me them."), s("There must be something relating to Zadimus at the temple"), s("Did you find anything? If so, let me see it."), s("And best of luck!")])).await;
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::TRUFITUS.id() {
                self.trufitis_chat(player, n, -1).await;
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == JunglePotionQuestObjects::Snake_Jungle_Vine || Functions::is_object(obj, JunglePotionQuestObjects::Ardrigal_Palm_Tree) || Functions::is_object(obj, JunglePotionQuestObjects::Sito_Scorched_Earth) || Functions::is_object(obj, JunglePotionQuestObjects::Volencia_Rocks);
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::is_object(obj, JunglePotionQuestObjects::Snake_Jungle_Vine) {
                if !Functions::at_quest_stage_player_questinterface_int(player, &self.up(), 1) && player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 0 {
                    player.message(&s("Yep, it looks like a vine..."));
                    return;
                }
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) >= 1 && player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) <= 6 {
                    player.message(&s("Yep, it looks like a vine..."));
                    return;
                }
                if !player.get_carried_items().has_catalog_id_2(ItemId::UNIDENTIFIED_SNAKE_WEED.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::SNAKE_WEED.id(), &Optional::of(&Some(false))) && (player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) >= 6 || !self.has_cache_key_set_true(player, &s("got_snake_weed")) && Functions::at_quest_stage_player_questinterface_int(player, &self.up(), 1)) {
                    Functions::mes(&arr!([s("Small amounts of a herb are growing near this vine")]));
                    Functions::delay_1(3).await;
                    Functions::addobject(ItemId::UNIDENTIFIED_SNAKE_WEED.id(), 1, obj.get_x(), obj.get_y(), player);
                    if Functions::at_quest_stage_player_questinterface_int(player, &self.up(), 1) {
                        player.get_cache().store(&s("got_snake_weed"), Some(true));
                    }
                } else {
                    player.message(&s("Yep, it looks like a vine..."));
                }
            } else if Functions::is_object(obj, JunglePotionQuestObjects::Ardrigal_Palm_Tree) {
                if player.get_quest_stage_questinterface(&self.up()) < 1 && player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 0 {
                    player.message(&s("You find nothing of interest this time, sorry!"));
                    return;
                }
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) >= 1 && player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) <= 6 {
                    player.message(&s("You find nothing of interest this time, sorry!"));
                    return;
                }
                if !player.get_carried_items().has_catalog_id_2(ItemId::UNIDENTIFIED_ARDRIGAL.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::ARDRIGAL.id(), &Optional::of(&Some(false))) && (player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) >= 6 || !self.has_cache_key_set_true(player, &s("got_ardigal")) && Functions::at_quest_stage_player_questinterface_int(player, &self.up(), 2)) {
                    Functions::mes(&arr!([s("You find a herb plant growing at the base of the palm")]));
                    Functions::delay_1(3).await;
                    Functions::addobject(ItemId::UNIDENTIFIED_ARDRIGAL.id(), 1, obj.get_x(), obj.get_y(), player);
                    if Functions::at_quest_stage_player_questinterface_int(player, &self.up(), 2) {
                        player.get_cache().store(&s("got_ardigal"), Some(true));
                    }
                } else {
                    player.message(&s("You find nothing of interest this time, sorry!"));
                }
            } else if Functions::is_object(obj, JunglePotionQuestObjects::Sito_Scorched_Earth) {
                if !player.get_carried_items().has_catalog_id_2(ItemId::UNIDENTIFIED_SITO_FOIL.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::SITO_FOIL.id(), &Optional::of(&Some(false))) && !self.has_cache_key_set_true(player, &s("got_sito_foil")) && Functions::at_quest_stage_player_questinterface_int(player, &self.up(), 3) {
                    Functions::mes(&arr!([s("A small herb plant is growing in the scorched soil.")]));
                    Functions::delay_1(3).await;
                    Functions::addobject(ItemId::UNIDENTIFIED_SITO_FOIL.id(), 1, obj.get_x(), obj.get_y(), player);
                    player.get_cache().store(&s("got_sito_foil"), Some(true));
                } else {
                    player.message(&s("You just find scorched earth."));
                }
            } else if Functions::is_object(obj, JunglePotionQuestObjects::Volencia_Rocks) {
                if !player.get_carried_items().has_catalog_id_2(ItemId::UNIDENTIFIED_VOLENCIA_MOSS.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::VOLENCIA_MOSS.id(), &Optional::of(&Some(false))) && !self.has_cache_key_set_true(player, &s("got_volencia_moss")) && Functions::at_quest_stage_player_questinterface_int(player, &self.up(), 4) {
                    Functions::mes(&arr!([s("Small amounts of herb moss are growing at the base of this rock")]));
                    Functions::delay_1(3).await;
                    Functions::addobject(ItemId::UNIDENTIFIED_VOLENCIA_MOSS.id(), 1, obj.get_x(), obj.get_y(), player);
                    player.get_cache().store(&s("got_volencia_moss"), Some(true));
                } else {
                    player.message(&s("You find nothing of interest."));
                }
            }
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return obj.get_id() == JunglePotionQuestObjects::Rogues_Purse_Wall;
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::is_object(obj, JunglePotionQuestObjects::Rogues_Purse_Wall) {
                if !player.get_carried_items().has_catalog_id_2(ItemId::UNIDENTIFIED_ROGUES_PURSE.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::ROGUES_PURSE.id(), &Optional::of(&Some(false))) && !self.has_cache_key_set_true(player, &s("got_rogues_purse")) && Functions::at_quest_stage_player_questinterface_int(player, &self.up(), 5) {
                    Functions::mes(&arr!([s("Small amounts of herb fungus are growing at the base of this cavern wall")]));
                    Functions::delay_1(3).await;
                    Functions::addobject(ItemId::UNIDENTIFIED_ROGUES_PURSE.id(), 1, player.get_x(), player.get_y(), player);
                    player.get_cache().store(&s("got_rogues_purse"), Some(true));
                } else {
                    player.message(&s("You find nothing of interest."));
                }
            }
        })
    }
    pub fn has_cache_key_set_true(&self, player: &Player, key: &Str) -> bool {
        return player.get_cache().has_key(key) && player.get_cache().get_boolean(key).unwrap();
    }
}

class! {
    pub JunglePotionTrufitus(JunglePotionTrufitusFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.Jungle_Potion$Trufitus" [] {
        outer: JunglePotion,
    }
    methods {
    }
}

impl JunglePotionTrufitus {
    pub const WHAT_DO_YOU_KNOW_ABOUT_MOSEL_REI: i32 = 0;
    pub const WHAT_DO_YOU_KNOW_ABOUT_RASHILIYIA: i32 = 1;
    pub const SOMETHING_ABOUT_A_LEGEND: i32 = 2;
    pub const MORE_ABOUT_THE_TEMPLE: i32 = 3;
    pub const EVACUATE_ISLAND: i32 = 4;
    pub const THANKS_FOR_THE_INFORMATION: i32 = 5;
    pub const AH_ZA_RHOON: i32 = 6;
    pub const RESTING_PLACE: i32 = 7;
    pub const OH_OK: i32 = 8;
    pub const WEAKNESS: i32 = 9;
    pub const SHOW_ME_TEMPLE_ITEMS: i32 = 10;
    pub const SHOW_ME_TEMPLE_ITEMS2: i32 = 11;
    pub const KEYS_AND_KIN: i32 = 12;
    pub const ACTUALLY_NEED_HELP_WITH_SOMETHING_ELSE: i32 = 13;
    pub const HELP_WITH_RASH: i32 = 14;
    pub const HELP_WITH_ZADIMUS: i32 = 15;
    pub const HELP_WITH_BERVIRIUS: i32 = 16;
    pub const HELP_WITH_AH_ZA_RHOON_TEMPLE: i32 = 17;
    pub const DIDNT_FIND_ANYTHING_IN_THE_TOMB: i32 = 18;
    pub const DROPED_RASHILIYIA: i32 = 19;
    pub const FOUND_NOTHING: i32 = 20;
    pub fn new(outer: &JunglePotion) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}

class! {
    pub JunglePotionQuestObjects(JunglePotionQuestObjectsFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.Jungle_Potion$QuestObjects" [] {
        outer: JunglePotion,
    }
    methods {
    }
}

impl JunglePotionQuestObjects {
    pub const Snake_Jungle_Vine: i32 = 564;
    pub const Ardrigal_Palm_Tree: i32 = 553;
    pub const Sito_Scorched_Earth: i32 = 554;
    pub const Volencia_Rocks: i32 = 555;
    pub const Rogues_Purse_Wall: i32 = 151;
    pub fn new(outer: &JunglePotion) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
