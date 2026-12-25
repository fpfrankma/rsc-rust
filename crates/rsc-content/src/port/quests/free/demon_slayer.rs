// Translated from com.openrsc.server.plugins.authentic.quests.free.DemonSlayer by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DemonSlayer(DemonSlayerFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.DemonSlayer" [QuestInterface, KillNpcTrigger, TalkNpcTrigger, OpLocTrigger, UseLocTrigger, PlayerRangeNpcTrigger, AttackNpcTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| DemonSlayer::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| DemonSlayer::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| DemonSlayer::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| DemonSlayer::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| DemonSlayer::of(this).handle_reward(player);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| DemonSlayer::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| DemonSlayer::of(this).on_use_loc(player, obj, item);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| DemonSlayer::of(this).block_talk_npc(player, n);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| DemonSlayer::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| DemonSlayer::of(this).on_op_loc(player, obj, command);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| DemonSlayer::of(this).on_talk_npc(player, n);
        ATTACK_NPC_TRIGGER_ON_ATTACK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, affectedmob| DemonSlayer::of(this).on_attack_npc(player, affectedmob);
        ATTACK_NPC_TRIGGER_BLOCK_ATTACK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| DemonSlayer::of(this).block_attack_npc(player, n);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| DemonSlayer::of(this).on_kill_npc(player, npc);
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| DemonSlayer::of(this).block_kill_npc(player, n);
        PLAYER_RANGE_NPC_TRIGGER_BLOCK_PLAYER_RANGE_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| DemonSlayer::of(this).block_player_range_npc(player, n);
        PLAYER_RANGE_NPC_TRIGGER_ON_PLAYER_RANGE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| DemonSlayer::of(this).on_player_range_npc(player, n);
    }
}

impl DemonSlayer {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::DEMON_SLAYER;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Demon slayer");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::DEMON_SLAYER().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("You have completed the demonslayer quest"));
            let reward: QuestReward = Quest::DEMON_SLAYER().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == 77;
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 77 {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 1 => {
                        Functions::mes(&arr!([s("I have no reason to do that.")]));
                        Functions::delay_1(3).await;
                    }
                    2 | 3 | 4 | -1 => {
                        if item.get_catalog_id() == ItemId::BUCKET_OF_WATER.id() {
                            Functions::mes(&arr!([s("You pour the liquid down the drain")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("Ok I think I've washed the key down into the sewer")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("I'd better go down and get it before someone else finds it")]));
                            Functions::delay_1(3).await;
                            player.get_carried_items().remove(&Item::new(ItemId::BUCKET_OF_WATER.id()));
                            player.get_carried_items().get_inventory().add(&Item::new(ItemId::BUCKET.id()));
                            player.get_world().register_item(&GroundItem::new_6(&player.get_world(), ItemId::SILVERLIGHT_KEY_3.id(), 117, 3294, 1, player));
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return DataConversions::in_array(&arr!([NpcId::GYPSY.id(), NpcId::SIR_PRYSIN.id(), NpcId::TRAIBORN_THE_WIZARD.id(), NpcId::CAPTAIN_ROVIN.id()]), n.get_id());
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 77;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 77 && obj.get_y() == 461 {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 1 => {
                        Functions::mes(&arr!([s("I can see a key but can't quite reach it...")]));
                        Functions::delay_1(3).await;
                    }
                    2 | 3 | 4 => {
                        Functions::mes(&arr!([s("This is the drainpipe")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("Running from the kitchen sink to the sewer")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("I can see a key just inside the drain")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("That must be the key Sir Prysin dropped")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("I don't seem to be able to quite reach it")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("It's stuck part way down")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("I wonder if I can dislodge it somehow")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("And knock it down into the sewers")]));
                        Functions::delay_1(3).await;
                    }
                    -1 => {
                        Functions::mes(&arr!([s("This is the drainpipe")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("Running from the kitchen sink to the sewer")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("I can see a key just inside the drain")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("I don't seem to be able to quite reach it")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("It's stuck part way down")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("I wonder if I can dislodge it somehow")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("And knock it down into the sewers")]));
                        Functions::delay_1(3).await;
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::GYPSY.id() {
                self.gypsy_dialogue(player, n, -1).await;
            } else if n.get_id() == NpcId::SIR_PRYSIN.id() {
                self.sir_prysin_dialogue(player, n, -1).await;
            } else if n.get_id() == NpcId::TRAIBORN_THE_WIZARD.id() {
                self.traiborn_the_wiz_dialogue(player, n, -1).await;
            } else if n.get_id() == NpcId::CAPTAIN_ROVIN.id() {
                self.captain_rovin_dialogue(player, n, -1).await;
            }
        })
    }
    pub fn captain_rovin_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let quest_stage: i32 = player.get_quest_stage_questinterface(&self.up());
            if c_id == -1 {
                let choices: List<Str> = List::<Str>::new();
                Functions::npcsay(player, n, &arr!([s("What are you doing up here?"), s("Only the palace guards are allowed up here")])).await;
                choices.add(&s("I am one of the palace guards"));
                choices.add(&s("What about the king?"));
                if quest_stage >= 2 {
                    choices.add(&s("Yes I know but this important"));
                }
                let choice: i32 = Functions::multi_4(player, n, false, &choices.to_array()).await;
                if choice == 0 {
                    Functions::say_3(player, n, &arr!([s("I am one of the palace guard")])).await;
                    self.captain_rovin_dialogue(player, n, DemonSlayerCaptainRovin::PALACE).await;
                } else if choice == 1 {
                    Functions::say_3(player, n, &arr!([s("What about the king?")])).await;
                    self.captain_rovin_dialogue(player, n, DemonSlayerCaptainRovin::KING).await;
                } else {
                    if choice != -1 && choices.get(choice).equals_ignore_case(&s("Attack Skillcape")) {
                    } else if choices.get(choice).equals_ignore_case(&s("Yes I know but this important")) {
                        if quest_stage > 1 {
                            Functions::say_3(player, n, &arr!([s("Yes, I know, but this is important")])).await;
                            self.captain_rovin_dialogue(player, n, DemonSlayerCaptainRovin::IMPORTANT).await;
                        }
                    }
                }
            }
            match c_id {
                DemonSlayerCaptainRovin::PALACE => {
                    Functions::npcsay(player, n, &arr!([s("No, you're not. I know all the palace guard")])).await;
                    let choice2: i32 = Functions::multi_3(player, n, &arr!([s("I'm a new recruit"), s("I've had extensive plastic surgery")])).await;
                    if choice2 == 0 {
                        self.captain_rovin_dialogue(player, n, DemonSlayerCaptainRovin::RECRUIT).await;
                    } else if choice2 == 1 {
                        self.captain_rovin_dialogue(player, n, DemonSlayerCaptainRovin::SURGERY).await;
                    }
                }
                DemonSlayerCaptainRovin::SURGERY => {
                    Functions::npcsay(player, n, &arr!([s("What sort of surgery is that?"), s("Never heard of it"), s("Besides, you look reasonably healthy"), s("Why is this relevant anyway?"), s("You still shouldn't be here")])).await;
                }
                DemonSlayerCaptainRovin::KING => {
                    Functions::say_3(player, n, &arr!([s("Surely you'd let him up here?")])).await;
                    Functions::npcsay(player, n, &arr!([s("Well, yes, I suppose we'd let him up"), s("He doesn't generally want to come up here"), s("But if he did want to"), s("He could come up"), s("Anyway, you're not the king either"), s("So get out of my sight")])).await;
                }
                DemonSlayerCaptainRovin::IMPORTANT => {
                    Functions::npcsay(player, n, &arr!([s("Ok, I'm listening"), s("Tell me what's so important")])).await;
                    let choice: i32 = Functions::multi_3(player, n, &arr!([s("There's a demon who wants to invade this city"), s("Erm I forgot"), s("The castle has just received it's ale delivery")])).await;
                    if choice == 0 {
                        self.captain_rovin_dialogue(player, n, DemonSlayerCaptainRovin::DEMON_INVASION).await;
                    } else if choice == 1 {
                        self.captain_rovin_dialogue(player, n, DemonSlayerCaptainRovin::I_FORGOT).await;
                    } else if choice == 2 {
                        self.captain_rovin_dialogue(player, n, DemonSlayerCaptainRovin::DELIVERY).await;
                    }
                }
                DemonSlayerCaptainRovin::DEMON_INVASION => {
                    Functions::npcsay(player, n, &arr!([s("Is it a powerful demon?")])).await;
                    Functions::say_3(player, n, &arr!([s("Yes, very")])).await;
                    Functions::npcsay(player, n, &arr!([s("Well as good as the palace guards are"), s("I don't think they're up to taking on a very powerful demon")])).await;
                    Functions::say_3(player, n, &arr!([s("No no, it's not them who's going to fight the demon"), s("It's me")])).await;
                    Functions::npcsay(player, n, &arr!([s("What all by yourself?")])).await;
                    Functions::say_3(player, n, &arr!([s("Well I am going to use the powerful sword silverlight"), s("Which I believe you have one of the keys for")])).await;
                    Functions::npcsay(player, n, &arr!([s("Yes you're right"), s("Here you go")])).await;
                    Functions::mes(&arr!([s("Captain Rovin hands you a key")]));
                    Functions::delay_1(3).await;
                    Functions::give(player, ItemId::SILVERLIGHT_KEY_2.id(), 1);
                }
                DemonSlayerCaptainRovin::I_FORGOT => {
                    Functions::npcsay(player, n, &arr!([s("Well it can't be that important then")])).await;
                    Functions::say_3(player, n, &arr!([s("How do you know?")])).await;
                    Functions::npcsay(player, n, &arr!([s("Just go away")])).await;
                }
                DemonSlayerCaptainRovin::DELIVERY => {
                    Functions::npcsay(player, n, &arr!([s("Now that is important"), s("However, I'm the wrong person to speak to about it"), s("Go talk to the kitchen staff")])).await;
                }
                DemonSlayerCaptainRovin::RECRUIT => {
                    Functions::npcsay(player, n, &arr!([s("I interview all the new recruits"), s("I'd know if you were one of them")])).await;
                    Functions::say_3(player, n, &arr!([s("That blows that story out of the window then")])).await;
                    Functions::npcsay(player, n, &arr!([s("Get out of my sight")])).await;
                }
                _ => {}
            }
        })
    }
    pub fn traiborn_the_wiz_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if c_id == -1 {
                match player.get_quest_stage_questinterface(&self.up()) {
                    -1 | 0 | 1 => {
                        Functions::npcsay(player, n, &arr!([s("Ello young thingummywut")])).await;
                        let choice: i32 = Functions::multi_3(player, n, &arr!([s("Whats a thingummywut?"), s("Teach me to be a mighty and powerful wizard")])).await;
                        if choice == 0 {
                            self.traiborn_the_wiz_dialogue(player, n, DemonSlayerTraiborn::THINGWUT).await;
                            let choice2: i32 = Functions::multi_3(player, n, &arr!([s("Err you just called me thingummywut"), s("Tell me what they look like and I'll mash 'em")])).await;
                            if choice2 == 0 {
                                self.traiborn_the_wiz_dialogue(player, n, DemonSlayerTraiborn::CALLEDME).await;
                                let choice3: i32 = Functions::multi_3(player, n, &arr!([s("Err I'd better be off really"), s("They're right, you are mad")])).await;
                                if choice3 == 0 {
                                    self.traiborn_the_wiz_dialogue(player, n, DemonSlayerTraiborn::BEOFF).await;
                                } else if choice3 == 1 {
                                    self.traiborn_the_wiz_dialogue(player, n, DemonSlayerTraiborn::MAD).await;
                                }
                            } else if choice2 == 1 {
                                self.traiborn_the_wiz_dialogue(player, n, DemonSlayerTraiborn::MASHEM).await;
                            }
                        } else if choice == 1 {
                            self.traiborn_the_wiz_dialogue(player, n, DemonSlayerTraiborn::TEACHME).await;
                        }
                    }
                    3 | 4 => {
                        if player.get_carried_items().has_catalog_id(ItemId::SILVERLIGHT_KEY_1.id()) {
                            Functions::npcsay(player, n, &arr!([s("Ello young thingummywut")])).await;
                            let choice3: i32 = Functions::multi_3(player, n, &arr!([s("Whats a thingummywut?"), s("Teach me to be a mighty and powerful wizard")])).await;
                            if choice3 == 0 {
                                self.traiborn_the_wiz_dialogue(player, n, DemonSlayerTraiborn::THINGWUT).await;
                            } else if choice3 == 1 {
                                self.traiborn_the_wiz_dialogue(player, n, DemonSlayerTraiborn::TEACHME).await;
                            }
                        } else if player.get_cache().has_key(&s("done_bone_task")) {
                            Functions::say_3(player, n, &arr!([s("I've lost the key you gave me")])).await;
                            Functions::npcsay(player, n, &arr!([s("Yes I know"), s("It was returned to me"), s("If you want it back"), s("you're going to have to collect another 25 sets of bones")])).await;
                            player.get_cache().remove(&s("done_bone_task"));
                        } else {
                            Functions::npcsay(player, n, &arr!([s("How are you doing finding bones?")])).await;
                            if player.get_carried_items().get_inventory().count_id(ItemId::BONES.id()) <= 0 {
                                Functions::say_3(player, n, &arr!([s("I haven't got any at the moment")])).await;
                                Functions::npcsay(player, n, &arr!([s("Never mind. Keep working on it")])).await;
                                return;
                            }
                            Functions::say_3(player, n, &arr!([s("I have some bones")])).await;
                            Functions::npcsay(player, n, &arr!([s("Give 'em here then")])).await;
                            let mut bone_count: i32 = 0;
                            if !player.get_cache().has_key(&s("traiborn_bones")) {
                                player.get_cache().set(&s("traiborn_bones"), bone_count);
                            } else {
                                bone_count = player.get_cache().get_int(&s("traiborn_bones"));
                            }
                            while player.get_carried_items().get_inventory().count_id(ItemId::BONES.id()) > 0 {
                                player.get_carried_items().remove(&Item::new(ItemId::BONES.id()));
                                player.message(&s("You give Traiborn a set of bones"));
                                bone_count += 1;
                                Functions::delay().await;
                                if bone_count >= 25 {
                                    break;
                                }
                            }
                            player.get_cache().set(&s("traiborn_bones"), bone_count);
                            if bone_count >= 25 {
                                Functions::npcsay(player, n, &arr!([s("Hurrah! That's all 25 sets of bones")])).await;
                                Functions::mes(&arr!([s("Traiborn places the bones in a circle on the floor")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("Traiborn waves his arms about")]));
                                Functions::delay_1(3).await;
                                Functions::npcsay(player, n, &arr!([s("Wings of dark and colour too"), s("Spreading in the morning dew")])).await;
                                Functions::mes(&arr!([s("The wizard waves his arms some more")]));
                                Functions::delay_1(3).await;
                                Functions::npcsay(player, n, &arr!([s("Locked away I have a key"), s("Return it now unto me")])).await;
                                Functions::mes(&arr!([s("Traiborn smiles")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("Traiborn hands you a key")]));
                                Functions::delay_1(3).await;
                                player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::SILVERLIGHT_KEY_1.id(), 1));
                                player.get_cache().store(&s("done_bone_task"), Some(true));
                                Functions::say_3(player, n, &arr!([s("Thank you very much")])).await;
                                Functions::npcsay(player, n, &arr!([s("Not a problem for a friend of sir what's-his-face")])).await;
                                player.get_cache().remove(&s("traiborn_bones"));
                            } else {
                                Functions::say_3(player, n, &arr!([s("That's all of them")])).await;
                                Functions::npcsay(player, n, &arr!([s("I still need more")])).await;
                                Functions::say_3(player, n, &arr!([s("Ok, I'll look for some more")])).await;
                            }
                        }
                    }
                    2 => {
                        Functions::npcsay(player, n, &arr!([s("Ello young thingummywut")])).await;
                        let mut choice4: i32 = 0;
                        if !player.get_carried_items().has_catalog_id(ItemId::SILVERLIGHT_KEY_1.id()) {
                            choice4 = Functions::multi_3(player, n, &arr!([s("Whats a thingummywut?"), s("Teach me to be a mighty and powerful wizard"), s("I need to get a key given to you by Sir Prysin")])).await;
                        } else {
                            choice4 = Functions::multi_3(player, n, &arr!([s("Whats a thingummywut?"), s("Teach me to be a mighty and powerful wizard")])).await;
                        }
                        if choice4 == 0 {
                            self.traiborn_the_wiz_dialogue(player, n, DemonSlayerTraiborn::THINGWUT).await;
                        } else if choice4 == 1 {
                            self.traiborn_the_wiz_dialogue(player, n, DemonSlayerTraiborn::TEACHME).await;
                        } else if choice4 == 2 {
                            Functions::npcsay(player, n, &arr!([s("Sir Prysin?  Who's that?"), s("What would I want his key for?")])).await;
                            let choice5: i32 = Functions::multi_3(player, n, &arr!([s("He told me you were looking after it for him"), s("He's one of the king's knights"), s("Well, have you got any keys knocking around?")])).await;
                            if choice5 == 0 {
                                Functions::npcsay(player, n, &arr!([s("That wasn't very clever of him"), s("I'd lose my head if it wasn't screwed on properly"), s("Go tell him to find someone else"), s("to look after his valuables in future")])).await;
                                let choice6: i32 = Functions::multi_3(player, n, &arr!([s("Ok, I'll go and tell him that"), s("Well, have you got any keys knocking around?")])).await;
                                if choice6 == 0 {
                                    Functions::npcsay(player, n, &arr!([s("Oh that's great"), s("If it wouldn't be too much trouble")])).await;
                                    let choice7: i32 = Functions::multi_3(player, n, &arr!([s("Err I'd better be off really"), s("Well, have you got any keys knocking around?")])).await;
                                    if choice7 == 0 {
                                        self.traiborn_the_wiz_dialogue(player, n, DemonSlayerTraiborn::BEOFF).await;
                                    } else if choice7 == 1 {
                                        self.traiborn_the_wiz_dialogue(player, n, DemonSlayerTraiborn::KNOCKING).await;
                                    }
                                } else if choice6 == 1 {
                                    self.traiborn_the_wiz_dialogue(player, n, DemonSlayerTraiborn::KNOCKING).await;
                                }
                            } else if choice5 == 1 {
                                Functions::npcsay(player, n, &arr!([s("Say, I remember a knight with a key"), s("He had nice shoes"), s("and didn't like my homemade spinach rolls"), s("Would you like a spinach roll?")])).await;
                                let choice8: i32 = Functions::multi_3(player, n, &arr!([s("Yes Please"), s("Just tell me if you have the key")])).await;
                                if choice8 == 0 {
                                    Functions::mes(&arr!([s("Traiborn digs around in the pockets of his robes")]));
                                    Functions::delay_1(3).await;
                                    Functions::mes(&arr!([s("Traiborn hands you a spinach roll")]));
                                    Functions::delay_1(3).await;
                                    Functions::give(player, ItemId::SPINACH_ROLL.id(), 1);
                                    Functions::say_3(player, n, &arr!([s("Thank you very much")])).await;
                                    let choice9: i32 = Functions::multi_3(player, n, &arr!([s("Err I'd better be off really"), s("Well, have you got any keys knocking around?")])).await;
                                    if choice9 == 0 {
                                        self.traiborn_the_wiz_dialogue(player, n, DemonSlayerTraiborn::BEOFF).await;
                                    } else if choice9 == 1 {
                                        self.traiborn_the_wiz_dialogue(player, n, DemonSlayerTraiborn::KNOCKING).await;
                                    }
                                } else if choice8 == 1 {
                                    Functions::npcsay(player, n, &arr!([s("The key?"), s("The key to what?"), s("There's more than one key in the world, don't you know?"), s("Would be a bit odd if there was only one")])).await;
                                    let choice9a: i32 = Functions::multi_4(player, n, false, &arr!([s("It's the key to get a sword called Silverlight"), s("You've lost it, haven't you?")])).await;
                                    if choice9a == 0 {
                                        Functions::say_3(player, n, &arr!([s("Its the key to get a sword called Silverlight")])).await;
                                        Functions::npcsay(player, n, &arr!([s("Silverlight? Never heard of that"), s("Sounds a good name for a ship"), s("Are you sure it's not the name of a ship, rather than a sword?")])).await;
                                        let choice9b: i32 = Functions::multi_3(player, n, &arr!([s("Yeah, pretty sure"), s("Well, have you got any keys knocking around?")])).await;
                                        if choice9b == 0 {
                                            Functions::npcsay(player, n, &arr!([s("That's a pity"), s("Waste of a name")])).await;
                                            let opts: i32 = Functions::multi_3(player, n, &arr!([s("Err I'd better be off really"), s("Well, have you got any keys knocking around?")])).await;
                                            if opts == 0 {
                                                self.traiborn_the_wiz_dialogue(player, n, DemonSlayerTraiborn::BEOFF).await;
                                            } else if opts == 1 {
                                                self.traiborn_the_wiz_dialogue(player, n, DemonSlayerTraiborn::KNOCKING).await;
                                            }
                                        } else if choice9b == 1 {
                                            self.traiborn_the_wiz_dialogue(player, n, DemonSlayerTraiborn::KNOCKING).await;
                                        }
                                    } else if choice9a == 1 {
                                        Functions::say_3(player, n, &arr!([s("You've lost it, haven't you?")])).await;
                                        Functions::npcsay(player, n, &arr!([s("Me?  Lose things?"), s("Thats a nasty accusation")])).await;
                                        Functions::say_3(player, n, &arr!([s("Well, have you got any keys knocking around?")])).await;
                                        self.traiborn_the_wiz_dialogue(player, n, DemonSlayerTraiborn::KNOCKING).await;
                                    }
                                }
                            } else if choice5 == 2 {
                                self.traiborn_the_wiz_dialogue(player, n, DemonSlayerTraiborn::KNOCKING).await;
                            }
                        }
                    }
                    _ => {}
                }
            }
            match c_id {
                DemonSlayerTraiborn::TEACHME => {
                    Functions::npcsay(player, n, &arr!([s("Wizard, Eh?"), s("You don't want any truck with that sort"), s("They're not to be trusted"), s("That's what I've heard anyways")])).await;
                    let choice4: i32 = Functions::multi_4(player, n, false, &arr!([s("So aren't you a wizard?"), s("Oh I'd better stop talking to you then")])).await;
                    if choice4 == 0 {
                        Functions::say_3(player, n, &arr!([s("So aren't you a wizard")])).await;
                        Functions::npcsay(player, n, &arr!([s("How dare you?"), s("Of course I'm a wizard"), s("Now don't be so cheeky or I'll turn you into a frog")])).await;
                    } else if choice4 == 1 {
                        Functions::say_3(player, n, &arr!([s("Oh I'd better stop talking to you then")])).await;
                        Functions::npcsay(player, n, &arr!([s("Cheerio then"), s("Was nice chatting to you")])).await;
                    }
                }
                DemonSlayerTraiborn::THINGWUT => {
                    Functions::npcsay(player, n, &arr!([s("A thingummywut?"), s("Where? , Where?"), s("Those pesky thingummywuts"), s("They get everywhere"), s("They leave a terrible mess too")])).await;
                }
                DemonSlayerTraiborn::CALLEDME => {
                    Functions::npcsay(player, n, &arr!([s("You're a thingummywut?"), s("I've never seen one up close before"), s("They said I was mad"), s("Now you are my proof"), s("There ARE thingummywuts in this tower"), s("Now where can I find a cage big enough to keep you?")])).await;
                }
                DemonSlayerTraiborn::MASHEM => {
                    Functions::npcsay(player, n, &arr!([s("Don't be ridiculous"), s("No-one has ever seen one"), s("They're invisible"), s("Or a myth"), s("Or a figment of my imagination"), s("Can't remember which right now")])).await;
                }
                DemonSlayerTraiborn::BEOFF => {
                    Functions::npcsay(player, n, &arr!([s("Oh ok have a good time"), s("and watch out for sheep!"), s("They're more cunning than they look")])).await;
                }
                DemonSlayerTraiborn::MAD => {
                    Functions::npcsay(player, n, &arr!([s("That's a pity"), s("I thought maybe they were winding me up")])).await;
                }
                DemonSlayerTraiborn::KNOCKING => {
                    Functions::npcsay(player, n, &arr!([s("Now you come to mention it - yes I do have a key"), s("Its in my special closet of valuable stuff"), s("Now how do I get into that?")])).await;
                    Functions::mes(&arr!([s("The wizard scratches his head")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, n, &arr!([s("I sealed it using one of my magic rituals"), s("so it would make sense that another ritual"), s("Would open it again")])).await;
                    Functions::mes(&arr!([s("The wizard beams")]));
                    Functions::delay_1(3).await;
                    Functions::say_3(player, n, &arr!([s("So do you know what ritual to use?")])).await;
                    Functions::npcsay(player, n, &arr!([s("Let me think a second")])).await;
                    Functions::delay_1(2).await;
                    Functions::npcsay(player, n, &arr!([s("Yes a simple drazier style ritual should suffice"), s("Hmm"), s("Main problem with that is I'll need 25 sets of bones"), s("Now where am I going to get hold of something like that")])).await;
                    let choices: i32 = Functions::multi_4(player, n, false, &arr!([s("Hmm, that's too bad. I really need that key"), s("I'll get the bones for you")])).await;
                    if choices == 0 {
                        Functions::say_3(player, n, &arr!([s("Hmm, thats too bad. I really need that key")])).await;
                        Functions::npcsay(player, n, &arr!([s("Ah well sorry I couldn't be any more help")])).await;
                    } else if choices == 1 {
                        Functions::say_3(player, n, &arr!([s("I'll get the bones for you")])).await;
                        self.traiborn_the_wiz_dialogue(player, n, DemonSlayerTraiborn::BONES).await;
                    }
                }
                DemonSlayerTraiborn::BONES => {
                    Functions::npcsay(player, n, &arr!([s("Ooh that would very good of you")])).await;
                    Functions::say_3(player, n, &arr!([s("Ok I'll speak to you when I've got some bones")])).await;
                    player.update_quest_stage_questinterface_int(&self.up(), 3);
                }
                _ => {}
            }
        })
    }
    pub fn sir_prysin_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if c_id == -1 {
                let quest_stage: i32 = player.get_quest_stage_questinterface(&self.up());
                let mut choice: i32 = 0;
                match quest_stage {
                    0 | 1 => {
                        Functions::npcsay(player, n, &arr!([s("Hello, who are you")])).await;
                        let mut choices: Array<Str> = arr!([s("I am a mighty adventurer. Who are you?"), s("I'm not sure, I was hoping you could tell me")]);
                        if quest_stage > 0 {
                            choices = arr!([s("I am a mighty adventurer. Who are you?"), s("I'm not sure, I was hoping you could tell me"), s("Gypsy Aris said I should come and talk to you")]);
                        }
                        choice = Functions::multi_4(player, n, false, &choices).await;
                        if choice == 0 {
                            Functions::say_3(player, n, &arr!([s("I am a mighty adventurer. Who are you?")])).await;
                            Functions::npcsay(player, n, &arr!([s("I am Sir Prysin"), s("A bold and famous knight of the realm")])).await;
                        } else if choice == 1 {
                            Functions::say_3(player, n, &arr!([s("I'm not sure. I was hoping you could tell me")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well I've never met you before")])).await;
                        } else if choice == 2 && quest_stage > 0 {
                            Functions::say_3(player, n, &arr!([s("Gypsy Aris said I should come and talk to you")])).await;
                            self.sir_prysin_dialogue(player, n, DemonSlayerSirPrysin::GYPSY).await;
                        }
                    }
                    2 | 3 | 4 => {
                        if !player.get_carried_items().has_catalog_id(ItemId::SILVERLIGHT.id()) {
                            Functions::npcsay(player, n, &arr!([s("So how are you doing with getting the keys?")])).await;
                            if player.get_carried_items().has_catalog_id(ItemId::SILVERLIGHT_KEY_2.id()) && player.get_carried_items().has_catalog_id(ItemId::SILVERLIGHT_KEY_1.id()) && player.get_carried_items().has_catalog_id(ItemId::SILVERLIGHT_KEY_3.id()) {
                                Functions::say_3(player, n, &arr!([s("I've got them all")])).await;
                                self.sir_prysin_dialogue(player, n, DemonSlayerSirPrysin::GOT_THEM).await;
                                return;
                            } else if !player.get_carried_items().has_catalog_id(ItemId::SILVERLIGHT_KEY_2.id()) && !player.get_carried_items().has_catalog_id(ItemId::SILVERLIGHT_KEY_1.id()) && !player.get_carried_items().has_catalog_id(ItemId::SILVERLIGHT_KEY_3.id()) {
                                Functions::say_3(player, n, &arr!([s("I've not found any of them yet")])).await;
                            } else {
                                Functions::say_3(player, n, &arr!([s("I've made a start")])).await;
                            }
                            if player.get_carried_items().has_catalog_id(ItemId::SILVERLIGHT_KEY_2.id()) {
                                Functions::say_3(player, n, &arr!([s("I've got the key off Wizard Traiborn")])).await;
                            }
                            if player.get_carried_items().has_catalog_id(ItemId::SILVERLIGHT_KEY_1.id()) {
                                Functions::say_3(player, n, &arr!([s("I've got the key off Captain Rovin")])).await;
                            }
                            if player.get_carried_items().has_catalog_id(ItemId::SILVERLIGHT_KEY_3.id()) {
                                Functions::say_3(player, n, &arr!([s("I've got the key You dropped down the drain")])).await;
                            }
                            choice = Functions::multi_4(player, n, false, &arr!([s("Can you remind me where all the keys were again?"), s("I'm still looking")])).await;
                            if choice == 0 {
                                Functions::say_3(player, n, &arr!([s("Can you remind me where all the keys were again")])).await;
                                Functions::npcsay(player, n, &arr!([s("I kept one of the keys"), s("I gave the other two"), s("To other people for safe keeping"), s("One I gave to Rovin"), s("who is captain of the palace guard"), s("I gave the other to the wizard Traiborn")])).await;
                                choice = Functions::multi_3(player, n, &arr!([s("Can you give me your key?"), s("Where can I find Captain Rovin?"), s("Where does the wizard live?")])).await;
                                if choice == 0 {
                                    self.sir_prysin_dialogue(player, n, DemonSlayerSirPrysin::YOUR_KEY).await;
                                } else if choice == 1 {
                                    self.sir_prysin_dialogue(player, n, DemonSlayerSirPrysin::ROVIN).await;
                                } else if choice == 2 {
                                    self.sir_prysin_dialogue(player, n, DemonSlayerSirPrysin::WIZARD).await;
                                }
                            } else if choice == 1 {
                                Functions::say_3(player, n, &arr!([s("I'm still looking")])).await;
                                Functions::npcsay(player, n, &arr!([s("Ok, tell me when you've got them all")])).await;
                            }
                        } else {
                            Functions::npcsay(player, n, &arr!([s("You sorted that demon yet?")])).await;
                            Functions::say_3(player, n, &arr!([s("No, not yet")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well get on with it"), s("He'll be pretty powerful when he gets to full strength")])).await;
                        }
                    }
                    -1 => {
                        Functions::npcsay(player, n, &arr!([s("Hello. I've heard you stopped the demon well done")])).await;
                        Functions::say_3(player, n, &arr!([s("Yes, that's right")])).await;
                        Functions::npcsay(player, n, &arr!([s("A good job well done then")])).await;
                        Functions::say_3(player, n, &arr!([s("Thank you")])).await;
                    }
                    _ => {}
                }
            }
            let mut choice: i32 = 0;
            'cases2: {
                match c_id {
                    DemonSlayerSirPrysin::GOT_THEM => {
                        Functions::npcsay(player, n, &arr!([s("Excellent. Now I can give you Silverlight")])).await;
                        Functions::mes(&arr!([s("You give all three keys to Sir Prysin")]));
                        Functions::delay_1(3).await;
                        player.get_carried_items().remove(&Item::new(ItemId::SILVERLIGHT_KEY_1.id()));
                        player.get_carried_items().remove(&Item::new(ItemId::SILVERLIGHT_KEY_2.id()));
                        player.get_carried_items().remove(&Item::new(ItemId::SILVERLIGHT_KEY_3.id()));
                        Functions::mes(&arr!([s("Sir Prysin unlocks a long thin box")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("Prysin hands you an impressive looking sword")]));
                        Functions::delay_1(3).await;
                        Functions::give(player, ItemId::SILVERLIGHT.id(), 1);
                        player.update_quest_stage_questinterface_int(&self.up(), 4);
                    }
                    DemonSlayerSirPrysin::GYPSY => {
                        Functions::npcsay(player, n, &arr!([s("Gypsy Aris?  Is she still alive?"), s("I remember her from when I was pretty young"), s("Well what do you need to talk to me about?")])).await;
                        choice = Functions::multi_3(player, n, &arr!([s("I need to find Silverlight"), s("Yes, she is still alive")])).await;
                        if choice == 0 {
                        } else if choice == 1 {
                            Functions::npcsay(player, n, &arr!([s("I would have thought she would have died by now"), s("She was pretty old, when I was a lad"), s("Anyway, what can I do for you?")])).await;
                            Functions::say_3(player, n, &arr!([s("I need to find Silverlight")])).await;
                        } else {
                            break 'cases2;
                        }
                        self.sir_prysin_dialogue(player, n, DemonSlayerSirPrysin::SILVERLIGHT).await;
                    }
                    DemonSlayerSirPrysin::SILVERLIGHT => {
                        Functions::npcsay(player, n, &arr!([s("What do you need to find that for?")])).await;
                        Functions::say_3(player, n, &arr!([s("I need it to fight Delrith")])).await;
                        Functions::npcsay(player, n, &arr!([s("Delrith?"), s("I thought the world was rid of him")])).await;
                        choice = Functions::multi_3(player, n, &arr!([s("Well, the gypsy's crystal ball seems to think otherwise"), s("He's back and unfortunatly I've got to deal with him")])).await;
                        if choice == 0 {
                            Functions::npcsay(player, n, &arr!([s("Well if the ball says so, I'd better help you")])).await;
                        } else if choice == 1 {
                            Functions::npcsay(player, n, &arr!([s("You don't look up to much"), s("I suppose Silverlight may be good enough to carry you through though")])).await;
                        } else {
                            break 'cases2;
                        }
                        Functions::npcsay(player, n, &arr!([s("The problem is getting silverlight")])).await;
                        Functions::say_3(player, n, &arr!([s("You mean you don't have it?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Oh I do have it"), s("But it is so powerful"), s("That I have put it in a special box"), s("Which needs three different keys to open it"), s("That way, it won't fall into the wrong hands")])).await;
                        choice = Functions::multi_3(player, n, &arr!([s("So give me the keys"), s("And why is this a problem?")])).await;
                        if choice == 0 {
                            Functions::npcsay(player, n, &arr!([s("Um"), s("Well, It's not so easy")])).await;
                        } else if choice == 1 {
                        } else {
                            break 'cases2;
                        }
                        self.sir_prysin_dialogue(player, n, DemonSlayerSirPrysin::PROBLEM).await;
                    }
                    DemonSlayerSirPrysin::PROBLEM => {
                        Functions::npcsay(player, n, &arr!([s("I kept one of the keys"), s("I gave the other two"), s("To other people for safe keeping"), s("One I gave to Rovin"), s("who is captain of the palace guard"), s("I gave the other to the wizard Traiborn")])).await;
                        player.update_quest_stage_questinterface_int(&self.up(), 2);
                        let problem_menu: i32 = Functions::multi_3(player, n, &arr!([s("Can you give me your key?"), s("Where can I find Captain Rovin?"), s("Where does the wizard live?")])).await;
                        if problem_menu == 0 {
                            self.sir_prysin_dialogue(player, n, DemonSlayerSirPrysin::YOUR_KEY).await;
                        } else if problem_menu == 1 {
                            self.sir_prysin_dialogue(player, n, DemonSlayerSirPrysin::ROVIN).await;
                        } else if problem_menu == 2 {
                            self.sir_prysin_dialogue(player, n, DemonSlayerSirPrysin::WIZARD).await;
                        }
                    }
                    DemonSlayerSirPrysin::YOUR_KEY => {
                        Functions::npcsay(player, n, &arr!([s("Um"), s("Ah"), s("Well there's a problem there as well"), s("I managed to drop the key in the drain"), s("Just outside the palace kitchen"), s("It is just inside and I can't reach it")])).await;
                        let your_key: i32 = Functions::multi_4(player, n, false, &arr!([s("So what does the drain lead to?"), s("Where can I find Captain Rovin?"), s("Where does the wizard live?")])).await;
                        if your_key == 0 {
                            Functions::say_3(player, n, &arr!([s("So what does the drain connect to?")])).await;
                            self.sir_prysin_dialogue(player, n, DemonSlayerSirPrysin::DRAIN).await;
                        } else if your_key == 1 {
                            Functions::say_3(player, n, &arr!([s("Where can I find Captain Rovin?")])).await;
                            self.sir_prysin_dialogue(player, n, DemonSlayerSirPrysin::ROVIN).await;
                        } else if your_key == 2 {
                            Functions::say_3(player, n, &arr!([s("Where does the wizard live?")])).await;
                            self.sir_prysin_dialogue(player, n, DemonSlayerSirPrysin::WIZARD).await;
                        }
                    }
                    DemonSlayerSirPrysin::DRAIN => {
                        Functions::npcsay(player, n, &arr!([s("It is the drain"), s("For the drainpipe running from the sink in the kitchen"), s("Down to the palace sewers")])).await;
                        let drain_menu: i32 = Functions::multi_3(player, n, &arr!([s("Where can I find Captain Rovin?"), s("Where does the wizard live?"), s("Well I'd better go key hunting")])).await;
                        if drain_menu == 0 {
                            self.sir_prysin_dialogue(player, n, DemonSlayerSirPrysin::ROVIN).await;
                        } else if drain_menu == 1 {
                            self.sir_prysin_dialogue(player, n, DemonSlayerSirPrysin::WIZARD).await;
                        } else if drain_menu == 2 {
                            self.sir_prysin_dialogue(player, n, DemonSlayerSirPrysin::Stage2).await;
                        }
                    }
                    DemonSlayerSirPrysin::Stage2 => {
                        Functions::npcsay(player, n, &arr!([s("Ok goodbye")])).await;
                    }
                    DemonSlayerSirPrysin::ROVIN => {
                        Functions::npcsay(player, n, &arr!([s("Captain Rovin lives at the top of the guards quarters"), s("in the northwest wing of this palace")])).await;
                        let rovin_menu: i32 = Functions::multi_3(player, n, &arr!([s("Can you give me your key"), s("Where does the wizard live?"), s("Well I'd better go key hunting")])).await;
                        if rovin_menu == 0 {
                            self.sir_prysin_dialogue(player, n, DemonSlayerSirPrysin::YOUR_KEY).await;
                        } else if rovin_menu == 1 {
                            self.sir_prysin_dialogue(player, n, DemonSlayerSirPrysin::WIZARD).await;
                        } else if rovin_menu == 2 {
                            self.sir_prysin_dialogue(player, n, DemonSlayerSirPrysin::Stage2).await;
                        }
                    }
                    DemonSlayerSirPrysin::WIZARD => {
                        Functions::npcsay(player, n, &arr!([s("Wizard Traiborn?"), s("He is one of the wizards who lives in the tower"), s("On the little island just off the south coast"), s("I believe his quarters are on the first floor of the tower")])).await;
                        let wizard_menu: i32 = Functions::multi_3(player, n, &arr!([s("Can you give me your key?"), s("Where can I find Captain Rovin?"), s("Well I'd better go key hunting")])).await;
                        if wizard_menu == 0 {
                            self.sir_prysin_dialogue(player, n, DemonSlayerSirPrysin::YOUR_KEY).await;
                        } else if wizard_menu == 1 {
                            self.sir_prysin_dialogue(player, n, DemonSlayerSirPrysin::ROVIN).await;
                        } else if wizard_menu == 2 {
                            self.sir_prysin_dialogue(player, n, DemonSlayerSirPrysin::Stage2).await;
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn gypsy_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, conversation_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if conversation_id == -1 {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::INTRO).await;
                    }
                    1 => {
                        Functions::npcsay(player, n, &arr!([s("Greetings how goes thy quest?")])).await;
                        Functions::say_3(player, n, &arr!([s("I'm still working on it")])).await;
                        Functions::npcsay(player, n, &arr!([s("Well if you need any advice I'm always here young one")])).await;
                        let choice: i32 = Functions::multi_3(player, n, &arr!([s("What is the magical incantation?"), s("Where can I find Silverlight?"), s("Well I'd better press on with it"), s("Stop calling me that")])).await;
                        if choice == 0 {
                            self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::INCANTATION).await;
                        } else if choice == 1 {
                            self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::SILVERLIGHT).await;
                        } else if choice == 2 {
                            Functions::npcsay(player, n, &arr!([s("See you anon")])).await;
                        } else if choice == 4 {
                            Functions::npcsay(player, n, &arr!([s("In the scheme of things you are very young")])).await;
                            let choice2: i32 = Functions::multi_3(player, n, &arr!([s("Ok but how old are you"), s("Oh if its in the scheme of things that's ok")])).await;
                            if choice2 == 0 {
                                self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::HOW_OLD_TWO).await;
                            } else if choice2 == 1 {
                                Functions::npcsay(player, n, &arr!([s("You show wisdom for one so young")])).await;
                            }
                        }
                    }
                    2 | 3 | 4 => {
                        Functions::npcsay(player, n, &arr!([s("How goes the quest?")])).await;
                        if !player.get_carried_items().has_catalog_id(ItemId::SILVERLIGHT.id()) {
                            Functions::say_3(player, n, &arr!([s("I found Sir Prysin. Unfortunately, I haven't got the sword yet")])).await;
                            Functions::say_3(player, n, &arr!([s("He's made it complicated for me!")])).await;
                            Functions::npcsay(player, n, &arr!([s("Ok, hurry, we haven't much time")])).await;
                        } else {
                            Functions::say_3(player, n, &arr!([s("I have the sword, now. I just need to kill the demon I think")])).await;
                            Functions::npcsay(player, n, &arr!([s("Yep, that's right")])).await;
                        }
                    }
                    -1 => {
                        Functions::npcsay(player, n, &arr!([s("Greetings young one"), s("You're a hero now"), s("That was a good bit of demonslaying")])).await;
                        let choice3: i32 = Functions::multi_3(player, n, &arr!([s("How do you know I killed it?"), s("Thanks"), s("Stop calling me that")])).await;
                        if choice3 == 0 {
                            Functions::npcsay(player, n, &arr!([s("You forget"), s("I'm good at knowing these things")])).await;
                        } else if choice3 == 2 {
                            Functions::npcsay(player, n, &arr!([s("In the scheme of things you are very young")])).await;
                            let choice2: i32 = Functions::multi_4(player, n, false, &arr!([s("Ok but how old are you"), s("Oh if its in the scheme of things that's ok")])).await;
                            if choice2 == 0 {
                                Functions::say_3(player, n, &arr!([s("Ok but how old are you?")])).await;
                                self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::HOW_OLD_TWO).await;
                            } else if choice2 == 1 {
                                Functions::say_3(player, n, &arr!([s("Oh if its in the scheme of things that's ok")])).await;
                                Functions::npcsay(player, n, &arr!([s("You show wisdom for one so young")])).await;
                            }
                        }
                    }
                    _ => {}
                }
            }
            let mut choice: i32 = 0;
            'cases2: {
                match conversation_id {
                    DemonSlayerGypsyConversation::INTRO => {
                        Functions::npcsay(player, n, &arr!([s("Hello, young one"), s("Cross my palm with silver and the future will be revealed to you")])).await;
                        let introduce_menu: i32 = Functions::multi_3(player, n, &arr!([s("Ok, here you go"), s("Who are you calling young one?!"), s("No, I don't believe in that stuff")])).await;
                        if introduce_menu == 0 {
                            self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::QUEST_START).await;
                        } else if introduce_menu == 1 {
                            Functions::npcsay(player, n, &arr!([s("You have been on this world"), s("A relatively short time"), s("At least compared to me"), s("So do you want your fortune told or not?")])).await;
                            let choice: i32 = Functions::multi_3(player, n, &arr!([s("Yes please"), s("No, I don't believe in that stuff"), s("Ooh how old are you then?")])).await;
                            if choice == 0 {
                                self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::YES_PLEASE).await;
                            } else if choice == 1 {
                                Functions::npcsay(player, n, &arr!([s("Ok suit yourself")])).await;
                            } else if choice == 2 {
                                self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::HOW_OLD).await;
                            }
                        } else if introduce_menu == 2 {
                            Functions::npcsay(player, n, &arr!([s("Ok suit yourself")])).await;
                        }
                    }
                    DemonSlayerGypsyConversation::HOW_OLD => {
                        Functions::npcsay(player, n, &arr!([s("Older than you imagine")])).await;
                        choice = Functions::multi_4(player, n, false, &arr!([s("Believe me, I have a good imagination"), s("How do you know how old I think you are?"), s("Oh pretty old then")])).await;
                        if choice == 0 {
                            Functions::say_3(player, n, &arr!([s("Believe me, I have a good imagination")])).await;
                            Functions::npcsay(player, n, &arr!([s("You seem like just the sort of person"), s("Who would want their fortune told then")])).await;
                            choice = Functions::multi_3(player, n, &arr!([s("No, I don't believe in that stuff"), s("Yes please")])).await;
                            if choice == 0 {
                                Functions::npcsay(player, n, &arr!([s("Ok suit yourself")])).await;
                            } else if choice == 1 {
                                self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::YES_PLEASE).await;
                            }
                        } else if choice == 1 {
                            Functions::say_3(player, n, &arr!([s("How do you know how old I think you are")])).await;
                            Functions::npcsay(player, n, &arr!([s("I have the power to know"), s("Just as I have the power to foresee the future")])).await;
                            choice = Functions::multi_4(player, n, false, &arr!([s("Ok what am I thinking now?"), s("Ok but how old are you?"), s("Go on then, what's my future?")])).await;
                            if choice == 0 {
                                Functions::say_3(player, n, &arr!([s("Ok what am I thinking now?")])).await;
                                Functions::npcsay(player, n, &arr!([s("You are thinking that I'll never guess what you are thinking")])).await;
                            } else if choice == 1 {
                                Functions::say_3(player, n, &arr!([s("Ok but how old are you?")])).await;
                                self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::HOW_OLD_TWO).await;
                            } else if choice == 2 {
                                Functions::say_3(player, n, &arr!([s("Go on then what's my future")])).await;
                                Functions::npcsay(player, n, &arr!([s("Cross my palm with silver and I'll tell you")])).await;
                                let crosspalm: i32 = Functions::multi_4(player, n, false, &arr!([s("Ok here you go"), s("Oh you want me to pay. No thanks")])).await;
                                if crosspalm == 0 {
                                    Functions::say_3(player, n, &arr!([s("Ok, here you go")])).await;
                                    self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::QUEST_START).await;
                                } else if crosspalm == 1 {
                                    Functions::say_3(player, n, &arr!([s("Oh you want me to pay. No thanks")])).await;
                                    Functions::npcsay(player, n, &arr!([s("Go away then")])).await;
                                }
                            }
                        } else if choice == 2 {
                            Functions::say_3(player, n, &arr!([s("Oh pretty old then")])).await;
                            Functions::npcsay(player, n, &arr!([s("Yes I'm old"), s("Don't rub it in")])).await;
                        }
                    }
                    DemonSlayerGypsyConversation::HOW_OLD_TWO => {
                        Functions::npcsay(player, n, &arr!([s("Count the number of legs of the chairs in the blue moon inn"), s("And multiply that number by seven")])).await;
                        Functions::say_3(player, n, &arr!([s("Errr yeah whatever")])).await;
                    }
                    DemonSlayerGypsyConversation::YES_PLEASE => {
                        Functions::npcsay(player, n, &arr!([s("Cross my palm with silver then")])).await;
                        let crosspalm: i32 = Functions::multi_4(player, n, false, &arr!([s("Ok here you go"), s("Oh you want me to pay. No thanks")])).await;
                        if crosspalm == 0 {
                            Functions::say_3(player, n, &arr!([s("Ok, here you go")])).await;
                            self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::QUEST_START).await;
                        } else if crosspalm == 1 {
                            Functions::say_3(player, n, &arr!([s("Oh you want me to pay. No thanks")])).await;
                            Functions::npcsay(player, n, &arr!([s("Go away then")])).await;
                        }
                    }
                    DemonSlayerGypsyConversation::QUEST_START => {
                        if player.get_carried_items().has_catalog_id(ItemId::COINS.id()) {
                            player.get_carried_items().remove(&Item::new(ItemId::COINS.id()));
                        } else {
                            Functions::say_3(player, n, &arr!([s("Oh dear. I don't have any money")])).await;
                            break 'cases2;
                        }
                        Functions::npcsay(player, n, &arr!([s("Come closer"), s("And listen carefully to what the future holds for you"), s("As I peer into the swirling mists of the crystal ball"), s("I can see images forming"), s("I can see you"), s("You are holding a very impressive looking sword"), s("I'm sure I recognise that sword"), s("There is a big dark shadow appearing now"), s("Aaargh")])).await;
                        let aargh: i32 = Functions::multi_3(player, n, &arr!([s("Very interesting what does the Aaargh bit mean?"), s("Are you alright?"), s("Aaargh?")])).await;
                        if aargh > -1 {
                            Functions::npcsay(player, n, &arr!([s("Aaargh its Delrith"), s("Delrith is coming")])).await;
                            choice = Functions::multi_3(player, n, &arr!([s("Who's Delrith?"), s("Get a grip!")])).await;
                            if choice == 0 {
                                self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::WHO_IS_DELRITH).await;
                            } else if choice == 1 {
                                Functions::npcsay(player, n, &arr!([s("Sorry. I didn't expect to see Delrith"), s("I had to break away quickly in case he detected me")])).await;
                                Functions::say_3(player, n, &arr!([s("Who's Delrith?")])).await;
                                self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::WHO_IS_DELRITH).await;
                            }
                            player.update_quest_stage_questinterface_int(&self.up(), 1);
                        }
                    }
                    DemonSlayerGypsyConversation::WHO_IS_DELRITH => {
                        Functions::npcsay(player, n, &arr!([s("Delrith"), s("Delrtih is a powerfull demon"), s("Oh I really hope he didn't see me"), s("Looking at him through my crystal ball"), s("He tried to destroy this city 150 years ago"), s("He was stopped just in time, by the great hero Wally"), s("Wally managed to trap the demon"), s("In the stone circle just south of this city"), s("Using his magic sword silverlight"), s("Ye Gods"), s("Silverlight was the sword you were holding in the ball vision"), s("You are the one destined to try and stop the demon this time")])).await;
                        choice = Functions::multi_4(player, n, false, &arr!([s("How am I meant to fight a demon who can destroy cities?"), s("Ok where is he? I'll kill him for you"), s("Wally doesn't sound like a very heroic name")])).await;
                        if choice == 0 {
                            Functions::say_3(player, n, &arr!([s("How am I meant to fight a demon who can destroy cities")])).await;
                            Functions::npcsay(player, n, &arr!([s("I admit it won't be easy")])).await;
                            self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::DEFEATING_DELRITH).await;
                        } else if choice == 1 {
                            Functions::say_3(player, n, &arr!([s("Ok where is he? I'll kill him for you")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well you can't just go and fight"), s("He can't be harmed by ordinary weapons")])).await;
                            self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::DEFEATING_DELRITH).await;
                        } else if choice == 2 {
                            Functions::say_3(player, n, &arr!([s("Wally doesn't sound a very heroic name")])).await;
                            self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::WALLY).await;
                        }
                    }
                    DemonSlayerGypsyConversation::DEFEATING_DELRITH => {
                        Functions::npcsay(player, n, &arr!([s("Wally managed to arrive at the stone circle"), s("Just as Delrith was summoned by a cult of chaos druids"), s("By reciting the correct magical incantation"), s("and thrusting Silverlight into Delrith, while he was newly summoned"), s("Wally was able to imprison Delrith"), s("in the stone block in the centre of the circle"), s("Delrith will come forth from the stone circle again"), s("I would imagine an evil sorcerer is already starting on the rituals"), s("To summon Delrith as we speak")])).await;
                        self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::INCANTATION_SILVERLIGHT_MENU).await;
                    }
                    DemonSlayerGypsyConversation::INCANTATION => {
                        Functions::npcsay(player, n, &arr!([s("Oh yes let me think a second")])).await;
                        Functions::mes(&arr!([s("The gypsy is thinking")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, n, &arr!([s("Alright I've got it now I think"), s("It goes"), s("Carlem"), s("Aber"), s("Camerinthum"), s("Purchai"), s("Gabindo"), s("Have you got that?")])).await;
                        Functions::say_3(player, n, &arr!([s("I think so, yes")])).await;
                        choice = Functions::multi_3(player, n, &arr!([s("Ok thanks. I'll do my best to stop the Demon"), s("Where can I find Silverlight?")])).await;
                        if choice == 0 {
                            self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::ILL_DO_MY_BEST).await;
                        } else if choice == 1 {
                            self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::SILVERLIGHT).await;
                        }
                    }
                    DemonSlayerGypsyConversation::INCANTATION_SILVERLIGHT_MENU => {
                        choice = Functions::multi_3(player, n, &arr!([s("What is the magical incantation?"), s("Where can I find Silverlight?")])).await;
                        if choice == 0 {
                            Functions::npcsay(player, n, &arr!([s("Oh yes let me think a second")])).await;
                            Functions::mes(&arr!([s("The gypsy is thinking")]));
                            Functions::delay_1(3).await;
                            Functions::npcsay(player, n, &arr!([s("Alright I've got it now I think"), s("It goes"), s("Carlem"), s("Aber"), s("Camerinthum"), s("Purchai"), s("Gabindo"), s("Have you got that?")])).await;
                            Functions::say_3(player, n, &arr!([s("I think so, yes")])).await;
                            choice = Functions::multi_3(player, n, &arr!([s("Ok thanks. I'll do my best to stop the Demon"), s("Where can I find Silverlight?")])).await;
                            if choice == 0 {
                                self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::ILL_DO_MY_BEST).await;
                            } else if choice == 1 {
                                self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::SILVERLIGHT).await;
                            }
                        } else if choice == 1 {
                            Functions::npcsay(player, n, &arr!([s("Silverlight has been passed down through Wally's descendents"), s("I believe it is currently in the care of one of the king's knights"), s("called Sir Prysin"), s("He shouldn't be to hard to find he lives in the royal palace in this city"), s("Tell him Gypsy Aris sent you")])).await;
                            choice = Functions::multi_3(player, n, &arr!([s("Ok thanks. I'll do my best to stop the Demon"), s("What is the magical incantation?")])).await;
                            if choice == 0 {
                                self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::ILL_DO_MY_BEST).await;
                            } else if choice == 1 {
                                self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::INCANTATION).await;
                            }
                        }
                    }
                    DemonSlayerGypsyConversation::WALLY => {
                        Functions::npcsay(player, n, &arr!([s("Yes I know. Maybe that is why history doesn't remember him"), s("However he was a very great hero."), s("Who knows how much pain and suffering"), s("Delrith would have brought forth without Wally to stop him"), s("It looks like you are going to need to perform similar heroics")])).await;
                        choice = Functions::multi_3(player, n, &arr!([s("How am I meant to fight a demon who can destroy cities?"), s("Ok where is he? I'll kill him for you")])).await;
                        if choice == 0 {
                            Functions::npcsay(player, n, &arr!([s("I admit it won't be easy")])).await;
                            self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::DEFEATING_DELRITH).await;
                        } else if choice == 1 {
                            Functions::npcsay(player, n, &arr!([s("Well you can't just go and fight"), s("He can't be harmed by ordinary weapons")])).await;
                            self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::DEFEATING_DELRITH).await;
                        }
                    }
                    DemonSlayerGypsyConversation::SILVERLIGHT => {
                        Functions::npcsay(player, n, &arr!([s("Silverlight has been passed down through Wally's descendents"), s("I believe it is currently in the care of one of the king's knights"), s("called Sir Prysin"), s("He shouldn't be to hard to find he lives in the royal palace in this city"), s("Tell him Gypsy Aris sent you")])).await;
                        choice = Functions::multi_3(player, n, &arr!([s("Ok thanks. I'll do my best to stop the Demon"), s("What is the magical incantation?")])).await;
                        if choice == 0 {
                            self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::ILL_DO_MY_BEST).await;
                        } else if choice == 1 {
                            self.gypsy_dialogue(player, n, DemonSlayerGypsyConversation::INCANTATION).await;
                        }
                    }
                    DemonSlayerGypsyConversation::ILL_DO_MY_BEST => {
                        Functions::npcsay(player, n, &arr!([s("Good luck, may Guthix be with you")])).await;
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn on_attack_npc<'a>(&'a self, player: &'a Player, affectedmob: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if affectedmob.get_id() == NpcId::DELRITH.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 1 | 2 | 3 => {
                        Functions::say_3(player, &null(), &arr!([s("I'd rather not. He looks scary")])).await;
                        if !player.get_carried_items().get_equipment().has_equipped(ItemId::SILVERLIGHT.id()) {
                            Functions::say_3(player, &null(), &arr!([s("Maybe I'd better wield silverlight first")])).await;
                        } else {
                            affectedmob.get_skills().set_level(Skill::HITS().get().id().unwrap(), affectedmob.get_def().get_hits());
                            player.reset_menu_handler();
                            player.set_option(-1);
                        }
                    }
                    4 => {
                        if !player.get_carried_items().get_equipment().has_equipped(ItemId::SILVERLIGHT.id()) {
                            Functions::say_3(player, &null(), &arr!([s("Maybe I'd better wield silverlight first")])).await;
                        } else {
                            affectedmob.get_skills().set_level(Skill::HITS().get().id().unwrap(), affectedmob.get_def().get_hits());
                            player.reset_menu_handler();
                            player.set_option(-1);
                        }
                    }
                    -1 => {
                        player.message(&s("You've already done that quest"));
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn block_attack_npc(&self, player: &Player, n: &Npc) -> bool {
        if n.get_id() == NpcId::DELRITH.id() {
            match player.get_quest_stage_questinterface(&self.up()) {
                0 | 1 | 2 | 3 => {
                    return true;
                }
                4 => {
                    if !player.get_carried_items().get_equipment().has_equipped(ItemId::SILVERLIGHT.id()) {
                        return true;
                    }
                }
                -1 => {
                    return true;
                }
                _ => {}
            }
        }
        return false;
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            npc.get_skills().set_level(Skill::HITS().get().id().unwrap(), npc.get_def().get_hits());
            if player.get_menu_handler().is_null() && player.get_carried_items().get_equipment().has_equipped(ItemId::SILVERLIGHT.id()) && player.in_combat() {
                Functions::mes(&arr!([s("As you strike Delrith a vortex opens up")]));
                Functions::delay_1(3).await;
                if !player.in_combat() {
                    Mob::f(npc).killed.set(false);
                    return;
                }
                Functions::say_3(player, npc, &arr!([s("Now what was that incantation again")])).await;
                let choice: i32 = Functions::multi_3(player, npc, &arr!([s("Carlem Gabindo Purchai Zaree Camerinthum"), s("Purchai Zaree Gabindo Carlem Camerinthum"), s("Purchai Camerinthum Aber Gabindo Carlem"), s("Carlem Aber Camerinthum Purchai Gabindo")])).await;
                if choice == -1 {
                    Mob::f(npc).killed.set(false);
                } else if choice == 3 {
                    Functions::mes(&arr!([s("Delrith is sucked back into the dark dimension from which he came")]));
                    Functions::delay_1(2).await;
                    npc.remove();
                    if player.get_quest_stage(ServerConstantsQuests::DEMON_SLAYER) != -1 {
                        player.get_cache().remove(&s("done_bone_task"));
                        player.get_cache().remove(&s("traiborn_bones"));
                        player.send_quest_complete(self.get_quest_id()).await;
                    }
                    return;
                } else {
                    Functions::mes(&arr!([s("As you chant, Delrith is sucked towards the vortex")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("Suddenly the vortex closes")]));
                    Functions::delay_1(2).await;
                    player.message(&s("And Delrith is still here"));
                    player.message(&s("That was the wrong incantation"));
                }
            }
            Mob::f(npc).killed.set(false);
        })
    }
    pub fn block_kill_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::DELRITH.id();
    }
    pub fn block_player_range_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::DELRITH.id();
    }
    pub fn on_player_range_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::DELRITH.id() {
                player.message(&s("You cannot attack Delrith without the silverlight sword"));
            }
        })
    }
}

class! {
    pub DemonSlayerCaptainRovin(DemonSlayerCaptainRovinFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.DemonSlayer$CaptainRovin" [] {
        outer: DemonSlayer,
    }
    methods {
    }
}

impl DemonSlayerCaptainRovin {
    pub const PALACE: i32 = 7;
    pub const RECRUIT: i32 = 0;
    pub const DELIVERY: i32 = 1;
    pub const I_FORGOT: i32 = 2;
    pub const DEMON_INVASION: i32 = 3;
    pub const IMPORTANT: i32 = 4;
    pub const KING: i32 = 5;
    pub const SURGERY: i32 = 6;
    pub fn new(outer: &DemonSlayer) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}

class! {
    pub DemonSlayerTraiborn(DemonSlayerTraibornFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.DemonSlayer$Traiborn" [] {
        outer: DemonSlayer,
    }
    methods {
    }
}

impl DemonSlayerTraiborn {
    pub const TEACHME: i32 = 0;
    pub const THINGWUT: i32 = 1;
    pub const CALLEDME: i32 = 2;
    pub const MASHEM: i32 = 3;
    pub const BEOFF: i32 = 4;
    pub const MAD: i32 = 5;
    pub const KNOCKING: i32 = 6;
    pub const BONES: i32 = 7;
    pub fn new(outer: &DemonSlayer) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}

class! {
    pub DemonSlayerSirPrysin(DemonSlayerSirPrysinFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.DemonSlayer$SirPrysin" [] {
        outer: DemonSlayer,
    }
    methods {
    }
}

impl DemonSlayerSirPrysin {
    pub const GOT_THEM: i32 = 9;
    pub const ALIVE: i32 = 8;
    pub const DRAIN: i32 = 7;
    pub const PROBLEM: i32 = 6;
    pub const WIZARD: i32 = 5;
    pub const ROVIN: i32 = 4;
    pub const YOUR_KEY: i32 = 3;
    pub const Stage2: i32 = 2;
    pub const SILVERLIGHT: i32 = 1;
    pub const GYPSY: i32 = 0;
    pub fn new(outer: &DemonSlayer) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}

class! {
    pub DemonSlayerGypsyConversation(DemonSlayerGypsyConversationFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.DemonSlayer$GypsyConversation" [] {
        outer: DemonSlayer,
    }
    methods {
    }
}

impl DemonSlayerGypsyConversation {
    pub const INTRO: i32 = 0;
    pub const YES_PLEASE: i32 = 1;
    pub const QUEST_START: i32 = 2;
    pub const DEFEATING_DELRITH: i32 = 3;
    pub const WHO_IS_DELRITH: i32 = 4;
    pub const WALLY: i32 = 5;
    pub const INCANTATION_SILVERLIGHT_MENU: i32 = 6;
    pub const SILVERLIGHT: i32 = 7;
    pub const ILL_DO_MY_BEST: i32 = 8;
    pub const INCANTATION: i32 = 9;
    pub const HOW_OLD: i32 = 10;
    pub const HOW_OLD_TWO: i32 = 11;
    pub fn new(outer: &DemonSlayer) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
