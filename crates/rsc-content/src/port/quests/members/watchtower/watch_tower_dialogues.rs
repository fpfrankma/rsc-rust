// Translated from com.openrsc.server.plugins.authentic.quests.members.watchtower.WatchTowerDialogues by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WatchTowerDialogues(WatchTowerDialoguesFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.watchtower.WatchTowerDialogues" [QuestInterface, TalkNpcTrigger, UseNpcTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| WatchTowerDialogues::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| WatchTowerDialogues::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| WatchTowerDialogues::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| WatchTowerDialogues::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| WatchTowerDialogues::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| WatchTowerDialogues::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| WatchTowerDialogues::of(this).on_talk_npc(player, n);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, npc, item| WatchTowerDialogues::of(this).on_use_npc(player, npc, item);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| WatchTowerDialogues::of(this).block_use_npc(player, npc, item);
    }
}

impl WatchTowerDialogues {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::WATCHTOWER;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Watchtower (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::WATCHTOWER().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return Functions::in_array_object_objects(&n.get_id().obj(), &arr!([NpcId::WATCHTOWER_WIZARD.id().obj(), NpcId::GREW.id().obj(), NpcId::OG.id().obj(), NpcId::TOBAN.id().obj(), NpcId::OGRE_CITIZEN.id().obj(), NpcId::OGRE_TRADER_FOOD.id().obj(), NpcId::OGRE_GUARD_CAVE_ENTRANCE.id().obj(), NpcId::OGRE_TRADER_ROCKCAKE.id().obj(), NpcId::CITY_GUARD.id().obj(), NpcId::SKAVID_FINALQUIZ.id().obj(), NpcId::SKAVID_IG.id().obj(), NpcId::SKAVID_AR.id().obj(), NpcId::SKAVID_CUR.id().obj(), NpcId::SKAVID_NOD.id().obj(), NpcId::SKAVID_INITIAL.id().obj()]));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::SKAVID_FINALQUIZ.id() {
                if player.get_cache().has_key(&s("skavid_completed_language")) || player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == -1 {
                    Functions::npcsay(player, n, &arr!([s("What, you gots the crystal...")])).await;
                    let last_menu: i32 = Functions::multi_3(player, n, &arr!([s("But I've lost it!"), s("Oh okay then")])).await;
                    if last_menu == 0 {
                        if player.get_carried_items().has_catalog_id_2(ItemId::POWERING_CRYSTAL2.id(), &Optional::<Option<bool>>::empty()) || player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == -1 {
                            Functions::npcsay(player, n, &arr!([s("I have no more for you!")])).await;
                        } else {
                            Functions::npcsay(player, n, &arr!([s("All right, take this one then...")])).await;
                            player.message(&s("The skavid gives you a crystal"));
                            Functions::give(player, ItemId::POWERING_CRYSTAL2.id(), 1);
                        }
                    } else if last_menu == 1 {
                        Functions::npcsay(player, n, &arr!([s("I'll be on my way then")])).await;
                    }
                } else if player.get_cache().has_key(&s("language_cur")) && player.get_cache().has_key(&s("language_ar")) && player.get_cache().has_key(&s("language_ig")) && player.get_cache().has_key(&s("language_nod")) {
                    let say_chat: Array<Str> = arr!([s("Cur tanath..."), s("Ar cur..."), s("Bidith Ig..."), s("Gor nod...")]);
                    let randomize_chat: i32 = DataConversions::random(0, say_chat.len() - 1);
                    Functions::npcsay(player, n, &arr!([say_chat.at(randomize_chat)])).await;
                    let menu: i32 = Functions::multi_3(player, n, &arr!([s("Cur"), s("Ar"), s("Bidith"), s("Tanath"), s("Gor")])).await;
                    let mut correct_answer: bool = false;
                    if menu == 0 {
                        if randomize_chat == 2 {
                            correct_answer = true;
                        }
                    } else if menu == 2 {
                        if randomize_chat == 0 {
                            correct_answer = true;
                        }
                    } else if menu == 3 {
                        if randomize_chat == 3 {
                            correct_answer = true;
                        }
                    } else if menu == 4 {
                        if randomize_chat == 1 {
                            correct_answer = true;
                        }
                    }
                    if menu != -1 {
                        if correct_answer {
                            Functions::npcsay(player, n, &arr!([s("Heh-heh! So you speak a little skavid eh?"), s("I'm impressed, here take this prize...")])).await;
                            player.message(&s("The skavid gives you a large crystal"));
                            Functions::give(player, ItemId::POWERING_CRYSTAL2.id(), 1);
                            if player.get_cache().has_key(&s("language_cur")) && player.get_cache().has_key(&s("language_ar")) && player.get_cache().has_key(&s("language_ig")) && player.get_cache().has_key(&s("language_nod")) {
                                player.get_cache().remove(&s("language_cur"));
                                player.get_cache().remove(&s("language_ar"));
                                player.get_cache().remove(&s("language_ig"));
                                player.get_cache().remove(&s("language_nod"));
                                player.get_cache().remove(&s("skavid_started_language"));
                                player.get_cache().store(&s("skavid_completed_language"), Some(true));
                            }
                        } else if menu == 1 {
                            Functions::npcsay(player, n, &arr!([s("Grrr!")])).await;
                            player.message(&s("It seems your response has upset the skavid"));
                        } else {
                            Functions::npcsay(player, n, &arr!([s("???")])).await;
                            player.message(&s("The response was wrong"));
                        }
                    }
                } else {
                    Functions::npcsay(player, n, &arr!([s("Tanath Gor Ar Bidith ?")])).await;
                    Functions::say_3(player, n, &arr!([s("???")])).await;
                    player.message(&s("You cannot communicate with the skavid"));
                    player.message(&s("It seems you haven't learned enough of thier language yet..."));
                }
            } else if Functions::in_array_object_objects(&n.get_id().obj(), &arr!([NpcId::SKAVID_IG.id().obj(), NpcId::SKAVID_AR.id().obj(), NpcId::SKAVID_CUR.id().obj(), NpcId::SKAVID_NOD.id().obj()])) {
                if n.get_id() == NpcId::SKAVID_IG.id() {
                    if player.get_cache().has_key(&s("skavid_completed_language")) || player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == -1 {
                        Functions::npcsay(player, n, &arr!([s("Ar cur!")])).await;
                        player.message(&s("You have already learned the skavid language"));
                        return;
                    } else if player.get_cache().has_key(&s("language_ig")) {
                        Functions::npcsay(player, n, &arr!([s("Bidith Ig...")])).await;
                        player.message(&s("You have already talked to this skavid"));
                        return;
                    }
                    Functions::npcsay(player, n, &arr!([s("Cur bidith...")])).await;
                } else if n.get_id() == NpcId::SKAVID_AR.id() {
                    if player.get_cache().has_key(&s("skavid_completed_language")) || player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == -1 {
                        Functions::npcsay(player, n, &arr!([s("Ar cur!")])).await;
                        player.message(&s("You have already learned the skavid language"));
                        return;
                    } else if player.get_cache().has_key(&s("language_ar")) {
                        Functions::npcsay(player, n, &arr!([s("Ar cur...")])).await;
                        player.message(&s("You have already talked to this skavid"));
                        return;
                    }
                    Functions::npcsay(player, n, &arr!([s("Gor cur...")])).await;
                } else if n.get_id() == NpcId::SKAVID_CUR.id() {
                    if player.get_cache().has_key(&s("skavid_completed_language")) || player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == -1 {
                        Functions::npcsay(player, n, &arr!([s("Ar cur!")])).await;
                        player.message(&s("You have already learned the skavid language"));
                        return;
                    } else if player.get_cache().has_key(&s("language_cur")) {
                        Functions::npcsay(player, n, &arr!([s("Cur tanath...")])).await;
                        player.message(&s("You have already talked to this skavid"));
                        return;
                    }
                    Functions::npcsay(player, n, &arr!([s("Bidith tanath...")])).await;
                } else if n.get_id() == NpcId::SKAVID_NOD.id() {
                    if player.get_cache().has_key(&s("skavid_completed_language")) || player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == -1 {
                        Functions::npcsay(player, n, &arr!([s("Ar cur!")])).await;
                        player.message(&s("You have already learned the skavid language"));
                        return;
                    } else if player.get_cache().has_key(&s("language_nod")) {
                        Functions::npcsay(player, n, &arr!([s("Gor nod...")])).await;
                        player.message(&s("You have already talked to this skavid"));
                        return;
                    }
                    Functions::npcsay(player, n, &arr!([s("Tanath gor...")])).await;
                }
                if player.get_cache().has_key(&s("skavid_started_language")) {
                    player.message(&s("The skavid is trying to communicate..."));
                    let mut correct_word: bool = false;
                    let learn_menu: i32 = Functions::multi_3(player, n, &arr!([s("Cur"), s("Ar"), s("Ig"), s("Nod"), s("Gor")])).await;
                    if learn_menu == 0 {
                        if n.get_id() == NpcId::SKAVID_CUR.id() {
                            Functions::npcsay(player, n, &arr!([s("Cur"), s("Cur tanath")])).await;
                            player.get_cache().store(&s("language_cur"), Some(true));
                            correct_word = true;
                        }
                    } else if learn_menu == 1 {
                        if n.get_id() == NpcId::SKAVID_AR.id() {
                            Functions::npcsay(player, n, &arr!([s("Ar"), s("Ar cur")])).await;
                            player.get_cache().store(&s("language_ar"), Some(true));
                            correct_word = true;
                        }
                    } else if learn_menu == 2 {
                        if n.get_id() == NpcId::SKAVID_IG.id() {
                            Functions::npcsay(player, n, &arr!([s("Ig"), s("Bidith Ig")])).await;
                            player.get_cache().store(&s("language_ig"), Some(true));
                            correct_word = true;
                        }
                    } else if learn_menu == 3 {
                        if n.get_id() == NpcId::SKAVID_NOD.id() {
                            Functions::npcsay(player, n, &arr!([s("Nod"), s("Gor nod")])).await;
                            player.get_cache().store(&s("language_nod"), Some(true));
                            correct_word = true;
                        }
                    }
                    if learn_menu != -1 {
                        if correct_word {
                            player.message(&s("It seems the skavid understood you"));
                        } else {
                            Functions::npcsay(player, n, &arr!([s("???")])).await;
                            Functions::mes(&arr!([s("It seems that was the wrong reply")]));
                            Functions::delay_1(3).await;
                        }
                    }
                } else {
                    Functions::say_3(player, n, &arr!([s("???")])).await;
                    player.message(&s("The skavid is trying to communicate..."));
                    player.message(&s("You don't know any skavid words yet!"));
                }
            } else if n.get_id() == NpcId::SKAVID_INITIAL.id() {
                if player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == -1 {
                    Functions::npcsay(player, n, &arr!([s("Ah master..."), s("You did well to master our language...")])).await;
                    return;
                }
                if player.get_cache().has_key(&s("language_cur")) && player.get_cache().has_key(&s("language_ar")) && player.get_cache().has_key(&s("language_ig")) && player.get_cache().has_key(&s("language_nod")) || player.get_cache().has_key(&s("skavid_completed_language")) {
                    Functions::npcsay(player, n, &arr!([s("Master, my kinsmen tell me you have learned skavid"), s("You should speak to the mad ones in their cave...")])).await;
                    return;
                } else if player.get_cache().has_key(&s("skavid_started_language")) {
                    Functions::npcsay(player, n, &arr!([s("Master, how are you doing learning our language ?")])).await;
                    Functions::say_3(player, n, &arr!([s("I am studying the speech of your kind...")])).await;
                } else {
                    Functions::npcsay(player, n, &arr!([s("Tanath cur, tanath cur")])).await;
                    Functions::say_3(player, n, &arr!([s("???")])).await;
                    Functions::npcsay(player, n, &arr!([s("Don't hurt me, don't hurt me!")])).await;
                    Functions::say_3(player, n, &arr!([s("Stop moaning creature"), s("I know about you skavids"), s("You serve those monsters the ogres")])).await;
                    Functions::npcsay(player, n, &arr!([s("Please dont touch me!")])).await;
                    Functions::say_3(player, n, &arr!([s("You have something that belongs to me...")])).await;
                    Functions::npcsay(player, n, &arr!([s("I don't have anything, please believe me!")])).await;
                    Functions::say_3(player, n, &arr!([s("Somehow I find your words hard to believe")])).await;
                    Functions::npcsay(player, n, &arr!([s("I'm begging your kindness, I don't have it!")])).await;
                    let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("I don't believe you hand it over!"), s("Okay okay i'm not going to hurt you")])).await;
                    if menu == 0 {
                        Functions::say_3(player, n, &arr!([s("I don't believe you, hand it over!")])).await;
                        Functions::npcsay(player, n, &arr!([s("Ahhhhh, help!")])).await;
                        player.message(&s("The skavid runs away..."));
                        Functions::delnpc(n, true);
                        Functions::say_3(player, n, &arr!([s("Oh great...I've scared it off!")])).await;
                    } else if menu == 1 {
                        Functions::say_3(player, n, &arr!([s("Okay, okay i'm not going to hurt you")])).await;
                        Functions::npcsay(player, n, &arr!([player.get_text(&s("WatchTowerSkavidThankYouKindHuman")), s("I'll tells you where that things you wants is..."), s("The mad skavids have it in their cave in the city"), s("You will have to learn skavid"), s("Otherwise they will not talks to you"), s("Make sure you remembers all that you hear"), s("Let me tells you the most common skavid words..."), s("Ar"), s("Nod"), s("Gor"), s("Ig"), s("Cur"), s("That will gets you started...")])).await;
                        player.get_cache().store(&s("skavid_started_language"), Some(true));
                        player.update_quest_stage(ServerConstantsQuests::WATCHTOWER, 5);
                    }
                }
            } else if n.get_id() == NpcId::WATCHTOWER_WIZARD.id() {
                self.watchtower_wizard_dialogue(player, n, -1).await;
            } else if n.get_id() == NpcId::OGRE_CITIZEN.id() {
                Functions::npcsay(player, n, &arr!([s("Uh ? what are you doing here ?")])).await;
            } else if n.get_id() == NpcId::OGRE_TRADER_FOOD.id() {
                Functions::npcsay(player, n, &arr!([s("Grrr, little animal.. I shall destroy you!")])).await;
                n.start_combat(player);
            } else if n.get_id() == NpcId::OGRE_GUARD_CAVE_ENTRANCE.id() {
                if player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) >= 0 && player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) < 5 {
                    Functions::npcsay(player, n, &arr!([s("Stop bothering me minion!")])).await;
                } else if player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) != -1 {
                    Functions::npcsay(player, n, &arr!([s("What do you want ?")])).await;
                    let menu: i32 = Functions::multi_3(player, n, &arr!([s("I want to go in there"), s("I want to rid the world of ogres")])).await;
                    if menu == 0 {
                        Functions::npcsay(player, n, &arr!([s("Oh you do, do you ?"), s("How about no ?")])).await;
                        n.start_combat(player);
                    } else if menu == 1 {
                        Functions::npcsay(player, n, &arr!([s("You dare mock me creature!!!")])).await;
                        n.start_combat(player);
                    }
                } else {
                    player.message(&s("The guard is occupied at the moment"));
                }
            } else if n.get_id() == NpcId::OGRE_TRADER_ROCKCAKE.id() {
                Functions::npcsay(player, n, &arr!([s("Arr, small thing wants my food does it ?"), s("I'll teach you to deal with ogres!")])).await;
                n.start_combat(player);
            } else if n.get_id() == NpcId::CITY_GUARD.id() {
                if player.get_cache().has_key(&s("city_guard_riddle")) && player.get_cache().get_boolean(&s("city_guard_riddle")).unwrap() {
                    Functions::npcsay(player, n, &arr!([s("What is it ?")])).await;
                    let menu: i32 = Functions::multi_3(player, n, &arr!([s("Do you have any other riddles for me ?"), s("I have lost the map you gave me")])).await;
                    if menu == 0 {
                        Functions::npcsay(player, n, &arr!([s("Yes, what looks good on a plate with salad ?")])).await;
                        let sub_menu: i32 = Functions::multi_3(player, n, &arr!([s("I don't know..."), s("A nice pizza ?")])).await;
                        if sub_menu == 0 {
                            Functions::npcsay(player, n, &arr!([s("You!!!"), s("Now go and bother me no more...")])).await;
                        } else if sub_menu == 1 {
                            Functions::npcsay(player, n, &arr!([s("Grr.. think you are a comedian eh ?"), s("Get lost!")])).await;
                        }
                    } else if menu == 1 {
                        if player.get_carried_items().has_catalog_id_2(ItemId::SKAVID_MAP.id(), &Optional::of(&Some(false))) {
                            Functions::npcsay(player, n, &arr!([s("Are you blind ? what is that you are carrying ?")])).await;
                            Functions::say_3(player, n, &arr!([s("Oh, that map....")])).await;
                        } else {
                            Functions::npcsay(player, n, &arr!([s("What's the point ? take this copy and bother me no more!")])).await;
                            Functions::give(player, ItemId::SKAVID_MAP.id(), 1);
                        }
                    }
                } else {
                    Functions::npcsay(player, n, &arr!([s("Grrrr, what business have you here ?")])).await;
                    Functions::say_3(player, n, &arr!([s("I am on an errand...")])).await;
                    Functions::npcsay(player, n, &arr!([s("So what do you want with me ?")])).await;
                    let menu: i32 = Functions::multi_3(player, n, &arr!([s("I am an ogre killer come to destroy you!"), s("I seek passage into the skavid caves")])).await;
                    if menu == 0 {
                        Functions::npcsay(player, n, &arr!([s("I would like to see you try!")])).await;
                        n.start_combat(player);
                    } else if menu == 1 {
                        Functions::npcsay(player, n, &arr!([s("Is that so..."), s("You humour me small thing, answer this riddle and I will help you..."), s("I want you to bring me an item"), s("I will give you all the letters of this item, you work out what it is..."), s("My first is in days, but not in years"), s("My second is in evil, and also in tears"), s("My third is in all, but not in none"), s("My fourth is in hot, but not in sun"), s("My fifth is in heaven, and also in hate"), s("My sixth is in fearing, but not in fate"), s("My seventh is in plush, but not in place"), s("My eighth is in nine, but not in eight"), s("My last is in earth, and also in in great"), s("My whole is an object, that magic will make"), s("It brings wrack and ruin to all in it's wake..."), s("Now how long I wonder, will this riddle take ?")])).await;
                        player.get_cache().store(&s("city_guard_riddle"), Some(false));
                    }
                }
            } else if n.get_id() == NpcId::GREW.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    -1 => {
                        player.message(&s("The ogre is not interested in you anymore"));
                    }
                    0 | 1 => {
                        player.message(&s("The ogre has nothing to say at the moment..."));
                    }
                    2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 => {
                        if player.get_cache().has_key(&s("ogre_relic_part_2")) {
                            Functions::npcsay(player, n, &arr!([s("What are you doing here morsel ?")])).await;
                            let menu: i32 = Functions::multi_3(player, n, &arr!([s("Can I do anything else for you ?"), s("I've lost the relic part you gave me"), s("I've lost the crystal you gave me")])).await;
                            if menu == 0 {
                                Functions::npcsay(player, n, &arr!([s("I have nothing left for you but the cooking pot!")])).await;
                            } else if menu == 1 {
                                if !player.get_carried_items().has_catalog_id_2(ItemId::OGRE_RELIC_PART_BASE.id(), &Optional::<Option<bool>>::empty()) {
                                    Functions::npcsay(player, n, &arr!([s("Stupid morsel, I have another"), s("Take it and go now before I lose my temper")])).await;
                                    Functions::give(player, ItemId::OGRE_RELIC_PART_BASE.id(), 1);
                                } else {
                                    Functions::npcsay(player, n, &arr!([s("You lie to me morsel!")])).await;
                                }
                            } else if menu == 2 {
                                if !player.get_carried_items().has_catalog_id_2(ItemId::POWERING_CRYSTAL1.id(), &Optional::<Option<bool>>::empty()) {
                                    Functions::npcsay(player, n, &arr!([s("I suppose you want another ?"), s("I suppose just this once I could give you my copy...")])).await;
                                    Functions::give(player, ItemId::POWERING_CRYSTAL1.id(), 1);
                                } else {
                                    Functions::npcsay(player, n, &arr!([s("How dare you lie to me Morsel!"), s("I will finish you now!")])).await;
                                }
                            }
                        } else {
                            if player.get_cache().has_key(&s("ogre_grew")) {
                                self.tooth_dialogue(player, n).await;
                            } else {
                                Functions::npcsay(player, n, &arr!([s("What do you want tiny morsel ?"), s("You would look good on my plate")])).await;
                                Functions::say_3(player, n, &arr!([s("I want to enter the city of ogres")])).await;
                                Functions::npcsay(player, n, &arr!([s("Perhaps I should eat you instead ?")])).await;
                                let menu: i32 = Functions::multi_3(player, n, &arr!([s("Don't eat me, I can help you"), s("You will have to kill me first")])).await;
                                if menu == 0 {
                                    Functions::npcsay(player, n, &arr!([s("What can a morsel like you do for me ?")])).await;
                                    Functions::say_3(player, n, &arr!([s("I am a mighty adventurer"), s("Slayer of monsters and user of magic powers")])).await;
                                    Functions::npcsay(player, n, &arr!([s("Well well, perhaps the morsel can help after all..."), s("If you think you're tough"), s("Find Gorad my enemy in the south east settlement"), s("And knock one of his teeth out!"), s("Heheheheh!")])).await;
                                    player.get_cache().store(&s("ogre_grew"), Some(true));
                                } else if menu == 1 {
                                    Functions::npcsay(player, n, &arr!([s("That can be arranged - guards!!")])).await;
                                    self.ogre_spawn_and_attack(player, n).await;
                                }
                            }
                        }
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::OG.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    -1 => {
                        player.message(&s("The ogre is not interested in you anymore"));
                    }
                    0 | 1 => {
                        player.message(&s("He's busy, try him later"));
                    }
                    2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 => {
                        if player.get_cache().has_key(&s("ogre_relic_part_3")) {
                            Functions::npcsay(player, n, &arr!([s("It's the little rat again")])).await;
                            let menu: i32 = Functions::multi_3(player, n, &arr!([s("Do you have any other tasks for me ?"), s("I have lost the relic part you gave me")])).await;
                            if menu == 0 {
                                Functions::npcsay(player, n, &arr!([s("No, I have no more tasks for you, now go away")])).await;
                            } else if menu == 1 {
                                if !player.get_carried_items().has_catalog_id_2(ItemId::OGRE_RELIC_PART_HEAD.id(), &Optional::<Option<bool>>::empty()) {
                                    Functions::npcsay(player, n, &arr!([s("Grrr, why do I bother ?"), s("It's a good job I have another part!")])).await;
                                    Functions::give(player, ItemId::OGRE_RELIC_PART_HEAD.id(), 1);
                                } else {
                                    Functions::npcsay(player, n, &arr!([s("Are you blind! I can see you have it even from here!")])).await;
                                }
                            }
                        } else {
                            if player.get_cache().has_key(&s("ogre_og")) {
                                self.stolen_gold_dialogue(player, n).await;
                            } else {
                                Functions::npcsay(player, n, &arr!([s("Why are you here little rat ?")])).await;
                                let menu: i32 = Functions::multi_3(player, n, &arr!([s("I seek entrance to the city of ogres"), s("I have come to kill you")])).await;
                                if menu == 0 {
                                    Functions::npcsay(player, n, &arr!([s("You have no business there!"), s("Just a minute...maybe if you did something for me I might help you get in...")])).await;
                                    Functions::say_3(player, n, &arr!([s("What can I do to help an ogre ?")])).await;
                                    Functions::npcsay(player, n, &arr!([s("South East of here there is another settlement"), s("The name of the chieftan is Toban"), s("He stole some gold from me"), s("And I want it back!"), s("Here is a key to the chest it's in"), s("If you bring it here"), s("I may reward you...")])).await;
                                    Functions::give(player, ItemId::KEY.id(), 1);
                                    player.get_cache().store(&s("ogre_og"), Some(true));
                                } else if menu == 1 {
                                    Functions::npcsay(player, n, &arr!([s("Kill me eh ?"), s("you shall be crushed like the vermin you are!"), s("Guards!!")])).await;
                                    self.ogre_spawn_and_attack(player, n).await;
                                }
                            }
                        }
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::TOBAN.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    -1 => {
                        player.message(&s("The ogre is not interested in you anymore"));
                    }
                    0 | 1 => {
                        player.message(&s("He is busy at the moment..."));
                    }
                    2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 => {
                        if player.get_cache().has_key(&s("ogre_relic_part_1")) {
                            Functions::npcsay(player, n, &arr!([s("The small thing returns, what do you want now ?")])).await;
                            let sub_menu: i32 = Functions::multi_3(player, n, &arr!([s("I seek another task"), s("I can't find the relic part you gave me")])).await;
                            if sub_menu == 0 {
                                Functions::npcsay(player, n, &arr!([s("Have you arrived for dinner ?"), s("Ha ha ha! begone small thing!")])).await;
                            } else if sub_menu == 1 {
                                if !player.get_carried_items().has_catalog_id_2(ItemId::OGRE_RELIC_PART_BODY.id(), &Optional::<Option<bool>>::empty()) {
                                    Functions::npcsay(player, n, &arr!([s("Small thing, how could you be so careless ?"), s("Here, take this one")])).await;
                                    Functions::give(player, ItemId::OGRE_RELIC_PART_BODY.id(), 1);
                                } else {
                                    Functions::npcsay(player, n, &arr!([s("Small thing, you lie to me!"), s("I always says that small things are big trouble...")])).await;
                                }
                            }
                        } else {
                            if player.get_cache().has_key(&s("ogre_toban")) {
                                self.dragon_bone_dialogue(player, n).await;
                            } else {
                                Functions::npcsay(player, n, &arr!([s("What do you want small thing ?")])).await;
                                let menu: i32 = Functions::multi_3(player, n, &arr!([s("I seek entrance to the city of ogres"), s("Die creature")])).await;
                                if menu == 0 {
                                    Functions::npcsay(player, n, &arr!([s("Ha ha ha! you'll never get in there")])).await;
                                    Functions::say_3(player, n, &arr!([s("I fear not for that city")])).await;
                                    Functions::npcsay(player, n, &arr!([s("Bold words for a thing so small")])).await;
                                    let sub_menu: i32 = Functions::multi_3(player, n, &arr!([s("I could do something for you..."), s("Die creature")])).await;
                                    if sub_menu == 0 {
                                        Functions::npcsay(player, n, &arr!([s("Ha ha ha! this creature thinks it can help me!"), s("I would eat you now, but for your puny size"), s("Prove to me your might"), s("Bring me the bones of a dragon to chew on"), s("And I may spare you from a painful death")])).await;
                                        player.get_cache().store(&s("ogre_toban"), Some(true));
                                    } else if sub_menu == 1 {
                                        Functions::npcsay(player, n, &arr!([s("Ha ha ha! it thinks it's a match for toban does it ?")])).await;
                                        n.start_combat(player);
                                    }
                                } else if menu == 1 {
                                    Functions::npcsay(player, n, &arr!([s("Ha ha ha! it thinks it's a match for toban does it ?")])).await;
                                    n.start_combat(player);
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn finger_nails_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_quest_stage_questinterface(&self.up()) == 1 {
                Functions::say_3(player, n, &arr!([s("Have a look at these")])).await;
                player.get_carried_items().remove(&Item::new(ItemId::FINGERNAILS.id()));
                Functions::npcsay(player, n, &arr!([s("Interesting, very interesting"), s("Long nails...grey in colour"), s("Well chewed..."), s("Of course, they belong to a skavid")])).await;
                Functions::say_3(player, n, &arr!([s("A skavid ?")])).await;
                Functions::npcsay(player, n, &arr!([s("A servant race to the ogres"), s("Gray depressed looking creatures"), s("Always loosing nails, teeth and hair"), s("They inhabit the caves in the mendip hills"), s("They normally keep to themselves though"), s("It's unusual for them to venture from their caves")])).await;
                let m: i32 = Functions::multi_3(player, n, &arr!([s("What do you suggest that I do ?"), s("Shall I search the caves ?")])).await;
                if m == 0 {
                    self.watchtower_wizard_dialogue(player, n, WatchTowerDialoguesWatchTowerWizard::SEARCHINGTHECAVES).await;
                } else if m == 1 {
                    self.watchtower_wizard_dialogue(player, n, WatchTowerDialoguesWatchTowerWizard::SEARCHINGTHECAVES).await;
                }
            } else {
                player.message(&s("The wizard has no need for more evidence"));
            }
        })
    }
    pub fn stolen_gold_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Where is my gold from that traitor toban?")])).await;
            let sub_menu: i32 = Functions::multi_3(player, n, &arr!([s("I have your gold"), s("I haven't got it yet"), s("I have lost the key!")])).await;
            if sub_menu == 0 {
                if player.get_carried_items().has_catalog_id_2(ItemId::STOLEN_GOLD.id(), &Optional::of(&Some(false))) {
                    Functions::npcsay(player, n, &arr!([s("Well well, the little rat has got it!"), s("take this to show the little rat is a friend to the ogres"), s("Hahahahaha!")])).await;
                    player.get_carried_items().remove(&Item::new(ItemId::STOLEN_GOLD.id()));
                    player.message(&s("The ogre gives you part of a horrible statue"));
                    Functions::give(player, ItemId::OGRE_RELIC_PART_HEAD.id(), 1);
                    if player.get_cache().has_key(&s("ogre_og")) {
                        player.get_cache().remove(&s("ogre_og"));
                    }
                    if !player.get_cache().has_key(&s("ogre_relic_part_3")) {
                        player.get_cache().store(&s("ogre_relic_part_3"), Some(true));
                    }
                } else {
                    Functions::npcsay(player, n, &arr!([s("That is not what I want rat!"), s("If you want to impress me"), s("Then get the gold I asked for!")])).await;
                }
            } else if sub_menu == 1 {
                Functions::npcsay(player, n, &arr!([s("Don't come back until you have it"), s("Unless you want to be on tonight's menu!")])).await;
            } else if sub_menu == 2 {
                if player.get_carried_items().has_catalog_id_2(ItemId::KEY.id(), &Optional::of(&Some(false))) {
                    Functions::npcsay(player, n, &arr!([s("Oh yeah! what's that then ?")])).await;
                    player.message(&s("It seems you still have the key..."));
                } else {
                    Functions::npcsay(player, n, &arr!([s("Idiot! take another and don't lose it!")])).await;
                    Functions::give(player, ItemId::KEY.id(), 1);
                }
            }
        })
    }
    pub fn tooth_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("The morsel is back"), s("Does it have our tooth for us ?")])).await;
            if player.get_carried_items().has_catalog_id_2(ItemId::OGRE_TOOTH.id(), &Optional::of(&Some(false))) {
                Functions::say_3(player, n, &arr!([s("I have it")])).await;
                Functions::npcsay(player, n, &arr!([s("It's got it, good good"), s("That should annoy gorad wonderfully"), s("Heheheheh!")])).await;
                player.get_carried_items().remove(&Item::new(ItemId::OGRE_TOOTH.id()));
                Functions::npcsay(player, n, &arr!([s("Heres a token of my gratitude")])).await;
                Functions::give(player, ItemId::OGRE_RELIC_PART_BASE.id(), 1);
                Functions::npcsay(player, n, &arr!([s("Some old gem I stole from Gorad..."), s("And an old part of a statue"), s("Heheheheh!")])).await;
                player.message(&s("The ogre hands you a large crystal"));
                player.message(&s("The ogre gives you part of a statue"));
                Functions::give(player, ItemId::POWERING_CRYSTAL1.id(), 1);
                if player.get_cache().has_key(&s("ogre_grew")) {
                    player.get_cache().remove(&s("ogre_grew"));
                }
                if !player.get_cache().has_key(&s("ogre_relic_part_2")) {
                    player.get_cache().store(&s("ogre_relic_part_2"), Some(true));
                }
            } else {
                Functions::say_3(player, n, &arr!([s("Err, I don't have it")])).await;
                Functions::npcsay(player, n, &arr!([s("Morsel, you dare to return without the tooth!"), s("Either you are a fool, or want to be eaten!")])).await;
            }
        })
    }
    pub fn dragon_bone_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Ha ha ha! small thing returns"), s("Did you bring the dragon bone ?")])).await;
            if player.get_carried_items().has_catalog_id_2(ItemId::DRAGON_BONES.id(), &Optional::of(&Some(false))) {
                Functions::say_3(player, n, &arr!([s("When I say I will get something I get it!")])).await;
                player.get_carried_items().remove(&Item::new(ItemId::DRAGON_BONES.id()));
                Functions::npcsay(player, n, &arr!([s("Ha ha ha! small thing has done it"), s("Toban is glad, take this...")])).await;
                player.message(&s("The ogre gives you part of a statue"));
                Functions::give(player, ItemId::OGRE_RELIC_PART_BODY.id(), 1);
                if player.get_cache().has_key(&s("ogre_toban")) {
                    player.get_cache().remove(&s("ogre_toban"));
                }
                if !player.get_cache().has_key(&s("ogre_relic_part_1")) {
                    player.get_cache().store(&s("ogre_relic_part_1"), Some(true));
                }
            } else {
                Functions::say_3(player, n, &arr!([s("I have nothing for you")])).await;
                Functions::npcsay(player, n, &arr!([s("Then you shall get nothing from me!")])).await;
            }
        })
    }
    pub fn watchtower_wizard_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::WATCHTOWER_WIZARD.id() {
                if c_id == -1 {
                    match player.get_quest_stage_questinterface(&self.up()) {
                        -1 => {
                            if player.get_cache().has_key(&s("watchtower_scroll")) {
                                Functions::npcsay(player, n, &arr!([s("Greetings friend"), s("I trust all is well with you ?"), s("Yanilee is safe at last!")])).await;
                            } else {
                                Functions::npcsay(player, n, &arr!([s("Hello again adventurer"), s("Thanks again for your help in keeping us safe")])).await;
                                let finish: i32 = Functions::multi_3(player, n, &arr!([s("I lost the scroll you gave me"), s("That's okay")])).await;
                                if finish == 0 {
                                    if !player.get_bank().has_item_id(ItemId::SPELL_SCROLL.id()) && !player.get_carried_items().has_catalog_id(ItemId::SPELL_SCROLL.id()) {
                                        Functions::npcsay(player, n, &arr!([s("Never mind, have another...")])).await;
                                        Functions::give(player, ItemId::SPELL_SCROLL.id(), 1);
                                    } else if player.get_bank().has_item_id(ItemId::SPELL_SCROLL.id()) {
                                        Functions::npcsay(player, n, &arr!([s("Ho ho ho! a comedian to the finish!"), s("There it is, in your bank!")])).await;
                                    } else {
                                        Functions::npcsay(player, n, &arr!([s("Ho ho ho! a comedian to the finish!"), s("There it is, in your backpack!")])).await;
                                    }
                                } else if finish == 1 {
                                    Functions::npcsay(player, n, &arr!([s("We are always in your debt...")])).await;
                                }
                            }
                        }
                        0 => {
                            Functions::npcsay(player, n, &arr!([s("Oh my Oh my!")])).await;
                            let menu: i32 = Functions::multi_3(player, n, &arr!([s("What's the matter ?"), s("You wizards are always complaining")])).await;
                            if menu == 0 {
                                Functions::npcsay(player, n, &arr!([s("Oh dear oh dear"), s("Darn and drat"), s("We try hard to keep this town protected"), s("But how can we do that when the watchtower isn't working ?")])).await;
                                Functions::say_3(player, n, &arr!([s("What do you mean it isn't working ?")])).await;
                                Functions::npcsay(player, n, &arr!([s("The watchtower here works by the power of a magical device"), s("An ancient spell designed to ward off ogres"), s("That has been in place here for many moons"), s("The exact knowledge of the spell is lost to us now"), s("But the essence of the spell"), s("Has been infused into 4 powering crystals"), s("To keep the tower protected from the hordes in the mendips...")])).await;
                                let menu2: i32 = Functions::multi_3(player, n, &arr!([s("So how come the spell dosen't work ?"), s("I'm not interested in the rantings of an old wizard")])).await;
                                if menu2 == 0 {
                                    Functions::npcsay(player, n, &arr!([s("The crystals! the crystals!"), s("They have been taken!")])).await;
                                    Functions::say_3(player, n, &arr!([s("Taken...")])).await;
                                    Functions::npcsay(player, n, &arr!([s("Stolen!")])).await;
                                    Functions::say_3(player, n, &arr!([s("Stolen...")])).await;
                                    Functions::npcsay(player, n, &arr!([s("Yes, yes! do I have to repeat myself ?")])).await;
                                    player.message(&s("The wizard seems very stressed..."));
                                    let menu3: i32 = Functions::multi_3(player, n, &arr!([s("Can I be of help ?"), s("I'm not sure I can help"), s("I'm not interested")])).await;
                                    if menu3 == 0 {
                                        Functions::npcsay(player, n, &arr!([s("Help ?"), s("Oh wonderful dear traveller"), s("Yes I could do with an extra pair of eyes here")])).await;
                                        Functions::say_3(player, n, &arr!([s("???")])).await;
                                        Functions::npcsay(player, n, &arr!([s("There must be some evidence of what has happened somewhere"), s("Perhaps you could assist me in searching for clues")])).await;
                                        Functions::say_3(player, n, &arr!([s("I would be happy to")])).await;
                                        Functions::npcsay(player, n, &arr!([s("Try searching the surrounding area")])).await;
                                        player.update_quest_stage_questinterface_int(&self.up(), 1);
                                    } else if menu3 == 1 {
                                        Functions::npcsay(player, n, &arr!([s("Oh dear what am I to do ?"), s("The safety of this whole area is in jeopardy!")])).await;
                                    } else if menu3 == 2 {
                                        Functions::npcsay(player, n, &arr!([s("That's typical nowadays"), s("Its left to us wizards to do all the work...")])).await;
                                        player.message(&s("The wizard is not impressed"));
                                    }
                                } else if menu2 == 1 {
                                    player.message(&s("The wizard gives you a suspicious look"));
                                }
                            } else if menu == 1 {
                                Functions::npcsay(player, n, &arr!([s("Complaining ?.... complaining !"), s("What folks these days don't realize"), s("Is that if it wasn't for us wizards"), s("This entire world would be overrun"), s("With every creature that walks this world!")])).await;
                                player.message(&s("The wizard angrily walks away"));
                            }
                        }
                        1 => {
                            Functions::npcsay(player, n, &arr!([s("Hello again"), s("Did you find anything of interest ?")])).await;
                            if player.get_carried_items().has_catalog_id_2(ItemId::FINGERNAILS.id(), &Optional::of(&Some(false))) {
                                self.finger_nails_dialogue(player, n).await;
                            } else if player.get_carried_items().has_catalog_id_2(ItemId::EYE_PATCH.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::GOBLIN_ARMOUR.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::IRON_DAGGER.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::WIZARDS_ROBE.id(), &Optional::of(&Some(false))) {
                                if player.get_carried_items().has_catalog_id_2(ItemId::EYE_PATCH.id(), &Optional::of(&Some(false))) {
                                    Functions::say_3(player, n, &arr!([s("I found this eye patch")])).await;
                                } else if player.get_carried_items().has_catalog_id_2(ItemId::GOBLIN_ARMOUR.id(), &Optional::of(&Some(false))) {
                                    Functions::say_3(player, n, &arr!([s("Have a look at this goblin armour")])).await;
                                } else if player.get_carried_items().has_catalog_id_2(ItemId::IRON_DAGGER.id(), &Optional::of(&Some(false))) {
                                    Functions::say_3(player, n, &arr!([s("I found a dagger")])).await;
                                } else if player.get_carried_items().has_catalog_id_2(ItemId::WIZARDS_ROBE.id(), &Optional::of(&Some(false))) {
                                    Functions::say_3(player, n, &arr!([s("I have this robe")])).await;
                                }
                                Functions::npcsay(player, n, &arr!([s("Let me see..."), s("No, sorry this is not evidence"), s("You need to keep searching im afraid")])).await;
                            } else {
                                Functions::say_3(player, n, &arr!([s("No nothing yet")])).await;
                                Functions::npcsay(player, n, &arr!([s("Oh dear oh dear"), s("There must be something somewhere")])).await;
                            }
                        }
                        2 => {
                            Functions::npcsay(player, n, &arr!([s("How's it going ?")])).await;
                            let new_m: i32 = Functions::multi_3(player, n, &arr!([s("I am having difficulty with the tribes"), s("I have everything under control"), s("I have lost something the ogres gave to me")])).await;
                            if new_m == 0 {
                                Functions::npcsay(player, n, &arr!([s("Talk to them face to face"), s("And don't show any fear"), s("Make sure you are rested and well-fed"), s("And fight the good fight!")])).await;
                            } else if new_m == 1 {
                                Functions::npcsay(player, n, &arr!([s("Good, good! I will expect the crystals back shortly then...")])).await;
                            } else if new_m == 2 {
                                Functions::npcsay(player, n, &arr!([s("Oh deary me!"), s("Well there's nothing I can do about it"), s("You will have to go back to them i'm afraid")])).await;
                            }
                        }
                        3 => {
                            if !player.get_cache().has_key(&s("has_ogre_companionship")) && !player.get_cache().has_key(&s("city_guard_riddle")) {
                                Functions::npcsay(player, n, &arr!([s("Ah the warrior returns"), s("Have you found a way into Gu'Tanoth yet ?")])).await;
                                Functions::say_3(player, n, &arr!([s("I can't get past the guards")])).await;
                                Functions::npcsay(player, n, &arr!([s("Well, ogres dislike others apart from their kind"), s("What you need is some form of proof of friendship"), s("Something to trick them into believing you are their friend"), s("...Which shouldn't be too hard considering their intelligence!")])).await;
                                if !player.get_carried_items().has_catalog_id_2(ItemId::OGRE_RELIC.id(), &Optional::<Option<bool>>::empty()) {
                                    let lost_relic_menu: i32 = Functions::multi_3(player, n, &arr!([s("I have lost the relic you gave me"), s("I will find my way in, no problem")])).await;
                                    if lost_relic_menu == 0 {
                                        Functions::npcsay(player, n, &arr!([s("What! lost the relic ? How careless!"), s("It's a good job I copied that design then..."), s("You can take this copy instead, its just as good")])).await;
                                        Functions::give(player, ItemId::OGRE_RELIC.id(), 1);
                                    } else if lost_relic_menu == 1 {
                                        Functions::npcsay(player, n, &arr!([s("Yes, I'm sure you will...good luck")])).await;
                                    }
                                }
                            } else if player.get_cache().has_key(&s("has_ogre_companionship")) && !player.get_cache().has_key(&s("city_guard_riddle")) {
                                Functions::npcsay(player, n, &arr!([s("How are you doing with the ogres ?")])).await;
                                Functions::say_3(player, n, &arr!([s("I have gained entry to the city")])).await;
                                Functions::npcsay(player, n, &arr!([s("Already ? excellent!")])).await;
                                Functions::say_3(player, n, &arr!([s("I still can't navigate the skavid caves")])).await;
                                Functions::npcsay(player, n, &arr!([s("You need a map of some kind..."), s("I bet one of the ogres has one")])).await;
                                Functions::say_3(player, n, &arr!([s("Okay thanks, I'll go and find out")])).await;
                            } else {
                                Functions::npcsay(player, n, &arr!([s("How is the quest going ?")])).await;
                                let puzzle_menu: i32 = Functions::multi_3(player, n, &arr!([s("Some of the city guards have set me a puzzle"), s("Can you tell me more about the city ?")])).await;
                                if puzzle_menu == 0 {
                                    Functions::npcsay(player, n, &arr!([s("Ummm is that so ?"), s("I can't help you there, I never was much good at puzzles...")])).await;
                                } else if puzzle_menu == 1 {
                                    Functions::npcsay(player, n, &arr!([s("Yes indeed, this city is very ancient"), s("It's not clear whether the ogres actually constructed it"), s("Or whether they took it over from another race"), s("What I can tell you is that the whole city is controlled"), s("By a group of ogre shaman")])).await;
                                    Functions::say_3(player, n, &arr!([s("Ogre shaman ?")])).await;
                                    Functions::npcsay(player, n, &arr!([s("Indeed, these ogres have harnessed the black arts..."), s("They wield great power")])).await;
                                    Functions::say_3(player, n, &arr!([s("They sound nasty!")])).await;
                                    Functions::npcsay(player, n, &arr!([s("Indeed they are, but you must confront them"), s("To break the power of the ogres they must be beaten!")])).await;
                                    let s_menu: i32 = Functions::multi_4(player, n, false, &arr!([s("But I'm scared of those shaman!"), s("Leave it to me, I fear no ogre")])).await;
                                    if s_menu == 0 {
                                        Functions::say_3(player, n, &arr!([s("But i'm scared of those shaman!")])).await;
                                        Functions::npcsay(player, n, &arr!([s("Scared ? to get this far and to falter now..."), s("Perchance you are not ready for the final challenge ?")])).await;
                                    } else if s_menu == 1 {
                                        Functions::say_3(player, n, &arr!([s("Leave it to me, I fear no ogre")])).await;
                                        Functions::npcsay(player, n, &arr!([s("That's the spirit!"), s("May your search prove fruitful!")])).await;
                                    }
                                }
                            }
                        }
                        4 => {
                            Functions::npcsay(player, n, &arr!([s("How is the quest going ?")])).await;
                            Functions::say_3(player, n, &arr!([s("I have worked out the guard's puzzle")])).await;
                            Functions::npcsay(player, n, &arr!([s("My my! a wordsmith as well as a hero!")])).await;
                            let mymy_menu: i32 = Functions::multi_3(player, n, &arr!([s("I am still trying to navigate the skavid caves"), s("I am trying to get into the shaman's cave"), s("It is going well")])).await;
                            if mymy_menu == 0 {
                                Functions::npcsay(player, n, &arr!([s("Take some illumination with you or else it will be dark!")])).await;
                            } else if mymy_menu == 1 {
                                Functions::npcsay(player, n, &arr!([s("Yes it will be well-guarded"), s("Hmmm, let me see..."), s("Ah yes, I gather some ogres are allergic to certain herbs..."), s("Now what was it ?"), s("It had white berries and blue leaves.... I remember that!"), s("You should try looking through some of the caves...")])).await;
                            } else if mymy_menu == 2 {
                                Functions::npcsay(player, n, &arr!([s("Thats good to hear"), s("We are much closer to fixing the tower now")])).await;
                            }
                        }
                        5 => {
                            Functions::npcsay(player, n, &arr!([s("Hello again, how do you fare?")])).await;
                            let quest_menu5: i32 = Functions::multi_4(player, n, false, &arr!([s("It goes well, I can now navigate the skavid caves"), s("I had a crystal but I lost it"), s("I am now ready for the shaman")])).await;
                            if quest_menu5 == 0 {
                                Functions::say_3(player, n, &arr!([s("It goes well, I can now navigate the skavid caves")])).await;
                                Functions::npcsay(player, n, &arr!([s("That is good news"), s("Let me know if you find anything of interest...")])).await;
                            } else if quest_menu5 == 1 {
                                Functions::say_3(player, n, &arr!([s("I had a crystal, but I lost it")])).await;
                                Functions::npcsay(player, n, &arr!([s("Oh no, well you had better go back there again then!")])).await;
                            } else if quest_menu5 == 2 {
                                Functions::say_3(player, n, &arr!([s("I am now ready for the shaman")])).await;
                                Functions::npcsay(player, n, &arr!([s("Remember all I told you, you must distract the guard somehow"), s("The herbs with blue leaves and berries is what you are looking for"), s("This herb is very poisonous however, handle it carefully"), s("Also, be on your guard in that cave"), s("Who know what monsters may be present in that awful place")])).await;
                            }
                        }
                        6 => {
                            Functions::say_3(player, n, &arr!([s("I have found the cave of ogre shaman"), s("But I cannot touch them!")])).await;
                            Functions::npcsay(player, n, &arr!([s("That is because of their magical powers"), s("We must fight them with their own methods"), s("Do not speak to them!"), s("I suggest a potion..."), s("Collect some guam leaves"), s("and some jangerberries"), s("And mix in some ground bat bones"), s("It is essential to return it to me before you use it"), s("So I can empower it with my magic"), s("Be very careful how you mix it, its extremely volatile"), s("Mixing ingredients of this type in the wrong order can cause explosions!"), s("I hope you've been brushing up in herblaw and magic ?"), s("I must warn you that only experienced magicians can use this potion"), s("It is too dangerous in the hands of the unskilled...")])).await;
                            player.update_quest_stage_questinterface_int(&self.up(), 7);
                        }
                        7 => {
                            Functions::npcsay(player, n, &arr!([s("Any more news ?")])).await;
                            if player.get_carried_items().has_catalog_id_2(ItemId::OGRE_POTION.id(), &Optional::of(&Some(false))) {
                                Functions::say_3(player, n, &arr!([s("Yes I have made the potion")])).await;
                                Functions::npcsay(player, n, &arr!([s("That's great news, let me infuse it with magic...")])).await;
                                player.message(&s("The wizard mutters strange words over the liquid"));
                                player.get_carried_items().remove(&Item::new(ItemId::OGRE_POTION.id()));
                                Functions::give(player, ItemId::MAGIC_OGRE_POTION.id(), 1);
                                if player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == 7 {
                                    player.update_quest_stage(ServerConstantsQuests::WATCHTOWER, 8);
                                }
                                Functions::npcsay(player, n, &arr!([s("Here it is, a dangerous substance"), s("I must remind you that this potion can only be used"), s("If your magic ability is high enough")])).await;
                            } else {
                                Functions::say_3(player, n, &arr!([s("Can you tell me again what I need for the potion ?")])).await;
                                Functions::npcsay(player, n, &arr!([s("Yes indeed, you need some guam leaves,"), s("Jangerberries and ground bat bones"), s("Then the potion can be powered with magic"), s("And the ogre shaman can be destroyed")])).await;
                            }
                        }
                        8 => {
                            Functions::npcsay(player, n, &arr!([s("Hello again"), s("Did the potion work ?")])).await;
                            Functions::say_3(player, n, &arr!([s("I am still working to rid us of these shaman...")])).await;
                            Functions::npcsay(player, n, &arr!([s("May you have sucess in your task")])).await;
                            let q_menu: i32 = Functions::multi_3(player, n, &arr!([s("I had another crystal but I lost it"), s("I am looking for another crystal"), s("I have found another crystal!")])).await;
                            if q_menu == 0 {
                                Functions::npcsay(player, n, &arr!([s("Oh really ?"), s("It's probably been dropped in the shaman cave"), s("Go and have a good search that area again")])).await;
                            } else if q_menu == 1 {
                                Functions::npcsay(player, n, &arr!([s("I am sure the cave holds the final one"), s("Look for the source of the shaman power...")])).await;
                                Functions::say_3(player, n, &arr!([s("Okay I will go and have a look")])).await;
                            } else if q_menu == 2 {
                                Functions::npcsay(player, n, &arr!([s("Good, let's have it here...")])).await;
                            }
                        }
                        9 => {
                            if !player.get_cache().has_key(&s("crystal_rock")) {
                                Functions::npcsay(player, n, &arr!([s("Hello again"), s("Did the potion work ?")])).await;
                                Functions::say_3(player, n, &arr!([s("Indeed it did!"), s("I wiped out those ogre shaman!"), s("I am looking for another crystal")])).await;
                                Functions::npcsay(player, n, &arr!([s("I am sure the cave holds the final one"), s("Look for the source of the shaman power...")])).await;
                                Functions::say_3(player, n, &arr!([s("Okay I will go and have a look")])).await;
                            } else {
                                Functions::npcsay(player, n, &arr!([s("Well, how did it go ?"), s("Have you found any more crystals ?")])).await;
                                let r_menu: i32 = Functions::multi_4(player, n, false, &arr!([s("I did have the crystal but I lost it"), s("I can't find any more crystals yet..."), s("Yes, here it is")])).await;
                                if r_menu == 0 {
                                    Functions::say_3(player, n, &arr!([s("I did have the crystal but I lost it")])).await;
                                    Functions::npcsay(player, n, &arr!([s("Dissappointing, dissappointing..."), s("Well there's not much I can do..."), s("You had better go back and search the area again")])).await;
                                } else if r_menu == 1 {
                                    Functions::say_3(player, n, &arr!([s("I can't find any more crystals yet...")])).await;
                                    Functions::npcsay(player, n, &arr!([s("The rock of the shaman is the key"), s("I understand their power is linked to it in some way"), s("You may need something heavy to crack this boulder...")])).await;
                                } else if r_menu == 2 {
                                    Functions::say_3(player, n, &arr!([s("Yes, here it is!")])).await;
                                    Functions::npcsay(player, n, &arr!([s("Wonderful!"), s("Show it to me so I can confirm it's the real thing...")])).await;
                                }
                            }
                        }
                        10 => {
                            Functions::npcsay(player, n, &arr!([s("The system is not activated yet"), s("Throw the switch to start it...")])).await;
                        }
                        _ => {}
                    }
                }
                match c_id {
                    WatchTowerDialoguesWatchTowerWizard::SEARCHINGTHECAVES => {
                        Functions::npcsay(player, n, &arr!([s("It's no good searching the caves"), s("Well, not yet anyway")])).await;
                        Functions::say_3(player, n, &arr!([s("Why not ?")])).await;
                        Functions::npcsay(player, n, &arr!([s("They are deep and complex"), s("The only way you will navigate the caves is to have a map or something"), s("It may be that the ogres have one")])).await;
                        Functions::say_3(player, n, &arr!([s("And how do you know that ?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Well... I don't")])).await;
                        let m2: i32 = Functions::multi_4(player, n, false, &arr!([s("So what do I do ?"), s("I wont bother then")])).await;
                        if m2 == 0 {
                            Functions::say_3(player, n, &arr!([s("So what do I do ?")])).await;
                            Functions::npcsay(player, n, &arr!([s("You need to be fearless"), s("And gain entrance to Gu'Tanoth the city of ogres"), s("And find out how to navigate the caves")])).await;
                            Functions::say_3(player, n, &arr!([s("That sounds scary")])).await;
                            Functions::npcsay(player, n, &arr!([s("Ogres are nasty creatures yes"), s("Only a strong warrior, and a clever one at that"), s("Can get the better of the ogres...")])).await;
                            Functions::say_3(player, n, &arr!([s("What do I need to do to get into the city")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well the guards need to be dealt with"), s("You could start by checking out the ogre settlements around here"), s("Tribal ogres often hate their neighbours...")])).await;
                            player.update_quest_stage_questinterface_int(&self.up(), 2);
                        } else if m2 == 1 {
                            Functions::say_3(player, n, &arr!([s("I won't bother then")])).await;
                            Functions::npcsay(player, n, &arr!([s("Won't bother, won't bother ?"), s("...Perhaps this quest is too hard for you")])).await;
                            player.message(&s("The wizard walks away"));
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn ogre_spawn_and_attack<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::OGRE_GENERAL.id(), player.get_x(), player.get_y(), 60000 * 3);
            Functions::delay_1(3).await;
            let ogre: Npc = Functions::ifnearvisnpc(player, NpcId::OGRE_GENERAL.id(), 4);
            if !ogre.is_null() {
                ogre.start_combat(player);
            }
        })
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::WATCHTOWER_WIZARD.id() && item.get_catalog_id() == ItemId::FINGERNAILS.id() {
                self.finger_nails_dialogue(player, npc).await;
            } else if npc.get_id() == NpcId::OG.id() && item.get_catalog_id() == ItemId::STOLEN_GOLD.id() {
                if player.get_cache().has_key(&s("ogre_og")) || player.get_cache().has_key(&s("ogre_relic_part_3")) {
                    self.stolen_gold_dialogue(player, npc).await;
                } else {
                    player.message(&s("Nothing interesting happens"));
                }
            } else if npc.get_id() == NpcId::GREW.id() && item.get_catalog_id() == ItemId::OGRE_TOOTH.id() {
                if player.get_cache().has_key(&s("ogre_relic_part_2")) {
                    Functions::say_3(player, &null(), &arr!([s("I am not sure giving him another tooth will have any purpose")])).await;
                } else if player.get_cache().has_key(&s("ogre_grew")) {
                    self.tooth_dialogue(player, npc).await;
                } else {
                    player.message(&s("Nothing interesting happens"));
                }
            } else if npc.get_id() == NpcId::TOBAN.id() && item.get_catalog_id() == ItemId::DRAGON_BONES.id() {
                if player.get_cache().has_key(&s("ogre_toban")) || player.get_cache().has_key(&s("ogre_relic_part_1")) {
                    self.dragon_bone_dialogue(player, npc).await;
                } else {
                    player.message(&s("Nothing interesting happens"));
                }
            }
        })
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return !item.get_noted() && (npc.get_id() == NpcId::WATCHTOWER_WIZARD.id() && item.get_catalog_id() == ItemId::FINGERNAILS.id() || npc.get_id() == NpcId::OG.id() && item.get_catalog_id() == ItemId::STOLEN_GOLD.id() || npc.get_id() == NpcId::GREW.id() && item.get_catalog_id() == ItemId::OGRE_TOOTH.id() || npc.get_id() == NpcId::TOBAN.id() && item.get_catalog_id() == ItemId::DRAGON_BONES.id());
    }
}

class! {
    pub WatchTowerDialoguesWatchTowerWizard(WatchTowerDialoguesWatchTowerWizardFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.watchtower.WatchTowerDialogues$WatchTowerWizard" [] {
        outer: WatchTowerDialogues,
    }
    methods {
    }
}

impl WatchTowerDialoguesWatchTowerWizard {
    pub const SEARCHINGTHECAVES: i32 = 0;
    pub fn new(outer: &WatchTowerDialogues) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
