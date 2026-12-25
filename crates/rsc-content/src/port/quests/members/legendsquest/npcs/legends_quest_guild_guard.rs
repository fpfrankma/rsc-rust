// Translated from com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.LegendsQuestGuildGuard by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LegendsQuestGuildGuard(LegendsQuestGuildGuardFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.LegendsQuestGuildGuard" [TalkNpcTrigger, OpLocTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LegendsQuestGuildGuard::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| LegendsQuestGuildGuard::of(this).on_talk_npc(player, n);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| LegendsQuestGuildGuard::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| LegendsQuestGuildGuard::of(this).on_op_loc(player, obj, command);
    }
}

impl LegendsQuestGuildGuard {
    pub const MITHRIL_GATES: i32 = 1079;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn legends_guard_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::LEGENDS_GUILD_GUARD.id() {
                if c_id == -1 {
                    match player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) {
                        0 => {
                            Functions::npcsay(player, n, &arr!([player.get_text(&s("LegendsQuestGuildGuardYesHowCanIHelpYou"))])).await;
                            let menu: i32 = Functions::multi_3(player, n, &arr!([s("What is this place?"), s("How do I get in here?"), s("Can I speak to someone in charge?"), s("It's Ok thanks.")])).await;
                            if menu == 0 {
                                self.legends_guard_dialogue(player, n, LegendsQuestGuildGuardLegendsGuard::WHAT_IS_THIS_PLACE).await;
                            } else if menu == 1 {
                                self.legends_guard_dialogue(player, n, LegendsQuestGuildGuardLegendsGuard::HOW_DO_I_GET_IN_HERE).await;
                            } else if menu == 2 {
                                self.legends_guard_dialogue(player, n, LegendsQuestGuildGuardLegendsGuard::CAN_I_SPEAK_TO_SOMEONE_IN_CHARGE).await;
                            } else if menu == 3 {
                                self.legends_guard_dialogue(player, n, LegendsQuestGuildGuardLegendsGuard::ITS_OK_THANKS).await;
                            }
                        }
                        1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 => {
                            player.message(&s("A guard nods at you as you walk past."));
                            Functions::npcsay(player, n, &arr!([player.get_text(&s("LegendsQuestGuildGuardHopeTheQuestIsGoingWell"))])).await;
                        }
                        11 | -1 => {
                            player.message(&s("The guards Salute you as you walk past."));
                            Functions::npcsay(player, n, &arr!([s("! ! ! Attention ! ! !"), s("Legends Guild Member Approaching")])).await;
                            self.open_gates(player);
                        }
                        _ => {}
                    }
                }
                match c_id {
                    LegendsQuestGuildGuardLegendsGuard::WHAT_IS_THIS_PLACE => {
                        Functions::npcsay(player, n, &arr!([player.get_text(&s("LegendsQuestGuildGuardThisIsTheLegendsGuild")), s("Legendary RuneScape citizens are invited on a quest"), s("in order to become members of the guild.")])).await;
                        let opt: i32 = Functions::multi_3(player, n, &arr!([s("Can I go on the quest?"), s("What kind of quest is it?")])).await;
                        if opt == 0 {
                            self.legends_guard_dialogue(player, n, LegendsQuestGuildGuardLegendsGuard::CAN_I_GO_ON_THE_QUEST).await;
                        } else if opt == 1 {
                            self.legends_guard_dialogue(player, n, LegendsQuestGuildGuardLegendsGuard::WHAT_KIND_OF_QUEST_IS_IT).await;
                        }
                    }
                    LegendsQuestGuildGuardLegendsGuard::HOW_DO_I_GET_IN_HERE => {
                        Functions::npcsay(player, n, &arr!([player.get_text(&s("LegendsQuestGuildGuardHowDoIGetInHereWell")), s("you'll need to be a legendary citizen of RuneScape."), s("If you want to use the Legends Hall, "), s("you'll be invited to complete a quest."), s("Once you have completed that Quest,"), s("you'll be a fully fledged member of the Guild.")])).await;
                        let opt2: i32 = Functions::multi_3(player, n, &arr!([s("What is this place?"), s("Can I speak to someone in charge?"), s("Can I go on the quest?")])).await;
                        if opt2 == 0 {
                            self.legends_guard_dialogue(player, n, LegendsQuestGuildGuardLegendsGuard::WHAT_IS_THIS_PLACE).await;
                        } else if opt2 == 1 {
                            self.legends_guard_dialogue(player, n, LegendsQuestGuildGuardLegendsGuard::CAN_I_SPEAK_TO_SOMEONE_IN_CHARGE).await;
                        } else if opt2 == 2 {
                            self.legends_guard_dialogue(player, n, LegendsQuestGuildGuardLegendsGuard::CAN_I_GO_ON_THE_QUEST).await;
                        }
                    }
                    LegendsQuestGuildGuardLegendsGuard::CAN_I_SPEAK_TO_SOMEONE_IN_CHARGE => {
                        Functions::npcsay(player, n, &arr!([player.get_text(&s("LegendsQuestGuildGuardCanISpeakToSomeoneInChargeWell")), s("Radimus Erkle is the Grand Vizier of the Legends Guild."), s("He's a very busy man."), s("And he'll only talk to those people eligible for the quest.")])).await;
                        let opt3: i32 = Functions::multi_3(player, n, &arr!([s("Can I go on the quest?"), s("What kind of quest is it?")])).await;
                        if opt3 == 0 {
                            self.legends_guard_dialogue(player, n, LegendsQuestGuildGuardLegendsGuard::CAN_I_GO_ON_THE_QUEST).await;
                        } else if opt3 == 1 {
                            self.legends_guard_dialogue(player, n, LegendsQuestGuildGuardLegendsGuard::WHAT_KIND_OF_QUEST_IS_IT).await;
                        }
                    }
                    LegendsQuestGuildGuardLegendsGuard::ITS_OK_THANKS => {
                        Functions::npcsay(player, n, &arr!([player.get_text(&s("LegendsQuestGuildGuardVeryWell"))])).await;
                    }
                    LegendsQuestGuildGuardLegendsGuard::CAN_I_GO_ON_THE_QUEST => {
                        Functions::mes(&arr!([s("The guard gets out a scroll of paper and starts looking through it.")]));
                        Functions::delay_1(3).await;
                        if player.get_quest_points() >= 107 && player.get_quest_stage(ServerConstantsQuests::HEROS_QUEST) == -1 && player.get_quest_stage(ServerConstantsQuests::FAMILY_CREST) == -1 && player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == -1 && player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) == -1 && player.get_quest_stage(ServerConstantsQuests::WATERFALL_QUEST) == -1 {
                            Functions::npcsay(player, n, &arr!([s("Well, it looks as if you are eligable for the quest."), s("Grand Vizier Erkle will give you the details about the quest."), s("You can go and talk to him about it if you like?")])).await;
                            let opt4: i32 = Functions::multi_3(player, n, &arr!([s("Who is Grand Vizier Erkle?"), s("Yes, I'd like to talk to Grand Vizier Erkle."), s("Some other time perhaps.")])).await;
                            if opt4 == 0 {
                                self.legends_guard_dialogue(player, n, LegendsQuestGuildGuardLegendsGuard::WHO_IS_GRAND_VIZIER_ERKLE).await;
                            } else if opt4 == 1 {
                                self.legends_guard_dialogue(player, n, LegendsQuestGuildGuardLegendsGuard::LIKE_TO_TALK_TO_GVE).await;
                            }
                        } else {
                            Functions::npcsay(player, n, &arr!([s("I'm very sorry,"), s("But you need to complete more quests before you qualify."), s("You also need to have 107 quest points.")])).await;
                            let deny_menu: i32 = Functions::multi_3(player, n, &arr!([s("Which quests do I need to complete?"), s("Ok thanks.")])).await;
                            if deny_menu == 0 {
                                Functions::npcsay(player, n, &arr!([s("You need to complete the...")])).await;
                                if player.get_quest_stage(ServerConstantsQuests::HEROS_QUEST) != -1 {
                                    Functions::npcsay(player, n, &arr!([s("Hero's Quest.")])).await;
                                }
                                if player.get_quest_stage(ServerConstantsQuests::FAMILY_CREST) != -1 {
                                    Functions::npcsay(player, n, &arr!([s("Family Crest Quest.")])).await;
                                }
                                if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) != -1 {
                                    Functions::npcsay(player, n, &arr!([s("Shilo Village Quest.")])).await;
                                }
                                if player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) != -1 {
                                    Functions::npcsay(player, n, &arr!([s("Underground Pass Quest.")])).await;
                                }
                                if player.get_quest_stage(ServerConstantsQuests::WATERFALL_QUEST) != -1 {
                                    Functions::npcsay(player, n, &arr!([s("Waterfall Quest.")])).await;
                                }
                                if player.get_quest_points() < 107 {
                                    Functions::npcsay(player, n, &arr!([s("You also need to have 107 Quest Points as well!")])).await;
                                }
                                Functions::npcsay(player, n, &arr!([s("They don't call it the Legends Guild for nothing you know!"), s("Best of luck if you intend to become a member!")])).await;
                            } else if deny_menu == 1 {
                                Functions::npcsay(player, n, &arr!([s("That's no problem..."), s("Best of luck if you intend to become a member!")])).await;
                            }
                        }
                    }
                    LegendsQuestGuildGuardLegendsGuard::WHAT_KIND_OF_QUEST_IS_IT => {
                        Functions::npcsay(player, n, &arr!([player.get_text(&s("LegendsQuestGuildGuardWellToBeHonestImNotReallySure")), s("You'll need to talk to Grand Vizier Erkle to find that out.")])).await;
                        let opt4: i32 = Functions::multi_4(player, n, false, &arr!([s("Can I go on the quest?"), s("Thanks for your help.")])).await;
                        if opt4 == 0 {
                            Functions::say_3(player, n, &arr!([s("Can I go on the quest?")])).await;
                            self.legends_guard_dialogue(player, n, LegendsQuestGuildGuardLegendsGuard::CAN_I_GO_ON_THE_QUEST).await;
                        } else if opt4 == 1 {
                            Functions::say_3(player, n, &arr!([s("Thanks for your help")])).await;
                            Functions::npcsay(player, n, &arr!([s("You're welcome..")])).await;
                            player.message(&s("The Guard marches off on patrol again."));
                        }
                    }
                    LegendsQuestGuildGuardLegendsGuard::WHO_IS_GRAND_VIZIER_ERKLE => {
                        Functions::npcsay(player, n, &arr!([s("He is the head of the Legends Guild."), s("His full name is Radimus Erkle."), s("Would you like to talk to him about the quest?")])).await;
                        let opt5: i32 = Functions::multi_4(player, n, false, &arr!([s("Yes, I'd like to talk to Grand Vizier Erkle."), s("Some other time perhaps.")])).await;
                        if opt5 == 0 {
                            Functions::say_3(player, n, &arr!([s("Yes, I'd like to talk to Grand Vizier Erkle.")])).await;
                            self.legends_guard_dialogue(player, n, LegendsQuestGuildGuardLegendsGuard::LIKE_TO_TALK_TO_GVE).await;
                        } else if opt5 == 1 {
                            Functions::say_3(player, n, &arr!([s("Some other time perhaps")])).await;
                        }
                    }
                    LegendsQuestGuildGuardLegendsGuard::LIKE_TO_TALK_TO_GVE => {
                        Functions::npcsay(player, n, &arr!([s("Ok, very well..."), s("You need  to go into the building on the left, he's in his study.")])).await;
                        player.message(&s("The guard unlocks the gate and opens it for you."));
                        Functions::npcsay(player, n, &arr!([s("Good Luck!")])).await;
                        self.open_gates(player);
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn open_gates(&self, player: &Player) {
        let the_gate: GameObject = player.get_world().get_region_manager().get_region(&Point::location(512, 550)).get_game_object_2(&Point::location(512, 550), player);
        if the_gate.get_id() == LegendsQuestGuildGuard::MITHRIL_GATES {
            Functions::changeloc_3(&the_gate, 640 * 4, 181);
        }
        player.teleport(513, 549);
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::LEGENDS_GUILD_GUARD.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::LEGENDS_GUILD_GUARD.id() {
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 0 {
                    Functions::mes(&arr!([s("You approach a nearby guard...")]));
                    Functions::delay_1(2).await;
                }
                self.legends_guard_dialogue(player, n, -1).await;
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == LegendsQuestGuildGuard::MITHRIL_GATES;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == LegendsQuestGuildGuard::MITHRIL_GATES {
                if command.equals(&s("open")) {
                    if player.get_y() <= 550 {
                        Functions::changeloc_3(obj, 640 * 4, 181);
                        player.teleport(513, 552);
                        return;
                    }
                    let legends_guard: Npc = Functions::ifnearvisnpc(player, NpcId::LEGENDS_GUILD_GUARD.id(), 5);
                    match player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) {
                        0 => {
                            if !legends_guard.is_null() {
                                Functions::mes(&arr!([s("A nearby guard approaches you...")]));
                                Functions::delay_1(2).await;
                                legends_guard.initialize_talk_script(player);
                            } else {
                                player.message(&s("The guards is currently busy."));
                            }
                        }
                        1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 => {
                            if !legends_guard.is_null() {
                                player.message(&s("A guard nods at you as you walk past."));
                                Functions::npcsay(player, &legends_guard, &arr!([player.get_text(&s("LegendsQuestGuildGuardHopeTheQuestIsGoingWell"))])).await;
                            }
                            self.open_gates(player);
                        }
                        11 | -1 => {
                            if !legends_guard.is_null() {
                                player.message(&s("The guards Salute you as you walk past."));
                                Functions::npcsay(player, &legends_guard, &arr!([s("! ! ! Attention ! ! !"), s("Legends Guild Member Approaching")])).await;
                            }
                            self.open_gates(player);
                        }
                        _ => {}
                    }
                } else if command.equals(&s("search")) {
                    Functions::mes(&arr!([s("The gates to the Legends Guild are made from wrought Mithril.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("A small path leads away up to a very grandiose building.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("To the left is a smaller out building, but it is no less impressive.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("All the buildings are set in wonderfully landscaped gardens.")]));
                    Functions::delay_1(2).await;
                    player.message(&s("Two well dressed guards seem to be guarding the gate."));
                }
            }
        })
    }
}

class! {
    pub LegendsQuestGuildGuardLegendsGuard(LegendsQuestGuildGuardLegendsGuardFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.LegendsQuestGuildGuard$LegendsGuard" [] {
        outer: LegendsQuestGuildGuard,
    }
    methods {
    }
}

impl LegendsQuestGuildGuardLegendsGuard {
    pub const WHAT_IS_THIS_PLACE: i32 = 0;
    pub const HOW_DO_I_GET_IN_HERE: i32 = 1;
    pub const CAN_I_SPEAK_TO_SOMEONE_IN_CHARGE: i32 = 2;
    pub const ITS_OK_THANKS: i32 = 3;
    pub const CAN_I_GO_ON_THE_QUEST: i32 = 4;
    pub const WHAT_KIND_OF_QUEST_IS_IT: i32 = 5;
    pub const WHO_IS_GRAND_VIZIER_ERKLE: i32 = 6;
    pub const LIKE_TO_TALK_TO_GVE: i32 = 7;
    pub fn new(outer: &LegendsQuestGuildGuard) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
