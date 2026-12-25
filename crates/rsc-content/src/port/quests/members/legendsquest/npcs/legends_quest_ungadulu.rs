// Translated from com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.LegendsQuestUngadulu by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LegendsQuestUngadulu(LegendsQuestUngaduluFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.LegendsQuestUngadulu" [TalkNpcTrigger, AttackNpcTrigger, SpellNpcTrigger, PlayerRangeNpcTrigger, EscapeNpcTrigger, UseNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LegendsQuestUngadulu::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| LegendsQuestUngadulu::of(this).on_talk_npc(player, n);
        ATTACK_NPC_TRIGGER_BLOCK_ATTACK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LegendsQuestUngadulu::of(this).block_attack_npc(player, n);
        ATTACK_NPC_TRIGGER_ON_ATTACK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, affectedmob| LegendsQuestUngadulu::of(this).on_attack_npc(player, affectedmob);
        PLAYER_RANGE_NPC_TRIGGER_BLOCK_PLAYER_RANGE_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LegendsQuestUngadulu::of(this).block_player_range_npc(player, n);
        PLAYER_RANGE_NPC_TRIGGER_ON_PLAYER_RANGE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, affectedmob| LegendsQuestUngadulu::of(this).on_player_range_npc(player, affectedmob);
        SPELL_NPC_TRIGGER_BLOCK_SPELL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LegendsQuestUngadulu::of(this).block_spell_npc(player, n);
        SPELL_NPC_TRIGGER_ON_SPELL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, affectedmob| LegendsQuestUngadulu::of(this).on_spell_npc(player, affectedmob);
        ESCAPE_NPC_TRIGGER_BLOCK_ESCAPE_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LegendsQuestUngadulu::of(this).block_escape_npc(player, n);
        ESCAPE_NPC_TRIGGER_ON_ESCAPE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| LegendsQuestUngadulu::of(this).on_escape_npc(player, n);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| LegendsQuestUngadulu::of(this).block_use_npc(player, npc, item);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, npc, item| LegendsQuestUngadulu::of(this).on_use_npc(player, npc, item);
    }
}

impl LegendsQuestUngadulu {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn ungadulu_talk_to_dialogue<'a>(player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let mut n = n.clone();
            if n.get_id() == NpcId::UNGADULU.id() {
                if c_id == -1 {
                    'cases1: {
                        match player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) {
                            2 | 3 => {
                                Functions::npcsay(player, &n, &arr!([s("Please run for your life...")])).await;
                                Functions::mes_2(&n, &arr!([s("The Shaman seems to be fighting an inner battle.")]));
                                Functions::delay_1(2).await;
                                Functions::npcsay(player, &n, &arr!([s("Go...go now...!")])).await;
                                n = Functions::changenpc(&n, NpcId::EVIL_UNGADULU.id(), true);
                                Functions::mes_2(&n, &arr!([s("The Shaman seems to change in front of your eyes...")]));
                                Functions::delay_1(2).await;
                                LegendsQuestUngadulu::evil_ungadulu(player, &n).await;
                            }
                            4 => {
                                Functions::npcsay(player, &n, &arr!([s("Greetings bwana...many thanks for defeating the demon..."), s("and releasing me from this dreadful possesion..."), s("Pray tell me, what can I do to repay this great favour?")])).await;
                                let menu: i32 = Functions::multi_3(player, &n, &arr!([s("I need to collect some Yommi tree seeds for Gujuo."), s("How do I get out of here?"), s("Ok, thanks...")])).await;
                                if menu == 0 {
                                    LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::COLLECT_SOME_YOMMI_SEEDS_FOR_GUJUO).await;
                                } else if menu == 1 {
                                    LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::HOW_DO_I_GET_OUT_OF_HERE).await;
                                } else if menu == 2 {
                                    LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                                }
                            }
                            5 => {
                                Functions::npcsay(player, &n, &arr!([s("Hello Bwana, how goes your quest with the Yommi tree?")])).await;
                                let opt: i32 = Functions::multi_3(player, &n, &arr!([s("I have germinated the seeds."), s("Where do I plant the seeds?"), s("I need more Yommi tree seeds.")])).await;
                                if opt == 0 {
                                    LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::I_HAVE_GERMINATED_THE_SEEDS).await;
                                } else if opt == 1 {
                                    LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::WHERE_DO_I_PLANT_THE_SEEDS).await;
                                } else if opt == 2 {
                                    LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::I_NEED_MORE_YOMMI_TREE_SEEDS).await;
                                }
                            }
                            6 => {
                                Functions::npcsay(player, &n, &arr!([s("Hello Bwana, how goes your quest with the Yommi tree?")])).await;
                                let new_menu4: i32 = Functions::multi_3(player, &n, &arr!([s("The magic pool has dried up and I need some more pure water."), s("Where can I get more pure water?"), s("I need more Yommi tree seeds.")])).await;
                                if new_menu4 == 0 {
                                    LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::THE_MAGIC_POOL_HAS_DRIED_UP).await;
                                } else if new_menu4 == 1 {
                                    LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::WHERE_CAN_I_GET_MORE_PURE_WATER).await;
                                } else if new_menu4 == 2 {
                                    LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::I_NEED_MORE_YOMMI_TREE_SEEDS).await;
                                }
                            }
                            7 => {
                                if player.get_cache().has_key(&s("met_spirit")) && player.get_cache().has_key(&s("killed_viyeldi")) {
                                    Functions::npcsay(player, &n, &arr!([s("Hello Bwana, how goes your quest to find the water ?")])).await;
                                    let new_menu9: i32 = Functions::multi_3(player, &n, &arr!([s("I have killed Viyeldi!"), s("I met a spirit in the Viyeldi Caves."), s("The spirit told me to kill Viyeldi."), s("Do you know anything about daggers?"), s("I need more Yommi tree seeds.")])).await;
                                    if new_menu9 == 0 {
                                        LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::I_HAVE_KILLED_VIYELDI).await;
                                    } else if new_menu9 == 1 {
                                        LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::I_MET_A_SPIRIT_IN_THE_VIYELDI_CAVES).await;
                                    } else if new_menu9 == 2 {
                                        LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::THE_SPIRIT_TOLD_ME_TO_KILL_VIYELDI).await;
                                    } else if new_menu9 == 3 {
                                        LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::DO_YOU_KNOW_ANYTHING_ABOUT_DAGGERS).await;
                                    } else if new_menu9 == 4 {
                                        LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::I_NEED_MORE_YOMMI_TREE_SEEDS).await;
                                    }
                                } else if player.get_cache().has_key(&s("met_spirit")) && !player.get_cache().has_key(&s("killed_viyeldi")) {
                                    Functions::npcsay(player, &n, &arr!([s("Hello Bwana, how goes your quest to find the water ?")])).await;
                                    let new_menu9: i32 = Functions::multi_3(player, &n, &arr!([s("I met a spirit in the Viyeldi Caves."), s("The spirit told me to kill Viyeldi."), s("Do you know anything about daggers?"), s("I need more Yommi tree seeds."), s("Ok, thanks...")])).await;
                                    if new_menu9 == 0 {
                                        LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::I_MET_A_SPIRIT_IN_THE_VIYELDI_CAVES).await;
                                    } else if new_menu9 == 1 {
                                        LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::THE_SPIRIT_TOLD_ME_TO_KILL_VIYELDI).await;
                                    } else if new_menu9 == 2 {
                                        LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::DO_YOU_KNOW_ANYTHING_ABOUT_DAGGERS).await;
                                    } else if new_menu9 == 3 {
                                        LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::I_NEED_MORE_YOMMI_TREE_SEEDS).await;
                                    } else if new_menu9 == 4 {
                                        LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                                    }
                                } else {
                                    Functions::npcsay(player, &n, &arr!([s("Hello Bwana, how goes your quest with the Yommi tree?")])).await;
                                    let new_menu9: i32 = Functions::multi_3(player, &n, &arr!([s("I am on a quest to get more pure water."), s("What do you know about the source of the sacred water?"), s("I need more Yommi tree seeds.")])).await;
                                    if new_menu9 == 0 {
                                        LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::I_AM_ON_A_QUEST_TO_GET_MORE_PURE_WATER).await;
                                    } else if new_menu9 == 1 {
                                        LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::WHAT_DO_YOU_KNOW_ABOUT_THE_SOURCE_OF_THE_SACRED_WATER).await;
                                    } else if new_menu9 == 2 {
                                        LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::I_NEED_MORE_YOMMI_TREE_SEEDS).await;
                                    }
                                }
                            }
                            8 => {
                                if !player.get_cache().has_key(&s("crafted_totem_pole")) {
                                    Functions::mes_2(&n, &arr!([s("You approach Ungadulu...")]));
                                    Functions::delay_1(2).await;
                                    Functions::npcsay(player, &n, &arr!([s("Blessings on you Bwana."), s("Did you use the spell and kill the spirit?"), s("Do you have the sacred water yet?")])).await;
                                    Functions::mes_2(&n, &arr!([s("The Shaman looks so excited about seeing you that he is about to burst.")]));
                                    Functions::delay_1(2).await;
                                    let f_menu: i32 = Functions::multi_3(player, &n, &arr!([s("Yes, I've killed the Spirit."), s("Yes, I've got the water."), s("I need more Yommi tree seeds.")])).await;
                                    if f_menu == 0 {
                                        LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::I_HAVE_KILLED_THE_SPIRIT).await;
                                    } else if f_menu == 1 {
                                        LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::I_HAVE_GOT_THE_WATER).await;
                                    } else if f_menu == 2 {
                                        LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::I_NEED_MORE_YOMMI_TREE_SEEDS).await;
                                    }
                                    break 'cases1;
                                } else {
                                    if !player.get_carried_items().has_catalog_id_2(ItemId::TOTEM_POLE.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::YOMMI_TREE_SEED.id(), &Optional::of(&Some(false))) {
                                        Functions::npcsay(player, &n, &arr!([s("I see you have no totem pole, or Yommi tree seeds, is everything Ok?")])).await;
                                        let menuopts: i32 = Functions::multi_3(player, &n, &arr!([s("Yes, everything's fine."), s("I need more Yommi tree seeds.")])).await;
                                        if menuopts == 0 {
                                            Functions::npcsay(player, &n, &arr!([s("Your Legendary exploits are travelling the whole jungle."), s("How goes your quest to grow the sacred Yommi tree ?")])).await;
                                            let submenu: i32 = Functions::multi_3(player, &n, &arr!([s("I've already made the totem pole."), s("I'm not sure what to do with the Totem pole."), s("Ok, thanks...")])).await;
                                            if submenu == 0 {
                                                LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::MADE_TOTEM_POLE).await;
                                            } else if submenu == 1 {
                                                LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::WHAT_DO_TOTEM_POLE).await;
                                            } else if submenu == 2 {
                                                LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                                            }
                                        } else if menuopts == 1 {
                                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::I_NEED_MORE_YOMMI_TREE_SEEDS).await;
                                        }
                                    } else {
                                        Functions::npcsay(player, &n, &arr!([s("Your Legendary exploits are travelling the whole jungle."), s("How goes your quest to grow the sacred Yommi tree ?")])).await;
                                        let submenu: i32 = Functions::multi_3(player, &n, &arr!([s("I've already made the totem pole."), s("I'm not sure what to do with the Totem pole."), s("Ok, thanks...")])).await;
                                        if submenu == 0 {
                                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::MADE_TOTEM_POLE).await;
                                        } else if submenu == 1 {
                                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::WHAT_DO_TOTEM_POLE).await;
                                        } else if submenu == 2 {
                                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                                        }
                                    }
                                }
                            }
                            9 => {
                                Functions::npcsay(player, &n, &arr!([s("Your Legendary exploits are travelling the whole jungle."), s("How goes your quest to grow the sacred Yommi tree ?")])).await;
                                let new_menu10: i32 = Functions::multi_3(player, &n, &arr!([s("I've killed Nezikchened the Demon again."), s("I've replaced the evil Totem pole."), s("Ok, thanks...")])).await;
                                if new_menu10 == 0 {
                                    LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::KILLED_DEMON_AGAIN).await;
                                } else if new_menu10 == 1 {
                                    LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::REPLACED_EVIL_TOTEM).await;
                                } else if new_menu10 == 2 {
                                    LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                                }
                            }
                            10 | 11 | -1 => {
                                Functions::npcsay(player, &n, &arr!([s("Your Legendary exploits are travelling the whole jungle."), s("Gujuo has been to see me. "), s("He told me that you have been given a sacred totem pole."), s("It was constructed by one of my ancestors many moons ago."), s("It is a noble prize Bwana, you have earned it,"), s("look after it well.")])).await;
                            }
                            _ => {}
                        }
                    }
                }
                match c_id {
                    LegendsQuestUngaduluUngadulu::OK_THANKS => {
                        Functions::npcsay(player, &n, &arr!([s("My sincerest pleasure Bwana...")])).await;
                    }
                    LegendsQuestUngaduluUngadulu::WHAT_DO_I_DO_NOW => {
                        Functions::npcsay(player, &n, &arr!([s("Well, you should be able to plant the Yommi tree."), s("And then water it with the sacred water."), s("You should then be able to start making the Totem pole."), s("So long as you have banished the spirit"), s("And managed to get some of the sacred water.")])).await;
                        let y_menu: i32 = Functions::multi_3(player, &n, &arr!([s("Yes, I've got the water."), s("Yes, I've killed the Spirit."), s("Ok, thanks...")])).await;
                        if y_menu == 0 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::I_HAVE_GOT_THE_WATER).await;
                        } else if y_menu == 1 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::I_HAVE_KILLED_THE_SPIRIT).await;
                        } else if y_menu == 2 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                        }
                    }
                    LegendsQuestUngaduluUngadulu::I_HAVE_KILLED_THE_SPIRIT => {
                        Functions::say_3(player, &n, &arr!([s("The spirit actually turned out to be the Demon - Nezikchened.")])).await;
                        Functions::npcsay(player, &n, &arr!([s("That's truly a miracle Bwana,"), s("very few come out of Viyeldi's caves alive."), s("And you managed to defeat Nezikchened a second time?"), s("You are truly a legend bwana."), s("Do you have the sacred water yet?")])).await;
                        let f_menu: i32 = Functions::multi_3(player, &n, &arr!([s("Yes, I've got the water."), s("What do I do now?"), s("Ok, thanks...")])).await;
                        if f_menu == 0 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::I_HAVE_GOT_THE_WATER).await;
                        } else if f_menu == 1 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::WHAT_DO_I_DO_NOW).await;
                        } else if f_menu == 2 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                        }
                    }
                    LegendsQuestUngaduluUngadulu::I_HAVE_GOT_THE_WATER => {
                        Functions::npcsay(player, &n, &arr!([s("That is truly great Bwana...well done!"), s("You have the spirit of the jungle lion"), s("Did you use the spell and kill the spirit?")])).await;
                        let x_menu: i32 = Functions::multi_4(player, &n, false, &arr!([s("Yes, I've killed the Spirit."), s("What do I do now?"), s("Ok, thanks...")])).await;
                        if x_menu == 0 {
                            Functions::say_3(player, &n, &arr!([s("Yes, I've killed the Spirit.")])).await;
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::I_HAVE_KILLED_THE_SPIRIT).await;
                        } else if x_menu == 1 {
                            Functions::say_3(player, &n, &arr!([s("What do I do now ?")])).await;
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::WHAT_DO_I_DO_NOW).await;
                        } else if x_menu == 2 {
                            Functions::say_3(player, &n, &arr!([s("Ok, thanks...")])).await;
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                        }
                    }
                    LegendsQuestUngaduluUngadulu::DO_YOU_KNOW_ANYTHING_ABOUT_DAGGERS => {
                        Functions::npcsay(player, &n, &arr!([s("I know something about them, especially magical daggers."), s("If you have a specific one, show it to me and I'll help"), s("as much as I can.")])).await;
                        let killed_viyeldi: bool = player.get_cache().has_key(&s("killed_viyeldi"));
                        let mut menu_opts: Array<Str> = null();
                        if killed_viyeldi {
                            menu_opts = arr!([s("I have killed Viyeldi!"), s("The spirit told me to kill Viyeldi."), s("Ok, thanks...")]);
                        } else {
                            menu_opts = arr!([s("I met a spirit in the Viyeldi Caves."), s("The spirit told me to kill Viyeldi."), s("Ok, thanks...")]);
                        }
                        let reply3: i32 = Functions::multi_3(player, &n, &menu_opts).await;
                        if reply3 == 0 {
                            if killed_viyeldi {
                                LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::I_HAVE_KILLED_VIYELDI).await;
                            } else {
                                LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::I_MET_A_SPIRIT_IN_THE_VIYELDI_CAVES).await;
                            }
                        } else if reply3 == 1 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::THE_SPIRIT_TOLD_ME_TO_KILL_VIYELDI).await;
                        } else if reply3 == 2 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                        }
                    }
                    LegendsQuestUngaduluUngadulu::I_HAVE_KILLED_VIYELDI => {
                        Functions::npcsay(player, &n, &arr!([s("Why on earth did you do that?")])).await;
                        Functions::mes_2(&n, &arr!([s("The Shaman screams at you...")]));
                        Functions::delay_1(2).await;
                        Functions::say_3(player, &n, &arr!([s("A spirit called Echned Zekin said I had to avenge his spirit"), s("by killing Viyeldi if I wanted to get the pure water.")])).await;
                        Functions::mes_2(&n, &arr!([s("The Shaman puts his head in his hands.")]));
                        Functions::delay_1(2).await;
                        Functions::npcsay(player, &n, &arr!([s("Bwana, you have been tricked by a spirit !"), s("And you have done the worst thing imaginable."), s("Viyeldi was the sorcerer who controlled the Hero's who protect."), s("the source."), s("The spirits of these hero's are now free"), s("to be controlled by other, more powerful forces."), s("Most likely the spirit that tricked you.")])).await;
                        let reply4: i32 = Functions::multi_3(player, &n, &arr!([s("Do you know anything about daggers?"), s("What can we do?"), s("Ok, thanks...")])).await;
                        if reply4 == 0 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::DO_YOU_KNOW_ANYTHING_ABOUT_DAGGERS).await;
                        } else if reply4 == 1 {
                            if player.get_carried_items().has_catalog_id_2(ItemId::HOLY_FORCE_SPELL.id(), &Optional::of(&Some(false))) {
                                Functions::npcsay(player, &n, &arr!([s("You can use that Holy Force spell to try and defeat the spirit."), s("Come back and let me know if I can help in any other way.")])).await;
                            } else {
                                Functions::npcsay(player, &n, &arr!([s("I am not sure at this time Bwana."), s("Give me a few moments to think."), s("Hmmm....")])).await;
                                Functions::mes_2(&n, &arr!([s("The Shaman looks as if he's thinking very deeply.")]));
                                Functions::delay_1(2).await;
                                Functions::mes_2(&n, &arr!([s("The wizened old Shaman hands over a piece of paper.")]));
                                Functions::delay_1(2).await;
                                Functions::npcsay(player, &n, &arr!([s("Take this spell and pray that you can defeat"), s("this evil spirit before it's too late.")])).await;
                                Functions::give(player, ItemId::HOLY_FORCE_SPELL.id(), 1);
                                Functions::npcsay(player, &n, &arr!([s("I'll take that dagger from you now!")])).await;
                                player.get_carried_items().remove(&Item::new(ItemId::GLOWING_DARK_DAGGER.id()));
                            }
                        } else if reply4 == 2 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                        }
                    }
                    LegendsQuestUngaduluUngadulu::I_MET_A_SPIRIT_IN_THE_VIYELDI_CAVES => {
                        Functions::npcsay(player, &n, &arr!([s("You did well to come to me Bwana..."), s("As I said, I am an expert in spirits of the underworld..."), s("In most circumstances you should just ignore them."), s("However, beware as many spirits will try to trick you.")])).await;
                        let reply2: i32 = Functions::multi_3(player, &n, &arr!([s("The spirit told me to kill Viyeldi."), s("Ok, thanks...")])).await;
                        if reply2 == 0 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::THE_SPIRIT_TOLD_ME_TO_KILL_VIYELDI).await;
                        } else if reply2 == 1 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                        }
                    }
                    LegendsQuestUngaduluUngadulu::THE_SPIRIT_TOLD_ME_TO_KILL_VIYELDI => {
                        Functions::npcsay(player, &n, &arr!([s("That sounds very strange Bwana,"), s("I'm glad to see that you didn't comit such a foul act."), s("I can make a spell that would help you to defeat the spirit."), s("But I need an item that belongs to the spirit to make it work."), s("If you have something like that, please show it to me."), s("And I'll give you the spell."), s("Beware of everyone in these caves,"), s("I was tricked very easily and was enslaved, as you well know.")])).await;
                        let reply: i32 = Functions::multi_3(player, &n, &arr!([s("I met a spirit in the Viyeldi Caves."), s("Ok, thanks...")])).await;
                        if reply == 0 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::I_MET_A_SPIRIT_IN_THE_VIYELDI_CAVES).await;
                        } else if reply == 1 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                        }
                    }
                    LegendsQuestUngaduluUngadulu::WHAT_DO_YOU_KNOW_ABOUT_THE_SOURCE_OF_THE_SACRED_WATER => {
                        Functions::npcsay(player, &n, &arr!([s("It is said that the caves where the stream is located, "), s("are littered with strange remains of a past civilisation."), s("The dwarves are said to have excavated the area in search"), s("of the source of the sacred water."), s("Something bad must have happened because soon the area was cursed."), s("Anyone who entered the area looking for the source of the water,"), s("And who died, would be forver cursed to protect the water..."), s("...forever...")])).await;
                        let new_menu8: i32 = Functions::multi_3(player, &n, &arr!([s("I am on a quest to get more pure water."), s("Ok, thanks...")])).await;
                        if new_menu8 == 0 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::I_AM_ON_A_QUEST_TO_GET_MORE_PURE_WATER).await;
                        } else if new_menu8 == 1 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                        }
                    }
                    LegendsQuestUngaduluUngadulu::I_AM_ON_A_QUEST_TO_GET_MORE_PURE_WATER => {
                        Functions::npcsay(player, &n, &arr!([s("Well, good luck with your quest Bwana."), s("You may well find it worthwhile exploring these catacombs."), s("There is said to be an entrance to the Viyeldi caves."), s("Which is where the sacred source of the magic pool exists."), s("Beware though as it is said that the area is cursed."), s("Anyone who is killed seeking the sacred water,"), s("will forever be sworn to protect it's secret.")])).await;
                        let new_menu7: i32 = Functions::multi_3(player, &n, &arr!([s("What do you know about the source of the sacred water?"), s("Ok, thanks...")])).await;
                        if new_menu7 == 0 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::WHAT_DO_YOU_KNOW_ABOUT_THE_SOURCE_OF_THE_SACRED_WATER).await;
                        } else if new_menu7 == 1 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                        }
                    }
                    LegendsQuestUngaduluUngadulu::THE_MAGIC_POOL_HAS_DRIED_UP => {
                        Functions::npcsay(player, &n, &arr!([s("Hmmm, that sounds odd.."), s("I'm sure that Gujuo will tell you the same as me though."), s("Searching for the source of the water pool will be difficult."), s("However, with some help, it might be possible.")])).await;
                        let new_menu6: i32 = Functions::multi_3(player, &n, &arr!([s("Where can I get more pure water?"), s("Ok, thanks...")])).await;
                        if new_menu6 == 0 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::WHERE_CAN_I_GET_MORE_PURE_WATER).await;
                        } else if new_menu6 == 1 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                        }
                    }
                    LegendsQuestUngaduluUngadulu::WHERE_CAN_I_GET_MORE_PURE_WATER => {
                        Functions::npcsay(player, &n, &arr!([s("There is said to be a stream of the sacred water that exists underground."), s("I'm sure that Gujuo will tell you quite a lot about it."), s("I'm have not explored outside of this room, but I have heard"), s("that there is a door within these catacombs which challenges any"), s("person with a riddle."), s("Very few have solved the riddle, "), s("and fewer have been returned alive if they did solve it."), s("You can try to explore these caverns, it may help."), s("You may just be able to find the Viyeldi caves."), s("That is where the sacred source of the pure water resides...")])).await;
                        let new_menu5: i32 = Functions::multi_3(player, &n, &arr!([s("The magic pool has dried up and I need some more pure water."), s("Ok, thanks...")])).await;
                        if new_menu5 == 0 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::THE_MAGIC_POOL_HAS_DRIED_UP).await;
                        } else if new_menu5 == 1 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                        }
                    }
                    LegendsQuestUngaduluUngadulu::I_NEED_MORE_YOMMI_TREE_SEEDS => {
                        if player.get_carried_items().has_catalog_id_2(ItemId::GERMINATED_YOMMI_TREE_SEED.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::YOMMI_TREE_SEED.id(), &Optional::of(&Some(false))) {
                            Functions::npcsay(player, &n, &arr!([s("You already have some Yommi tree seeds..."), s("Use those first and then come back to me if you need any more.")])).await;
                            player.message(&s("Ungadulu goes back to his studies."));
                        } else {
                            Functions::mes_2(&n, &arr!([s("Ungadulu gives you some more seeds..")]));
                            Functions::delay_1(2).await;
                            Functions::give(player, ItemId::GERMINATED_YOMMI_TREE_SEED.id(), 3);
                            Functions::npcsay(player, &n, &arr!([s("Take more care of these this time around.")])).await;
                        }
                    }
                    LegendsQuestUngaduluUngadulu::I_HAVE_GERMINATED_THE_SEEDS => {
                        Functions::npcsay(player, &n, &arr!([s("Great Bwana, now go plant them in the fertile soil."), s("You should soon have a great Yommi tree worthy of a most marvelous"), s("totem pole.")])).await;
                        let opt3: i32 = Functions::multi_3(player, &n, &arr!([s("Where do I plant the seeds?"), s("Ok, thanks...")])).await;
                        if opt3 == 0 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::WHERE_DO_I_PLANT_THE_SEEDS).await;
                        } else if opt3 == 1 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                        }
                    }
                    LegendsQuestUngaduluUngadulu::WHERE_DO_I_PLANT_THE_SEEDS => {
                        Functions::npcsay(player, &n, &arr!([s("Above ground and spaced out througout the whole jungle area"), s("are specially cultivated ferteile soil areas."), s("Seek one out and plant the Yommi tree in that..."), s("be prepared to water it though...")])).await;
                        let opt2: i32 = Functions::multi_3(player, &n, &arr!([s("I have germinated the seeds."), s("Ok, thanks...")])).await;
                        if opt2 == 0 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::I_HAVE_GERMINATED_THE_SEEDS).await;
                        } else if opt2 == 1 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                        }
                    }
                    LegendsQuestUngaduluUngadulu::HOW_DO_I_GET_OUT_OF_HERE => {
                        if player.get_carried_items().has_catalog_id_2(ItemId::MAGICAL_FIRE_PASS.id(), &Optional::of(&Some(false))) {
                            Functions::npcsay(player, &n, &arr!([s("Just use the Magical Fire Pass that I gave you to"), s("get past the flames..."), s("Then you should be able to find your way out through"), s("the cave entrance that you came in.")])).await;
                        } else {
                            Functions::npcsay(player, &n, &arr!([s("Well, the way you came, but here...")])).await;
                            Functions::mes_2(&n, &arr!([s("The Shaman scrawls a some strange markings onto a piece of paper.")]));
                            Functions::delay_1(2).await;
                            Functions::give(player, ItemId::MAGICAL_FIRE_PASS.id(), 1);
                            player.message(&s("He hands the paper to you..."));
                            Functions::npcsay(player, &n, &arr!([s("This will allow you to pass the fire without harm in future.")])).await;
                        }
                        let chapter: i32 = Functions::multi_3(player, &n, &arr!([s("I need to collect some Yommi tree seeds for Gujuo."), s("What will you do now?"), s("Ok, thanks...")])).await;
                        if chapter == 0 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::COLLECT_SOME_YOMMI_SEEDS_FOR_GUJUO).await;
                        } else if chapter == 1 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::WHAT_WILL_YOU_DO_NOW).await;
                        } else if chapter == 2 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                        }
                    }
                    LegendsQuestUngaduluUngadulu::WHAT_WILL_YOU_DO_NOW => {
                        Functions::npcsay(player, &n, &arr!([s("I will remain here in the protection of the flaming Octagram"), s("and continue my research into the spirit world..."), s("I am somewhat of an authority with my recent experience!"), s("But do remember me from time to time and come to visit an old man."), s("You never know, I may be able to help in you in the future."), s("And repay you the favour of releasing me from that terrible Demon...")])).await;
                        let chapter2: i32 = Functions::multi_3(player, &n, &arr!([s("I need to collect some Yommi tree seeds for Gujuo."), s("How do I get out of here?"), s("Ok, thanks...")])).await;
                        if chapter2 == 0 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::COLLECT_SOME_YOMMI_SEEDS_FOR_GUJUO).await;
                        } else if chapter2 == 1 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::HOW_DO_I_GET_OUT_OF_HERE).await;
                        } else if chapter2 == 2 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                        }
                    }
                    LegendsQuestUngaduluUngadulu::COLLECT_SOME_YOMMI_SEEDS_FOR_GUJUO => {
                        if !player.get_carried_items().has_catalog_id_2(ItemId::YOMMI_TREE_SEED.id(), &Optional::of(&Some(false))) {
                            Functions::npcsay(player, &n, &arr!([s("Oh, yes, Bwana...you will be doing a great favour to our people"), s("by doing this..however, you must know that it is a difficult task."), s("the Yommi tree is difficult to grow. You must have a natural ability"), s("with such things to have a chance...")])).await;
                            Functions::mes_2(&n, &arr!([s("The Shaman holds out his gnarly old hand and reveals three largish green seeds.")]));
                            Functions::delay_1(2).await;
                            Functions::npcsay(player, &n, &arr!([s("Here you go..."), s("Accept these with my gratitude..."), s("You'll need to soak them in pure water before planting them."), s("I notice that you are already familiar with it "), s("to have passed the flaming Octagram.")])).await;
                            Functions::give(player, ItemId::YOMMI_TREE_SEED.id(), 3);
                            let new_menu: i32 = Functions::multi_3(player, &n, &arr!([s("How do I grow the Yommi tree."), s("What do you know about the pure water."), s("Ok, thanks...")])).await;
                            if new_menu == 0 {
                                LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::HOW_DO_I_GROW_THE_YOMMI_TREE).await;
                            } else if new_menu == 1 {
                                LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::WHAT_DO_YOU_KNOW_ABOUT_THE_PURE_WATER).await;
                            } else if new_menu == 2 {
                                LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                            }
                        } else {
                            Functions::npcsay(player, &n, &arr!([s("You already have some Yommi tree seeds, use those first.."), s("and let me know how you get along.")])).await;
                            let option2: i32 = Functions::multi_3(player, &n, &arr!([s("How do I grow the Yommi tree."), s("What do you know about the pure water.")])).await;
                            if option2 == 0 {
                                LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::HOW_DO_I_GROW_THE_YOMMI_TREE).await;
                            } else if option2 == 1 {
                                LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::WHAT_DO_YOU_KNOW_ABOUT_THE_PURE_WATER).await;
                            }
                        }
                    }
                    LegendsQuestUngaduluUngadulu::HOW_DO_I_GROW_THE_YOMMI_TREE => {
                        Functions::npcsay(player, &n, &arr!([s("A good question Bwana...but it is essentially quite simple."), s("First you will need to soak the seeds in some pure water..."), s("This will help to geminate the seed and begin the growing process."), s("The Yommi tree is sacred and is also slightly magical."), s("You need to seek out a patch of fertile earth. "), s("Such places are located around the jungle and should give "), s("the Yommi tree a good chance of survival."), s("The tree should show some remarkable growth quite early"), s("But will slow down, you may be able to speed the process up "), s("by watering the tree with more pure water, although"), s("it can be difficult to find it.")])).await;
                        let option: i32 = Functions::multi_3(player, &n, &arr!([s("What will you do now?"), s("What do you know about the pure water."), s("Ok, thanks...")])).await;
                        if option == 0 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::WHAT_WILL_YOU_DO_NOW).await;
                        } else if option == 1 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::WHAT_DO_YOU_KNOW_ABOUT_THE_PURE_WATER).await;
                        } else if option == 2 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                        }
                    }
                    LegendsQuestUngaduluUngadulu::WHAT_DO_YOU_KNOW_ABOUT_THE_PURE_WATER => {
                        Functions::npcsay(player, &n, &arr!([s("Hmmm, the pure water is sacred to us."), s("It is from a sacred spring which is fed from deep underground."), s("It is said that the spring is protected by spirits of long "), s("dead adventurers who went in search of the springs source.."), s("But it is likely a myth and the source of the spring is buried"), s("deep in the ground with no chance of access.")])).await;
                        let next: i32 = Functions::multi_3(player, &n, &arr!([s("What will you do now?"), s("How do I get out of here?"), s("Ok, thanks...")])).await;
                        if next == 0 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::WHAT_WILL_YOU_DO_NOW).await;
                        } else if next == 1 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::HOW_DO_I_GET_OUT_OF_HERE).await;
                        } else if next == 2 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                        }
                    }
                    LegendsQuestUngaduluUngadulu::MADE_TOTEM_POLE => {
                        Functions::npcsay(player, &n, &arr!([s("This is great news Bwana, you've done really well."), s("Perhaps we can start to rally our people together now."), s("And live once again without fear in the jungle.")])).await;
                        let otheropts: i32 = Functions::multi_3(player, &n, &arr!([s("I'm not sure what to do with the Totem pole."), s("Ok, thanks...")])).await;
                        if otheropts == 0 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::WHAT_DO_TOTEM_POLE).await;
                        } else if otheropts == 1 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                        }
                    }
                    LegendsQuestUngaduluUngadulu::WHAT_DO_TOTEM_POLE => {
                        Functions::npcsay(player, &n, &arr!([s("Well, Bwana, you can simply replace the corrupted totem"), s("pole with the good one you have created."), s("This will make my people very happy.")])).await;
                        let otheropts2: i32 = Functions::multi_3(player, &n, &arr!([s("I've already made the totem pole."), s("Ok, thanks...")])).await;
                        if otheropts2 == 0 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::MADE_TOTEM_POLE).await;
                        } else if otheropts2 == 1 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                        }
                    }
                    LegendsQuestUngaduluUngadulu::KILLED_DEMON_AGAIN => {
                        Functions::npcsay(player, &n, &arr!([s("If you have killed him for the third time,"), s("then you have banished him from our world completely."), s("This is indeed a legendary accomplishment Bwana,"), s("you should feel proud.")])).await;
                        let other: i32 = Functions::multi_3(player, &n, &arr!([s("I've replaced the evil Totem pole."), s("Ok, thanks...")])).await;
                        if other == 0 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::REPLACED_EVIL_TOTEM).await;
                        } else if other == 1 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                        }
                    }
                    LegendsQuestUngaduluUngadulu::REPLACED_EVIL_TOTEM => {
                        Functions::npcsay(player, &n, &arr!([s("Many thanks Bwana, my people are truly grateful."), s("Have you seen Gujuo, I am sure that he may have something"), s("for you as a token of our appreciation.")])).await;
                        let other2: i32 = Functions::multi_3(player, &n, &arr!([s("I've killed Nezikchened the Demon again."), s("Ok, thanks...")])).await;
                        if other2 == 0 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::KILLED_DEMON_AGAIN).await;
                        } else if other2 == 1 {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, LegendsQuestUngaduluUngadulu::OK_THANKS).await;
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn evil_ungadulu<'a>(player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let mut n = n.clone();
            Functions::npcsay(player, &n, &arr!([s("Ha Ha ha Vacu...now you will be my pawn...")])).await;
            Functions::mes_2(&n, &arr!([s("The Shaman starts an incantation...")]));
            Functions::delay_1(2).await;
            Functions::npcsay(player, &n, &arr!([s("Iles Resti Yam Darkus Spiritus Possesi Yanai..")])).await;
            Functions::mes_2(&n, &arr!([s("You feel a strange power coming over you...")]));
            Functions::delay_1(2).await;
            player.damage(5);
            player.get_skills().set_level(Skill::ATTACK().get().id().unwrap(), player.get_skills().get_level(Skill::ATTACK().get().id().unwrap()) - 5);
            player.get_skills().set_level(Skill::DEFENSE().get().id().unwrap(), player.get_skills().get_level(Skill::DEFENSE().get().id().unwrap()) - 5);
            player.get_skills().set_level(Skill::STRENGTH().get().id().unwrap(), player.get_skills().get_level(Skill::STRENGTH().get().id().unwrap()) - 5);
            Functions::mes_2(&n, &arr!([s("The Shaman seems to get stronger...")]));
            Functions::delay_1(2).await;
            Functions::mes_2(&n, &arr!([s("The Shaman seems to return to normal...")]));
            Functions::delay_1(2).await;
            n = Functions::changenpc(&n, NpcId::UNGADULU.id(), true);
            Functions::npcsay(player, &n, &arr!([s("Run, run away..."), s("Run like the leapard bwana...")])).await;
        })
    }
    pub fn ungadulu_wall_dialogue<'a>(player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let mut n = n.clone();
            if n.get_id() == NpcId::UNGADULU.id() {
                if c_id == -1 {
                    match player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) {
                        2 | 3 => {
                            player.message(&s("You see a white robed figure gesturing to you."));
                            Functions::npcsay(player, &n, &arr!([s("Please come no closer...the flames will incinerate you.")])).await;
                            let menu: i32 = Functions::multi_3(player, &n, &arr!([s("How can I extinguish the flames?"), s("Who are you?")])).await;
                            if menu == 0 {
                                LegendsQuestUngadulu::ungadulu_wall_dialogue(player, &n, LegendsQuestUngaduluUngadulu::EXTINGUISH_THE_FLAMES).await;
                            } else if menu == 1 {
                                LegendsQuestUngadulu::ungadulu_wall_dialogue(player, &n, LegendsQuestUngaduluUngadulu::WHO_ARE_YOU).await;
                            }
                        }
                        4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | -1 => {
                            LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, &n, -1).await;
                        }
                        _ => {}
                    }
                }
                match c_id {
                    LegendsQuestUngaduluUngadulu::EXTINGUISH_THE_FLAMES => {
                        Functions::npcsay(player, &n, &arr!([s("Please don't try to extinguish...")])).await;
                        n = Functions::changenpc(&n, NpcId::EVIL_UNGADULU.id(), true);
                        Functions::npcsay(player, &n, &arr!([s("Yes, douse the flames with water, pure water...foo...")])).await;
                        Functions::delay().await;
                        n = Functions::changenpc(&n, NpcId::UNGADULU.id(), true);
                        Functions::npcsay(player, &n, &arr!([s("Please, leave now...don't listen to me..."), s("I beg you,leave now, don't touch the flames...")])).await;
                        let opt: i32 = Functions::multi_3(player, &n, &arr!([s("Where do I get pure water from ?"), s("Who are you?")])).await;
                        if opt == 0 {
                            LegendsQuestUngadulu::ungadulu_wall_dialogue(player, &n, LegendsQuestUngaduluUngadulu::WHERE_DO_I_GET_PURE_WATER_FROM).await;
                        } else if opt == 1 {
                            LegendsQuestUngadulu::ungadulu_wall_dialogue(player, &n, LegendsQuestUngaduluUngadulu::WHO_ARE_YOU).await;
                        }
                    }
                    LegendsQuestUngaduluUngadulu::WHO_ARE_YOU => {
                        Functions::npcsay(player, &n, &arr!([s("I am Ungadulu,trapped here many years now..."), s("Leave these caves and save yourself...")])).await;
                        n = Functions::changenpc(&n, NpcId::EVIL_UNGADULU.id(), true);
                        Functions::npcsay(player, &n, &arr!([s("Wait...get pure water from the pool...above lands...")])).await;
                        Functions::delay().await;
                        n = Functions::changenpc(&n, NpcId::UNGADULU.id(), true);
                        Functions::npcsay(player, &n, &arr!([s("Please Bwana, don't listen to me...run, save yourself...")])).await;
                        let menu: i32 = Functions::multi_3(player, &n, &arr!([s("How can I extinguish the flames?"), s("Where do I get pure water from ?")])).await;
                        if menu == 0 {
                            LegendsQuestUngadulu::ungadulu_wall_dialogue(player, &n, LegendsQuestUngaduluUngadulu::EXTINGUISH_THE_FLAMES).await;
                        } else if menu == 1 {
                            LegendsQuestUngadulu::ungadulu_wall_dialogue(player, &n, LegendsQuestUngaduluUngadulu::WHERE_DO_I_GET_PURE_WATER_FROM).await;
                        }
                    }
                    LegendsQuestUngaduluUngadulu::WHERE_DO_I_GET_PURE_WATER_FROM => {
                        Functions::npcsay(player, &n, &arr!([s("Please, leave now...")])).await;
                        n = Functions::changenpc(&n, NpcId::EVIL_UNGADULU.id(), true);
                        Functions::npcsay(player, &n, &arr!([s("...from the above lands...hurry and release me...")])).await;
                        n = Functions::changenpc(&n, NpcId::UNGADULU.id(), true);
                        Functions::npcsay(player, &n, &arr!([s("Leave here, please, go...now...")])).await;
                        n = Functions::changenpc(&n, NpcId::EVIL_UNGADULU.id(), true);
                        Functions::npcsay(player, &n, &arr!([s("Hurry, Vacu, the heat kills me...ha ha ha")])).await;
                        n = Functions::changenpc(&n, NpcId::UNGADULU.id(), true);
                        player.message(&s("The Shaman throws himself down on the floor and starts shaking."));
                        if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 2 {
                            player.update_quest_stage(ServerConstantsQuests::LEGENDS_QUEST, 3);
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::UNGADULU.id() || n.get_id() == NpcId::EVIL_UNGADULU.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::UNGADULU.id() {
                LegendsQuestUngadulu::ungadulu_talk_to_dialogue(player, n, -1).await;
            } else if n.get_id() == NpcId::EVIL_UNGADULU.id() {
                LegendsQuestUngadulu::evil_ungadulu(player, n).await;
            }
        })
    }
    pub fn block_attack_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::UNGADULU.id() || n.get_id() == NpcId::EVIL_UNGADULU.id();
    }
    pub fn on_attack_npc<'a>(&'a self, player: &'a Player, affectedmob: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if affectedmob.get_id() == NpcId::UNGADULU.id() {
                player.message(&s("You feel a strange force coming over you..."));
                player.message(&s("You feel weakened...."));
                player.get_skills().set_level(Skill::ATTACK().get().id().unwrap(), 0);
                player.get_skills().set_level(Skill::STRENGTH().get().id().unwrap(), 0);
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) >= 9 || player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == -1 {
                    Functions::mes(&arr!([s("The Shaman casts a debilitating spell on you..")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("You're sent reeling backwards through the flames..")]));
                    Functions::delay_1(2).await;
                    player.teleport(454, 3702);
                    player.damage(5);
                    Functions::npcsay(player, affectedmob, &arr!([s("Think twice in future before attacking me..")])).await;
                    Functions::say_3(player, affectedmob, &arr!([s("Ughhh!")])).await;
                    return;
                }
                player.start_combat(affectedmob);
            } else if affectedmob.get_id() == NpcId::EVIL_UNGADULU.id() {
                player.message(&s("A strange power stops you from attacking the Shaman."));
                LegendsQuestUngadulu::evil_ungadulu(player, affectedmob).await;
            }
        })
    }
    pub fn block_player_range_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::UNGADULU.id() || n.get_id() == NpcId::EVIL_UNGADULU.id();
    }
    pub fn on_player_range_npc<'a>(&'a self, player: &'a Player, affectedmob: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if affectedmob.get_id() == NpcId::UNGADULU.id() {
                player.message(&s("You feel a strange force coming over you..."));
                player.message(&s("You feel weakened...."));
                player.get_skills().set_level(Skill::ATTACK().get().id().unwrap(), 0);
                player.get_skills().set_level(Skill::STRENGTH().get().id().unwrap(), 0);
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) >= 9 || player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == -1 {
                    Functions::mes(&arr!([s("The Shaman casts a debilitating spell on you..")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("You're sent reeling backwards through the flames..")]));
                    Functions::delay_1(2).await;
                    player.teleport(454, 3702);
                    player.damage(5);
                    Functions::npcsay(player, affectedmob, &arr!([s("Think twice in future before attacking me..")])).await;
                    Functions::say_3(player, affectedmob, &arr!([s("Ughhh!")])).await;
                    return;
                }
                player.start_combat(affectedmob);
            } else if affectedmob.get_id() == NpcId::EVIL_UNGADULU.id() {
                player.message(&s("A strange power stops you from attacking the Shaman."));
                LegendsQuestUngadulu::evil_ungadulu(player, affectedmob).await;
            }
        })
    }
    pub fn block_spell_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::UNGADULU.id() || n.get_id() == NpcId::EVIL_UNGADULU.id();
    }
    pub fn on_spell_npc<'a>(&'a self, player: &'a Player, affectedmob: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if affectedmob.get_id() == NpcId::UNGADULU.id() {
                player.message(&s("You feel a strange force coming over you..."));
                player.message(&s("You feel weakened...."));
                player.get_skills().set_level(Skill::ATTACK().get().id().unwrap(), 0);
                player.get_skills().set_level(Skill::STRENGTH().get().id().unwrap(), 0);
                player.message(&s("The spell fizzles and dies..."));
                player.message(&s("Some sort of magical effect seems to be protecting the Shaman."));
                return;
            } else if affectedmob.get_id() == NpcId::EVIL_UNGADULU.id() {
                player.message(&s("A strange power stops you from attacking the Shaman."));
                LegendsQuestUngadulu::evil_ungadulu(player, affectedmob).await;
            }
        })
    }
    pub fn block_escape_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::UNGADULU.id();
    }
    pub fn on_escape_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::UNGADULU.id() {
                n.reset_combat_event();
                Functions::npc_walk_from_player(player, n);
                Functions::delay().await;
                Functions::npcsay(player, n, &arr!([s("Run then....run away...."), s("Save yourself....")])).await;
                player.get_skills().set_level(Skill::ATTACK().get().id().unwrap(), player.get_skills().get_max_stat(Skill::ATTACK().get().id().unwrap()) - 19 + player.get_skills().get_level(Skill::ATTACK().get().id().unwrap()));
                player.get_skills().set_level(Skill::STRENGTH().get().id().unwrap(), player.get_skills().get_max_stat(Skill::STRENGTH().get().id().unwrap()) - 19 + player.get_skills().get_level(Skill::STRENGTH().get().id().unwrap()));
                player.message(&s("Strangely, you start to feel better."));
            }
        })
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return npc.get_id() == NpcId::UNGADULU.id() && (item.get_catalog_id() == ItemId::BOOKING_OF_BINDING.id() || item.get_catalog_id() == ItemId::GLOWING_DARK_DAGGER.id() || item.get_catalog_id() == ItemId::DARK_DAGGER.id());
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::UNGADULU.id() && item.get_catalog_id() == ItemId::DARK_DAGGER.id() {
                Functions::mes_2(npc, &arr!([s("You hand the dagger over to the Shaman.")]));
                Functions::delay_1(2).await;
                Functions::mes_2(npc, &arr!([s("The Shaman's face turns pale...")]));
                Functions::delay_1(2).await;
                if player.get_cache().has_key(&s("killed_viyeldi")) {
                    Functions::npcsay(player, npc, &arr!([s("Oh dear Bwana, I sense something terrible has happened."), s("This dagger is a portent of some evil action..."), s("Please, reveal to me anything that you have done"), s("so that I might understand this better.")])).await;
                    let killed: i32 = Functions::multi_3(player, npc, &arr!([s("I've killed Viyeldi."), s("Er, I can't think of anything.")])).await;
                    if killed == 0 {
                        Functions::npcsay(player, npc, &arr!([s("Poor Viyeldi',"), s("He was the guardian of the dead hero's that protected the source."), s("Their tormented spirits will now be at the beck and"), s("call of the one who gave you the dagger.")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::HOLY_FORCE_SPELL.id(), &Optional::of(&Some(false))) {
                            Functions::npcsay(player, npc, &arr!([s("Take the Holy Force spell I gave you and pray that you"), s("can defeat this spirit before it's too late.")])).await;
                        } else {
                            Functions::give(player, ItemId::HOLY_FORCE_SPELL.id(), 1);
                            Functions::mes_2(npc, &arr!([s("The wizened old Shaman hands over a piece of paper.")]));
                            Functions::delay_1(2).await;
                            Functions::npcsay(player, npc, &arr!([s("Take this spell and pray that you can defeat"), s("this evil spirit before it's too late."), s("The spell will force the spirit to reveal its true self."), s("And it will also be vulerable to normal attacks.")])).await;
                        }
                    } else if killed == 1 {
                        Functions::npcsay(player, npc, &arr!([s("Well, that is strange..."), s("I sense a growing evil power since you visited the caves.")])).await;
                        player.message(&s("The Wizened old Shaman mutters to himself and wanders off."));
                    }
                    return;
                }
                Functions::npcsay(player, npc, &arr!([s("This dagger has been made for one purpose only..."), s("Praise the gods that you brought it to me."), s("I can make you a spell with this item which will force the spirit"), s("to reveal its true self."), s("Once activated, you will be able to attack it like"), s("a normal creature.")])).await;
                player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                Functions::give(player, ItemId::HOLY_FORCE_SPELL.id(), 1);
                Functions::mes_2(npc, &arr!([s("The Shaman takes the dagger and gives you a folded piece of paper.")]));
                Functions::delay_1(2).await;
                Functions::npcsay(player, npc, &arr!([s("Use this spell on the Spirit."), s("It will force the spirit to show it's true self."), s("And it will also be vulerable to normal attacks.")])).await;
            } else if npc.get_id() == NpcId::UNGADULU.id() && item.get_catalog_id() == ItemId::GLOWING_DARK_DAGGER.id() {
                Functions::mes_2(npc, &arr!([s("You hand the dagger over to the Shaman.")]));
                Functions::delay_1(2).await;
                Functions::mes_2(npc, &arr!([s("The Shaman's face turns pale...")]));
                Functions::delay_1(2).await;
                Functions::npcsay(player, npc, &arr!([s("Oh dear Bwana."), s("Poor Viyeldi's spirit is trapped inside this weapon."), s("No doubt the evil spirit that told you to kill Viyeldi,"), s("is planning to use it for some vile purpose."), s("I will try to release Viyeldi's spirit from the dagger."), s("Here, you take this spell...")])).await;
                player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                Functions::give(player, ItemId::HOLY_FORCE_SPELL.id(), 1);
                Functions::mes_2(npc, &arr!([s("The Shaman takes the dagger and gives you a folded piece of paper.")]));
                Functions::delay_1(2).await;
                Functions::npcsay(player, npc, &arr!([s("Use this spell on the Spirit."), s("It will force the spirit to show it's true self."), s("And it will also be vulerable to normal attacks.")])).await;
            } else if npc.get_id() == NpcId::UNGADULU.id() && item.get_catalog_id() == ItemId::BOOKING_OF_BINDING.id() {
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 3 {
                    Functions::mes_2(npc, &arr!([s("You open the book of binding in front of Ungadulu.")]));
                    Functions::delay_1(3).await;
                    Functions::mes_2(npc, &arr!([s("A blinding light fills the room...")]));
                    Functions::delay_1(2).await;
                    Functions::mes_2(npc, &arr!([s("A supernatural light falls on Ungadulu...")]));
                    Functions::delay_1(2).await;
                    Functions::mes_2(npc, &arr!([s("And a mighty demon forms in front of you...")]));
                    Functions::delay_1(2).await;
                    let nez: Npc = Functions::addnpc_int_int_int_int_player(NpcId::NEZIKCHENED.id(), npc.get_x(), npc.get_y(), TimeUnit::SECONDS.to_millis(500) as i32, player);
                    if !nez.is_null() {
                        Functions::npcsay(player, &nez, &arr!([s("Curse you foul intruder...your faith will help you little here.")])).await;
                        nez.start_combat(player);
                        player.get_skills().set_level(Skill::PRAYER().get().id().unwrap(), f64::ceil((player.get_skills().get_level(Skill::PRAYER().get().id().unwrap()) as f64) / 4.0) as i32);
                        Functions::mes(&arr!([s("A sense of hopelessness fills your body...")]));
                        Functions::delay_1(2).await;
                        Functions::npcsay(player, &nez, &arr!([s("'Ere near to death ye comes now that ye has meddled in my dealings..")])).await;
                        if player.get_cache().has_key(&s("holy_water_neiz")) {
                            player.message(&s("The holy water starts smoking on the Demons skin..."));
                            Functions::npcsay(player, &nez, &arr!([s("Ahhhrhhhhhghhhh...it burns.....")])).await;
                            for i in 0..3 {
                                let current_stat: i32 = npc.get_skills().get_level(i);
                                let new_stat: i32 = current_stat - (((current_stat as f64) * 0.15) as i32);
                                npc.get_skills().set_level(i, new_stat);
                            }
                        }
                    }
                } else {
                    Functions::npcsay(player, npc, &arr!([s("Ha, ha ha! There's no need to use that on me any more..."), s("I'm cured now, remember...")])).await;
                }
            }
        })
    }
}

class! {
    pub LegendsQuestUngaduluUngadulu(LegendsQuestUngaduluUngaduluFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.LegendsQuestUngadulu$Ungadulu" [] {
        outer: LegendsQuestUngadulu,
    }
    methods {
    }
}

impl LegendsQuestUngaduluUngadulu {
    pub const EXTINGUISH_THE_FLAMES: i32 = 0;
    pub const WHO_ARE_YOU: i32 = 1;
    pub const WHERE_DO_I_GET_PURE_WATER_FROM: i32 = 2;
    pub const HOW_DO_I_GET_OUT_OF_HERE: i32 = 3;
    pub const WHAT_WILL_YOU_DO_NOW: i32 = 4;
    pub const COLLECT_SOME_YOMMI_SEEDS_FOR_GUJUO: i32 = 5;
    pub const HOW_DO_I_GROW_THE_YOMMI_TREE: i32 = 6;
    pub const WHAT_DO_YOU_KNOW_ABOUT_THE_PURE_WATER: i32 = 7;
    pub const WHERE_DO_I_PLANT_THE_SEEDS: i32 = 8;
    pub const I_HAVE_GERMINATED_THE_SEEDS: i32 = 9;
    pub const I_NEED_MORE_YOMMI_TREE_SEEDS: i32 = 10;
    pub const WHERE_CAN_I_GET_MORE_PURE_WATER: i32 = 11;
    pub const THE_MAGIC_POOL_HAS_DRIED_UP: i32 = 12;
    pub const I_AM_ON_A_QUEST_TO_GET_MORE_PURE_WATER: i32 = 13;
    pub const WHAT_DO_YOU_KNOW_ABOUT_THE_SOURCE_OF_THE_SACRED_WATER: i32 = 14;
    pub const I_HAVE_KILLED_VIYELDI: i32 = 15;
    pub const I_MET_A_SPIRIT_IN_THE_VIYELDI_CAVES: i32 = 16;
    pub const THE_SPIRIT_TOLD_ME_TO_KILL_VIYELDI: i32 = 17;
    pub const DO_YOU_KNOW_ANYTHING_ABOUT_DAGGERS: i32 = 18;
    pub const I_HAVE_KILLED_THE_SPIRIT: i32 = 19;
    pub const I_HAVE_GOT_THE_WATER: i32 = 20;
    pub const WHAT_DO_I_DO_NOW: i32 = 21;
    pub const OK_THANKS: i32 = 22;
    pub const MADE_TOTEM_POLE: i32 = 23;
    pub const WHAT_DO_TOTEM_POLE: i32 = 24;
    pub const KILLED_DEMON_AGAIN: i32 = 25;
    pub const REPLACED_EVIL_TOTEM: i32 = 26;
    pub fn new(outer: &LegendsQuestUngadulu) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
