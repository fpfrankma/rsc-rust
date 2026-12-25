// Translated from com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.LegendsQuestGujuo by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LegendsQuestGujuo(LegendsQuestGujuoFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.LegendsQuestGujuo" [TalkNpcTrigger, UseNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LegendsQuestGujuo::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| LegendsQuestGujuo::of(this).on_talk_npc(player, n);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, npc, item| LegendsQuestGujuo::of(this).on_use_npc(player, npc, item);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| LegendsQuestGujuo::of(this).block_use_npc(player, npc, item);
    }
}

impl LegendsQuestGujuo {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn gujuo_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::GUJUO.id() {
                if c_id == -1 {
                    match player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) {
                        1 => {
                            Functions::npcsay(player, n, &arr!([s("Grettings Bwana..."), s("Why do you make such strange sounds and disturb the peace of the jungle?")])).await;
                            let menu: i32 = Functions::multi_3(player, n, &arr!([s("I was hoping to attract the attention of a native."), s("Sorry, it was a mistake?")])).await;
                            if menu == 0 {
                                Functions::npcsay(player, n, &arr!([s("Well, it had the desired effect..."), s("I am Gujuo, proud member of the Kharazi tribe."), s("What did you want to talk about Bwana ?")])).await;
                                let opt4: i32 = Functions::multi_3(player, n, &arr!([s("I want to develop friendly relations with your people."), s("Sorry, it was a mistake?")])).await;
                                if opt4 == 0 {
                                    self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_WANT_TO_DEVELOP_FRIENDLY_RELATIONS).await;
                                } else if opt4 == 1 {
                                    self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::SORRY_IT_WAS_A_MISTAKE).await;
                                }
                            } else if menu == 1 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::SORRY_IT_WAS_A_MISTAKE).await;
                            }
                        }
                        2 => {
                            Functions::npcsay(player, n, &arr!([s("How goes your quest to release Ungadulu Bwana?")])).await;
                            let menu_cave: i32 = Functions::multi_3(player, n, &arr!([s("I've found the caves, but I don't know what to do."), s("Ok thanks for your help.")])).await;
                            if menu_cave == 0 {
                                Functions::npcsay(player, n, &arr!([s("Search the caves and try to talk to Ungadulu, there may be some"), s("clues to be had by searching all the items in the cave...")])).await;
                                self.gujuo_bye(player, n).await;
                            } else if menu_cave == 1 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                            }
                        }
                        3 => {
                            if player.get_carried_items().has_catalog_id_2(ItemId::GOLDEN_BOWL.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::GOLDEN_BOWL_WITH_PURE_WATER.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::GOLDEN_BOWL_WITH_PLAIN_WATER.id(), &Optional::of(&Some(false))) {
                                Functions::npcsay(player, n, &arr!([s("Greetings Bwana."), s("Ah I see you have the golden bowl !"), s("Would like me to show you how to bless it?")])).await;
                                let bowl: i32 = Functions::multi(player, &arr!([s("Yes, I'd like you to bless my gold bowl."), s("No thanks, I need help with something else.")])).await;
                                if bowl == 0 {
                                    self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::BLESS_THE_BOWL).await;
                                } else if bowl == 1 {
                                    self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::HOW_GOES_YOUR_QUEST_TO_RELEASE_UNGADULU).await;
                                }
                            } else if player.get_carried_items().has_catalog_id_2(ItemId::BLESSED_GOLDEN_BOWL.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::BLESSED_GOLDEN_BOWL_WITH_PURE_WATER.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::BLESSED_GOLDEN_BOWL_WITH_PLAIN_WATER.id(), &Optional::of(&Some(false))) {
                                Functions::npcsay(player, n, &arr!([s("How goes your quest to release Ungadulu Bwana?")])).await;
                                let releaseopt: i32 = Functions::multi_3(player, n, &arr!([s("Ungadulu looks strange."), s("I need to douse some flames with pure water."), s("I'm not sure what to do?"), s("Can you help me?")])).await;
                                if releaseopt == 0 {
                                    self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::UNGADULU_LOOKS_STRANGE).await;
                                } else if releaseopt == 1 {
                                    self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_NEED_TO_DOUSE_SOME_FLAMES_WITH_PURE_WATER).await;
                                } else if releaseopt == 2 {
                                    self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::IM_NOT_SURE_WHAT_TO_DO).await;
                                } else if releaseopt == 3 {
                                    self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::CAN_YOU_HELP_ME).await;
                                }
                            } else {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::HOW_GOES_YOUR_QUEST_TO_RELEASE_UNGADULU).await;
                            }
                        }
                        4 => {
                            Functions::npcsay(player, n, &arr!([s("How goes your Quest to release Ungadulu?")])).await;
                            let opt16: i32 = Functions::multi_3(player, n, &arr!([s("Ungadulu is free, he was possesed by a demon and I killed it."), s("I have the Yommi tree seeds."), s("What do I do now?")])).await;
                            if opt16 == 0 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::UNGADULU_IS_FREE).await;
                            } else if opt16 == 1 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_HAVE_THE_YOMMI_TREE_SEEDS).await;
                            } else if opt16 == 2 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHAT_DO_I_DO_NOW).await;
                            }
                        }
                        5 => {
                            Functions::npcsay(player, n, &arr!([s("Congratulations on releasing Ungadulu! My people are very pleased..."), s("How goes the growing of the Yommi tree?")])).await;
                            let new_menu1: i32 = Functions::multi_3(player, n, &arr!([s("I have germinated the Yommi tree seeds."), s("Where is the fertile soil."), s("Ok thanks for your help.")])).await;
                            if new_menu1 == 0 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_HAVE_GERMINATED_THE_YOMMI_TREE_SEEDS).await;
                            } else if new_menu1 == 1 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_IS_THE_FETILE_SOIL).await;
                            } else if new_menu1 == 2 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                            }
                        }
                        6 => {
                            Functions::npcsay(player, n, &arr!([s("I have visited Ungadulu in the caves, he is hard at work studying."), s("He looks well!"), s("Have you grown the Yommi tree yet?")])).await;
                            let opt20: i32 = Functions::multi_4(player, n, false, &arr!([s("The water pool has dried up and I need more water."), s("The Yommi tree died")])).await;
                            if opt20 == 0 {
                                Functions::say_3(player, n, &arr!([s("The water pool has dried up and I need more pure water.")])).await;
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::THE_WATER_POOL_HAS_DRIED_UP_AND_I_NEED_MORE_WATER).await;
                            } else if opt20 == 1 {
                                Functions::say_3(player, n, &arr!([s("The Yommi tree died")])).await;
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::THE_YOMMI_TREE_DIED).await;
                            }
                        }
                        7 => {
                            Functions::npcsay(player, n, &arr!([s("I have visited Ungadulu in the caves, he is hard at work studying.."), s("He looks well!"), s("How is your quest Bwana ?")])).await;
                            if player.get_cache().has_key(&s("cavernous_opening")) {
                                let opt25a: i32 = Functions::multi_3(player, n, &arr!([s("I have found a way into the caves !"), s("Where is the source of the spring of pure water ?"), s("I searched the catacombs thoroughly but found nothing else."), s("If I went in search of the source, could you help me?"), s("Ok thanks for your help.")])).await;
                                if opt25a == 0 {
                                    self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_CAN_I_GET_MORE_WATER_FOR_THE_YOMMI_TREE).await;
                                } else if opt25a == 1 {
                                    self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_IS_THE_SOURCE_OF_THE_SPRING_OF_PURE_WATER2).await;
                                } else if opt25a == 2 {
                                    self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_SEARCHED_THE_CATACOMBS_THOROUGHLY_BUT_FOUND_NADA_NIET).await;
                                } else if opt25a == 3 {
                                    self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::IF_I_WENT_IN_SEARCH_OF_THE_SOURCE_COULD_U_HELP_ME).await;
                                } else if opt25a == 4 {
                                    self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                                }
                            } else {
                                let opt25: i32 = Functions::multi_3(player, n, &arr!([s("Where can I get more water for the Yommi tree?"), s("Where is the source of the spring of pure water ?"), s("I searched the catacombs thoroughly but found nothing else."), s("If I went in search of the source, could you help me?"), s("Ok thanks for your help.")])).await;
                                if opt25 == 0 {
                                    self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_CAN_I_GET_MORE_WATER_FOR_THE_YOMMI_TREE).await;
                                } else if opt25 == 1 {
                                    self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_IS_THE_SOURCE_OF_THE_SPRING_OF_PURE_WATER2).await;
                                } else if opt25 == 2 {
                                    self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_SEARCHED_THE_CATACOMBS_THOROUGHLY_BUT_FOUND_NADA_NIET).await;
                                } else if opt25 == 3 {
                                    self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::IF_I_WENT_IN_SEARCH_OF_THE_SOURCE_COULD_U_HELP_ME).await;
                                } else if opt25 == 4 {
                                    self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                                }
                            }
                        }
                        8 | 9 => {
                            Functions::npcsay(player, n, &arr!([s("Hello Bwana, I am very pleased to see you again."), s("Things seem much happier now in the Kharazi Jungle."), s("I suspect that it is down to your good doings !")])).await;
                            let a_menu: i32 = Functions::multi_3(player, n, &arr!([s("I found the source of the spring and I got the water."), s("I killed the demon again."), s("How do I make the totem pole?"), s("Ok thanks for your help.")])).await;
                            if a_menu == 0 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_FOUND_THE_SOURCE_OF_THE_SPRING_AND_I_GOT_THE_WATER).await;
                            } else if a_menu == 1 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_KILLED_THE_DEMON_AGAIN).await;
                            } else if a_menu == 2 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::HOW_DO_I_MAKE_THE_TOTEM_POLE).await;
                            } else if a_menu == 3 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                            }
                        }
                        10 | 11 | -1 => {
                            if !player.get_cache().has_key(&s("rewarded_totem")) && player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) >= 10 {
                                n.reset_path();
                                Functions::delay().await;
                                Functions::npc_walk_from_player(player, n);
                                Functions::npcsay(player, n, &arr!([s("Greetins Bwana,"), s("We witnessed your fight with the Demon from some distance away."), s("My people are so pleased with your heroic efforts."), s("Your strength and ability as a warrior are Legendary.")])).await;
                                Functions::mes_2(n, &arr!([s("Gujuo offers you an awe inspiring jungle crafted Totem Pole.")]));
                                Functions::delay_1(2).await;
                                Functions::give(player, ItemId::GILDED_TOTEM_POLE.id(), 1);
                                player.get_cache().store(&s("rewarded_totem"), Some(true));
                                Functions::npcsay(player, n, &arr!([s("Please accept this as a token of our appreciation."), s("Please, now consider yourself a friend of my people."), s("And visit us anytime.")])).await;
                                if player.get_carried_items().has_catalog_id_2(ItemId::GERMINATED_YOMMI_TREE_SEED.id(), &Optional::of(&Some(false))) {
                                    player.get_carried_items().remove(&Item::new_int_int(ItemId::GERMINATED_YOMMI_TREE_SEED.id(), player.get_carried_items().get_inventory().count_id(ItemId::GERMINATED_YOMMI_TREE_SEED.id())));
                                    Functions::npcsay(player, n, &arr!([s("I'll take those Germinated Yommi tree seeds to Ungadulu,"), s("I'm sure he'll apreciate them.")])).await;
                                }
                                self.gujuo_bye(player, n).await;
                                return;
                            }
                            Functions::npcsay(player, n, &arr!([s("Good day Bwana.")])).await;
                            Functions::npcsay(player, n, &arr!([if DataConversions::get_random().next_boolean() { s("The Kharazi jungle is especially beautifull today isn't it?") } else { s("The jungle is especially beatifull today isn't it?") }])).await;
                            Functions::npcsay(player, n, &arr!([s("My village people pass on their thanks to you.")])).await;
                            let mut menu_opts: Array<Str> = null();
                            if player.get_carried_items().has_catalog_id_2(ItemId::GILDED_TOTEM_POLE.id(), &Optional::of(&Some(false))) || player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == -1 {
                                menu_opts = arr!([s("Do you have any news?"), s("Where are all your people."), s("Ok thanks for your help.")]);
                            } else {
                                menu_opts = arr!([s("Do you have any news?"), s("Where are all your people."), s("I've lost the tribal gift you gave me."), s("Ok thanks for your help.")]);
                            }
                            let last: i32 = Functions::multi_3(player, n, &menu_opts).await;
                            if last == 0 {
                                Functions::npcsay(player, n, &arr!([s("Just that everything is fine in the jungle with us."), s("And that we are gratefull to you for your help.")])).await;
                            } else if last == 1 {
                                Functions::npcsay(player, n, &arr!([s("My people are all happy living in the jungle."), s("They are still afraid of strangers and will not approach"), s("But they are around, none the less."), s("Your story has been woven into the fabric of our society."), s("And we all sing your many praises Bwana.")])).await;
                            } else if last == 2 || last == 3 {
                                if last == 2 && !player.get_carried_items().has_catalog_id_2(ItemId::GILDED_TOTEM_POLE.id(), &Optional::of(&Some(false))) && menu_opts.len() == 4 {
                                    Functions::npcsay(player, n, &arr!([s("Well, that wasn't very nice of you."), s("It took us a long time to make that Totem pole."), s("Luckily, I made another one at the same time.")])).await;
                                    player.message(&s("Gujuo hands over another totem pole."));
                                    Functions::give(player, ItemId::GILDED_TOTEM_POLE.id(), 1);
                                } else {
                                    self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                                }
                            }
                        }
                        _ => {}
                    }
                }
                match c_id {
                    LegendsQuestGujuoGujuo::WHO_IS_VIYELDI => {
                        Functions::mes_2(n, &arr!([s("Gujuo scratches his head for a moment.")]));
                        Functions::delay_1(2).await;
                        Functions::npcsay(player, n, &arr!([s("Well, I have heard that name before, perhaps from the eldars.")])).await;
                        Functions::mes_2(n, &arr!([s("Gujuo suddenly has an inspiration.")]));
                        Functions::delay_1(2).await;
                        Functions::npcsay(player, n, &arr!([s("Ah, yes, I think that is the name of the wizard who first"), s("went in search of the source."), s("Be wary of him Bwana, he may try to trick you.")])).await;
                        let viymenu: i32 = Functions::multi_3(player, n, &arr!([s("I have found a way into the caves !"), s("Do you know anything more about the caves?"), s("Where is the source of the spring of pure water ?"), s("Ok thanks for your help.")])).await;
                        if viymenu == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_FOUND_WAY_INTO_CAVES).await;
                        } else if viymenu == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::DO_YOU_KNOW_MORE_ABOUT_CAVES).await;
                        } else if viymenu == 2 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_IS_THE_SOURCE_OF_THE_SPRING_OF_PURE_WATER2).await;
                        } else if viymenu == 3 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::DO_YOU_KNOW_MORE_ABOUT_CAVES => {
                        Functions::npcsay(player, n, &arr!([s("I am sorry to say that I don't Bwana."), s("You will need to explore that area,"), s("but use your wits, and you may be lucky.")])).await;
                        let submenu: i32 = Functions::multi_3(player, n, &arr!([s("I have found a way into the caves !"), s("Who is Viyeldi?"), s("Where is the source of the spring of pure water ?"), s("Ok thanks for your help.")])).await;
                        if submenu == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_FOUND_WAY_INTO_CAVES).await;
                        } else if submenu == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHO_IS_VIYELDI).await;
                        } else if submenu == 2 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_IS_THE_SOURCE_OF_THE_SPRING_OF_PURE_WATER2).await;
                        } else if submenu == 3 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::I_FOUND_WAY_INTO_CAVES => {
                        Functions::npcsay(player, n, &arr!([s("That's great Bwana, good luck with your quest..."), s("and take care!")])).await;
                        let aa_menu: i32 = Functions::multi_3(player, n, &arr!([s("Do you know anything more about the caves?"), s("Who is Viyeldi?"), s("Where is the source of the spring of pure water ?"), s("Ok thanks for your help.")])).await;
                        if aa_menu == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::DO_YOU_KNOW_MORE_ABOUT_CAVES).await;
                        } else if aa_menu == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHO_IS_VIYELDI).await;
                        } else if aa_menu == 2 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_IS_THE_SOURCE_OF_THE_SPRING_OF_PURE_WATER2).await;
                        } else if aa_menu == 3 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::I_FOUND_THE_SOURCE_OF_THE_SPRING_AND_I_GOT_THE_WATER => {
                        Functions::npcsay(player, n, &arr!([s("Great Bwana, you are truly a brave warrior."), s("Now you can try to grow the Yommi tree in earnest and make the totem pole.")])).await;
                        let b_menu: i32 = Functions::multi_3(player, n, &arr!([s("I found the source of the spring and I got the water."), s("I killed the demon again."), s("How do I make the totem pole?"), s("Ok thanks for your help.")])).await;
                        if b_menu == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_FOUND_THE_SOURCE_OF_THE_SPRING_AND_I_GOT_THE_WATER).await;
                        } else if b_menu == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_KILLED_THE_DEMON_AGAIN).await;
                        } else if b_menu == 2 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::HOW_DO_I_MAKE_THE_TOTEM_POLE).await;
                        } else if b_menu == 3 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::I_KILLED_THE_DEMON_AGAIN => {
                        Functions::npcsay(player, n, &arr!([s("You are indeed very brave Bwana,"), s("We have  noticed a difference in the Kharazi jungle,"), s("The tree's seem to sing again."), s("And we have you to thank for it.")])).await;
                        let c_menu: i32 = Functions::multi_3(player, n, &arr!([s("I found the source of the spring and I got the water."), s("I killed the demon again."), s("How do I make the totem pole?"), s("Ok thanks for your help.")])).await;
                        if c_menu == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_FOUND_THE_SOURCE_OF_THE_SPRING_AND_I_GOT_THE_WATER).await;
                        } else if c_menu == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_KILLED_THE_DEMON_AGAIN).await;
                        } else if c_menu == 2 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::HOW_DO_I_MAKE_THE_TOTEM_POLE).await;
                        } else if c_menu == 3 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::HOW_DO_I_MAKE_THE_TOTEM_POLE => {
                        Functions::npcsay(player, n, &arr!([s("You will need to grow the Yommi tree to full height."), s("And then, before it rots. you must chop it down."), s("Once you have felled the tree, you need to trim the branches."), s("And finally, you need to craft the totem pole out of the trunk."), s("You'll need a very sharp, very tough axe to do all this."), s("But once you have completed the totem pole."), s("You will need to use it to replace a totem pole that already exists."), s("As they're all placed on sacred areas to my people.")])).await;
                        let a_menu: i32 = Functions::multi_3(player, n, &arr!([s("I found the source of the spring and I got the water."), s("I killed the demon again."), s("How do I make the totem pole?"), s("Ok thanks for your help.")])).await;
                        if a_menu == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_FOUND_THE_SOURCE_OF_THE_SPRING_AND_I_GOT_THE_WATER).await;
                        } else if a_menu == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_KILLED_THE_DEMON_AGAIN).await;
                        } else if a_menu == 2 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::HOW_DO_I_MAKE_THE_TOTEM_POLE).await;
                        } else if a_menu == 3 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::WILL_I_NEED_THIS_POTION_I_FEEL_BRAVE_AS_I_AM => {
                        Functions::npcsay(player, n, &arr!([s("I would urge you to take it, Bwana, ")])).await;
                        if player.get_cache().has_key(&s("gujuo_potion")) {
                            Functions::npcsay(player, n, &arr!([s("I have heard that the caves are protected by supernatural ")])).await;
                        } else {
                            Functions::npcsay(player, n, &arr!([s("I have heard that the caves are protected by a supernatural ")])).await;
                        }
                        Functions::npcsay(player, n, &arr!([s("fear that renders even the bravest man to a trembling wreck."), s("You will need all your wits about you when dealing with"), s("the terrors that exist down there. ")])).await;
                        if !player.get_cache().has_key(&s("gujuo_potion")) {
                            player.get_cache().store(&s("gujuo_potion"), Some(true));
                        }
                        let opt33: i32 = Functions::multi_3(player, n, &arr!([s("Where can I find Snake weed?"), s("Where is the source of the spring of pure water ?"), s("Where can I find ardrigal."), s("Ok thanks for your help.")])).await;
                        if opt33 == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_CAN_I_FIND_SNAKE_WEED).await;
                        } else if opt33 == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_IS_THE_SOURCE_OF_THE_SPRING_OF_PURE_WATER2).await;
                        } else if opt33 == 2 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_CAN_I_FIND_ARDRIGAL).await;
                        } else if opt33 == 3 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::WHERE_CAN_I_FIND_ARDRIGAL => {
                        let mut opt32: i32 = 0;
                        Functions::npcsay(player, n, &arr!([s("Ardrigal is often found growing near to large groups of palms."), s("Such a collection exists in the North. If you head east out of"), s("Tai Bwo Wannai village you should come across them."), s("The herb grows in the shade of the palm so check carefully.")])).await;
                        if player.get_cache().has_key(&s("gujuo_potion")) {
                            opt32 = Functions::multi_3(player, n, &arr!([s("Where can I find Snake weed ?"), s("Where is the source of the spring of pure water ?"), s("If I went, could you help me ?"), s("Will I need this potion? I feel brave enough as I am."), s("Ok thanks for your help.")])).await;
                            if opt32 == 0 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_CAN_I_FIND_SNAKE_WEED).await;
                            } else if opt32 == 1 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_IS_THE_SOURCE_OF_THE_SPRING_OF_PURE_WATER2).await;
                            } else if opt32 == 2 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::IF_I_WENT_IN_SEARCH_OF_THE_SOURCE_COULD_U_HELP_ME).await;
                            } else if opt32 == 3 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WILL_I_NEED_THIS_POTION_I_FEEL_BRAVE_AS_I_AM).await;
                            } else if opt32 == 4 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                            }
                        } else {
                            opt32 = Functions::multi_4(player, n, false, &arr!([s("Where is the source of the spring of pure water ?"), s("Where can I find Snake weed?"), s("If I went in search of the source, could you help me?"), s("Ok thanks for your help.")])).await;
                            if opt32 == 0 {
                                Functions::say_3(player, n, &arr!([s("Where is the source of the spring of pure water ?")])).await;
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_IS_THE_SOURCE_OF_THE_SPRING_OF_PURE_WATER2).await;
                            } else if opt32 == 1 {
                                Functions::say_3(player, n, &arr!([s("Where can I find Snake weed ?")])).await;
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_CAN_I_FIND_SNAKE_WEED).await;
                            } else if opt32 == 2 {
                                Functions::say_3(player, n, &arr!([s("If I went in search of the source, could you help me?")])).await;
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::IF_I_WENT_IN_SEARCH_OF_THE_SOURCE_COULD_U_HELP_ME).await;
                            } else if opt32 == 3 {
                                Functions::say_3(player, n, &arr!([s("Ok thanks for your help.")])).await;
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                            }
                        }
                    }
                    LegendsQuestGujuoGujuo::WHERE_CAN_I_FIND_SNAKE_WEED => {
                        let mut opt31: i32 = 0;
                        if player.get_cache().has_key(&s("gujuo_potion")) {
                            Functions::npcsay(player, n, &arr!([s("Snake weed is usually found by swampy marshy areas."), s("It is not very common and it may be quite difficult to find."), s("There is some marsh to the south of Tai Bwo Wannai village,"), s("The herb grows near Jungle Vines, so check all around very carefully.")])).await;
                            opt31 = Functions::multi_3(player, n, &arr!([s("Where can I find ardrigal."), s("Where is the source of the spring of pure water ?"), s("If I went, could you help me ?"), s("Will I need this potion? I feel brave enough as I am."), s("Ok thanks for your help.")])).await;
                            if opt31 == 0 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_CAN_I_FIND_ARDRIGAL).await;
                            } else if opt31 == 1 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_IS_THE_SOURCE_OF_THE_SPRING_OF_PURE_WATER2).await;
                            } else if opt31 == 2 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::IF_I_WENT_IN_SEARCH_OF_THE_SOURCE_COULD_U_HELP_ME).await;
                            } else if opt31 == 3 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WILL_I_NEED_THIS_POTION_I_FEEL_BRAVE_AS_I_AM).await;
                            } else if opt31 == 4 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                            }
                        } else {
                            Functions::npcsay(player, n, &arr!([s("Snake weed is usually found in swampy marshy areas."), s("It is not very common and it may be quite difficult to find."), s("There is some marsh to the South of Tai Bwo Wannai village."), s("Near to where the river becomes the sea."), s("The herb grows near Jungle Vines, so check all around very carefully.")])).await;
                            opt31 = Functions::multi_3(player, n, &arr!([s("Where is the source of the spring of pure water ?"), s("Where can I find ardrigal."), s("If I went in search of the source, could you help me?"), s("Ok thanks for your help.")])).await;
                            if opt31 == 0 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_IS_THE_SOURCE_OF_THE_SPRING_OF_PURE_WATER2).await;
                            } else if opt31 == 1 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_CAN_I_FIND_ARDRIGAL).await;
                            } else if opt31 == 2 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::IF_I_WENT_IN_SEARCH_OF_THE_SOURCE_COULD_U_HELP_ME).await;
                            } else if opt31 == 3 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                            }
                        }
                    }
                    LegendsQuestGujuoGujuo::I_SEARCHED_THE_CATACOMBS_THOROUGHLY_BUT_FOUND_NADA_NIET => {
                        Functions::npcsay(player, n, &arr!([s("Perhaps the location has been hidden or buried under a rubble?"), s("These stories were told to me as a child by the village elders."), s("They were probably meant to frighten us away from the caves."), s("It could all just be a myth !"), s("You should perhaps talk to Ungadulu, he may know something ?"), s("Perhaps there is another way to get to the source of the stream?"), s("But I am not sure where it is...")])).await;
                        let options: List<Str> = List::<Str>::new();
                        options.add(&s("Where is the source of the spring of pure water ?"));
                        if player.get_cache().has_key(&s("gujuo_potion")) {
                            options.add(&s("If I went in search of the source, could you help me?"));
                        } else {
                            options.add(&s("If I went, could you help me?"));
                        }
                        options.add(&s("Ok thanks for your help."));
                        let final_options: Array<Str> = Array::<Str>::new(options.size());
                        let opt30: i32 = Functions::multi_4(player, n, false, &options.to_array_in(&final_options)).await;
                        if opt30 == 0 {
                            Functions::say_3(player, n, &arr!([s("Where is the source of the spring of pure water ?")])).await;
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_IS_THE_SOURCE_OF_THE_SPRING_OF_PURE_WATER2).await;
                        } else if opt30 == 1 {
                            Functions::say_3(player, n, &arr!([s("If I went, could you help me?")])).await;
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::IF_I_WENT_IN_SEARCH_OF_THE_SOURCE_COULD_U_HELP_ME).await;
                        } else if opt30 == 2 {
                            Functions::say_3(player, n, &arr!([s("Ok thanks for your help.")])).await;
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::IF_I_WENT_IN_SEARCH_OF_THE_SOURCE_COULD_U_HELP_ME => {
                        Functions::npcsay(player, n, &arr!([s("Well, if you are sure you want to go."), s("I will assist as much as I can."), s("You will need the bravery of the Jungle lion,"), s("if you are to go into that forbidden place."), s("I can give you the recipe for a potion to help with that.")])).await;
                        if player.get_cache().has_key(&s("gujuo_potion")) {
                            Functions::npcsay(player, n, &arr!([s("You will need to find two herbs, Snake weed and ardrigal."), s("Add them both to a vial of water,"), s("and you will walk with the bravery of the lion.")])).await;
                        } else {
                            Functions::npcsay(player, n, &arr!([s("You will need to find two herbs, Snake weed and Ardrigal."), s("Add them both to a vial of water,"), s("and you will walk with the bravery of the Kharazi lion.")])).await;
                        }
                        let opt29: i32 = Functions::multi_4(player, n, false, &arr!([s("Where can I find Snake weed?"), s("Where is the source of the spring of pure water ?"), s("Where can I find ardrigal."), s("Will I need this potion? I feel brave enough as I am."), s("Ok thanks for your help.")])).await;
                        if opt29 == 0 {
                            Functions::say_3(player, n, &arr!([s("Where can I find Snake weed ?")])).await;
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_CAN_I_FIND_SNAKE_WEED).await;
                        } else if opt29 == 1 {
                            Functions::say_3(player, n, &arr!([s("Where is the source of the spring of pure water ?")])).await;
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_IS_THE_SOURCE_OF_THE_SPRING_OF_PURE_WATER2).await;
                        } else if opt29 == 2 {
                            Functions::say_3(player, n, &arr!([s("Where can I find ardrigal.")])).await;
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_CAN_I_FIND_ARDRIGAL).await;
                        } else if opt29 == 3 {
                            Functions::say_3(player, n, &arr!([s("Will I need this potion? I feel brave enough as I am.")])).await;
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WILL_I_NEED_THIS_POTION_I_FEEL_BRAVE_AS_I_AM).await;
                        } else if opt29 == 4 {
                            Functions::say_3(player, n, &arr!([s("Ok thanks for your help.")])).await;
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::OK_I_WONT_GO => {
                        Functions::npcsay(player, n, &arr!([s("I understand Bwana,"), s("It would be a waste of a perfectly good life."), s("We will try to defeat the evil spirits in other ways ?"), s("But I am not sure how we will do that.")])).await;
                        let opt_not_go: i32 = Functions::multi_3(player, n, &arr!([s("If I went, could you help me?"), s("Ok thanks for your help.")])).await;
                        if opt_not_go == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::IF_I_WENT_IN_SEARCH_OF_THE_SOURCE_COULD_U_HELP_ME).await;
                        } else if opt_not_go == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::WHERE_CAN_I_GET_MORE_WATER_FOR_THE_YOMMI_TREE => {
                        Functions::npcsay(player, n, &arr!([s("If the pool of sacred water has dried up,"), s("there may be a way to get to the source of the spring."), s("But it is said to be very, very dangerous.")])).await;
                        let opt27: i32 = Functions::multi_3(player, n, &arr!([s("Where is the source of the spring of pure water ?"), s("If I went in search of the source, could you help me?"), s("Ok thanks for your help.")])).await;
                        if opt27 == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_IS_THE_SOURCE_OF_THE_SPRING_OF_PURE_WATER2).await;
                        } else if opt27 == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::IF_I_WENT_IN_SEARCH_OF_THE_SOURCE_COULD_U_HELP_ME).await;
                        } else if opt27 == 2 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::THE_WATER_POOL_HAS_DRIED_UP_AND_I_NEED_MORE_WATER => {
                        Functions::npcsay(player, n, &arr!([s("This is indeed a bad omen Bwana, that pool is sacred to us..."), s("I have seen it and it is full of filth, it is not natural..."), s("I suspect that some evil is at work here.")])).await;
                        let opt24: i32 = Functions::multi_3(player, n, &arr!([s("Does the Yommi tree have to have pure water?"), s("Where is the source of the spring of pure water ?")])).await;
                        if opt24 == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::DOES_THE_YOMMI_TREE_HAVE_TO_HAVE_PURE_WATER).await;
                        } else if opt24 == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_IS_THE_SOURCE_OF_THE_SPRING_OF_PURE_WATER).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::WHERE_IS_THE_SOURCE_OF_THE_SPRING_OF_PURE_WATER => {
                        Functions::mes_2(n, &arr!([s("Gujuo looks very uncomfortable...")]));
                        Functions::delay_1(2).await;
                        Functions::npcsay(player, n, &arr!([s("I am not sure..."), s("But I have heard that deeper in the Catacombs where you found Ungadulu,"), s("deep underground,"), s("There is a terrible place guarded by the spirits of the undead."), s("Since they died trying to find the source of the stream,"), s("They are cursed to guard it for all eternity."), s("The first to seek the source was said to be a high level sorcerer."), s("He created a powerfull spell in the caves,"), s("Now, all those who venture near are overcome by a supernatural fear..."), s("With all my heart Bwana, I would never go near such a place.")])).await;
                        if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 6 {
                            player.update_quest_stage(ServerConstantsQuests::LEGENDS_QUEST, 7);
                        }
                        let opt23: i32 = Functions::multi_3(player, n, &arr!([s("Ok, I won't go..."), s("If I went, could you help me?"), s("I searched the catacombs thoroughly but found nothing else..")])).await;
                        if opt23 == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_I_WONT_GO).await;
                        } else if opt23 == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::IF_I_WENT_IN_SEARCH_OF_THE_SOURCE_COULD_U_HELP_ME).await;
                        } else if opt23 == 2 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_SEARCHED_THE_CATACOMBS_THOROUGHLY_BUT_FOUND_NADA_NIET).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::WHERE_IS_THE_SOURCE_OF_THE_SPRING_OF_PURE_WATER2 => {
                        Functions::mes_2(n, &arr!([s("Gujuo looks very uncomfortable...")]));
                        Functions::delay_1(2).await;
                        Functions::npcsay(player, n, &arr!([s("I am not sure..."), s("But I have heard that deeper in the Catacombs where you found Ungadulu,"), s("deep underground,"), s("There is a terrible place guarded by the spirits of the undead."), s("Since they died trying to find the source of the stream,"), s("They are cursed to guard it for all eternity."), s("The first to seek the source was said to be a high level sorcerer."), s("He created a powerfull spell in the caves,"), s("Now, all those who venture near are overcome by a supernatural fear..."), s("With all my heart Bwana, I would never go near such a place.")])).await;
                        let opt26: i32 = Functions::multi_3(player, n, &arr!([s("If I went in search of the source, could you help me?"), s("I searched the catacombs thoroughly but found nothing else.."), s("Ok thanks for your help.")])).await;
                        if opt26 == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::IF_I_WENT_IN_SEARCH_OF_THE_SOURCE_COULD_U_HELP_ME).await;
                        } else if opt26 == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_SEARCHED_THE_CATACOMBS_THOROUGHLY_BUT_FOUND_NADA_NIET).await;
                        } else if opt26 == 2 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::DOES_THE_YOMMI_TREE_HAVE_TO_HAVE_PURE_WATER => {
                        Functions::npcsay(player, n, &arr!([s("Yes, it is a magical tree and can only survive on the water "), s("from the sacred pool. This is indeed a tragedy...")])).await;
                        let opt22: i32 = Functions::multi_3(player, n, &arr!([s("Where is the source of the spring of pure water ?"), s("Ok thanks for your help.")])).await;
                        if opt22 == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_IS_THE_SOURCE_OF_THE_SPRING_OF_PURE_WATER).await;
                        } else if opt22 == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::THE_YOMMI_TREE_DIED => {
                        Functions::npcsay(player, n, &arr!([s("Well, it requires pure sacred water for it to grow."), s("It is a very special tree...")])).await;
                        let opt21: i32 = Functions::multi_3(player, n, &arr!([s("The sacred water pool has dried up and I need more water."), s("Does the Yommi tree have to have pure water?")])).await;
                        if opt21 == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::THE_WATER_POOL_HAS_DRIED_UP_AND_I_NEED_MORE_WATER).await;
                        } else if opt21 == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::DOES_THE_YOMMI_TREE_HAVE_TO_HAVE_PURE_WATER).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::I_HAVE_GERMINATED_THE_YOMMI_TREE_SEEDS => {
                        Functions::npcsay(player, n, &arr!([s("Well done Bwana,"), s("With the blessings of the gods we will soon have our Totem Pole."), s("Bwana, you now need to plant the seed in the fertile earth.")])).await;
                        let new_menu3: i32 = Functions::multi_3(player, n, &arr!([s("Where is the fertile soil."), s("Ok thanks for your help.")])).await;
                        if new_menu3 == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_IS_THE_FETILE_SOIL).await;
                        } else if new_menu3 == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::WHERE_IS_THE_FETILE_SOIL => {
                        Functions::npcsay(player, n, &arr!([s("You should be able to find many places where the "), s("ground is fertile in the Kharazi Jungle."), s("Planting the Yommi tree seeds in fertile soil gives it a good "), s("chance to grow. My people are trying to grow the Yommi tree as well."), s("But so far we have not met with any success."), s("If you find a rotten tree or what looks like a rotten totem pole."), s("You'll need to remove it yourself to get to the fertile soil."), s("It will take a very sharp, robust axe to do it.")])).await;
                        let new_menu2: i32 = Functions::multi_3(player, n, &arr!([s("I have germinated the Yommi tree seeds."), s("Ok thanks for your help.")])).await;
                        if new_menu2 == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_HAVE_GERMINATED_THE_YOMMI_TREE_SEEDS).await;
                        } else if new_menu2 == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::UNGADULU_IS_FREE => {
                        Functions::npcsay(player, n, &arr!([s("You are indeed brave Bwana, a truly fearsome warrior to take on "), s("Such an enemy! Well Done!")])).await;
                        let opt19: i32 = Functions::multi_3(player, n, &arr!([s("I have the Yommi tree seeds."), s("What do I do now?"), s("Ok thanks for your help.")])).await;
                        if opt19 == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_HAVE_THE_YOMMI_TREE_SEEDS).await;
                        } else if opt19 == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHAT_DO_I_DO_NOW).await;
                        } else if opt19 == 2 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::I_HAVE_THE_YOMMI_TREE_SEEDS => {
                        if player.get_carried_items().has_catalog_id_2(ItemId::YOMMI_TREE_SEED.id(), &Optional::of(&Some(false))) {
                            Functions::npcsay(player, n, &arr!([s("That's great Bwana. Now you just need to germinate "), s("the seeds and then plant them in some fertile soil."), s("I'm sure that Ungadulu has explained all this to you already.")])).await;
                            let opt18: i32 = Functions::multi_3(player, n, &arr!([s("Ungadulu is free, he was possesed by a demon and I killed it."), s("What do I do now?"), s("Ok thanks for your help.")])).await;
                            if opt18 == 0 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::UNGADULU_IS_FREE).await;
                            } else if opt18 == 1 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHAT_DO_I_DO_NOW).await;
                            } else if opt18 == 2 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                            }
                        } else {
                            Functions::npcsay(player, n, &arr!([s("Hmmm, well I don't see them..."), s("Why not go and see Ungadulu and see if you can get some more.")])).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::WHAT_DO_I_DO_NOW => {
                        Functions::npcsay(player, n, &arr!([s("If you have the Yommi tree seeds, you will need to germinate them."), s("You need to place the seeds into pure water."), s("And they will begin to sprout tiny shoots..."), s("You can then plant them in fertile soil.")])).await;
                        let opt17: i32 = Functions::multi_3(player, n, &arr!([s("Ungadulu is free, he was possesed by a demon and I killed it."), s("I have the Yommi tree seeds."), s("Ok thanks for your help.")])).await;
                        if opt17 == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::UNGADULU_IS_FREE).await;
                        } else if opt17 == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_HAVE_THE_YOMMI_TREE_SEEDS).await;
                        } else if opt17 == 2 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::SORRY_IT_WAS_A_MISTAKE => {
                        Functions::npcsay(player, n, &arr!([s("Very good Bwana...however, it begs the question..."), s("What are you doing in the Kharazi jungle")])).await;
                        let opt: i32 = Functions::multi_3(player, n, &arr!([s("I want to develop friendly relations with your people."), s("I'm lost, can you show me the way out?")])).await;
                        if opt == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_WANT_TO_DEVELOP_FRIENDLY_RELATIONS).await;
                        } else if opt == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::IM_LOST).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::IM_LOST => {
                        Functions::npcsay(player, n, &arr!([s("Yes Bwana..."), s("I can take you to the edge of the Kharazi jungle."), s("Would you like me to take you?")])).await;
                        let opt2: i32 = Functions::multi_3(player, n, &arr!([s("Yes Please..."), s("No thanks...")])).await;
                        if opt2 == 0 {
                            Functions::npcsay(player, n, &arr!([s("Follow me...")])).await;
                            Functions::mes(&arr!([s("Gujuo takes you out of the jungle...")]));
                            Functions::delay_1(2).await;
                            player.teleport(397, 865);
                            if !n.is_null() {
                                n.teleport(398, 865);
                                Functions::delay().await;
                                Functions::npcsay(player, n, &arr!([s("")])).await;
                            }
                            Functions::mes(&arr!([s("Gujuo disapears into the Kharazi jungle as swiftly as he appeared...")]));
                            Functions::delay_1(3).await;
                            if !n.is_null() {
                                n.remove();
                            }
                        } else if opt2 == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::NO_THANKS).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::NO_THANKS => {
                        Functions::npcsay(player, n, &arr!([s("As you wish..."), s("Again, Bwana, What is it that brings you to the Kharazi jungle?")])).await;
                        let opt3: i32 = Functions::multi_3(player, n, &arr!([s("I want to develop friendly relations with your people."), s("I'm lost, can you show me the way out?")])).await;
                        if opt3 == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_WANT_TO_DEVELOP_FRIENDLY_RELATIONS).await;
                        } else if opt3 == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::IM_LOST).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::I_WILL_RELEASE_UNGADULU => {
                        Functions::npcsay(player, n, &arr!([s("You make me very happy Bwana..."), s("In the North western part of this Kharazi jungle area, near some great cliffs."), s("You will find three rocks that form a triangle shape."), s("They are flanked by the palm which also forms the divine geometry"), s("You will find that they cover a small entrance..."), s("That is where Ungadulu is being kept,"), s("If you can free him, he will entrust to you some of the sacred Yommi tree seeds.")])).await;
                        if !player.get_cache().has_key(&s("legends_cavern")) {
                            player.get_cache().store(&s("legends_cavern"), Some(true));
                        }
                        self.gujuo_bye(player, n).await;
                    }
                    LegendsQuestGujuoGujuo::I_WANT_TO_DEVELOP_FRIENDLY_RELATIONS => {
                        Functions::mes_2(n, &arr!([s("Gujuo smiles and shakes your hand warmly...")]));
                        Functions::delay_1(2).await;
                        Functions::npcsay(player, n, &arr!([s("Very good Bwana...this is indeed a very pleasant gesture."), s("However, my people are very distributed throughout the Kharazi jungle.")])).await;
                        let opt5: i32 = Functions::multi_3(player, n, &arr!([s("Can you get your people together ?"), s("I'm lost, can you show me the way out?")])).await;
                        if opt5 == 0 {
                            Functions::npcsay(player, n, &arr!([s("All of my people normally congregate around a totem pole, "), s("But ours has been polluted by an evil spirit."), s("It has been transformed, "), s("and now our people are afraid to approach it..."), s("We tried to drive the evil spirit out of the totem pole,"), s("but it does not seem to work.")])).await;
                            let opt6: i32 = Functions::multi_3(player, n, &arr!([s("What can we do instead then?"), s("I'm lost, can you show me the way out?")])).await;
                            if opt6 == 0 {
                                Functions::npcsay(player, n, &arr!([s("We could try to make a new totem pole."), s("However, we need to make it from the trunk of the "), s("sacred Yommi tree. ")])).await;
                                let opt7: i32 = Functions::multi_4(player, n, false, &arr!([s("How do we make the totem pole?"), s("I'm lost, can you show me the way out?")])).await;
                                if opt7 == 0 {
                                    Functions::say_3(player, n, &arr!([s("How do we make a totem pole?")])).await;
                                    Functions::npcsay(player, n, &arr!([s("First we need to plant a sacred Yommi tree.."), s("It is a magical tree of great power, however, our Shaman.."), s("Ungadulu is the only person with the seeds for this tree.")])).await;
                                    Functions::mes(&arr!([s("Gujuo's expression changes to sadness...")]));
                                    Functions::delay_1(2).await;
                                    Functions::npcsay(player, n, &arr!([s("And I fear that it is impossible to get some seeds."), s("He is being held against his will in some caves in "), s("north western part of the Kharazi jungle.")])).await;
                                    let opt8: i32 = Functions::multi_3(player, n, &arr!([s("I will release Ungadulu..."), s("Oh well, sorry to hear about that ?")])).await;
                                    if opt8 == 0 {
                                        self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_WILL_RELEASE_UNGADULU).await;
                                    } else if opt8 == 1 {
                                        Functions::mes(&arr!([s("Gujuo's expression of sadness deepens...")]));
                                        Functions::delay_1(2).await;
                                        Functions::npcsay(player, n, &arr!([s("Yes Bwana, perhaps we will become friends sometime in the future..."), s("But not today..."), s("Ungadulu has problably lost his mind anyway... "), s("it is most likely a lost cause...")])).await;
                                        let opt9: i32 = Functions::multi_3(player, n, &arr!([s("I will release Ungadulu..."), s("Ok thanks for your help.")])).await;
                                        if opt9 == 0 {
                                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_WILL_RELEASE_UNGADULU).await;
                                        } else if opt9 == 1 {
                                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                                        }
                                    }
                                } else if opt7 == 1 {
                                    Functions::say_3(player, n, &arr!([s("I'm lost, can you show me the way out?")])).await;
                                    self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::IM_LOST).await;
                                }
                            } else if opt6 == 1 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::IM_LOST).await;
                            }
                        } else if opt5 == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::IM_LOST).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP => {
                        Functions::npcsay(player, n, &arr!([s("You are more than welcome bwana...")])).await;
                        self.gujuo_bye(player, n).await;
                    }
                    LegendsQuestGujuoGujuo::UNGADULU_LOOKS_STRANGE => {
                        Functions::npcsay(player, n, &arr!([s("Be wary Bwana."), s("There are many unknown spirits that reside in these dark areas."), s("You may be tricked by an unknown force...")])).await;
                        let new_menu: i32 = Functions::multi_3(player, n, &arr!([s("I need to douse some flames with pure water."), s("What kind of unknown forces..."), s("Ok thanks for your help.")])).await;
                        if new_menu == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_NEED_TO_DOUSE_SOME_FLAMES_WITH_PURE_WATER).await;
                        } else if new_menu == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::UNKNOWN_FORCES).await;
                        } else if new_menu == 2 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::UNGADULU_CALLED_ME_VACU => {
                        Functions::mes(&arr!([s("Gujuo shakes his head slightly in sadness.")]));
                        Functions::delay_1(2).await;
                        Functions::npcsay(player, n, &arr!([s("It seems that Ungadulu has started to lose his senses."), s("In our native and ancient history, "), s("the Vacu were the servants of the evil spirits from the underworld."), s("Originally they were priests who had summoned spirits of our ancestors,"), s("but they were enslaved...along with the rest of the village."), s("But this is ancient history and is most likely a myth,"), s("a story told to frighten poorly behaved children...")])).await;
                        let m: i32 = Functions::multi_3(player, n, &arr!([s("Ungadulu looks strange."), s("I need to douse some flames with pure water."), s("Ok thanks for your help.")])).await;
                        if m == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::UNGADULU_LOOKS_STRANGE).await;
                        } else if m == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_NEED_TO_DOUSE_SOME_FLAMES_WITH_PURE_WATER).await;
                        } else if m == 2 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::UNKNOWN_FORCES => {
                        Functions::npcsay(player, n, &arr!([s("Strange spirits that our forefathers summoned for visions."), s("They haunt the underworld and caves that exist in this area."), s("Take not anything as it might first appear.")])).await;
                        let check: i32 = Functions::multi_3(player, n, &arr!([s("I need to douse some flames with pure water."), s("How did they summon the spirits?"), s("Ok thanks for your help.")])).await;
                        if check == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_NEED_TO_DOUSE_SOME_FLAMES_WITH_PURE_WATER).await;
                        } else if check == 1 {
                            Functions::npcsay(player, n, &arr!([s("I am unlearned in such matters."), s("But I am told of sacred patterns that are scored on the ground"), s("to bind the spirit and confine it..."), s("But that is all I know.")])).await;
                            let next_menu: i32 = Functions::multi_3(player, n, &arr!([s("Ungadulu looks strange."), s("I need to douse some flames with pure water."), s("Ok thanks for your help.")])).await;
                            if next_menu == 0 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::UNGADULU_LOOKS_STRANGE).await;
                            } else if next_menu == 1 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_NEED_TO_DOUSE_SOME_FLAMES_WITH_PURE_WATER).await;
                            } else if next_menu == 2 {
                                self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                            }
                        } else if check == 2 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::I_NEED_TO_DOUSE_SOME_FLAMES_WITH_PURE_WATER => {
                        Functions::npcsay(player, n, &arr!([s("This sounds very strange Bwana...but maybe I can help."), s("There is a pool of water that is sacred to us..."), s("It is located in the middle of the Kharazi jungle "), s("The water contains special properties but it can only"), s("be contained in a blessed vessel made from metal of the sun."), s("The water is difficult to get to, "), s("but I am sure you will manage to claim some.")])).await;
                        let opt11: i32 = Functions::multi_3(player, n, &arr!([s("Metal of the sun, what is that?"), s("Ungadulu looks strange."), s("What kind of a vessel?"), s("Ok thanks for your help.")])).await;
                        if opt11 == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::METAL_OF_SUN_WHAT_IS_THAT).await;
                        } else if opt11 == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::UNGADULU_LOOKS_STRANGE).await;
                        } else if opt11 == 2 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHAT_KIND_OF_A_VESSEL).await;
                        } else if opt11 == 3 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::WHAT_KIND_OF_A_VESSEL => {
                        Functions::npcsay(player, n, &arr!([s("A vessel made of sun metal, but it can be of any shape."), s("However, it must be blessed.")])).await;
                        if !player.get_carried_items().has_catalog_id_2(ItemId::ROUGH_SKETCH_OF_A_BOWL.id(), &Optional::of(&Some(false))) {
                            Functions::mes(&arr!([s("Gujuo takes out a small scroll and some charcoal and draws a rough sketch.")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("When he has finished, he gives the sketch to you.")]));
                            Functions::delay_1(2).await;
                            Functions::give(player, ItemId::ROUGH_SKETCH_OF_A_BOWL.id(), 1);
                            Functions::npcsay(player, n, &arr!([s("Here, have this as an example...I pray that it will help you.")])).await;
                        } else {
                            Functions::npcsay(player, n, &arr!([s("Similar to the picture I have already given you.")])).await;
                        }
                        let opt12: i32 = Functions::multi_3(player, n, &arr!([s("Ungadulu looks strange."), s("I need to douse some flames with pure water."), s("How do I bless the bowl."), s("Ok thanks for your help.")])).await;
                        if opt12 == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::UNGADULU_LOOKS_STRANGE).await;
                        } else if opt12 == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_NEED_TO_DOUSE_SOME_FLAMES_WITH_PURE_WATER).await;
                        } else if opt12 == 2 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::HOW_DO_I_BLESS_THE_BOWL).await;
                        } else if opt12 == 3 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::METAL_OF_SUN_WHAT_IS_THAT => {
                        Functions::npcsay(player, n, &arr!([s("It is a bright and precious metal that is very rare."), s("It is the same glorious colour as the sun and it never loses"), s("it's wonderous lustre..."), s("A blessed vessel made of this metal protects the purity of the water.")])).await;
                        let opt13: i32 = Functions::multi_3(player, n, &arr!([s("Where can I find this metal?"), s("What kind of a vessel?"), s("Ok thanks for your help.")])).await;
                        if opt13 == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHERE_CAN_I_FIND_THIS_METAL).await;
                        } else if opt13 == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHAT_KIND_OF_A_VESSEL).await;
                        } else if opt13 == 2 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::HOW_DO_I_BLESS_THE_BOWL => {
                        Functions::npcsay(player, n, &arr!([s("When you have made a bowl, bring it to me and I will help."), s("But you need to ensure that you are devout and have faith."), s("Your ability in prayer will be thoroughly tested.")])).await;
                        let opt14: i32 = Functions::multi_3(player, n, &arr!([s("Ungadulu looks strange."), s("I need to douse some flames with pure water."), s("What kind of a vessel?"), s("Ok thanks for your help.")])).await;
                        if opt14 == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::UNGADULU_LOOKS_STRANGE).await;
                        } else if opt14 == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_NEED_TO_DOUSE_SOME_FLAMES_WITH_PURE_WATER).await;
                        } else if opt14 == 2 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHAT_KIND_OF_A_VESSEL).await;
                        } else if opt14 == 3 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::WHERE_CAN_I_FIND_THIS_METAL => {
                        Functions::npcsay(player, n, &arr!([s("It is found in some rocks and must be extracted."), s("It has a magical ability over some men and women, it can posess them."), s("They fall within it's power and seek to gain more and more of this"), s("precious metal for themselves."), s("A blessed vessel made of this metal protects the purity of the water.")])).await;
                        let opt15: i32 = Functions::multi_3(player, n, &arr!([s("Metal of the sun, what is that?"), s("Ungadulu looks strange."), s("What kind of a vessel?"), s("Ok thanks for your help.")])).await;
                        if opt15 == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::METAL_OF_SUN_WHAT_IS_THAT).await;
                        } else if opt15 == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::UNGADULU_LOOKS_STRANGE).await;
                        } else if opt15 == 2 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::WHAT_KIND_OF_A_VESSEL).await;
                        } else if opt15 == 3 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::HOW_GOES_YOUR_QUEST_TO_RELEASE_UNGADULU => {
                        Functions::npcsay(player, n, &arr!([s("How goes your quest to release Ungadulu Bwana?")])).await;
                        let opt10: i32 = Functions::multi_3(player, n, &arr!([s("Ungadulu looks strange."), s("I need to douse some flames with pure water."), s("Ungadulu called me 'Vacu', what does that mean?"), s("Ok thanks for your help.")])).await;
                        if opt10 == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::UNGADULU_LOOKS_STRANGE).await;
                        } else if opt10 == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::I_NEED_TO_DOUSE_SOME_FLAMES_WITH_PURE_WATER).await;
                        } else if opt10 == 2 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::UNGADULU_CALLED_ME_VACU).await;
                        } else if opt10 == 3 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::CAN_YOU_HELP_ME => {
                        Functions::npcsay(player, n, &arr!([s("I am sorry Bwana, but I have no experience of these things."), s("I am sure that I would get in your way...")])).await;
                        let helpopts: i32 = Functions::multi_3(player, n, &arr!([s("I'm not sure what to do?"), s("Ok thanks for your help.")])).await;
                        if helpopts == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::IM_NOT_SURE_WHAT_TO_DO).await;
                        } else if helpopts == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::IM_NOT_SURE_WHAT_TO_DO => {
                        Functions::npcsay(player, n, &arr!([s("Don't you need to take some pure water down to the caves?"), s("If you haven't got the water yet, try getting some from the pool.")])).await;
                        let sureopts: i32 = Functions::multi_3(player, n, &arr!([s("Can you help me?"), s("Ok thanks for your help.")])).await;
                        if sureopts == 0 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::CAN_YOU_HELP_ME).await;
                        } else if sureopts == 1 {
                            self.gujuo_dialogue(player, n, LegendsQuestGujuoGujuo::OK_THANKS_FOR_YOUR_HELP).await;
                        }
                    }
                    LegendsQuestGujuoGujuo::BLESS_THE_BOWL => {
                        self.gujuo_bless_bowl(player, n).await;
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn gujuo_bless_bowl<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::get_current_level(player, Skill::PRAYER().get().id().unwrap()) < 42 {
                Functions::npcsay(player, npc, &arr!([s("Bwana, I am very sorry,"), s("But you are too inexperienced to bless this bowl.")])).await;
                player.message(&s("You need a prayer ability of 42 to complete this task."));
            } else {
                Functions::npcsay(player, npc, &arr!([s("Very well Bwana...")])).await;
                Functions::mes(&arr!([s("Gujuo places the bowl on the floor in front of you,")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("and leads you into a deep meditation...")]));
                Functions::delay_1(3).await;
                Functions::npcsay(player, npc, &arr!([s("Ohhhhhmmmmmm")])).await;
                Functions::say_3(player, npc, &arr!([s("Oooooommmmmmmmmm")])).await;
                Functions::npcsay(player, npc, &arr!([s("Ohhhhhmmmmmm")])).await;
                Functions::say_3(player, npc, &arr!([s("Oooooohhhhmmmmmmmmmm")])).await;
                Functions::npcsay(player, npc, &arr!([s("Ohhhhhmmmmmm")])).await;
                if Formulae::fail_calculation(player, Skill::PRAYER().get().id().unwrap(), 42) {
                    Functions::mes(&arr!([s("A totally peacefull aura surrounds you and you ")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("bring down the blessings of your god on the bowl.")]));
                    Functions::delay_1(2).await;
                    if player.get_carried_items().has_catalog_id_2(ItemId::GOLDEN_BOWL.id(), &Optional::of(&Some(false))) {
                        player.get_carried_items().remove(&Item::new(ItemId::GOLDEN_BOWL.id()));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::BLESSED_GOLDEN_BOWL.id()));
                    } else if player.get_carried_items().has_catalog_id_2(ItemId::GOLDEN_BOWL_WITH_PURE_WATER.id(), &Optional::of(&Some(false))) {
                        player.get_carried_items().remove(&Item::new(ItemId::GOLDEN_BOWL_WITH_PURE_WATER.id()));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::BLESSED_GOLDEN_BOWL_WITH_PURE_WATER.id()));
                    } else if player.get_carried_items().has_catalog_id_2(ItemId::GOLDEN_BOWL_WITH_PLAIN_WATER.id(), &Optional::of(&Some(false))) {
                        player.get_carried_items().remove(&Item::new(ItemId::GOLDEN_BOWL_WITH_PLAIN_WATER.id()));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::BLESSED_GOLDEN_BOWL_WITH_PLAIN_WATER.id()));
                    }
                    self.gujuo_dialogue(player, npc, LegendsQuestGujuoGujuo::HOW_GOES_YOUR_QUEST_TO_RELEASE_UNGADULU).await;
                } else {
                    Functions::mes(&arr!([s("You were not able to go into a deep enough trance.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("You lose some prayer...")]));
                    Functions::delay_1(2).await;
                    player.get_skills().set_level(Skill::PRAYER().get().id().unwrap(), player.get_skills().get_level(Skill::PRAYER().get().id().unwrap()) - 5);
                    Functions::npcsay(player, npc, &arr!([s("Would you like to try again.")])).await;
                    let fail_menu: i32 = Functions::multi_4(player, npc, false, &arr!([s("Yes, I'd like to bless my golden bowl."), s("No thanks, I'll wait.")])).await;
                    if fail_menu == 0 {
                        self.gujuo_dialogue(player, npc, LegendsQuestGujuoGujuo::BLESS_THE_BOWL).await;
                    } else if fail_menu == 1 {
                        Functions::say_3(player, npc, &arr!([s("No thanks, I'll wait.")])).await;
                        Functions::npcsay(player, npc, &arr!([s("Very well, let me know when you want to try?")])).await;
                        self.gujuo_dialogue(player, npc, LegendsQuestGujuoGujuo::HOW_GOES_YOUR_QUEST_TO_RELEASE_UNGADULU).await;
                    }
                }
            }
        })
    }
    pub fn gujuo_bye<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let yell: i32 = DataConversions::random(0, 3);
            if yell == 0 {
                Functions::npcsay(player, n, &arr!([s("I am tired Bwana, I must go and rest...")])).await;
            }
            if yell == 1 {
                Functions::npcsay(player, n, &arr!([s("I must visit my people now...")])).await;
            } else if yell == 2 {
                Functions::npcsay(player, n, &arr!([s("I must go and hunt now Bwana..")])).await;
            } else if yell == 3 {
                Functions::npcsay(player, n, &arr!([s("I have to collect herbs now Bwana...")])).await;
            } else {
                Functions::npcsay(player, n, &arr!([s("I have work to do Bwana, I may see you again...")])).await;
            }
            Functions::npcsay(player, n, &arr!([s("")])).await;
            player.get_world().get_server().get_game_event_handler().add(&LegendsQuestGujuoSingleEvent1::new(self, player, n, &player.get_world(), &null(), 640 * 3, &s("Legends Quest Gujuo Disappears")));
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::GUJUO.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::GUJUO.id() {
                self.gujuo_dialogue(player, n, -1).await;
            }
        })
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::GUJUO.id() && !item.get_noted() {
                if item.get_catalog_id() == ItemId::GOLDEN_BOWL.id() || item.get_catalog_id() == ItemId::GOLDEN_BOWL_WITH_PURE_WATER.id() || item.get_catalog_id() == ItemId::GOLDEN_BOWL_WITH_PLAIN_WATER.id() {
                    Functions::npcsay(player, npc, &arr!([s("Aha Bwana, well done, you have made the golden bowl."), s("Would you like me to show you how to bless it.")])).await;
                    let menu: i32 = Functions::multi_4(player, npc, false, &arr!([s("Yes, I'd like to bless my golden bowl."), s("No thanks, I'll wait.")])).await;
                    if menu == 0 {
                        self.gujuo_bless_bowl(player, npc).await;
                    } else if menu == 1 {
                        Functions::say_3(player, npc, &arr!([s("No thanks, I'll wait.")])).await;
                        Functions::npcsay(player, npc, &arr!([s("Very well, let me know when you want to try?")])).await;
                        self.gujuo_dialogue(player, npc, LegendsQuestGujuoGujuo::HOW_GOES_YOUR_QUEST_TO_RELEASE_UNGADULU).await;
                    }
                }
            }
        })
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return npc.get_id() == NpcId::GUJUO.id() && !item.get_noted() && (item.get_catalog_id() == ItemId::GOLDEN_BOWL.id() || item.get_catalog_id() == ItemId::GOLDEN_BOWL_WITH_PURE_WATER.id() || item.get_catalog_id() == ItemId::GOLDEN_BOWL_WITH_PLAIN_WATER.id());
    }
}

class! {
    pub LegendsQuestGujuoGujuo(LegendsQuestGujuoGujuoFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.LegendsQuestGujuo$Gujuo" [] {
        outer: LegendsQuestGujuo,
    }
    methods {
    }
}

impl LegendsQuestGujuoGujuo {
    pub const SORRY_IT_WAS_A_MISTAKE: i32 = 0;
    pub const IM_LOST: i32 = 1;
    pub const NO_THANKS: i32 = 2;
    pub const I_WILL_RELEASE_UNGADULU: i32 = 3;
    pub const I_WANT_TO_DEVELOP_FRIENDLY_RELATIONS: i32 = 4;
    pub const OK_THANKS_FOR_YOUR_HELP: i32 = 5;
    pub const UNGADULU_LOOKS_STRANGE: i32 = 6;
    pub const UNGADULU_CALLED_ME_VACU: i32 = 7;
    pub const UNKNOWN_FORCES: i32 = 8;
    pub const I_NEED_TO_DOUSE_SOME_FLAMES_WITH_PURE_WATER: i32 = 9;
    pub const WHAT_KIND_OF_A_VESSEL: i32 = 10;
    pub const METAL_OF_SUN_WHAT_IS_THAT: i32 = 11;
    pub const HOW_DO_I_BLESS_THE_BOWL: i32 = 12;
    pub const WHERE_CAN_I_FIND_THIS_METAL: i32 = 13;
    pub const HOW_GOES_YOUR_QUEST_TO_RELEASE_UNGADULU: i32 = 14;
    pub const BLESS_THE_BOWL: i32 = 15;
    pub const IM_NOT_SURE_WHAT_TO_DO: i32 = 16;
    pub const CAN_YOU_HELP_ME: i32 = 17;
    pub const WHAT_DO_I_DO_NOW: i32 = 18;
    pub const I_HAVE_THE_YOMMI_TREE_SEEDS: i32 = 19;
    pub const UNGADULU_IS_FREE: i32 = 20;
    pub const WHERE_IS_THE_FETILE_SOIL: i32 = 21;
    pub const I_HAVE_GERMINATED_THE_YOMMI_TREE_SEEDS: i32 = 22;
    pub const THE_YOMMI_TREE_DIED: i32 = 23;
    pub const DOES_THE_YOMMI_TREE_HAVE_TO_HAVE_PURE_WATER: i32 = 24;
    pub const WHERE_IS_THE_SOURCE_OF_THE_SPRING_OF_PURE_WATER: i32 = 25;
    pub const THE_WATER_POOL_HAS_DRIED_UP_AND_I_NEED_MORE_WATER: i32 = 26;
    pub const WHERE_CAN_I_GET_MORE_WATER_FOR_THE_YOMMI_TREE: i32 = 27;
    pub const I_SEARCHED_THE_CATACOMBS_THOROUGHLY_BUT_FOUND_NADA_NIET: i32 = 28;
    pub const IF_I_WENT_IN_SEARCH_OF_THE_SOURCE_COULD_U_HELP_ME: i32 = 29;
    pub const WHERE_IS_THE_SOURCE_OF_THE_SPRING_OF_PURE_WATER2: i32 = 30;
    pub const WHERE_CAN_I_FIND_SNAKE_WEED: i32 = 31;
    pub const WHERE_CAN_I_FIND_ARDRIGAL: i32 = 32;
    pub const WILL_I_NEED_THIS_POTION_I_FEEL_BRAVE_AS_I_AM: i32 = 33;
    pub const I_FOUND_WAY_INTO_CAVES: i32 = 34;
    pub const DO_YOU_KNOW_MORE_ABOUT_CAVES: i32 = 35;
    pub const WHO_IS_VIYELDI: i32 = 36;
    pub const I_FOUND_THE_SOURCE_OF_THE_SPRING_AND_I_GOT_THE_WATER: i32 = 37;
    pub const I_KILLED_THE_DEMON_AGAIN: i32 = 38;
    pub const HOW_DO_I_MAKE_THE_TOTEM_POLE: i32 = 39;
    pub const OK_I_WONT_GO: i32 = 40;
    pub fn new(outer: &LegendsQuestGujuo) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}

class! {
    pub LegendsQuestGujuoSingleEvent1(LegendsQuestGujuoSingleEvent1Fields): SingleEvent, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.LegendsQuestGujuo$1" [] {
        outer: LegendsQuestGujuo,
        c_player: Player,
        c_n: Npc,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| LegendsQuestGujuoSingleEvent1::of(this).action();
    }
}

impl LegendsQuestGujuoSingleEvent1 {
    pub fn new(outer: &LegendsQuestGujuo, c_player: &Player, c_n: &Npc, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_n.set(c_n.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        if !self.f().c_player.get().is_null() {
            self.f().c_player.get().message(&s("Gujuo disapears into the Kharazi jungle as swiftly as he appeared..."));
        }
        if !self.f().c_n.get().is_null() {
            self.f().c_n.get().remove();
        }
    }
}
