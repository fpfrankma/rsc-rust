// Translated from com.openrsc.server.plugins.authentic.quests.members.TempleOfIkov by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub TempleOfIkov(TempleOfIkovFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.TempleOfIkov" [QuestInterface, TalkNpcTrigger, OpLocTrigger, TakeObjTrigger, UseLocTrigger, SpellNpcTrigger, KillNpcTrigger, AttackNpcTrigger, PlayerRangeNpcTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| TempleOfIkov::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| TempleOfIkov::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| TempleOfIkov::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| TempleOfIkov::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| TempleOfIkov::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| TempleOfIkov::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| TempleOfIkov::of(this).on_talk_npc(player, n);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| TempleOfIkov::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| TempleOfIkov::of(this).on_op_loc(player, obj, command);
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, i| TempleOfIkov::of(this).block_take_obj(player, i);
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, i| TempleOfIkov::of(this).on_take_obj(player, i);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| TempleOfIkov::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| TempleOfIkov::of(this).on_use_loc(player, obj, item);
        SPELL_NPC_TRIGGER_BLOCK_SPELL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| TempleOfIkov::of(this).block_spell_npc(player, n);
        SPELL_NPC_TRIGGER_ON_SPELL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| TempleOfIkov::of(this).on_spell_npc(player, n);
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| TempleOfIkov::of(this).block_kill_npc(player, n);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| TempleOfIkov::of(this).on_kill_npc(player, npc);
        ATTACK_NPC_TRIGGER_BLOCK_ATTACK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| TempleOfIkov::of(this).block_attack_npc(player, n);
        ATTACK_NPC_TRIGGER_ON_ATTACK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| TempleOfIkov::of(this).on_attack_npc(player, n);
        PLAYER_RANGE_NPC_TRIGGER_BLOCK_PLAYER_RANGE_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| TempleOfIkov::of(this).block_player_range_npc(player, n);
        PLAYER_RANGE_NPC_TRIGGER_ON_PLAYER_RANGE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| TempleOfIkov::of(this).on_player_range_npc(player, n);
    }
}

impl TempleOfIkov {
    #[allow(non_snake_case)]
    pub fn STAIR_DOWN() -> &'static Field<i32> {
        static_field!(i32 = 370)
    }
    #[allow(non_snake_case)]
    pub fn STAIR_UP() -> &'static Field<i32> {
        static_field!(i32 = 369)
    }
    #[allow(non_snake_case)]
    pub fn LEVER() -> &'static Field<i32> {
        static_field!(i32 = 361)
    }
    #[allow(non_snake_case)]
    pub fn LEVER_BRACKET() -> &'static Field<i32> {
        static_field!(i32 = 367)
    }
    #[allow(non_snake_case)]
    pub fn COMPLETE_LEVER() -> &'static Field<i32> {
        static_field!(i32 = 368)
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::TEMPLE_OF_IKOV;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Temple of Ikov (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::TEMPLE_OF_IKOV().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.get_cache().remove(&s("openSpiderDoor"));
            player.get_cache().remove(&s("completeLever"));
            player.get_cache().remove(&s("killedLesarkus"));
            let reward: QuestReward = Quest::TEMPLE_OF_IKOV().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            player.message(&s("Well done you have completed the temple of Ikov quest"));
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return DataConversions::in_array(&arr!([NpcId::LUCIEN.id(), NpcId::WINELDA.id(), NpcId::GUARDIAN_OF_ARMADYL_FEMALE.id(), NpcId::GUARDIAN_OF_ARMADYL_MALE.id(), NpcId::LUCIEN_EDGE.id()]), n.get_id());
    }
    pub fn lucien_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::LUCIEN.id() {
                if c_id == -1 {
                    match player.get_quest_stage_questinterface(&self.up()) {
                        0 => {
                            Functions::npcsay(player, n, &arr!([s("I come here seeking a hero who can help me")])).await;
                            let menu: i32 = Functions::multi_3(player, n, &arr!([s("I am a hero"), s("Yep lots of heroes about here")])).await;
                            if menu == 0 {
                                Functions::npcsay(player, n, &arr!([s("I need someone who can enter the tunnels under the deserted temple of Ikov"), s("Near Hemenster, to the north of here"), s("Kill the fire warrior of Lesarkus"), s("And retrieve the staff of Armardyl")])).await;
                                let new_menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Why can't you do it yourself?"), s("That sounds like fun"), s("That sounds too dangerous for me"), s("How much will you pay me?")])).await;
                                if new_menu == 0 {
                                    Functions::say_3(player, n, &arr!([s("Why can't you do that yourself?")])).await;
                                    Functions::npcsay(player, n, &arr!([s("The guardians of the staff of Armardyl fear me"), s("They know my kind is powerful"), s("So they have set up magical wards against are race")])).await;
                                    let new_menu2: i32 = Functions::multi_4(player, n, false, &arr!([s("How much will you pay me?"), s("That sounds like fun"), s("Who are your kind?"), s("That sounds too dangerous for me")])).await;
                                    if new_menu2 == 0 {
                                        Functions::say_3(player, n, &arr!([s("How much will you pay me")])).await;
                                        self.lucien_dialogue(player, n, TempleOfIkovLucien::PAYME).await;
                                    } else if new_menu2 == 1 {
                                        Functions::say_3(player, n, &arr!([s("That sounds like fun")])).await;
                                        self.lucien_dialogue(player, n, TempleOfIkovLucien::SOUNDSFUN).await;
                                    } else if new_menu2 == 2 {
                                        Functions::say_3(player, n, &arr!([s("Who are your kind?")])).await;
                                        Functions::npcsay(player, n, &arr!([s("An ancient and powerful race"), s("Back in the second age we held great influence in this world"), s("There are few of us left now")])).await;
                                    } else if new_menu2 == 3 {
                                        Functions::say_3(player, n, &arr!([s("That sounds too dangerous for me")])).await;
                                        Functions::npcsay(player, n, &arr!([s("Fortune favours the bold")])).await;
                                    }
                                } else if new_menu == 1 {
                                    Functions::say_3(player, n, &arr!([s("That sounds like fun")])).await;
                                    self.lucien_dialogue(player, n, TempleOfIkovLucien::SOUNDSFUN).await;
                                } else if new_menu == 2 {
                                    Functions::say_3(player, n, &arr!([s("That sounds too dangerous for me")])).await;
                                    Functions::npcsay(player, n, &arr!([s("Fortune favours the bold")])).await;
                                } else if new_menu == 3 {
                                    Functions::say_3(player, n, &arr!([s("How much will you pay me")])).await;
                                    self.lucien_dialogue(player, n, TempleOfIkovLucien::PAYME).await;
                                }
                            }
                        }
                        1 | 2 | -1 | -2 => {
                            Functions::npcsay(player, n, &arr!([s("I thought I told you not to meet me here again")])).await;
                            if player.get_carried_items().has_catalog_id_2(ItemId::PENDANT_OF_LUCIEN.id(), &Optional::<Option<bool>>::empty()) {
                                Functions::say_3(player, n, &arr!([s("Yes you did, sorry")])).await;
                            } else {
                                let lost_amulet_menu: i32 = Functions::multi_3(player, n, &arr!([s("I lost that pendant you gave me"), s("Yes you did sorry")])).await;
                                if lost_amulet_menu == 0 {
                                    Functions::npcsay(player, n, &arr!([s("Hmm"), s("Imbecile")])).await;
                                    player.message(&s("Lucien gives you another pendant"));
                                    Functions::give(player, ItemId::PENDANT_OF_LUCIEN.id(), 1);
                                }
                            }
                        }
                        _ => {}
                    }
                }
                match c_id {
                    TempleOfIkovLucien::SOUNDSFUN => {
                        Functions::npcsay(player, n, &arr!([s("Well it's not that easy"), s("The fire warrior can only be killed with a weapon of ice"), s("And there are many other traps and hazards in those tunnels")])).await;
                        Functions::say_3(player, n, &arr!([s("Well I am brave I shall give it a go")])).await;
                        Functions::npcsay(player, n, &arr!([s("Take this pendant you will need it to get through the chamber of fear")])).await;
                        Functions::give(player, ItemId::PENDANT_OF_LUCIEN.id(), 1);
                        Functions::npcsay(player, n, &arr!([s("It is not safe for me to linger here much longer"), s("When you have done meet me in the forest north of Varrock"), s("I have a small holding up there")])).await;
                        player.update_quest_stage_questinterface_int(&self.up(), 1);
                    }
                    TempleOfIkovLucien::PAYME => {
                        Functions::npcsay(player, n, &arr!([s("Ah the mercenary type I see")])).await;
                        Functions::say_3(player, n, &arr!([s("It's a living")])).await;
                        Functions::npcsay(player, n, &arr!([s("I shall adequately reward you"), s("With both money and power")])).await;
                        Functions::say_3(player, n, &arr!([s("Sounds rather too vague for me")])).await;
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn winelda_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::WINELDA.id() {
                if c_id == -1 {
                    if Functions::ifheld_3(player, ItemId::LIMPWURT_ROOT.id(), 20) {
                        Functions::say_3(player, n, &arr!([s("I have the 20 limpwurt roots, now transport me please")])).await;
                        Functions::npcsay(player, n, &arr!([s("Oh marverlous"), s("Brace yourself then")])).await;
                        for i in 0..20 {
                            player.get_carried_items().remove(&Item::new(ItemId::LIMPWURT_ROOT.id()));
                        }
                        player.teleport(557, 3290);
                        Functions::delay().await;
                        ActionSender::send_tele_bubble(player, player.get_x(), player.get_y(), false);
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Hehe in a bit of a pickle are we?"), s("Want to be getting over the nasty lava stream do we?")])).await;
                        let menu: i32 = Functions::multi_3(player, n, &arr!([s("Not really, no"), s("Yes we do"), s("Yes I do")])).await;
                        if menu == 0 {
                            Functions::npcsay(player, n, &arr!([s("Hehe ye'll come back later"), s("They always come back later")])).await;
                        } else if menu == 1 {
                            self.winelda_dialogue(player, n, TempleOfIkovWinelda::YES).await;
                        } else if menu == 2 {
                            self.winelda_dialogue(player, n, TempleOfIkovWinelda::YES).await;
                        }
                    }
                }
                match c_id {
                    TempleOfIkovWinelda::YES => {
                        Functions::npcsay(player, n, &arr!([s("Well keep it under your helmet"), s("But I'm knowing some useful magic tricks"), s("I could get you over there easy as that")])).await;
                        Functions::say_3(player, n, &arr!([s("Okay get me over there")])).await;
                        Functions::npcsay(player, n, &arr!([s("Okay brace yourself"), s("Actually no no"), s("Why should I do it for free"), s("Bring me a bite to eat and I'll be a touch more helpful"), s("How about some nice tasty limpwurt roots to chew on"), s("Yes yes that's good, bring me 20 limpwurt roots and over you go")])).await;
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn guardian_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::GUARDIAN_OF_ARMADYL_FEMALE.id() || n.get_id() == NpcId::GUARDIAN_OF_ARMADYL_MALE.id() {
                if c_id == -1 {
                    match player.get_quest_stage_questinterface(&self.up()) {
                        1 => {
                            if player.get_carried_items().get_equipment().has_equipped(ItemId::PENDANT_OF_LUCIEN.id()) && !player.get_carried_items().has_catalog_id_2(ItemId::STAFF_OF_ARMADYL.id(), &Optional::of(&Some(false))) {
                                Functions::npcsay(player, n, &arr!([s("Ahh tis a foul agent of Lucien"), s("Get ye from our master's house")])).await;
                                if !n.is_null() {
                                    n.start_combat(player);
                                }
                                return;
                            }
                            if player.get_carried_items().has_catalog_id_2(ItemId::STAFF_OF_ARMADYL.id(), &Optional::of(&Some(false))) {
                                Functions::npcsay(player, n, &arr!([s("Stop"), s("You cannot take the staff of Armadyl")])).await;
                                n.set_chasing(player);
                                return;
                            }
                            Functions::npcsay(player, n, &arr!([s("Thou dost venture deep in the tunnels"), s("It has been many a year since someone has passed thus far")])).await;
                            let menu: i32 = Functions::multi_3(player, n, &arr!([s("I seek the staff of Armadyl"), s("Out of my way fool"), s("Who are you?")])).await;
                            if menu == 0 {
                                Functions::npcsay(player, n, &arr!([s("We guard that here"), s("As did our fathers"), s("And our father's fathers"), s("Why dost thou seeketh it?")])).await;
                                let seek_menu: i32 = Functions::multi_4(player, n, false, &arr!([s("A guy named Lucien is paying me"), s("Just give it to me"), s("I am a collector of rare and powerful artifacts")])).await;
                                if seek_menu == 0 {
                                    Functions::say_3(player, n, &arr!([s("A guy named Lucien is paying me")])).await;
                                    self.guardian_dialogue(player, n, TempleOfIkovGuardian::WORKINGFORLUCIEN).await;
                                } else if seek_menu == 1 {
                                    Functions::say_3(player, n, &arr!([s("Just give it to me")])).await;
                                    Functions::npcsay(player, n, &arr!([s("The staff is a sacred object"), s("Not to be given away to anyone who asks")])).await;
                                } else if seek_menu == 2 {
                                    Functions::say_3(player, n, &arr!([s("I am a collector of rare and powerful objects")])).await;
                                    Functions::npcsay(player, n, &arr!([s("The staff is not yours to collect")])).await;
                                }
                            } else if menu == 1 {
                                Functions::npcsay(player, n, &arr!([s("I may be a fool, but I will not step aside")])).await;
                                let fool_menu: i32 = Functions::multi_3(player, n, &arr!([s("Why not?"), s("Then I must strike you down"), s("Then I guess I will turn back")])).await;
                                if fool_menu == 0 {
                                    Functions::npcsay(player, n, &arr!([s("Only members of our order are allowed further")])).await;
                                } else if fool_menu == 1 {
                                    n.start_combat(player);
                                }
                            } else if menu == 2 {
                                Functions::npcsay(player, n, &arr!([s("I am a guardian of Armadyl"), s("We have kept this place safe and holy"), s("For many generations"), s("Many evil souls would like to get their hands on what lies here"), s("Especially the Mahjarrat")])).await;
                                let who_menu: i32 = Functions::multi_3(player, n, &arr!([s("What is an Armadyl?"), s("Who are the Mahjarrat?"), s("Wow you must be old")])).await;
                                if who_menu == 0 {
                                    Functions::npcsay(player, n, &arr!([s("Armadyl is our God"), s("We are his servants"), s("Who have the honour to stay here"), s("And guard his artifacts"), s("Till he needs them to smite his enemies")])).await;
                                    let bla: i32 = Functions::multi_4(player, n, false, &arr!([s("Ok that's nice to know"), s("Someone told me there were only three gods")])).await;
                                    if bla == 0 {
                                        Functions::say_3(player, n, &arr!([s("I am a collector of rare and powerful objects")])).await;
                                        Functions::npcsay(player, n, &arr!([s("The staff is not yours to collect")])).await;
                                    } else if bla == 1 {
                                        Functions::say_3(player, n, &arr!([s("Someone told me there were only three gods"), s("Saradomin, Zamorak and Guthix")])).await;
                                        Functions::npcsay(player, n, &arr!([s("Was that someone a Saradominist?"), s("I hear Saradominism is the principle doctrine"), s("Out in the world currently"), s("They only Acknowledge those three gods"), s("They are wrong"), s("Depending on what you define as a god"), s("We are aware of at least twenty")])).await;
                                    }
                                } else if who_menu == 1 {
                                    Functions::npcsay(player, n, &arr!([s("Ancient powerful beings"), s("They are very evil"), s("They were said to once dominate this plane of existance"), s("Zamorak was said to once have been of their stock"), s("They are few in number and have less power these days"), s("Some still have presence in this world in their liche forms"), s("Mahjarrat such as Lucien and Azzanadra would become extremely powerful"), s("If they got their hands on the staff of Armadyl")])).await;
                                    let maj: i32 = Functions::multi_4(player, n, false, &arr!([s("Did you say Lucien?"), s("You had better guard it well then")])).await;
                                    if maj == 0 {
                                        Functions::say_3(player, n, &arr!([s("Did you say Lucien?"), s("He's the one who sent me to fetch the staff")])).await;
                                        self.guardian_dialogue(player, n, TempleOfIkovGuardian::WORKINGFORLUCIEN).await;
                                    } else if maj == 1 {
                                        Functions::say_3(player, n, &arr!([s("You had better guard it well them")])).await;
                                        Functions::npcsay(player, n, &arr!([s("Don't fret, for we shall")])).await;
                                    }
                                } else if who_menu == 2 {
                                    Functions::npcsay(player, n, &arr!([s("No no, I have not guarded here for all those generations"), s("Many generations of my family have though")])).await;
                                }
                            }
                        }
                        2 => {
                            Functions::npcsay(player, n, &arr!([s("Any luck against Lucien?")])).await;
                            if !player.get_carried_items().has_catalog_id_2(ItemId::PENDANT_OF_ARMADYL.id(), &Optional::<Option<bool>>::empty()) {
                                let option: i32 = Functions::multi_3(player, n, &arr!([s("Not yet"), s("No I've lost the pendant you gave me")])).await;
                                if option == 0 {
                                    Functions::npcsay(player, n, &arr!([s("Well good luck on your quest")])).await;
                                } else if option == 1 {
                                    Functions::npcsay(player, n, &arr!([s("Thou art a careless buffoon"), s("Have another one")])).await;
                                    player.message(&s("The guardian gives you a pendant"));
                                    Functions::give(player, ItemId::PENDANT_OF_ARMADYL.id(), 1);
                                }
                            } else {
                                Functions::say_3(player, n, &arr!([s("Not yet")])).await;
                                Functions::npcsay(player, n, &arr!([s("Well good luck on your quest")])).await;
                            }
                        }
                        -1 => {
                            Functions::say_3(player, n, &arr!([s("I have defeated Lucien")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well done"), s("We can only hope that will keep him quiet for a while")])).await;
                        }
                        -2 => {
                            Functions::npcsay(player, n, &arr!([s("Get away from here"), s("Thou evil agent of Lucien")])).await;
                        }
                        _ => {}
                    }
                }
                match c_id {
                    TempleOfIkovGuardian::WORKINGFORLUCIEN => {
                        Functions::npcsay(player, n, &arr!([s("Thou art working for him?"), s("Thy fool"), s("Quick you must be cleansed to save your soul")])).await;
                        let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("How dare you call me a fool?"), s("Erm I think I'll be leaving now"), s("Yes I could do with a bath")])).await;
                        if menu == 0 {
                            Functions::say_3(player, n, &arr!([s("How dare you call me a fool"), s("I will work for who I please")])).await;
                            Functions::npcsay(player, n, &arr!([s("This one is too far gone"), s("He must be cut down to stop the spread of the blight")])).await;
                            n.start_combat(player);
                        } else if menu == 1 {
                            Functions::say_3(player, n, &arr!([s("Erm, I think I'll be leaving now")])).await;
                            Functions::npcsay(player, n, &arr!([s("We cannot allow an agent of Lucien to roam free")])).await;
                            n.start_combat(player);
                        } else if menu == 2 {
                            Functions::say_3(player, n, &arr!([s("Yes I could do with a bath")])).await;
                            player.message(&s("The guardian splashes holy water over you"));
                            Functions::npcsay(player, n, &arr!([s("That should do the trick"), s("Now you say that Lucien sent you to retrieve the staff"), s("He must not get a hold of it"), s("He would become too powerful with the staff"), s("Hast thou heard of the undead necromancer?"), s("Who raised an undead army against Varrock a few years past"), s("That was Lucien"), s("If thou knowest where to find him maybe you can help us against him")])).await;
                            let last_menu: i32 = Functions::multi_3(player, n, &arr!([s("Ok I will help"), s("No I shan't turn against my employer"), s("I need time to consider this")])).await;
                            if last_menu == 0 {
                                Functions::npcsay(player, n, &arr!([s("So you know where he lurks?")])).await;
                                Functions::say_3(player, n, &arr!([s("Yes")])).await;
                                Functions::npcsay(player, n, &arr!([s("He must be growing in power again if he is after the staff"), s("If you can defeat him, it may weaken him for a time"), s("You will need to use this pendant to even be able to attack him")])).await;
                                player.message(&s("The guardian gives you a pendant"));
                                Functions::give(player, ItemId::PENDANT_OF_ARMADYL.id(), 1);
                                player.update_quest_stage_questinterface_int(&self.up(), 2);
                            } else if last_menu == 1 {
                                Functions::npcsay(player, n, &arr!([s("This one is too far gone"), s("He must be cut down to stop the spread of the blight")])).await;
                                n.start_combat(player);
                            } else if last_menu == 2 {
                                Functions::npcsay(player, n, &arr!([s("Come back when you have made your choice")])).await;
                            }
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::LUCIEN_EDGE.id() {
                if player.get_quest_stage_questinterface(&self.up()) == -1 || player.get_quest_stage_questinterface(&self.up()) == -2 {
                    player.message(&s("You have already completed this quest"));
                    return;
                }
                Functions::npcsay(player, n, &arr!([s("Have you got the staff of Armadyl yet?")])).await;
                if player.get_carried_items().has_catalog_id_2(ItemId::STAFF_OF_ARMADYL.id(), &Optional::of(&Some(false))) {
                    let menu: i32 = Functions::multi_3(player, n, &arr!([s("Yes here it is"), s("No not yet")])).await;
                    if menu == 0 {
                        Functions::mes(&arr!([s("You give the staff to Lucien")]));
                        Functions::delay_1(3).await;
                        player.get_carried_items().remove(&Item::new(ItemId::STAFF_OF_ARMADYL.id()));
                        Functions::npcsay(player, n, &arr!([s("Muhahahaha"), s("Already I can feel the power of this staff running through my limbs"), s("Soon I shall be exceedingly powerful"), s("I suppose you would like a reward now"), s("I shall grant you much power")])).await;
                        player.message(&s("A glow eminates from Lucien's helmet"));
                        player.send_quest_complete(ServerConstantsQuests::TEMPLE_OF_IKOV).await;
                        player.update_quest_stage_questinterface_int(&self.up(), -2);
                        Functions::npcsay(player, n, &arr!([s("I must be away now to make preparations for my conquest"), s("Muhahahaha")])).await;
                        n.remove();
                    }
                } else {
                    Functions::say_3(player, n, &arr!([s("No not yet")])).await;
                }
            } else if n.get_id() == NpcId::LUCIEN.id() {
                self.lucien_dialogue(player, n, -1).await;
            } else if n.get_id() == NpcId::WINELDA.id() {
                self.winelda_dialogue(player, n, -1).await;
            } else if n.get_id() == NpcId::GUARDIAN_OF_ARMADYL_FEMALE.id() || n.get_id() == NpcId::GUARDIAN_OF_ARMADYL_MALE.id() {
                self.guardian_dialogue(player, n, -1).await;
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == TempleOfIkov::STAIR_DOWN().get() || obj.get_id() == TempleOfIkov::STAIR_UP().get() || (obj.get_id() == TempleOfIkov::LEVER().get() || obj.get_id() == TempleOfIkov::COMPLETE_LEVER().get());
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == TempleOfIkov::STAIR_DOWN().get() {
                if player.get_carried_items().has_catalog_id_2(ItemId::LIT_CANDLE.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::LIT_BLACK_CANDLE.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::LIT_TORCH.id(), &Optional::of(&Some(false))) {
                    player.message(&s("Your flame lights up the room"));
                    player.teleport(537, 3372);
                } else {
                    player.message(&s("You cannot see any further into the room"));
                    player.teleport(537, 3394);
                    Functions::delay_1(3).await;
                    player.message(&s("It is too dark"));
                }
            } else if obj.get_id() == TempleOfIkov::STAIR_UP().get() {
                player.teleport(536, 3338);
            } else if obj.get_id() == TempleOfIkov::LEVER().get() {
                if command.equals(&s("pull")) {
                    if !player.get_cache().has_key(&s("ikovLever")) {
                        player.message(&s("You have activated a trap on the lever"));
                        player.damage(DataConversions::round_up((player.get_skills().get_level(Skill::HITS().get().id().unwrap()) / 5) as f64));
                    } else {
                        Functions::mes(&arr!([s("You pull the lever")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You hear a clunk")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("The trap on the lever resets")]));
                        Functions::delay_1(3).await;
                        if player.get_cache().has_key(&s("ikovLever")) {
                            player.get_cache().remove(&s("ikovLever"));
                        }
                        if !player.get_cache().has_key(&s("openSpiderDoor")) && (player.get_quest_stage_questinterface(&self.up()) != -1 || player.get_quest_stage_questinterface(&self.up()) != -2) {
                            player.get_cache().store(&s("openSpiderDoor"), Some(true));
                        }
                    }
                } else if command.equals(&s("searchfortraps")) {
                    player.message(&s("You search the lever for traps"));
                    if Functions::get_current_level(player, Skill::THIEVING().get().id().unwrap()) < 42 {
                        player.message(&s("You have not high thieving enough to disable this trap"));
                        return;
                    }
                    Functions::mes(&arr!([s("You find a trap on the lever")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("You disable the trap")]));
                    Functions::delay_1(3).await;
                    if !player.get_cache().has_key(&s("ikovLever")) {
                        player.get_cache().store(&s("ikovLever"), Some(true));
                    }
                }
            } else if obj.get_id() == TempleOfIkov::COMPLETE_LEVER().get() {
                Functions::mes(&arr!([s("You pull the lever")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("You hear the door next to you make a clunking noise")]));
                Functions::delay_1(3).await;
                if !player.get_cache().has_key(&s("completeLever")) && (player.get_quest_stage_questinterface(&self.up()) != -1 || player.get_quest_stage_questinterface(&self.up()) != -2) {
                    player.get_cache().store(&s("completeLever"), Some(true));
                }
            }
        })
    }
    pub fn block_take_obj(&self, player: &Player, i: &GroundItem) -> bool {
        if i.get_id() == ItemId::ICE_ARROWS.id() {
            return true;
        }
        if i.get_id() == ItemId::STAFF_OF_ARMADYL.id() {
            let guardian: Npc = Functions::ifnearvisnpc_player_int_ints(player, 5, &arr!([NpcId::GUARDIAN_OF_ARMADYL_FEMALE.id(), NpcId::GUARDIAN_OF_ARMADYL_MALE.id()]));
            if guardian.is_null() {
                return false;
            } else {
                return true;
            }
        }
        return false;
    }
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, i: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            if i.get_id() == ItemId::ICE_ARROWS.id() {
                if i.get_x() == 560 && i.get_y() == 3352 || i.get_x() == 563 && i.get_y() == 3354 {
                    Functions::give(player, ItemId::ICE_ARROWS.id(), 1);
                    player.teleport(538, 3348);
                    Functions::delay().await;
                    ActionSender::send_tele_bubble(player, player.get_x(), player.get_y(), false);
                    Functions::delay_1(2).await;
                    player.message(&s("Suddenly your surroundings change"));
                } else {
                    Functions::mes(&arr!([s("You can only take ice arrows from the cave of ice spiders")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("In the temple of Ikov")]));
                    Functions::delay_1(3).await;
                }
            } else if i.get_id() == ItemId::STAFF_OF_ARMADYL.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 2 || player.get_quest_stage_questinterface(&self.up()) == -1 || player.get_quest_stage_questinterface(&self.up()) == -2 {
                    player.message(&s("I shouldn't steal this"));
                    return;
                }
                if player.get_carried_items().has_catalog_id_2(ItemId::STAFF_OF_ARMADYL.id(), &Optional::of(&Some(false))) {
                    player.message(&s("I already have one of those"));
                    return;
                }
                let n: Npc = Functions::ifnearvisnpc_player_int_ints(player, 5, &arr!([NpcId::GUARDIAN_OF_ARMADYL_FEMALE.id(), NpcId::GUARDIAN_OF_ARMADYL_MALE.id()]));
                if !n.is_null() {
                    Functions::npcsay(player, &n, &arr!([s("That is not thine to take")])).await;
                    n.set_chasing(player);
                    return;
                }
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return item.get_catalog_id() == ItemId::LEVER.id() && obj.get_id() == TempleOfIkov::LEVER_BRACKET().get();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::LEVER.id() && obj.get_id() == TempleOfIkov::LEVER_BRACKET().get() {
                player.message(&s("You fit the lever into the bracket"));
                player.get_carried_items().remove(&Item::new(ItemId::LEVER.id()));
                player.get_world().replace_game_object(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), TempleOfIkov::COMPLETE_LEVER().get(), obj.get_direction(), obj.get_type()));
                player.get_world().delayed_spawn_object(&obj.get_loc(), 15000);
            }
        })
    }
    pub fn block_spell_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::THE_FIRE_WARRIOR_OF_LESARKUS.id();
    }
    pub fn on_spell_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::THE_FIRE_WARRIOR_OF_LESARKUS.id() {
                if player.get_cache().has_key(&s("killedLesarkus")) || player.get_quest_stage_questinterface(&self.up()) == -1 || player.get_quest_stage_questinterface(&self.up()) == -2 {
                    player.message(&s("You have already killed the fire warrior"));
                    return;
                }
                player.message(&s("You need to kill the fire warrior with ice arrows"));
            }
        })
    }
    pub fn block_kill_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::THE_FIRE_WARRIOR_OF_LESARKUS.id() || n.get_id() == NpcId::LUCIEN_EDGE.id();
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::THE_FIRE_WARRIOR_OF_LESARKUS.id() {
                if !player.get_cache().has_key(&s("killedLesarkus")) {
                    player.get_cache().store(&s("killedLesarkus"), Some(true));
                }
            } else if npc.get_id() == NpcId::LUCIEN_EDGE.id() {
                if player.get_quest_stage_questinterface(&self.up()) == -1 || player.get_quest_stage_questinterface(&self.up()) == -2 {
                    player.message(&s("You have already completed this quest"));
                    npc.get_skills().set_level(Skill::HITS().get().id().unwrap(), npc.get_skills().get_max_stat(Skill::HITS().get().id().unwrap()));
                    Mob::f(npc).killed.set(false);
                    return;
                }
                npc.get_skills().set_level(Skill::HITS().get().id().unwrap(), npc.get_skills().get_max_stat(Skill::HITS().get().id().unwrap()));
                Functions::npcsay(player, npc, &arr!([s("You may have defeated me for now"), s("But I will be back")])).await;
                player.send_quest_complete(ServerConstantsQuests::TEMPLE_OF_IKOV).await;
                npc.display_npc_teleport_bubble(npc.get_x(), npc.get_y());
                npc.remove();
            }
        })
    }
    pub fn block_attack_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::LUCIEN_EDGE.id();
    }
    pub fn on_attack_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::LUCIEN_EDGE.id() {
                if player.get_quest_stage_questinterface(&self.up()) == -1 || player.get_quest_stage_questinterface(&self.up()) == -2 {
                    player.message(&s("You have already completed this quest"));
                } else {
                    if player.get_carried_items().get_equipment().has_equipped(ItemId::PENDANT_OF_ARMADYL.id()) {
                        player.start_combat(n);
                    } else {
                        Functions::npcsay(player, n, &arr!([s("I'm sure you don't want to attack me really"), s("I am your friend")])).await;
                        Functions::mes(&arr!([s("You decide you don't want to attack Lucien really")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("He is your friend")]));
                        Functions::delay_1(3).await;
                    }
                }
            }
        })
    }
    pub fn block_player_range_npc(&self, player: &Player, n: &Npc) -> bool {
        if n.get_id() == NpcId::LUCIEN_EDGE.id() && (player.get_quest_stage(ServerConstantsQuests::TEMPLE_OF_IKOV) == -1 || player.get_quest_stage(ServerConstantsQuests::TEMPLE_OF_IKOV) == -2 || !player.get_carried_items().get_equipment().has_equipped(ItemId::PENDANT_OF_ARMADYL.id())) {
            return true;
        }
        if n.get_id() == NpcId::THE_FIRE_WARRIOR_OF_LESARKUS.id() && (player.get_cache().has_key(&s("killedLesarkus")) || player.get_quest_stage(ServerConstantsQuests::TEMPLE_OF_IKOV) == -1 || player.get_quest_stage(ServerConstantsQuests::TEMPLE_OF_IKOV) == -2) {
            return true;
        } else {
            if n.get_id() == NpcId::THE_FIRE_WARRIOR_OF_LESARKUS.id() && (player.get_carried_items().has_catalog_id(ItemId::ICE_ARROWS.id()) && self.has_good_bow(player) || player.get_cache().has_key(&s("shot_ice"))) {
                player.get_cache().store(&s("shot_ice"), Some(true));
                return false;
            }
        }
        if n.get_id() == NpcId::THE_FIRE_WARRIOR_OF_LESARKUS.id() && !player.get_cache().has_key(&s("shot_ice")) {
            return true;
        }
        return false;
    }
    pub fn has_good_bow(&self, player: &Player) -> bool {
        let allowed_bows_ice: Array<i32> = arr!([ItemId::YEW_LONGBOW.id(), ItemId::YEW_SHORTBOW.id(), ItemId::MAGIC_LONGBOW.id(), ItemId::MAGIC_SHORTBOW.id()]);
        let mut has_good_bow: bool = false;
        for bow in allowed_bows_ice.each() {
            has_good_bow |= player.get_carried_items().has_catalog_id(bow) && player.get_carried_items().get_equipment().has_equipped(bow);
        }
        return has_good_bow;
    }
    pub fn on_player_range_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::LUCIEN_EDGE.id() {
                if player.get_quest_stage(ServerConstantsQuests::TEMPLE_OF_IKOV) == -1 || player.get_quest_stage(ServerConstantsQuests::TEMPLE_OF_IKOV) == -2 {
                    player.message(&s("You have already completed this quest"));
                    return;
                }
                if !player.get_carried_items().get_equipment().has_equipped(ItemId::PENDANT_OF_ARMADYL.id()) {
                    Functions::npcsay(player, n, &arr!([s("I'm sure you don't want to attack me really"), s("I am your friend")])).await;
                    Functions::mes(&arr!([s("You decide you don't want to attack Lucien really")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("He is your friend")]));
                    Functions::delay_1(3).await;
                    return;
                }
            } else if n.get_id() == NpcId::THE_FIRE_WARRIOR_OF_LESARKUS.id() {
                if player.get_cache().has_key(&s("killedLesarkus")) || player.get_quest_stage(ServerConstantsQuests::TEMPLE_OF_IKOV) == -1 || player.get_quest_stage(ServerConstantsQuests::TEMPLE_OF_IKOV) == -2 {
                    player.message(&s("You have already killed the fire warrior"));
                    return;
                }
                if !player.get_cache().has_key(&s("shot_ice")) {
                    player.message(&s("You need to kill the fire warrior with ice arrows"));
                    return;
                }
            }
        })
    }
}

class! {
    pub TempleOfIkovLucien(TempleOfIkovLucienFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.TempleOfIkov$Lucien" [] {
        outer: TempleOfIkov,
    }
    methods {
    }
}

impl TempleOfIkovLucien {
    pub const SOUNDSFUN: i32 = 0;
    pub const PAYME: i32 = 1;
    pub fn new(outer: &TempleOfIkov) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}

class! {
    pub TempleOfIkovWinelda(TempleOfIkovWineldaFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.TempleOfIkov$Winelda" [] {
        outer: TempleOfIkov,
    }
    methods {
    }
}

impl TempleOfIkovWinelda {
    pub const YES: i32 = 0;
    pub fn new(outer: &TempleOfIkov) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}

class! {
    pub TempleOfIkovGuardian(TempleOfIkovGuardianFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.TempleOfIkov$Guardian" [] {
        outer: TempleOfIkov,
    }
    methods {
    }
}

impl TempleOfIkovGuardian {
    pub const WORKINGFORLUCIEN: i32 = 0;
    pub fn new(outer: &TempleOfIkov) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
