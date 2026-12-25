// Translated from com.openrsc.server.plugins.authentic.quests.members.digsite.DigsiteExaminer by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DigsiteExaminer(DigsiteExaminerFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.digsite.DigsiteExaminer" [TalkNpcTrigger] {
        correct_answers: i32,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| DigsiteExaminer::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| DigsiteExaminer::of(this).on_talk_npc(player, n);
    }
}

impl DigsiteExaminer {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().correct_answers.set(0);
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::EXAMINER.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::EXAMINER.id() {
                self.digsite_examiner_dialogue(player, n, -1).await;
            }
        })
    }
    pub fn digsite_examiner_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::EXAMINER.id() {
                if c_id == -1 {
                    match player.get_quest_stage(ServerConstantsQuests::DIGSITE) {
                        -1 => {
                            Functions::npcsay(player, n, &arr!([s("Hi there"), s("My colleague tells me you helped to uncover"), s("A hidden altar to the god zaros"), s("A great scholar and archaeologist indeed!"), s("Good health and prosperity to you")])).await;
                            let final_menu: i32 = Functions::multi_3(player, n, &arr!([s("Thanks!"), s("I have lost my trowel!")])).await;
                            if final_menu == 1 {
                                if player.get_carried_items().has_catalog_id_2(ItemId::TROWEL.id(), &Optional::of(&Some(false))) {
                                    Functions::npcsay(player, n, &arr!([s("Really ?"), s("Look in your backpack and make sure first")])).await;
                                } else {
                                    Functions::give(player, ItemId::TROWEL.id(), 1);
                                    Functions::npcsay(player, n, &arr!([s("Deary me.. that was a good one as well"), s("It's a good job I have another"), s("Here you go")])).await;
                                }
                            }
                        }
                        0 => {
                            Functions::say_3(player, n, &arr!([s("Hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("Ah hello there"), s("I am the resident lecturer on antiquities and artifacts"), s("I also set the earth sciences exams")])).await;
                            Functions::say_3(player, n, &arr!([s("earth sciences ?")])).await;
                            Functions::npcsay(player, n, &arr!([s("That is right dear"), s("The world of RuneScape holds many wonders beneath it's surface")])).await;
                            let menu: i32 = Functions::multi_3(player, n, &arr!([s("Can I take an exam ?"), s("Interesting...")])).await;
                            if menu == 0 {
                                Functions::npcsay(player, n, &arr!([s("You can if you get this letter of recommendation stamped"), s("By the curator of varrock museum")])).await;
                                Functions::say_3(player, n, &arr!([s("Oh right, I'll see what I can do")])).await;
                                Functions::give(player, ItemId::UNSTAMPED_LETTER_OF_RECOMMENDATION.id(), 1);
                                player.update_quest_stage(ServerConstantsQuests::DIGSITE, 1);
                            } else if menu == 1 {
                                Functions::npcsay(player, n, &arr!([s("You could gain much with an understanding of the world below")])).await;
                            }
                        }
                        1 => {
                            Functions::say_3(player, n, &arr!([s("Hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("Hello again")])).await;
                            if player.get_carried_items().has_catalog_id_2(ItemId::STAMPED_LETTER_OF_RECOMMENDATION.id(), &Optional::of(&Some(false))) {
                                Functions::say_3(player, n, &arr!([s("Here is the stamped letter you asked for")])).await;
                                player.get_carried_items().remove(&Item::new(ItemId::STAMPED_LETTER_OF_RECOMMENDATION.id()));
                                player.update_quest_stage(ServerConstantsQuests::DIGSITE, 2);
                                Functions::npcsay(player, n, &arr!([s("Good good, we will begin the exam...")])).await;
                                self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM_AND_MENU_ONE).await;
                            } else {
                                Functions::npcsay(player, n, &arr!([s("I am still waiting for your stamped letter of recommendation")])).await;
                                let opt: i32 = Functions::multi_4(player, n, false, &arr!([s("I have lost the letter you gave me"), s("All right I'll try and get it")])).await;
                                if opt == 0 {
                                    Functions::say_3(player, n, &arr!([s("I have lost the letter you gave me")])).await;
                                    if player.get_carried_items().has_catalog_id_2(ItemId::UNSTAMPED_LETTER_OF_RECOMMENDATION.id(), &Optional::of(&Some(false))) {
                                        Functions::npcsay(player, n, &arr!([s("Oh now come on"), s("You have it with you!")])).await;
                                    } else {
                                        Functions::npcsay(player, n, &arr!([s("That was foolish!"), s("Take this one and keep it safe this time...")])).await;
                                        Functions::give(player, ItemId::UNSTAMPED_LETTER_OF_RECOMMENDATION.id(), 1);
                                    }
                                } else if opt == 1 {
                                    Functions::say_3(player, n, &arr!([s("All right i'll try and get it")])).await;
                                    Functions::npcsay(player, n, &arr!([s("I am sure you wont get any problems")])).await;
                                }
                            }
                        }
                        2 => {
                            Functions::say_3(player, n, &arr!([s("Hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("Hello again"), s("Are you ready for another shot at the exam ?")])).await;
                            let opt2: i32 = Functions::multi_4(player, n, false, &arr!([s("Yes I certainly am"), s("No, not at the moment")])).await;
                            if opt2 == 0 {
                                Functions::say_3(player, n, &arr!([s("Yes I certainly am")])).await;
                                self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM_AND_MENU_ONE).await;
                            } else if opt2 == 1 {
                                Functions::say_3(player, n, &arr!([s("Sorry, I didn't mean to disturb you...")])).await;
                                Functions::npcsay(player, n, &arr!([s("Oh, no problem at all")])).await;
                            }
                        }
                        3 => {
                            Functions::say_3(player, n, &arr!([s("Hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("Hi there")])).await;
                            let opt3: i32 = Functions::multi_3(player, n, &arr!([s("I am ready for the next exam section"), s("I am stuck on a question"), s("Sorry, I didn't mean to disturb you..."), s("I have lost my trowel!")])).await;
                            if opt3 == 0 {
                                self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM2_AND_MENU_ONE).await;
                            } else if opt3 == 1 {
                                Functions::npcsay(player, n, &arr!([s("Well well, have you not been doing your studies ?"), s("I am not going to give you the answers"), s("Talk to the other students and remember the answers")])).await;
                            } else if opt3 == 2 {
                                Functions::npcsay(player, n, &arr!([s("Oh, no problem at all")])).await;
                            } else if opt3 == 3 {
                                if player.get_carried_items().has_catalog_id_2(ItemId::TROWEL.id(), &Optional::of(&Some(false))) {
                                    Functions::npcsay(player, n, &arr!([s("Really ?"), s("Look in your backpack and make sure first")])).await;
                                } else {
                                    Functions::give(player, ItemId::TROWEL.id(), 1);
                                    Functions::npcsay(player, n, &arr!([s("Deary me.. that was a good one as well"), s("It's a good job I have another"), s("Here you go")])).await;
                                }
                            }
                        }
                        4 => {
                            Functions::say_3(player, n, &arr!([s("Hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("Ah hello again")])).await;
                            let opt4: i32 = Functions::multi_3(player, n, &arr!([s("I am ready for the last part of the exam"), s("I am stuck on a question"), s("Sorry, I didn't mean to disturb you..."), s("I have lost my trowel!")])).await;
                            if opt4 == 0 {
                                self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM3_AND_MENU_ONE).await;
                            } else if opt4 == 1 {
                                Functions::npcsay(player, n, &arr!([s("Well well, have you not been doing your studies ?"), s("I am not going to give you the answers"), s("Talk to the other students and remember the answers")])).await;
                            } else if opt4 == 2 {
                                Functions::npcsay(player, n, &arr!([s("Oh, no problem at all")])).await;
                            } else if opt4 == 3 {
                                if player.get_carried_items().has_catalog_id_2(ItemId::TROWEL.id(), &Optional::of(&Some(false))) {
                                    Functions::npcsay(player, n, &arr!([s("Really ?"), s("Look in your backpack and make sure first")])).await;
                                } else {
                                    Functions::give(player, ItemId::TROWEL.id(), 1);
                                    Functions::npcsay(player, n, &arr!([s("Deary me.. that was a good one as well"), s("It's a good job I have another"), s("Here you go")])).await;
                                }
                            }
                        }
                        5 | 6 => {
                            Functions::say_3(player, n, &arr!([s("Hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("Hi"), s("You have finished all the earth science exams now"), s("Congratulations on your graduation"), s("You now have free access to dig anywhere on the digsite")])).await;
                            let opt5: i32 = Functions::multi_3(player, n, &arr!([s("Thanks!"), s("I have lost my trowel!")])).await;
                            if opt5 == 1 {
                                if player.get_carried_items().has_catalog_id_2(ItemId::TROWEL.id(), &Optional::of(&Some(false))) {
                                    Functions::npcsay(player, n, &arr!([s("Really ?"), s("Look in your backpack and make sure first")])).await;
                                } else {
                                    Functions::give(player, ItemId::TROWEL.id(), 1);
                                    Functions::npcsay(player, n, &arr!([s("Deary me.. that was a good one as well"), s("It's a good job I have another"), s("Here you go")])).await;
                                }
                            }
                        }
                        _ => {}
                    }
                }
                match c_id {
                    DigsiteExaminerExaminerNPC::START_EXAM_AND_MENU_ONE => {
                        Functions::npcsay(player, n, &arr!([s("Okay, we will start with the first level exam:"), s("Earth sciences level 1 - Beginner"), s("Question 1 - Earth sciences overview..."), s("Can you tell me what earth sciences is ?")])).await;
                        self.f().correct_answers.set(0);
                        let mut menu1: i32 = 0;
                        if player.get_cache().has_key(&s("student_orange_c")) && player.get_cache().has_key(&s("student_green_c")) && player.get_cache().has_key(&s("student_purple_c")) {
                            menu1 = Functions::multi_4(player, n, false, &arr!([s("The study of the earth, It's contents and It's history"), s("The study of planets, and the history of forming worlds"), s("The combination of all skills applied to the working of the earth")])).await;
                        } else {
                            menu1 = Functions::multi_4(player, n, false, &arr!([s("The study of gardening, planting and fruiting vegetation"), s("The study of planets, and the history of worlds"), s("The combination of all skills applied to the working of the earth")])).await;
                        }
                        if menu1 == 0 {
                            if player.get_cache().has_key(&s("student_orange_c")) && player.get_cache().has_key(&s("student_green_c")) && player.get_cache().has_key(&s("student_purple_c")) {
                                Functions::say_3(player, n, &arr!([s("The study of the earth, It's contents and It's history")])).await;
                                self.f().correct_answers.add(1);
                            } else {
                                Functions::say_3(player, n, &arr!([s("The study of gardening, planting and fruiting vegetation")])).await;
                            }
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM_MENU_TWO).await;
                        } else if menu1 == 1 {
                            Functions::say_3(player, n, &arr!([s("The study of planets, and the history of forming worlds")])).await;
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM_MENU_TWO).await;
                        } else if menu1 == 2 {
                            Functions::say_3(player, n, &arr!([s("The combination of all skills applied to the working of the earth")])).await;
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM_MENU_TWO).await;
                        }
                    }
                    DigsiteExaminerExaminerNPC::START_EXAM_MENU_TWO => {
                        Functions::npcsay(player, n, &arr!([s("Okay, next question..."), s("Earth sciences level 1"), s("Question 2 - Elligibility"), s("Can you tell me what people are allowed to use the digsite ?")])).await;
                        let mut menu2: i32 = 0;
                        if player.get_cache().has_key(&s("student_orange_c")) && player.get_cache().has_key(&s("student_green_c")) && player.get_cache().has_key(&s("student_purple_c")) {
                            menu2 = Functions::multi_3(player, n, &arr!([s("Professors, students and workmen only"), s("Local residents, and contractors only"), s("All that have passed the appropriate earth sciences exam")])).await;
                        } else {
                            menu2 = Functions::multi_3(player, n, &arr!([s("Magic users, miners and their escorts"), s("Professors, students and workmen only"), s("Local residents, and contractors only")])).await;
                        }
                        if menu2 == 0 {
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM_MENU_THREE).await;
                        } else if menu2 == 1 {
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM_MENU_THREE).await;
                        } else if menu2 == 2 {
                            if player.get_cache().has_key(&s("student_orange_c")) && player.get_cache().has_key(&s("student_green_c")) && player.get_cache().has_key(&s("student_purple_c")) {
                                self.f().correct_answers.add(1);
                            }
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM_MENU_THREE).await;
                        }
                    }
                    DigsiteExaminerExaminerNPC::START_EXAM_MENU_THREE => {
                        Functions::npcsay(player, n, &arr!([s("Okay, next question..."), s("Earth sciences level 1"), s("Question 3 - Health and safety"), s("Can you tell me the proper safety points when working in a digsite ?")])).await;
                        let mut menu3: i32 = 0;
                        if player.get_cache().has_key(&s("student_orange_c")) && player.get_cache().has_key(&s("student_green_c")) && player.get_cache().has_key(&s("student_purple_c")) {
                            menu3 = Functions::multi_3(player, n, &arr!([s("Overcoats and facemasks to be worn at all times"), s("Gloves and boots to be worn at all times, proper tools must be used"), s("Protective clothing to be worn, tools kept away from site")])).await;
                        } else {
                            menu3 = Functions::multi_3(player, n, &arr!([s("Heat-resistant clothing to be worn at all times"), s("Overcoats and facemasks to be worn at all times"), s("Protective clothing to be worn, tools kept away from site")])).await;
                        }
                        if menu3 == 0 {
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM_FINAL).await;
                        } else if menu3 == 1 {
                            if player.get_cache().has_key(&s("student_orange_c")) && player.get_cache().has_key(&s("student_green_c")) && player.get_cache().has_key(&s("student_purple_c")) {
                                self.f().correct_answers.add(1);
                            }
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM_FINAL).await;
                        } else if menu3 == 2 {
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM_FINAL).await;
                        }
                    }
                    DigsiteExaminerExaminerNPC::START_EXAM_FINAL => {
                        Functions::npcsay(player, n, &arr!([s("Okay, that covers level 1 Earthsciences exam"), s("Let's see how you did...")])).await;
                        Functions::delay_1(5).await;
                        if player.get_cache().has_key(&s("student_orange_c")) && player.get_cache().has_key(&s("student_green_c")) && player.get_cache().has_key(&s("student_purple_c")) && self.f().correct_answers.get() == 3 {
                            Functions::npcsay(player, n, &arr!([s("You got all the questions correct, well done")])).await;
                            Functions::say_3(player, n, &arr!([s("Hey! Excellent!")])).await;
                            Functions::npcsay(player, n, &arr!([s("You have now passed the Earth sciences level 1 general exam"), s("Here is your certificate to prove it"), s("You also get a decent trowel to dig with")])).await;
                            Functions::npcsay(player, n, &arr!([s("Here you go...")])).await;
                            player.message(&s("The examiner hands you a trowel"));
                            Functions::give(player, ItemId::TROWEL.id(), 1);
                            Functions::give(player, ItemId::LEVEL_1_CERTIFICATE.id(), 1);
                            player.set_quest_stage(ServerConstantsQuests::DIGSITE, 3);
                            player.get_cache().remove(&s("student_orange_c"));
                            player.get_cache().remove(&s("student_green_c"));
                            player.get_cache().remove(&s("student_purple_c"));
                        } else {
                            if self.f().correct_answers.get() == 0 {
                                Functions::npcsay(player, n, &arr!([s("Oh deary me!"), s("This is appauling, none correct at all!"), s("I suggest you go and study properly...")])).await;
                                Functions::say_3(player, n, &arr!([s("Oh dear...")])).await;
                            } else if self.f().correct_answers.get() == 1 {
                                Functions::npcsay(player, n, &arr!([s("You got 1 question correct"), s("Better luck next time")])).await;
                                Functions::say_3(player, n, &arr!([s("Oh bother!")])).await;
                            } else if self.f().correct_answers.get() == 2 {
                                Functions::npcsay(player, n, &arr!([s("You got 2 questions correct"), s("Not bad, just a little more revision needed")])).await;
                                Functions::say_3(player, n, &arr!([s("Oh well...")])).await;
                            }
                        }
                    }
                    DigsiteExaminerExaminerNPC::START_EXAM2_AND_MENU_ONE => {
                        Functions::npcsay(player, n, &arr!([s("Okay, this is the next part of the earth sciences exam"), s("Earth sciences level 2- Intermediate"), s("Question 1 - Sample transportation"), s("Can you tell me how we transport samples ?")])).await;
                        self.f().correct_answers.set(0);
                        let mut exam2_menu1: i32 = 0;
                        if player.get_cache().has_key(&s("student_orange_exam2")) && player.get_cache().has_key(&s("student_green_exam2")) && player.get_cache().has_key(&s("student_purple_exam2")) {
                            exam2_menu1 = Functions::multi_3(player, n, &arr!([s("Samples ground and suspended in an acid solution"), s("Samples to be left at digsite for examination"), s("Samples taken in rough form, kept only in sealed containers")])).await;
                        } else {
                            exam2_menu1 = Functions::multi_3(player, n, &arr!([s("Samples cut and cleaned before transportation"), s("Samples ground and suspended in an acid solution"), s("Samples to be left at digsite for examination")])).await;
                        }
                        if exam2_menu1 == 0 {
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM2_MENU_TWO).await;
                        } else if exam2_menu1 == 1 {
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM2_MENU_TWO).await;
                        } else if exam2_menu1 == 2 {
                            if player.get_cache().has_key(&s("student_orange_exam2")) && player.get_cache().has_key(&s("student_green_exam2")) && player.get_cache().has_key(&s("student_purple_exam2")) {
                                self.f().correct_answers.add(1);
                            }
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM2_MENU_TWO).await;
                        }
                    }
                    DigsiteExaminerExaminerNPC::START_EXAM2_MENU_TWO => {
                        Functions::npcsay(player, n, &arr!([s("Okay, next question..."), s("Earth sciences level 2"), s("Question 2 - handling of finds"), s("What is the proper way to handle finds ?")])).await;
                        let mut exam2_menu2: i32 = 0;
                        if player.get_cache().has_key(&s("student_orange_exam2")) && player.get_cache().has_key(&s("student_green_exam2")) && player.get_cache().has_key(&s("student_purple_exam2")) {
                            exam2_menu2 = Functions::multi_3(player, n, &arr!([s("Finds must be carefully handled, and gloves worn"), s("Finds to be given to the site workmen"), s("Finds are kept together for safekeeping")])).await;
                        } else {
                            exam2_menu2 = Functions::multi_3(player, n, &arr!([s("Finds must not be handled by anyone"), s("Finds to be given to the site workmen"), s("Finds are kept together for safekeeping")])).await;
                        }
                        if exam2_menu2 == 0 {
                            if player.get_cache().has_key(&s("student_orange_exam2")) && player.get_cache().has_key(&s("student_green_exam2")) && player.get_cache().has_key(&s("student_purple_exam2")) {
                                self.f().correct_answers.add(1);
                            }
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM2_MENU_THREE).await;
                        } else if exam2_menu2 == 1 {
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM2_MENU_THREE).await;
                        } else if exam2_menu2 == 2 {
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM2_MENU_THREE).await;
                        }
                    }
                    DigsiteExaminerExaminerNPC::START_EXAM2_MENU_THREE => {
                        Functions::npcsay(player, n, &arr!([s("Okay, next question..."), s("Earth sciences level 2"), s("Question 3 - Rockpick usage"), s("Can you tell me the proper usage for a rockpick ?")])).await;
                        let mut exam2_menu3: i32 = 0;
                        if player.get_cache().has_key(&s("student_orange_exam2")) && player.get_cache().has_key(&s("student_green_exam2")) && player.get_cache().has_key(&s("student_purple_exam2")) {
                            exam2_menu3 = Functions::multi_3(player, n, &arr!([s("Rockpick must be used flat and with strong force"), s("Always handle with care, strike the rock cleanly on it's cleaving point"), s("Rockpicks to be used only in emergencies")])).await;
                        } else {
                            exam2_menu3 = Functions::multi_3(player, n, &arr!([s("Strike rock repeatedly until powdered"), s("Rockpick must be used flat and with strong force"), s("Rockpicks to be used only in emergencies")])).await;
                        }
                        if exam2_menu3 == 0 {
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM2_FINAL).await;
                        } else if exam2_menu3 == 1 {
                            if player.get_cache().has_key(&s("student_orange_exam2")) && player.get_cache().has_key(&s("student_green_exam2")) && player.get_cache().has_key(&s("student_purple_exam2")) {
                                self.f().correct_answers.add(1);
                            }
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM2_FINAL).await;
                        } else if exam2_menu3 == 2 {
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM2_FINAL).await;
                        }
                    }
                    DigsiteExaminerExaminerNPC::START_EXAM2_FINAL => {
                        Functions::npcsay(player, n, &arr!([s("Okay, that covers level 2 Earthsciences exam"), s("Let me add up your total...")])).await;
                        Functions::delay_1(3).await;
                        if player.get_cache().has_key(&s("student_orange_exam2")) && player.get_cache().has_key(&s("student_green_exam2")) && player.get_cache().has_key(&s("student_purple_exam2")) && self.f().correct_answers.get() == 3 {
                            Functions::npcsay(player, n, &arr!([s("You got all the questions correct, well done!")])).await;
                            Functions::say_3(player, n, &arr!([s("Great, I'm getting good at this")])).await;
                            Functions::npcsay(player, n, &arr!([s("You have now passed the Earth sciences level 2 intermediate exam"), s("Here is your certificate")])).await;
                            Functions::give(player, ItemId::LEVEL_2_CERTIFICATE.id(), 1);
                            player.set_quest_stage(ServerConstantsQuests::DIGSITE, 4);
                            player.get_cache().remove(&s("student_orange_exam2"));
                            player.get_cache().remove(&s("student_green_exam2"));
                            player.get_cache().remove(&s("student_purple_exam2"));
                        } else {
                            if self.f().correct_answers.get() == 0 {
                                Functions::npcsay(player, n, &arr!([s("No no no!"), s("This will not do"), s("They are all wrong, start again!")])).await;
                                Functions::say_3(player, n, &arr!([s("Oh no!")])).await;
                            } else if self.f().correct_answers.get() == 1 {
                                Functions::npcsay(player, n, &arr!([s("You got 1 question correct"), s("At least it's a start")])).await;
                                Functions::say_3(player, n, &arr!([s("Oh well...")])).await;
                            } else if self.f().correct_answers.get() == 2 {
                                Functions::npcsay(player, n, &arr!([s("You got 2 questions correct"), s("Not too bad, but you can do better...")])).await;
                                Functions::say_3(player, n, &arr!([s("Nearly got it")])).await;
                            }
                        }
                    }
                    DigsiteExaminerExaminerNPC::START_EXAM3_AND_MENU_ONE => {
                        Functions::npcsay(player, n, &arr!([s("Attention, this is the final part of the earth sciences exam"), s("Earth sciences level 3 - Advanced"), s("Question 1 - Sample preparation"), s("Can you tell me how we prepare samples ?")])).await;
                        self.f().correct_answers.set(0);
                        let mut exam3_menu1: i32 = 0;
                        if player.get_cache().has_key(&s("student_orange_exam3")) && player.get_cache().has_key(&s("student_green_exam3")) && player.get_cache().has_key(&s("student_purple_exam3")) {
                            exam3_menu1 = Functions::multi_3(player, n, &arr!([s("Samples cleaned and carried only in specimen jars"), s("Sample types catalogued and carried by hand only"), s("Samples not to be prepared by any means")])).await;
                        } else {
                            exam3_menu1 = Functions::multi_3(player, n, &arr!([s("Samples may be mixed together safely"), s("Sample types catalogued and carried by hand only"), s("Samples not to be prepared by any means")])).await;
                        }
                        if exam3_menu1 == 0 {
                            if player.get_cache().has_key(&s("student_orange_exam3")) && player.get_cache().has_key(&s("student_green_exam3")) && player.get_cache().has_key(&s("student_purple_exam3")) {
                                self.f().correct_answers.add(1);
                            }
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM3_MENU_TWO).await;
                        } else if exam3_menu1 == 1 {
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM3_MENU_TWO).await;
                        } else if exam3_menu1 == 2 {
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM3_MENU_TWO).await;
                        }
                    }
                    DigsiteExaminerExaminerNPC::START_EXAM3_MENU_TWO => {
                        Functions::npcsay(player, n, &arr!([s("Okay, next question..."), s("Earth sciences level 3"), s("Question 2 - Specimen brush use"), s("What is the proper way to use the specimen brush ?")])).await;
                        let mut exam3_menu2: i32 = 0;
                        if player.get_cache().has_key(&s("student_orange_exam3")) && player.get_cache().has_key(&s("student_green_exam3")) && player.get_cache().has_key(&s("student_purple_exam3")) {
                            exam3_menu2 = Functions::multi_3(player, n, &arr!([s("Brush carefully and slowly, using short strokes"), s("Brush pre-cleaned samples only"), s("Brush quickly and with force")])).await;
                        } else {
                            exam3_menu2 = Functions::multi_3(player, n, &arr!([s("Brush quickly using a wet brush"), s("Brush pre-cleaned samples only"), s("Brush quickly and with force")])).await;
                        }
                        if exam3_menu2 == 0 {
                            if player.get_cache().has_key(&s("student_orange_exam3")) && player.get_cache().has_key(&s("student_green_exam3")) && player.get_cache().has_key(&s("student_purple_exam3")) {
                                self.f().correct_answers.add(1);
                            }
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM3_MENU_THREE).await;
                        } else if exam3_menu2 == 1 {
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM3_MENU_THREE).await;
                        } else if exam3_menu2 == 2 {
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM3_MENU_THREE).await;
                        }
                    }
                    DigsiteExaminerExaminerNPC::START_EXAM3_MENU_THREE => {
                        Functions::npcsay(player, n, &arr!([s("Okay, next question..."), s("Earth sciences level 3"), s("Question 3 - Advanced techniques"), s("Can you tell me the proper technique for dealing with bones ?")])).await;
                        let mut exam3_menu3: i32 = 0;
                        if player.get_cache().has_key(&s("student_orange_exam3")) && player.get_cache().has_key(&s("student_green_exam3")) && player.get_cache().has_key(&s("student_purple_exam3")) {
                            exam3_menu3 = Functions::multi_3(player, n, &arr!([s("Bones must be suspended in a sterile solution"), s("Bones to be ground and tested for mineral content"), s("Handle bones very carefully, and keep away from other samples")])).await;
                        } else {
                            exam3_menu3 = Functions::multi_3(player, n, &arr!([s("Bones must not be taken from the digsite"), s("Bones must be suspended in a sterile solution"), s("Bones to be ground and tested for mineral content")])).await;
                        }
                        if exam3_menu3 == 0 {
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM3_FINAL).await;
                        } else if exam3_menu3 == 1 {
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM3_FINAL).await;
                        } else if exam3_menu3 == 2 {
                            if player.get_cache().has_key(&s("student_orange_exam3")) && player.get_cache().has_key(&s("student_green_exam3")) && player.get_cache().has_key(&s("student_purple_exam3")) {
                                self.f().correct_answers.add(1);
                            }
                            self.digsite_examiner_dialogue(player, n, DigsiteExaminerExaminerNPC::START_EXAM3_FINAL).await;
                        }
                    }
                    DigsiteExaminerExaminerNPC::START_EXAM3_FINAL => {
                        Functions::npcsay(player, n, &arr!([s("Okay, that concludes level 3 Earthsciences exam"), s("Let me add up the results...\"")])).await;
                        Functions::delay_1(3).await;
                        if player.get_cache().has_key(&s("student_orange_exam3")) && player.get_cache().has_key(&s("student_green_exam3")) && player.get_cache().has_key(&s("student_purple_exam3")) && self.f().correct_answers.get() == 3 {
                            Functions::npcsay(player, n, &arr!([s("You got all the questions correct, well done!")])).await;
                            Functions::say_3(player, n, &arr!([s("Hooray!")])).await;
                            Functions::npcsay(player, n, &arr!([s("Congratulations, You have now passed the Earth sciences level 3 advanced exam"), s("Here is your level 3 certificate")])).await;
                            Functions::give(player, ItemId::LEVEL_3_CERTIFICATE.id(), 1);
                            Functions::say_3(player, n, &arr!([s("I can dig wherever I want now...")])).await;
                            player.get_cache().remove(&s("student_orange_exam3"));
                            player.get_cache().remove(&s("student_green_exam3"));
                            player.get_cache().remove(&s("student_purple_exam3"));
                            player.set_quest_stage(ServerConstantsQuests::DIGSITE, 5);
                        } else {
                            if self.f().correct_answers.get() == 0 {
                                Functions::npcsay(player, n, &arr!([s("I cannot believe this!"), s("Absolutely none right at all"), s("I doubt you did any research before you took this exam...")])).await;
                                Functions::say_3(player, n, &arr!([s("Ah...yes...erm...."), s("I think I had better go and revise first!")])).await;
                            } else if self.f().correct_answers.get() == 1 {
                                Functions::npcsay(player, n, &arr!([s("You got 1 question correct"), s("Try harder!")])).await;
                                Functions::say_3(player, n, &arr!([s("Oh bother!")])).await;
                            } else if self.f().correct_answers.get() == 2 {
                                Functions::npcsay(player, n, &arr!([s("You got 2 questions correct"), s("A little more study and you will pass it")])).await;
                                Functions::say_3(player, n, &arr!([s("I'm nearly there...")])).await;
                            }
                        }
                    }
                    _ => {}
                }
            }
        })
    }
}

class! {
    pub DigsiteExaminerExaminerNPC(DigsiteExaminerExaminerNPCFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.digsite.DigsiteExaminer$ExaminerNPC" [] {
        outer: DigsiteExaminer,
    }
    methods {
    }
}

impl DigsiteExaminerExaminerNPC {
    pub const START_EXAM_AND_MENU_ONE: i32 = 0;
    pub const START_EXAM_MENU_TWO: i32 = 1;
    pub const START_EXAM_MENU_THREE: i32 = 2;
    pub const START_EXAM_FINAL: i32 = 3;
    pub const START_EXAM2_AND_MENU_ONE: i32 = 4;
    pub const START_EXAM2_MENU_TWO: i32 = 5;
    pub const START_EXAM2_MENU_THREE: i32 = 6;
    pub const START_EXAM2_FINAL: i32 = 7;
    pub const START_EXAM3_AND_MENU_ONE: i32 = 8;
    pub const START_EXAM3_MENU_TWO: i32 = 9;
    pub const START_EXAM3_MENU_THREE: i32 = 10;
    pub const START_EXAM3_FINAL: i32 = 11;
    pub fn new(outer: &DigsiteExaminer) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
