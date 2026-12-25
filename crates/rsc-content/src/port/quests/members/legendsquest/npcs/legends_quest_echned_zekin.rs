// Translated from com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.LegendsQuestEchnedZekin by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LegendsQuestEchnedZekin(LegendsQuestEchnedZekinFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.LegendsQuestEchnedZekin" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LegendsQuestEchnedZekin::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| LegendsQuestEchnedZekin::of(this).on_talk_npc(player, n);
    }
}

impl LegendsQuestEchnedZekin {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::ECHNED_ZEKIN.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::ECHNED_ZEKIN.id() {
                self.echned_dialogue(player, n, -1).await;
            }
        })
    }
    pub fn holy_force_spell<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("You thrust the Holy Force spell in front of the spirit.")]));
            Functions::delay_1(3).await;
            Functions::mes_2(n, &arr!([s("A bright, holy light streams out from the paper spell.")]));
            Functions::delay_1(2).await;
            if player.get_cache().has_key(&s("already_cast_holy_spell")) {
                Functions::npcsay(player, n, &arr!([s("Argghhhhh...not again....!")])).await;
            } else {
                Functions::npcsay(player, n, &arr!([s("Argghhhhh...noooooo!")])).await;
                player.get_cache().store(&s("already_cast_holy_spell"), Some(true));
            }
        })
    }
    pub fn nezi_attack<'a>(&'a self, player: &'a Player, n: &'a Npc, use_holy_spell: bool) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_cache().has_key(&s("ran_from_2nd_nezi")) {
                Functions::npcsay(player, n, &arr!([s("You have returned and I am ready for you...")])).await;
            }
            Functions::npcsay(player, n, &arr!([s("I will now reveal myself and spell out your doom.")])).await;
            let former_npc_x: i32 = n.get_x();
            let former_npc_y: i32 = n.get_y();
            if !n.is_null() {
                n.remove();
            }
            let second_nezikchened: Npc = Functions::addnpc_int_int_int_int_player(NpcId::NEZIKCHENED.id(), former_npc_x, former_npc_y, TimeUnit::SECONDS.to_millis(500) as i32, player);
            if !second_nezikchened.is_null() {
                if use_holy_spell {
                    self.holy_force_spell(player, &second_nezikchened).await;
                    Functions::mes_2(&second_nezikchened, &arr!([s("The spirit lets out an unearthly, blood curdling scream...")]));
                    Functions::delay_1(2).await;
                    Functions::mes_2(&second_nezikchened, &arr!([s("The spell seems to weaken the Demon.")]));
                    Functions::delay().await;
                    second_nezikchened.get_skills().set_level(Skill::DEFENSE().get().id().unwrap(), second_nezikchened.get_skills().get_level(Skill::DEFENSE().get().id().unwrap()) - 5);
                }
                second_nezikchened.start_combat(player);
                if use_holy_spell {
                    let new_pray: i32 = f64::ceil((player.get_skills().get_level(Skill::PRAYER().get().id().unwrap()) as f64) / 2.0) as i32;
                    if player.get_skills().get_level(Skill::PRAYER().get().id().unwrap()) - new_pray < 30 {
                        Functions::mes(&arr!([s("A sense of fear comes over you ")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("You feel a sense of loss...")]));
                        Functions::delay_1(2).await;
                    } else {
                        Functions::mes(&arr!([s("An intense sense of fear comes over you ")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("You feel a great sense of loss...")]));
                        Functions::delay_1(2).await;
                    }
                    player.get_skills().set_level(Skill::PRAYER().get().id().unwrap(), new_pray);
                    Functions::delay_1(11).await;
                    Functions::mes(&arr!([s("The Demon takes out a dark dagger and throws it at you...")]));
                    Functions::delay_1(2).await;
                    if DataConversions::random(0, 1) == 1 {
                        Functions::mes(&arr!([s("The dagger hits you with an agonising blow...")]));
                        Functions::delay_1(2).await;
                        player.damage(14);
                    } else {
                        Functions::mes(&arr!([s("But you neatly manage to dodge the attack.")]));
                        Functions::delay().await;
                    }
                } else {
                    Functions::mes(&arr!([s("A terrible fear comes over you. ")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("You feel a terrible sense of loss...")]));
                    Functions::delay_1(2).await;
                    player.get_skills().set_level(Skill::PRAYER().get().id().unwrap(), 0);
                }
            }
        })
    }
    pub fn echned_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::ECHNED_ZEKIN.id() {
                if c_id == -1 {
                    match player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) {
                        7 => {
                            if player.get_cache().has_key(&s("gave_glowing_dagger")) {
                                self.nezi_attack(player, n, player.get_carried_items().has_catalog_id_2(ItemId::HOLY_FORCE_SPELL.id(), &Optional::of(&Some(false)))).await;
                                return;
                            }
                            if player.get_carried_items().has_catalog_id_2(ItemId::HOLY_FORCE_SPELL.id(), &Optional::of(&Some(false))) {
                                Functions::npcsay(player, n, &arr!([s("Something seems different about you..."), s("Your sense of purpose seems not bent to my will..."), s("Give me the dagger that you used to slay Viyeldi or taste my wrath!")])).await;
                                let force_menu: i32 = Functions::multi_3(player, n, &arr!([s("I don't have the dagger."), s("I haven't slayed Viyeldi yet."), s("I have something else in mind!"), s("I have to be going...")])).await;
                                if force_menu == 0 {
                                    self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::I_DONT_HAVE_THE_DAGGER).await;
                                } else if force_menu == 1 {
                                    self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::I_HAVE_NOT_SLAYED_VIYELDI_YET).await;
                                } else if force_menu == 2 {
                                    self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::I_HAVE_SOMETHING_ELSE_IN_MIND).await;
                                } else if force_menu == 3 {
                                    self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::I_HAVE_TO_BE_GOING).await;
                                }
                            } else if player.get_carried_items().has_catalog_id_2(ItemId::GLOWING_DARK_DAGGER.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::HOLY_FORCE_SPELL.id(), &Optional::of(&Some(false))) {
                                Functions::npcsay(player, n, &arr!([s("Aha, I see you have completed your task. "), s("I'll take that dagger from you now.")])).await;
                                player.get_carried_items().remove(&Item::new(ItemId::GLOWING_DARK_DAGGER.id()));
                                if !player.get_cache().has_key(&s("gave_glowing_dagger")) {
                                    player.get_cache().store(&s("gave_glowing_dagger"), Some(true));
                                }
                                Functions::mes_2(n, &arr!([s("The formless shape of Echned Zekin takes the dagger from you.")]));
                                Functions::delay_1(2).await;
                                Functions::mes_2(n, &arr!([s("As a ghostly hand envelopes the dagger, something seems to move")]));
                                Functions::delay_1(2).await;
                                Functions::mes_2(n, &arr!([s("from the black weapon into the floating figure...")]));
                                Functions::delay_1(2).await;
                                Functions::npcsay(player, n, &arr!([s("Aahhhhhhhhh! As I take the spirit of one departed,"), s("I will now reveal myself and spell out your doom.")])).await;
                                Functions::mes_2(n, &arr!([s("A terrible fear comes over you. ")]));
                                Functions::delay_1(2).await;
                                let former_npc_x: i32 = n.get_x();
                                let former_npc_y: i32 = n.get_y();
                                if !n.is_null() {
                                    n.remove();
                                }
                                let second_nezikchened: Npc = Functions::addnpc_int_int_int_int_player(NpcId::NEZIKCHENED.id(), former_npc_x, former_npc_y, TimeUnit::SECONDS.to_millis(500) as i32, player);
                                if !second_nezikchened.is_null() {
                                    Functions::delay().await;
                                    second_nezikchened.start_combat(player);
                                    player.message(&s("You feel a terrible sense of loss..."));
                                    player.get_skills().set_level(Skill::PRAYER().get().id().unwrap(), 0);
                                }
                            } else if player.get_carried_items().has_catalog_id_2(ItemId::DARK_DAGGER.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::GLOWING_DARK_DAGGER.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::HOLY_FORCE_SPELL.id(), &Optional::of(&Some(false))) {
                                Functions::mes(&arr!([s("The shapeless entity of Echned Zekin appears in front of you.")]));
                                Functions::delay_1(3).await;
                                Functions::npcsay(player, n, &arr!([s("Why do you return when your task is still incomplete?")])).await;
                                Functions::mes(&arr!([s("There is an undercurrent of anger in his voice.")]));
                                Functions::delay_1(3).await;
                                let menu: i32 = Functions::multi_3(player, n, &arr!([s("Who am I supposed to kill again?"), s("Er I've had second thoughts."), s("I have to be going...")])).await;
                                if menu == 0 {
                                    self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::WHO_AM_I_SUPPOSED_TO_KILL_AGAIN).await;
                                } else if menu == 1 {
                                    self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::ER_IVE_HAD_SECOND_THOUGHTS).await;
                                } else if menu == 2 {
                                    self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::I_HAVE_TO_BE_GOING).await;
                                }
                            } else {
                                Functions::mes_2(n, &arr!([s("In a rasping, barely audible voice you hear the entity speak.")]));
                                Functions::delay_1(2).await;
                                Functions::npcsay(player, n, &arr!([s("Who disturbs the rocks of Zekin?")])).await;
                                Functions::mes_2(n, &arr!([s("There seems to be something slightly familiar about this presence.")]));
                                Functions::delay_1(2).await;
                                let menu: i32 = Functions::multi_3(player, n, &arr!([s("Er...me?"), s("Who's asking?")])).await;
                                if menu == 0 {
                                    Functions::npcsay(player, n, &arr!([s("So, you desire the water that flows here?")])).await;
                                    let opt1: i32 = Functions::multi_3(player, n, &arr!([s("Yes, I need it for my quest."), s("Not really, I just wondered if I could push that big rock.")])).await;
                                    if opt1 == 0 {
                                        Functions::npcsay(player, n, &arr!([s("The water babbles so loudly and I am already so tortured."), s("I cannot abide the sound so I have stoppered the streams..."), s("Care you not for my torment and pain?")])).await;
                                        let opt4: i32 = Functions::multi_3(player, n, &arr!([s("Why are you tortured?"), s("What can I do about that?")])).await;
                                        if opt4 == 0 {
                                            self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::WHY_ARE_YOU_TORTURED).await;
                                        } else if opt4 == 1 {
                                            self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::WHAT_CAN_I_DO_ABOUT_THAT).await;
                                        }
                                    } else if opt1 == 1 {
                                        Functions::npcsay(player, n, &arr!([s("The rock must remain, it stoppers the waters that babble."), s("The noise troubles my soul and I seek some rest..."), s("rest from this terrible torture...")])).await;
                                        let opt2: i32 = Functions::multi_3(player, n, &arr!([s("Why are you tortured?"), s("What can I do about that?")])).await;
                                        if opt2 == 0 {
                                            self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::WHY_ARE_YOU_TORTURED).await;
                                        } else if opt2 == 1 {
                                            self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::WHAT_CAN_I_DO_ABOUT_THAT).await;
                                        }
                                    }
                                } else if menu == 1 {
                                    Functions::mes_2(n, &arr!([s("The hooded, headless figure faces you...it's quite unnerving..")]));
                                    Functions::delay_1(2).await;
                                    Functions::npcsay(player, n, &arr!([s("I am Echned Zekin...and I seek peace from my eternal torture...")])).await;
                                    let opt3: i32 = Functions::multi_3(player, n, &arr!([s("What can I do about that?"), s("Do I know you?"), s("Why are you tortured?")])).await;
                                    if opt3 == 0 {
                                        self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::WHAT_CAN_I_DO_ABOUT_THAT).await;
                                    } else if opt3 == 1 {
                                        Functions::npcsay(player, n, &arr!([s("I am long since dead and buried, lost in the passages of time."), s("Long since have my kin departed and have I been forgotten..."), s("It is unlikely that you know me..."), s("I am a poor tortured soul looking for rest and eternal peace...")])).await;
                                        let opt5: i32 = Functions::multi_3(player, n, &arr!([s("Why are you tortured?"), s("What can I do about that?")])).await;
                                        if opt5 == 0 {
                                            self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::WHY_ARE_YOU_TORTURED).await;
                                        } else if opt5 == 1 {
                                            self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::WHAT_CAN_I_DO_ABOUT_THAT).await;
                                        }
                                    } else if opt3 == 2 {
                                        self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::WHY_ARE_YOU_TORTURED).await;
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
                match c_id {
                    LegendsQuestEchnedZekinEchned::WHAT_CAN_I_DO_ABOUT_THAT => {
                        Functions::npcsay(player, n, &arr!([s("I was brutally murdered by a viscious man called Viyeldi"), s("I sense his presence near by, but I know that he is no longer living"), s("My spirit burns with the need for revenge, I shall not rest while"), s("I sense his spirit still."), s("If you seek the pure water, you must ensure he meets his end."), s("If not, you will never see the source and your journey back must ye start."), s("What is your answer? Will ye put an end to Viyeldi for me?")])).await;
                        let sub_menu2: i32 = Functions::multi_3(player, n, &arr!([s("I'll do what I must to get the water."), s("No, I won't take someone's life for you.")])).await;
                        if sub_menu2 == 0 {
                            self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::I_WILL_DO_WHAT_I_MUST_TO_GET_THE_WATER).await;
                        } else if sub_menu2 == 1 {
                            self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::I_WONT_TAKE_SOMEONES_LIFE_FOR_YOU).await;
                        }
                    }
                    LegendsQuestEchnedZekinEchned::WHY_ARE_YOU_TORTURED => {
                        Functions::npcsay(player, n, &arr!([s("I was robbed of my life by a cruel man called Viyeldi"), s("And I hunger for revenge upon him...."), s("It is long since I have walked this world looking for him"), s("to haunt him and raise terror in his life..."), s("but tragedy of tragedies, his spirit is neither living or dead"), s("he serves the needs of the source."), s("He died trying to collect the water from this stream,"), s("and now I hang in torment for eternity.")])).await;
                        let sub_menu: i32 = Functions::multi_3(player, n, &arr!([s("What can I do about that?"), s("Can't I just get some water?")])).await;
                        if sub_menu == 0 {
                            self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::WHAT_CAN_I_DO_ABOUT_THAT).await;
                        } else if sub_menu == 1 {
                            Functions::npcsay(player, n, &arr!([s("Yes, you may get some water, but first you must help me."), s("Revenge is the only thing that keeps my spirit in this place"), s("help me take vengeance on Viyeldi and I will gladly remove"), s("the rocks and allow you access to the water"), s("What say you?")])).await;
                            let sub_menu3: i32 = Functions::multi_3(player, n, &arr!([s("I'll do what I must to get the water."), s("No, I won't take someone's life for you.")])).await;
                            if sub_menu3 == 0 {
                                self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::I_WILL_DO_WHAT_I_MUST_TO_GET_THE_WATER).await;
                            } else if sub_menu3 == 1 {
                                self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::I_WONT_TAKE_SOMEONES_LIFE_FOR_YOU).await;
                            }
                        }
                    }
                    LegendsQuestEchnedZekinEchned::ILL_DO_IT => {
                        player.message(&s("The formless shape shimmers brightly..."));
                        Functions::npcsay(player, n, &arr!([s("You will benefit from this decision, the source will be"), s("opened to you."), s("Bring the dagger back to me when you have completed this task.")])).await;
                        if !n.is_null() {
                            n.remove();
                        }
                    }
                    LegendsQuestEchnedZekinEchned::I_WONT_TAKE_SOMEONES_LIFE_FOR_YOU => {
                        Functions::npcsay(player, n, &arr!([s("Such noble thoughts, but Viyeldi is not alive."), s("He is merely a vessel by which the power of the source "), s("protects itself. "), s("If that is your decision, so be it, but expect not to "), s("gain the water from this stream.")])).await;
                        if !n.is_null() {
                            n.remove();
                        }
                    }
                    LegendsQuestEchnedZekinEchned::I_WILL_DO_WHAT_I_MUST_TO_GET_THE_WATER => {
                        Functions::mes_2(n, &arr!([s("The shapeless spirit seems to crackle with energy.")]));
                        Functions::delay_1(2).await;
                        Functions::npcsay(player, n, &arr!([s("You would release me from my torment and the source would"), s("be available to you."), s("However, you must realise that this will be no easy task.")])).await;
                        if !player.get_carried_items().has_catalog_id_2(ItemId::DARK_DAGGER.id(), &Optional::of(&Some(false))) {
                            Functions::npcsay(player, n, &arr!([s("I will furnish you with a weapon which will help you"), s("to achieve your aims..."), s("Here, take this...")])).await;
                            player.message(&s("The spiritless body waves an arm and in front of you appears"));
                            player.message(&s("a dark black dagger made of pure obsidian."));
                            Functions::npcsay(player, n, &arr!([s("To complete this task you must use this weapon on Viyeldi.")])).await;
                            Functions::give(player, ItemId::DARK_DAGGER.id(), 1);
                            player.message(&s("You take the dagger and place it in your inventory."));
                            if !player.get_cache().has_key(&s("met_spirit")) {
                                player.get_cache().store(&s("met_spirit"), Some(true));
                            }
                        }
                        Functions::npcsay(player, n, &arr!([s("Use the dagger I have provided for you to complete this task."), s("and then bring it to me when Viyeldi is dead.")])).await;
                        let sub_menu4: i32 = Functions::multi_3(player, n, &arr!([s("Ok, I'll do it."), s("I've changed my mind, I can't do it."), s("No, I won't take someone's life for you.")])).await;
                        if sub_menu4 == 0 {
                            self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::ILL_DO_IT).await;
                        } else if sub_menu4 == 1 {
                            Functions::npcsay(player, n, &arr!([s("The pure water you seek will forever be out of your reach.")])).await;
                            Functions::say_3(player, n, &arr!([s("I'll do what I must to get the water.")])).await;
                            player.message(&s("The shapeless spirit seems to crackle with energy."));
                            Functions::npcsay(player, n, &arr!([s("You would release me from my torment and the source would"), s("be available to you."), s("However, you must realise that this will be no easy task."), s("Use the dagger I have provided for you to complete this task."), s("and then bring it to me when Viyeldi is dead.")])).await;
                            let sub_menu5: i32 = Functions::multi_3(player, n, &arr!([s("Ok, I'll do it."), s("I've changed my mind, I can't do it.")])).await;
                            if sub_menu5 == 0 {
                                self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::ILL_DO_IT).await;
                            } else if sub_menu5 == 1 {
                                Functions::npcsay(player, n, &arr!([s("The decision is yours but you will have no other way to "), s("get to the source."), s("The pure water you seek will forever be out of your reach.")])).await;
                                let sub_menu6: i32 = Functions::multi_3(player, n, &arr!([s("I'll do what I must to get the water."), s("No, I won't take someone's life for you.")])).await;
                                if sub_menu6 == 0 {
                                    self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::I_WILL_DO_WHAT_I_MUST_TO_GET_THE_WATER).await;
                                } else if sub_menu6 == 1 {
                                    self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::I_WONT_TAKE_SOMEONES_LIFE_FOR_YOU).await;
                                }
                            }
                        } else if sub_menu4 == 2 {
                            self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::I_WONT_TAKE_SOMEONES_LIFE_FOR_YOU).await;
                        }
                    }
                    LegendsQuestEchnedZekinEchned::WHO_AM_I_SUPPOSED_TO_KILL_AGAIN => {
                        Functions::npcsay(player, n, &arr!([s("Avenge upon me the death of Viyeldi, the cruel."), s("And I will give you access to source...")])).await;
                        let new_menu: i32 = Functions::multi_3(player, n, &arr!([s("Er I've had second thoughts."), s("I have to be going...")])).await;
                        if new_menu == 0 {
                            self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::ER_IVE_HAD_SECOND_THOUGHTS).await;
                        } else if new_menu == 1 {
                            self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::I_HAVE_TO_BE_GOING).await;
                        }
                    }
                    LegendsQuestEchnedZekinEchned::ER_IVE_HAD_SECOND_THOUGHTS => {
                        Functions::npcsay(player, n, &arr!([s("It is too late for second thoughts..."), s("Do as you have agreed and return to me in all haste..."), s("His presence tortures me so...")])).await;
                        let thoughts: i32 = Functions::multi_3(player, n, &arr!([s("Who am I supposed to kill again?"), s("I have to be going...")])).await;
                        if thoughts == 0 {
                            self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::WHO_AM_I_SUPPOSED_TO_KILL_AGAIN).await;
                        } else if thoughts == 1 {
                            self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::I_HAVE_TO_BE_GOING).await;
                        }
                    }
                    LegendsQuestEchnedZekinEchned::I_HAVE_TO_BE_GOING => {
                        Functions::npcsay(player, n, &arr!([s("Return swiftly with the weapon as soon as your task is complete.")])).await;
                        player.message(&s("The spirit slowly fades and then disapears."));
                        if !n.is_null() {
                            n.remove();
                        }
                    }
                    LegendsQuestEchnedZekinEchned::I_DONT_HAVE_THE_DAGGER => {
                        Functions::mes_2(n, &arr!([s("The spirit seems to shake with anger...")]));
                        Functions::delay_1(2).await;
                        Functions::npcsay(player, n, &arr!([s("Bring it to me with all haste."), s("Or torment and pain will I bring to you..."), s("the spirit extends a wraithlike finger which touches you."), s("You feel a searing pain jolt through your body...")])).await;
                        player.damage(DataConversions::random(8, 15));
                        let c_menu: i32 = Functions::multi_3(player, n, &arr!([s("I haven't slayed Viyeldi yet."), s("I have something else in mind!"), s("I have to be going...")])).await;
                        if c_menu == 0 {
                            self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::I_HAVE_NOT_SLAYED_VIYELDI_YET).await;
                        } else if c_menu == 1 {
                            self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::I_HAVE_SOMETHING_ELSE_IN_MIND).await;
                        } else if c_menu == 2 {
                            self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::I_HAVE_TO_BE_GOING).await;
                        }
                    }
                    LegendsQuestEchnedZekinEchned::I_HAVE_NOT_SLAYED_VIYELDI_YET => {
                        Functions::npcsay(player, n, &arr!([s("Go now and slay him, as you agreed."), s("If you are forfeit on this."), s("And I will take you as a replacement for Viyeldi !")])).await;
                        let b_menu: i32 = Functions::multi_3(player, n, &arr!([s("I don't have the dagger."), s("I have something else in mind!"), s("I have to be going...")])).await;
                        if b_menu == 0 {
                            self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::I_DONT_HAVE_THE_DAGGER).await;
                        } else if b_menu == 1 {
                            self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::I_HAVE_SOMETHING_ELSE_IN_MIND).await;
                        } else if b_menu == 2 {
                            self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::I_HAVE_TO_BE_GOING).await;
                        }
                    }
                    LegendsQuestEchnedZekinEchned::I_HAVE_SOMETHING_ELSE_IN_MIND => {
                        Functions::npcsay(player, n, &arr!([s("You worthless Vacu, how dare you seek to trick me."), s("Go and slay Viyeldi as you promised "), s("or I will layer upon you all the pain and "), s("torment I have endured all these long years!")])).await;
                        let a_menu: i32 = Functions::multi_3(player, n, &arr!([s("I don't have the dagger."), s("I haven't slayed Viyeldi yet."), s("I have to be going...")])).await;
                        if a_menu == 0 {
                            self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::I_DONT_HAVE_THE_DAGGER).await;
                        } else if a_menu == 1 {
                            self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::I_HAVE_NOT_SLAYED_VIYELDI_YET).await;
                        } else if a_menu == 2 {
                            self.echned_dialogue(player, n, LegendsQuestEchnedZekinEchned::I_HAVE_TO_BE_GOING).await;
                        }
                    }
                    _ => {}
                }
            }
        })
    }
}

class! {
    pub LegendsQuestEchnedZekinEchned(LegendsQuestEchnedZekinEchnedFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.LegendsQuestEchnedZekin$Echned" [] {
        outer: LegendsQuestEchnedZekin,
    }
    methods {
    }
}

impl LegendsQuestEchnedZekinEchned {
    pub const WHAT_CAN_I_DO_ABOUT_THAT: i32 = 0;
    pub const WHY_ARE_YOU_TORTURED: i32 = 1;
    pub const I_WONT_TAKE_SOMEONES_LIFE_FOR_YOU: i32 = 2;
    pub const I_WILL_DO_WHAT_I_MUST_TO_GET_THE_WATER: i32 = 3;
    pub const ER_IVE_HAD_SECOND_THOUGHTS: i32 = 4;
    pub const I_HAVE_TO_BE_GOING: i32 = 5;
    pub const WHO_AM_I_SUPPOSED_TO_KILL_AGAIN: i32 = 6;
    pub const I_HAVE_SOMETHING_ELSE_IN_MIND: i32 = 7;
    pub const I_HAVE_NOT_SLAYED_VIYELDI_YET: i32 = 8;
    pub const I_DONT_HAVE_THE_DAGGER: i32 = 9;
    pub const ILL_DO_IT: i32 = 10;
    pub fn new(outer: &LegendsQuestEchnedZekin) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
