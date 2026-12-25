// Translated from com.openrsc.server.plugins.authentic.quests.members.touristtrap.TouristTrap by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub TouristTrap(TouristTrapFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.touristtrap.TouristTrap" [QuestInterface, TalkNpcTrigger, UseNpcTrigger, OpLocTrigger, OpNpcTrigger, KillNpcTrigger, AttackNpcTrigger, SpellNpcTrigger, PlayerRangeNpcTrigger, OpBoundTrigger] {
        wield_pos: List<Option<i32>>,
        allowed: List<Option<i32>>,
        desert_tp_points: Array<Point>,
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| TouristTrap::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| TouristTrap::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| TouristTrap::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| TouristTrap::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| TouristTrap::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| TouristTrap::of(this).block_talk_npc(player, npc);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| TouristTrap::of(this).on_talk_npc(player, npc);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| TouristTrap::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| TouristTrap::of(this).on_op_loc(player, obj, command);
        OP_NPC_TRIGGER_BLOCK_OP_NPC: fn(&Obj, &Player, &Npc, &Str) -> bool = |this, player, npc, command| TouristTrap::of(this).block_op_npc(player, npc, command);
        OP_NPC_TRIGGER_ON_OP_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Str) -> Later<'b, ()> = |this, player, npc, command| TouristTrap::of(this).on_op_npc(player, npc, command);
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| TouristTrap::of(this).block_kill_npc(player, npc);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| TouristTrap::of(this).on_kill_npc(player, npc);
        ATTACK_NPC_TRIGGER_BLOCK_ATTACK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| TouristTrap::of(this).block_attack_npc(player, npc);
        ATTACK_NPC_TRIGGER_ON_ATTACK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, affectedmob| TouristTrap::of(this).on_attack_npc(player, affectedmob);
        PLAYER_RANGE_NPC_TRIGGER_BLOCK_PLAYER_RANGE_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| TouristTrap::of(this).block_player_range_npc(player, npc);
        PLAYER_RANGE_NPC_TRIGGER_ON_PLAYER_RANGE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| TouristTrap::of(this).on_player_range_npc(player, npc);
        SPELL_NPC_TRIGGER_BLOCK_SPELL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| TouristTrap::of(this).block_spell_npc(player, npc);
        SPELL_NPC_TRIGGER_ON_SPELL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| TouristTrap::of(this).on_spell_npc(player, n);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| TouristTrap::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| TouristTrap::of(this).on_op_bound(player, obj, click);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| TouristTrap::of(this).block_use_npc(player, npc, item);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, npc, item| TouristTrap::of(this).on_use_npc(player, npc, item);
    }
}

impl TouristTrap {
    #[allow(non_snake_case)]
    pub fn restricted() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([0, 1, 3, 4, 5, 6, 7, 9]))
    }
    #[allow(non_snake_case)]
    pub fn allow() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::DESERT_ROBE.id(), ItemId::DESERT_SHIRT.id(), ItemId::METAL_KEY.id(), ItemId::SLAVES_ROBE_BOTTOM.id(), ItemId::SLAVES_ROBE_TOP.id()]))
    }
    #[allow(non_snake_case)]
    pub fn STONE_GATE() -> &'static Field<i32> {
        static_field!(i32 = 916)
    }
    #[allow(non_snake_case)]
    pub fn IRON_GATE() -> &'static Field<i32> {
        static_field!(i32 = 932)
    }
    #[allow(non_snake_case)]
    pub fn JAIL_DOOR() -> &'static Field<i32> {
        static_field!(i32 = 177)
    }
    #[allow(non_snake_case)]
    pub fn WINDOW() -> &'static Field<i32> {
        static_field!(i32 = 178)
    }
    #[allow(non_snake_case)]
    pub fn ROCK_1() -> &'static Field<i32> {
        static_field!(i32 = 953)
    }
    #[allow(non_snake_case)]
    pub fn WOODEN_DOORS() -> &'static Field<i32> {
        static_field!(i32 = 958)
    }
    #[allow(non_snake_case)]
    pub fn DESK() -> &'static Field<i32> {
        static_field!(i32 = ItemId::SLAVES_ROBE_TOP.id())
    }
    #[allow(non_snake_case)]
    pub fn BOOKCASE() -> &'static Field<i32> {
        static_field!(i32 = 1004)
    }
    #[allow(non_snake_case)]
    pub fn CAPTAINS_CHEST() -> &'static Field<i32> {
        static_field!(i32 = 1005)
    }
    #[allow(non_snake_case)]
    pub fn TENT_DOOR_1() -> &'static Field<i32> {
        static_field!(i32 = 198)
    }
    #[allow(non_snake_case)]
    pub fn TENT_DOOR_2() -> &'static Field<i32> {
        static_field!(i32 = 196)
    }
    #[allow(non_snake_case)]
    pub fn CAVE_JAIL_DOOR() -> &'static Field<i32> {
        static_field!(i32 = 180)
    }
    #[allow(non_snake_case)]
    pub fn STURDY_IRON_GATE() -> &'static Field<i32> {
        static_field!(i32 = 200)
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().wield_pos.set(List::<Option<i32>>::new());
        self.f().allowed.set(List::<Option<i32>>::new());
        self.f().desert_tp_points.set(arr!([Point::new(121, 743), Point::new(135, 775), Point::new(121, 803), Point::new(102, 775), Point::new(93, 765)]));
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::TOURIST_TRAP;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Tourist trap (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::TOURIST_TRAP().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s(""));
            Functions::delay().await;
            player.message(&s("@yel@                          !!!  Well Done !!!   "));
            Functions::delay().await;
            player.message(&s(""));
            Functions::delay().await;
            player.message(&s("@gre@***********************************************************"));
            Functions::delay().await;
            player.message(&s("@gre@*** You have completed the 'Tourist Trap' Quest ! ***"));
            Functions::delay().await;
            player.message(&s("@gre@***********************************************************"));
            Functions::delay().await;
            let reward: QuestReward = Quest::TOURIST_TRAP().get().reward();
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
        })
    }
    pub fn block_talk_npc(&self, player: &Player, npc: &Npc) -> bool {
        return Functions::in_array_object_objects(&npc.get_id().obj(), &arr!([NpcId::IRENA.id().obj(), NpcId::MERCENARY.id().obj(), NpcId::MERCENARY_CAPTAIN.id().obj(), NpcId::MERCENARY_ESCAPEGATES.id().obj(), NpcId::CAPTAIN_SIAD.id().obj(), NpcId::MINING_SLAVE.id().obj(), NpcId::ESCAPING_MINING_SLAVE.id().obj(), NpcId::BEDABIN_NOMAD.id().obj(), NpcId::BEDABIN_NOMAD_GUARD.id().obj(), NpcId::AL_SHABIM.id().obj(), NpcId::MERCENARY_LIFTPLATFORM.id().obj(), NpcId::MERCENARY_JAILDOOR.id().obj(), NpcId::ANA.id().obj()]));
    }
    pub fn irena_dialogue<'a>(&'a self, player: &'a Player, npc: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::IRENA.id() {
                if c_id == -1 {
                    match player.get_quest_stage_questinterface(&self.up()) {
                        0 => {
                            Functions::mes(&arr!([s("Irena seems to be very upset and cries as you start to approach her.")]));
                            Functions::delay_1(3).await;
                            Functions::npcsay(player, npc, &arr!([s("Boo hoo, oh dear, my only daughter....")])).await;
                            let menu: i32 = Functions::multi_3(player, npc, &arr!([s("What's the matter?"), s("Cheer up, it might never happen.")])).await;
                            if menu == 0 {
                                Functions::npcsay(player, npc, &arr!([s("Oh dear...my daughter, Ana, has gone missing in the desert."), s("I fear that she is lost, or perhaps...*sob* even worse.")])).await;
                                let matter_menu: i32 = Functions::multi_3(player, npc, &arr!([s("When did she go into the desert?"), s("What did she go into the desert for?"), s("Is there a reward if I get her back?")])).await;
                                if matter_menu == 0 {
                                    self.irena_dialogue(player, npc, TouristTrapIrene::WHENDIDSHEGO).await;
                                } else if matter_menu == 1 {
                                    self.irena_dialogue(player, npc, TouristTrapIrene::WHATDIDSHEGO).await;
                                } else if matter_menu == 2 {
                                    self.irena_dialogue(player, npc, TouristTrapIrene::REWARD).await;
                                }
                            } else if menu == 1 {
                                Functions::npcsay(player, npc, &arr!([s("It may already have happened you thoughtless oaf!"), s("My daughter, Ana, could be dead or dying in the desert!!!")])).await;
                                let new_menu: i32 = Functions::multi_3(player, npc, &arr!([s("When did she go into the desert?"), s("What did she go into the desert for?"), s("Is there a reward if I get her back?")])).await;
                                if new_menu == 0 {
                                    self.irena_dialogue(player, npc, TouristTrapIrene::WHENDIDSHEGO).await;
                                } else if new_menu == 1 {
                                    self.irena_dialogue(player, npc, TouristTrapIrene::WHATDIDSHEGO).await;
                                } else if new_menu == 2 {
                                    self.irena_dialogue(player, npc, TouristTrapIrene::REWARD).await;
                                }
                            }
                        }
                        1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 => {
                            Functions::npcsay(player, npc, &arr!([s("Please bring my daughter back to me."), s("She is most likely lost in the Desert somewhere."), s("I miss her so much...."), s("Wahhhhh!"), s("*Sob*")])).await;
                        }
                        9 => {
                            if !player.get_carried_items().has_catalog_id_2(ItemId::ANA_IN_A_BARREL.id(), &Optional::of(&Some(false))) {
                                Functions::npcsay(player, npc, &arr!([s("Please bring my daughter back to me."), s("She is most likely lost in the Desert somewhere."), s("I miss her so much...."), s("Wahhhhh!"), s("*Sob*")])).await;
                            } else {
                                Functions::npcsay(player, npc, &arr!([s("Hey, great you've found Ana!")])).await;
                                Functions::mes(&arr!([s("You show Irena the barrel with Ana in it.")]));
                                Functions::delay_1(3).await;
                                player.get_carried_items().remove(&Item::new(ItemId::ANA_IN_A_BARREL.id()));
                                player.update_quest_stage_questinterface_int(&self.up(), 10);
                                let ana: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::ANA.id(), player.get_x(), player.get_y(), 60000);
                                ana.teleport(player.get_x(), player.get_y() + 1);
                                if !ana.is_null() {
                                    Functions::delay().await;
                                    player.message(&s("@gre@Ana: Hey great, there's my Mum!"));
                                    Functions::npcsay(player, &ana, &arr!([s("Great! Thanks for getting me out of that mine!"), s("And that barrel wasn't too bad anyway!"), s("Pop by again sometime, I'm sure we'll have a barrel of laughs!"), s("Oh! I nearly forgot, here's a key I found in the tunnels."), s("It might be of some use to you, not sure what it opens.")])).await;
                                    Functions::give(player, ItemId::WROUGHT_IRON_KEY.id(), 1);
                                    Functions::mes(&arr!([s("Ana spots Irena and waves...")]));
                                    Functions::delay_1(3).await;
                                    Functions::npcsay(player, &ana, &arr!([s("Hi Mum!"), s("Sorry, I have to go now!")])).await;
                                    ana.remove();
                                }
                                Functions::npcsay(player, npc, &arr!([s("Hi Ana!")])).await;
                                self.reward_menu(player, npc, true).await;
                                player.get_cache().remove(&s("tried_ana_barrel"));
                            }
                        }
                        10 => {
                            if player.get_cache().has_key(&s("advanced1")) {
                                self.last_reward_menu(player, npc, true).await;
                            } else {
                                self.reward_menu(player, npc, true).await;
                            }
                        }
                        -1 => {
                            player.message(&s("Irena seems happy now that her daugher has returned home."));
                            Functions::npcsay(player, npc, &arr!([s("Thanks so much for returning my daughter to me."), s("I expect that she will go on another trip soon though."), s("She is the adventurous type...a bit like yourself really!"), s("Ok, see you around then!")])).await;
                            player.message(&s("Irena goes back to work."));
                        }
                        _ => {}
                    }
                }
                match c_id {
                    TouristTrapIrene::WHENDIDSHEGO => {
                        Functions::npcsay(player, npc, &arr!([s("*Sob*"), s("She went in there just a few days ago, "), s("She said she would be back yesterday."), s("And she's not...")])).await;
                        let menu: i32 = Functions::multi_3(player, npc, &arr!([s("What did she go into the desert for?"), s("Is there a reward if I get her back?"), s("I'll look for your daughter.")])).await;
                        if menu == 0 {
                            self.irena_dialogue(player, npc, TouristTrapIrene::WHATDIDSHEGO).await;
                        } else if menu == 1 {
                            self.irena_dialogue(player, npc, TouristTrapIrene::REWARD).await;
                        } else if menu == 2 {
                            self.irena_dialogue(player, npc, TouristTrapIrene::LOOKFORDAUGHTER).await;
                        }
                    }
                    TouristTrapIrene::WHATDIDSHEGO => {
                        Functions::npcsay(player, npc, &arr!([s("She was just travelling, a tourist you might say."), s("*Sob* She said she would be safe and now she could be..")])).await;
                        player.message(&s("Irena's bottom lip trembles a little."));
                        Functions::npcsay(player, npc, &arr!([s("*Whhhhhaaaaa*")])).await;
                        player.message(&s("Irena cries her heart out in front of you."));
                        let menu_what: i32 = Functions::multi_3(player, npc, &arr!([s("When did she go into the desert?"), s("Is there a reward if I get her back?"), s("I'll look for your daughter.")])).await;
                        if menu_what == 0 {
                            self.irena_dialogue(player, npc, TouristTrapIrene::WHENDIDSHEGO).await;
                        } else if menu_what == 1 {
                            self.irena_dialogue(player, npc, TouristTrapIrene::REWARD).await;
                        } else if menu_what == 2 {
                            self.irena_dialogue(player, npc, TouristTrapIrene::LOOKFORDAUGHTER).await;
                        }
                    }
                    TouristTrapIrene::REWARD => {
                        Functions::npcsay(player, npc, &arr!([player.get_text(&s("TouristTrapIreneWellYesYoullHaveMyGratitude")), s("And I'm sure that Ana will also be very pleased!"), s("And I may see if I can get a small reward together..."), s("But I cannot promise anything."), s("So does that mean that you'll look for her then?")])).await;
                        let reward_menu: i32 = Functions::multi_3(player, npc, &arr!([s("Oh, Ok, I'll get your daughter back for you."), s("No, sorry, I'm just too busy!")])).await;
                        if reward_menu == 0 {
                            self.irena_dialogue(player, npc, TouristTrapIrene::GETBACKDAUGHTER).await;
                        } else if reward_menu == 1 {
                            Functions::npcsay(player, npc, &arr!([s("Oh really, can't I persuade you in anyway?")])).await;
                        }
                    }
                    TouristTrapIrene::LOOKFORDAUGHTER => {
                        Functions::npcsay(player, npc, &arr!([s("That would be very good of you."), s("You would have the gratitude of a very loving mother."), s("Are you sure you want to take on that responsibility?")])).await;
                        let look_menu: i32 = Functions::multi_3(player, npc, &arr!([s("Oh, Ok, I'll get your daughter back for you."), s("No, sorry, I'm just too busy!")])).await;
                        if look_menu == 0 {
                            self.irena_dialogue(player, npc, TouristTrapIrene::GETBACKDAUGHTER).await;
                        } else if look_menu == 1 {
                            Functions::npcsay(player, npc, &arr!([s("Oh really, can't I persuade you in anyway?")])).await;
                        }
                    }
                    TouristTrapIrene::GETBACKDAUGHTER => {
                        Functions::npcsay(player, npc, &arr!([s("That would be great!"), s("That's really very nice of you!"), s("She was wearing a red silk scarf when she left.")])).await;
                        player.update_quest_stage_questinterface_int(&self.up(), 1);
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn last_reward_menu<'a>(&'a self, player: &'a Player, npc: &'a Npc, show_irena_dialogue: bool) -> Later<'a, ()> {
        Box::pin(async move {
            if show_irena_dialogue {
                Functions::npcsay(player, npc, &arr!([s("Thank you very much for returning my daughter to me."), s("I'm really very grateful..."), s("I would like to reward you for your bravery and daring."), s("I can offer you increased knowledge in one of the following areas.")])).await;
            }
            let orig_xp_reward: XPReward = Quest::TOURIST_TRAP().get().reward().get_xp_rewards().at(0);
            let xp_reward: XPReward = null();
            let last_reward_menu: i32 = Functions::multi_4(player, npc, false, &arr!([s("Fletching."), s("Agility."), s("Smithing."), s("Thieving")])).await;
            if last_reward_menu == 0 {
                self.skill_reward(player, npc, &Skill::FLETCHING().get(), false).await;
            } else if last_reward_menu == 1 {
                self.skill_reward(player, npc, &Skill::AGILITY().get(), false).await;
            } else if last_reward_menu == 2 {
                self.skill_reward(player, npc, &Skill::SMITHING().get(), false).await;
            } else if last_reward_menu == 3 {
                self.skill_reward(player, npc, &Skill::THIEVING().get(), false).await;
            }
        })
    }
    pub fn reward_menu<'a>(&'a self, player: &'a Player, npc: &'a Npc, show_irena_dialogue: bool) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, npc, &arr!([s("Thank you very much for returning my daughter to me."), s("I'm really very grateful..."), s("I would like to reward you for your bravery and daring."), s("I can offer you increased knowledge in two of the following areas.")])).await;
            let reward_menu: i32 = Functions::multi_4(player, npc, false, &arr!([s("Fletching."), s("Agility."), s("Smithing."), s("Thieving")])).await;
            if reward_menu == 0 {
                self.skill_reward(player, npc, &Skill::FLETCHING().get(), true).await;
            } else if reward_menu == 1 {
                self.skill_reward(player, npc, &Skill::AGILITY().get(), true).await;
            } else if reward_menu == 2 {
                self.skill_reward(player, npc, &Skill::SMITHING().get(), true).await;
            } else if reward_menu == 3 {
                self.skill_reward(player, npc, &Skill::THIEVING().get(), true).await;
            }
        })
    }
    pub fn skill_reward<'a>(&'a self, player: &'a Player, npc: &'a Npc, skill: &'a Skill, is_first: bool) -> Later<'a, ()> {
        Box::pin(async move {
            let orig_xp_reward: XPReward = Quest::TOURIST_TRAP().get().reward().get_xp_rewards().at(0);
            let xp_reward: XPReward = orig_xp_reward.copy_to(skill);
            Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            Functions::mes(&arr!([cat!("You advance your stat in ", StringUtil::convert_to_title_case(&skill.name()), ".")]));
            Functions::delay_1(3).await;
            if !is_first {
                player.send_quest_complete(ServerConstantsQuests::TOURIST_TRAP).await;
                if player.get_cache().has_key(&s("advanced1")) {
                    player.get_cache().remove(&s("advanced1"));
                }
            } else {
                Functions::mes(&arr!([s("Ok, now choose your second skil.")]));
                Functions::delay_1(3).await;
                if !player.get_cache().has_key(&s("advanced1")) {
                    player.get_cache().store(&s("advanced1"), Some(true));
                }
                self.last_reward_menu(player, npc, false).await;
            }
        })
    }
    pub fn mercenary_dialogue<'a>(&'a self, player: &'a Player, npc: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::MERCENARY.id() {
                if c_id == -1 {
                    match player.get_quest_stage_questinterface(&self.up()) {
                        0 => {
                            if player.get_carried_items().has_catalog_id_2(ItemId::METAL_KEY.id(), &Optional::of(&Some(false))) {
                                Functions::npcsay(player, npc, &arr!([s("Move along now..we've had enough of your sort!")])).await;
                                return;
                            }
                            Functions::npcsay(player, npc, &arr!([s("Yeah, what do you want?")])).await;
                            let menu: i32 = Functions::multi_3(player, npc, &arr!([s("What is this place?"), s("What are you guarding?")])).await;
                            if menu == 0 {
                                self.mercenary_dialogue(player, npc, TouristTrapMercenary::PLACE_START).await;
                            } else if menu == 1 {
                                self.mercenary_dialogue(player, npc, TouristTrapMercenary::GUARDING_FIRST).await;
                            }
                        }
                        1 | 2 | 3 | 4 | 5 => {
                            if player.get_carried_items().has_catalog_id_2(ItemId::METAL_KEY.id(), &Optional::of(&Some(false))) || player.get_location().in_tourist_trap_cave() {
                                Functions::npcsay(player, npc, &arr!([s("Move along now..we've had enough of your sort!")])).await;
                                return;
                            }
                            if player.get_quest_stage_questinterface(&self.up()) == 1 && player.get_cache().has_key(&s("first_kill_captn")) && player.get_cache().get_boolean(&s("first_kill_captn")).unwrap() {
                                let mut completed: bool = false;
                                if !player.get_cache().has_key(&s("mercenary_bet")) {
                                    Functions::npcsay(player, npc, &arr!([s("Well, you've killed our Captain."), s("I guess you've proved yourself in combat."), s("However, you've left a horrible mess now."), s("And it's gonna cost you for us to clean it up."), s("Let's say 20 gold and we won't have to get rough with you?")])).await;
                                    let opts: i32 = Functions::multi_4(player, npc, false, &arr!([s("Yeah, ok, I'll give you 20 gold."), s("I'll give you 15, that's all you're gettin'"), s("You can whistle for you money, I'll take you all on.")])).await;
                                    if opts == 0 {
                                        Functions::say_3(player, npc, &arr!([s("Yeah, ok, I'll give you 20 gold.")])).await;
                                        if Functions::ifheld_3(player, ItemId::COINS.id(), 20) {
                                            player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 20));
                                            Functions::npcsay(player, npc, &arr!([s("Good! Seeya, we have some cleaning to do.")])).await;
                                            completed = true;
                                        } else {
                                            Functions::npcsay(player, npc, &arr!([s("You don't have the gold and now we're gonna teach you a lesson.")])).await;
                                            Functions::mes(&arr!([s("The Guards search you!")]));
                                            Functions::delay_1(3).await;
                                            self.mercenary_dialogue(player, npc, TouristTrapMercenary::LEAVE_DESERT).await;
                                            completed = true;
                                        }
                                    } else if opts == 1 {
                                        Functions::say_3(player, npc, &arr!([s("I'll give you 15, that's all you're gettin'")])).await;
                                        if Functions::ifheld_3(player, ItemId::COINS.id(), 15) {
                                            player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 15));
                                            Functions::npcsay(player, npc, &arr!([s("Ok, we'll take fifteen, you push a hard bargain!")])).await;
                                            completed = true;
                                        } else {
                                            Functions::npcsay(player, npc, &arr!([s("You don't have the gold and now we're gonna teach you a lesson.")])).await;
                                            Functions::mes(&arr!([s("The Guards search you!")]));
                                            Functions::delay_1(3).await;
                                            self.mercenary_dialogue(player, npc, TouristTrapMercenary::LEAVE_DESERT).await;
                                            completed = true;
                                        }
                                    } else if opts == 2 {
                                        Functions::say_3(player, npc, &arr!([s("You can whistle for your money, I'll take you all on.")])).await;
                                        Functions::npcsay(player, npc, &arr!([s("Ok, that's it, we're gonna teach you a lesson.")])).await;
                                        Functions::mes(&arr!([s("The Guards search you!")]));
                                        Functions::delay_1(3).await;
                                        self.mercenary_dialogue(player, npc, TouristTrapMercenary::LEAVE_DESERT).await;
                                        completed = true;
                                    }
                                } else {
                                    Functions::say_3(player, npc, &arr!([s("Hey, I've come to collect my bet!")])).await;
                                    Functions::npcsay(player, npc, &arr!([s("Well, I guess congratulations are in order.")])).await;
                                    Functions::say_3(player, npc, &arr!([s("Thanks!")])).await;
                                    Functions::npcsay(player, npc, &arr!([s("And we'll only charge the paltry sum of..erm...")])).await;
                                    Functions::mes(&arr!([s("The guards starts to do some mental calculations...")]));
                                    Functions::delay_1(3).await;
                                    Functions::mes(&arr!([s("You can see his brow furrow and he starts to sweat profusely")]));
                                    Functions::delay_1(3).await;
                                    match player.get_cache().get_int(&s("mercenary_bet")) {
                                        5 => {
                                            Functions::npcsay(player, npc, &arr!([s("Five gold for cleaning up the mess."), s("You have won 1 Gold piece!")])).await;
                                            Functions::give(player, ItemId::COINS.id(), 1);
                                        }
                                        10 => {
                                            Functions::npcsay(player, npc, &arr!([s("10 gold for cleaning up the mess."), s("You have won 2 Gold pieces!")])).await;
                                            Functions::give(player, ItemId::COINS.id(), 2);
                                        }
                                        15 => {
                                            Functions::npcsay(player, npc, &arr!([s("15 gold for cleaning up the mess."), s("You have won 4 Gold pieces!")])).await;
                                            Functions::give(player, ItemId::COINS.id(), 4);
                                        }
                                        20 => {
                                            Functions::npcsay(player, npc, &arr!([s("20 gold for cleaning up the mess."), s("You have won 10 Gold pieces!")])).await;
                                            Functions::give(player, ItemId::COINS.id(), 10);
                                        }
                                        _ => {}
                                    }
                                    Functions::npcsay(player, npc, &arr!([s("Well done..!"), s("Ha, ha, ha ha!")])).await;
                                    player.message(&s("The guards walk off chuckling to themselves."));
                                    completed = true;
                                }
                                if completed {
                                    player.get_cache().store(&s("first_kill_captn"), Some(false));
                                }
                                return;
                            }
                            Functions::npcsay(player, npc, &arr!([s("Yeah, what do you want?")])).await;
                            let option: i32 = Functions::multi_3(player, npc, &arr!([s("What is this place?"), s("What are you guarding?"), s("I'm looking for a woman called Ana, have you seen her?")])).await;
                            if option == 0 {
                                self.mercenary_dialogue(player, npc, TouristTrapMercenary::PLACE_START).await;
                            } else if option == 1 {
                                self.mercenary_dialogue(player, npc, TouristTrapMercenary::GUARDING_FIRST).await;
                            } else if option == 2 {
                                self.mercenary_dialogue(player, npc, TouristTrapMercenary::ANA_FIRST).await;
                            }
                        }
                        6 | 7 | 8 | 9 | 10 => {
                            Functions::npcsay(player, npc, &arr!([s("Move along now..we've had enough of your sort!")])).await;
                        }
                        -1 => {
                            Functions::npcsay(player, npc, &arr!([s("What're you looking at?")])).await;
                        }
                        _ => {}
                    }
                }
                match c_id {
                    TouristTrapMercenary::THROW_PLAYER => {
                        Functions::npcsay(player, npc, &arr!([s("Don't try to fool me, you don't have five gold coins!"), s("Before you try to bribe someone, make sure you have the money effendi!")])).await;
                        self.mercenary_dialogue(player, npc, TouristTrapMercenary::LEAVE_DESERT).await;
                    }
                    TouristTrapMercenary::THROW_PRISON => {
                        Functions::mes(&arr!([s("The Guards search you!")]));
                        Functions::delay_1(3).await;
                        let rand: i32 = DataConversions::random(0, 3);
                        if player.get_carried_items().has_catalog_id_2(ItemId::CELL_DOOR_KEY.id(), &Optional::of(&Some(false))) && rand == 0 {
                            player.message(&s("The guards find the cell door key and remove it!"));
                            player.get_carried_items().remove(&Item::new(ItemId::CELL_DOOR_KEY.id()));
                        }
                        if player.get_carried_items().has_catalog_id_2(ItemId::METAL_KEY.id(), &Optional::of(&Some(false))) && rand == 1 {
                            player.message(&s("The guards find the main gate key and remove it!"));
                            player.get_carried_items().remove(&Item::new(ItemId::METAL_KEY.id()));
                        }
                        Functions::mes(&arr!([s("More guards rush to catch you.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You are roughed up a bit by the guards as you're manhandlded to a cell.")]));
                        Functions::delay_1(3).await;
                        if !npc.is_null() {
                            Functions::npcsay(player, npc, &arr!([s("Into the cell you go! I hope this teaches you a lesson.")])).await;
                        }
                        player.teleport(89, 801);
                    }
                    TouristTrapMercenary::LEAVE_DESERT => {
                        Functions::npcsay(player, npc, &arr!([s("Guards, guards!")])).await;
                        if !npc.in_combat() {
                            npc.set_chasing(player);
                        }
                        Functions::mes(&arr!([s("Nearby guards quickly grab you and rough you up a bit.")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, npc, &arr!([s("Let's see how good you are with desert survival techniques!")])).await;
                        Functions::mes(&arr!([s("You're bundled into the back of a cart and blindfolded...")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("Sometime later you wake up in the desert.")]));
                        Functions::delay_1(3).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::BOWL_OF_WATER.id(), &Optional::of(&Some(false))) {
                            Functions::npcsay(player, npc, &arr!([s("You won't be needing that water any more!")])).await;
                            Functions::mes(&arr!([s("The guards throw your water away...")]));
                            Functions::delay_1(3).await;
                            player.get_carried_items().remove(&Item::new(ItemId::BOWL_OF_WATER.id()));
                        }
                        let desert_loc: Point = self.f().desert_tp_points.get().at(DataConversions::get_random().below(self.f().desert_tp_points.get().len()));
                        player.teleport(desert_loc.get_x(), desert_loc.get_y());
                    }
                    TouristTrapMercenary::PLACE_START => {
                        Functions::npcsay(player, npc, &arr!([s("It's none of your business now get lost.")])).await;
                        let menu: i32 = Functions::multi_3(player, npc, &arr!([s("Perhaps five gold coins will make it my business?"), s("Ok, thanks.")])).await;
                        if menu == 0 {
                            Functions::npcsay(player, npc, &arr!([s("It certainly will!")])).await;
                            if Functions::ifheld_3(player, ItemId::COINS.id(), 5) {
                                player.message(&s("The guard takes the five gold coins."));
                                player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 5));
                                Functions::npcsay(player, npc, &arr!([s("Now then, what did you want to know?")])).await;
                                let second_menu: i32 = Functions::multi_3(player, npc, &arr!([s("What is this place?"), s("What are you guarding?")])).await;
                                if second_menu == 0 {
                                    self.mercenary_dialogue(player, npc, TouristTrapMercenary::PLACE_SECOND).await;
                                } else if second_menu == 1 {
                                    self.mercenary_dialogue(player, npc, TouristTrapMercenary::GUARDING_SECOND).await;
                                }
                            } else {
                                self.mercenary_dialogue(player, npc, TouristTrapMercenary::THROW_PLAYER).await;
                            }
                        } else if menu == 1 {
                            Functions::npcsay(player, npc, &arr!([s("Yeah, whatever!")])).await;
                        }
                    }
                    TouristTrapMercenary::PLACE_SECOND => {
                        Functions::npcsay(player, npc, &arr!([s("It's just a mining camp. Prisoners are sent here from Al Kharid."), s("They serve out their sentence by mining."), s("Most prisoners will end their days here, surrounded by desert.")])).await;
                        Functions::say_3(player, npc, &arr!([s("So you could almost say that they got their... 'just desserts'")])).await;
                        Functions::npcsay(player, npc, &arr!([s("You could say that...")])).await;
                        Functions::mes(&arr!([s("There is an awkward pause")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, npc, &arr!([s("But it wouldn't be very funny.")])).await;
                        Functions::mes(&arr!([s("There is another awkward pause.")]));
                        Functions::delay_1(3).await;
                        Functions::say_3(player, npc, &arr!([s("When they talk about the silence of the desert,"), s("this must be what they mean.")])).await;
                        player.message(&s("The guard starts losing interest in the conversation."));
                        let options: i32 = Functions::multi_3(player, npc, &arr!([s("Can I take a look around the place?"), s("Ok thanks.")])).await;
                        if options == 0 {
                            Functions::npcsay(player, npc, &arr!([s("Not really. The Captain won't let you in the compound."), s("He's the only one who has the key to the gate."), s("And if you talk to him, he'll probably just order us to kill you."), s("Unless...")])).await;
                            let new_menu: i32 = Functions::multi_3(player, npc, &arr!([s("Does the Captain order you to kill a lot of people?"), s("Unless what?")])).await;
                            if new_menu == 0 {
                                self.mercenary_dialogue(player, npc, TouristTrapMercenary::ORDER_KILL_PEOPLE).await;
                            } else if new_menu == 1 {
                                Functions::npcsay(player, npc, &arr!([s("Unless he has a use for you."), s("He's been trying to track down a someone called 'Al Zaba Bhasim'."), s("You could offer to catch him and that might put you in his good books?")])).await;
                                let tenth_menu: i32 = Functions::multi_3(player, npc, &arr!([s("Where would I find this Al Zaba Bhasim?"), s("Ok thanks.")])).await;
                                if tenth_menu == 0 {
                                    Functions::npcsay(player, npc, &arr!([s("Well, he could be anywhere, he's a nomadic desert dweller."), s("However, he is frequently to be found to the west in the "), s("hospitality of the tenti's.")])).await;
                                    let eleventh_menu: i32 = Functions::multi_4(player, npc, false, &arr!([s("The Tenti's, who are they?"), s("Ok thanks.")])).await;
                                    if eleventh_menu == 0 {
                                        Functions::say_3(player, npc, &arr!([s("The Tenti's, who are they?")])).await;
                                        Functions::npcsay(player, npc, &arr!([s("Well, we're not really sure what they're proper name is."), s("But they live in tents so we call them the 'Tenti's'.")])).await;
                                        let twelft_menu: i32 = Functions::multi_4(player, npc, false, &arr!([s("Ok thanks."), s("Is Al Zaba Bhasim very tough?")])).await;
                                        if twelft_menu == 0 {
                                            Functions::say_3(player, npc, &arr!([s("Ok, thanks.")])).await;
                                            Functions::npcsay(player, npc, &arr!([s("Yeah, whatever!")])).await;
                                        } else if twelft_menu == 1 {
                                            Functions::say_3(player, npc, &arr!([s("Is Al Zaba Bhasim very tough?")])).await;
                                            Functions::npcsay(player, npc, &arr!([s("Well, I'm not sure, but by all accounts, he is a slippery fellow."), s("The Captain has been trying to capture him for years."), s("A bit of a waste of time if you ask me."), s("Anyway, I have to get going, I do have work to do.")])).await;
                                            player.message(&s("The guard walks off."));
                                        }
                                    } else if eleventh_menu == 1 {
                                        Functions::say_3(player, npc, &arr!([s("Ok, thanks.")])).await;
                                        Functions::npcsay(player, npc, &arr!([s("Yeah, whatever!")])).await;
                                    }
                                } else if tenth_menu == 1 {
                                    Functions::npcsay(player, npc, &arr!([s("Yeah, whatever!")])).await;
                                }
                            }
                        } else if options == 1 {
                            Functions::npcsay(player, npc, &arr!([s("Yeah, whatever!")])).await;
                        }
                    }
                    TouristTrapMercenary::ORDER_KILL_PEOPLE => {
                        player.message(&s("The guard snorts."));
                        Functions::npcsay(player, npc, &arr!([s("*Snort*"), s("Just about anyone who talks to him."), s("Unless he has a use for you, he'll probably just order us to kill you."), s("And it's such a horrible job cleaning up the mess afterwards.")])).await;
                        let sixth_menu: i32 = Functions::multi_3(player, npc, &arr!([s("Not to mention the senseless waste of human life."), s("Ok thanks.")])).await;
                        if sixth_menu == 0 {
                            Functions::npcsay(player, npc, &arr!([s("Heh?")])).await;
                            Functions::mes(&arr!([s("The guard looks at you with a confused stare...")]));
                            Functions::delay_1(3).await;
                            let seventh_menu: i32 = Functions::multi_4(player, npc, false, &arr!([s("It doesn't sound as if you respect your Captain much."), s("Ok thanks.")])).await;
                            if seventh_menu == 0 {
                                Functions::say_3(player, npc, &arr!([s("It doesn't sound is if you respect your Captain much.")])).await;
                                Functions::npcsay(player, npc, &arr!([s("Well, to be honest.")])).await;
                                Functions::mes(&arr!([s("The guard looks around conspiratorially.")]));
                                Functions::delay_1(3).await;
                                Functions::npcsay(player, npc, &arr!([s("We think he's not exactly as brave as he makes out."), s("But we have to follow his orders."), s("If someone called him a coward, "), s("or managed to trick him into a one-on-one duel."), s("Many of us bet that he'll be slaughtered in double quick time."), s("And all the men agreed that they wouldn't intervene.")])).await;
                                let eight_menu: i32 = Functions::multi_4(player, npc, false, &arr!([s("Can I have a bet on that?"), s("Ok Thanks.")])).await;
                                if eight_menu == 0 {
                                    Functions::say_3(player, npc, &arr!([s("Can I have a bet on that?")])).await;
                                    if player.get_cache().has_key(&s("mercenary_bet")) {
                                        Functions::npcsay(player, npc, &arr!([s("Sorry, we've already taken your bet, wouldn't want any cheating now."), s("Anyway, I have to get back to work. See ya around...")])).await;
                                        return;
                                    }
                                    Functions::npcsay(player, npc, &arr!([s("Well, if you think you stand a chance, sure."), s("But remember, if he gives us an order, we have to obey.")])).await;
                                    let ninth_menu: i32 = Functions::multi_3(player, npc, &arr!([s("I'll bet 5 gold that I win."), s("I'll bet 10 gold that I win."), s("I'll bet 15 gold that I win."), s("I'll bet 20 gold that I win."), s("Ok, thanks.")])).await;
                                    if ninth_menu >= 0 && ninth_menu <= 3 {
                                        let mut bet_amount: i32 = 5;
                                        let mut recv_amount: i32 = 6;
                                        if ninth_menu == 0 {
                                            bet_amount = 5;
                                            recv_amount = 6;
                                        } else if ninth_menu == 1 {
                                            bet_amount = 10;
                                            recv_amount = 12;
                                        } else if ninth_menu == 2 {
                                            bet_amount = 15;
                                            recv_amount = 19;
                                        } else if ninth_menu == 3 {
                                            bet_amount = 20;
                                            recv_amount = 30;
                                        }
                                        if Functions::ifheld_3(player, ItemId::COINS.id(), bet_amount) {
                                            Functions::npcsay(player, npc, &arr!([s("Great, I'll take that bet.")])).await;
                                            player.message(&cat!("You hand over ", bet_amount, " gold coins."));
                                            player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), bet_amount));
                                            Functions::npcsay(player, npc, &arr!([cat!("Ok, if you win, you'll get ", recv_amount, "gold back.")])).await;
                                            player.get_cache().set(&s("mercenary_bet"), bet_amount);
                                        }
                                        Functions::npcsay(player, npc, &arr!([s("Anyway, I have to get going, I do have work to do.")])).await;
                                        player.message(&s("The guard walks off."));
                                    } else if ninth_menu == 4 {
                                        Functions::npcsay(player, npc, &arr!([s("Yeah, whatever!")])).await;
                                    }
                                } else if eight_menu == 1 {
                                    Functions::say_3(player, npc, &arr!([s("Ok, thanks.")])).await;
                                    Functions::npcsay(player, npc, &arr!([s("Yeah, whatever!")])).await;
                                }
                            } else if seventh_menu == 1 {
                                Functions::say_3(player, npc, &arr!([s("Ok, thanks.")])).await;
                                Functions::npcsay(player, npc, &arr!([s("Yeah, whatever!")])).await;
                            }
                        } else if sixth_menu == 1 {
                            Functions::npcsay(player, npc, &arr!([s("Yeah, whatever!")])).await;
                        }
                    }
                    TouristTrapMercenary::GUARDING_FIRST => {
                        Functions::npcsay(player, npc, &arr!([s("Get lost before I chop off your head!")])).await;
                        let chop_menu: i32 = Functions::multi_4(player, npc, false, &arr!([s("Ok thanks."), s("Perhaps these five gold coins will sweeten your mood?")])).await;
                        if chop_menu == 0 {
                            Functions::say_3(player, npc, &arr!([s("Ok, thanks.")])).await;
                            Functions::npcsay(player, npc, &arr!([s("Yeah, whatever!")])).await;
                        } else if chop_menu == 1 {
                            Functions::say_3(player, npc, &arr!([s("Perhaps these five gold coins will sweeten your mood?")])).await;
                            if Functions::ifheld_3(player, ItemId::COINS.id(), 5) {
                                Functions::npcsay(player, npc, &arr!([s("Well, it certainly will help...")])).await;
                                player.message(&s("The guard takes the five gold coins."));
                                player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 5));
                                Functions::npcsay(player, npc, &arr!([s("Now then, what did you want to know?")])).await;
                                let know_menu: i32 = Functions::multi_3(player, npc, &arr!([s("What is this place?"), s("What are you guarding?"), s("I'm looking for a woman called Ana, have you seen her?")])).await;
                                if know_menu == 0 {
                                    self.mercenary_dialogue(player, npc, TouristTrapMercenary::PLACE_SECOND).await;
                                } else if know_menu == 1 {
                                    self.mercenary_dialogue(player, npc, TouristTrapMercenary::GUARDING_SECOND).await;
                                } else if know_menu == 2 {
                                    self.mercenary_dialogue(player, npc, TouristTrapMercenary::ANA_SECOND).await;
                                }
                            } else {
                                self.mercenary_dialogue(player, npc, TouristTrapMercenary::THROW_PLAYER).await;
                            }
                        }
                    }
                    TouristTrapMercenary::GUARDING_SECOND => {
                        Functions::npcsay(player, npc, &arr!([s("Well, if you have to know, we're making sure that no prisoners get out.")])).await;
                        Functions::mes(&arr!([s("The guard gives you a disaproving look.")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, npc, &arr!([s("And to make sure that unauthorised people don't get in.")])).await;
                        Functions::mes(&arr!([s("The guard looks around nervously.")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, npc, &arr!([s("You'd better go now before the Captain orders us to kill you.")])).await;
                        let gmenu: i32 = Functions::multi_4(player, npc, false, &arr!([s("Does the Captain order you to kill a lot of people?"), s("Ok Thanks.")])).await;
                        if gmenu == 0 {
                            Functions::say_3(player, npc, &arr!([s("Does the Captain order you to kill a lot of people?")])).await;
                            self.mercenary_dialogue(player, npc, TouristTrapMercenary::ORDER_KILL_PEOPLE).await;
                        } else if gmenu == 2 {
                            Functions::say_3(player, npc, &arr!([s("Ok, thanks.")])).await;
                            Functions::npcsay(player, npc, &arr!([s("Yeah, whatever!")])).await;
                        }
                    }
                    TouristTrapMercenary::ANA_FIRST => {
                        Functions::npcsay(player, npc, &arr!([s("No, now get lost!")])).await;
                        let alt_menu: i32 = Functions::multi_3(player, npc, &arr!([s("Perhaps five gold coins will help you remember?"), s("Ok, thanks.")])).await;
                        if alt_menu == 0 {
                            Functions::npcsay(player, npc, &arr!([s("Hmm, it might help!")])).await;
                            if Functions::ifheld_3(player, ItemId::COINS.id(), 5) {
                                player.message(&s("The guards takes the five gold coins."));
                                player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 5));
                                Functions::npcsay(player, npc, &arr!([s("Now then, what did you want to know?")])).await;
                                let ana_menu: i32 = Functions::multi_3(player, npc, &arr!([s("I'm looking for a woman called Ana, have you seen her?"), s("What is this place?"), s("What are you guarding?")])).await;
                                if ana_menu == 0 {
                                    self.mercenary_dialogue(player, npc, TouristTrapMercenary::ANA_SECOND).await;
                                } else if ana_menu == 1 {
                                    self.mercenary_dialogue(player, npc, TouristTrapMercenary::PLACE_SECOND).await;
                                } else if ana_menu == 2 {
                                    self.mercenary_dialogue(player, npc, TouristTrapMercenary::GUARDING_SECOND).await;
                                }
                            } else {
                                self.mercenary_dialogue(player, npc, TouristTrapMercenary::THROW_PLAYER).await;
                            }
                        } else if alt_menu == 1 {
                            Functions::npcsay(player, npc, &arr!([s("Yeah, whatever!")])).await;
                        }
                    }
                    TouristTrapMercenary::ANA_SECOND => {
                        Functions::npcsay(player, npc, &arr!([s("Hmm, well, we get a lot of people in here."), s("But not many women though..."), s("Saw one come in last week...."), s("But I don't know if it's the woman you're looking for?")])).await;
                        let last_menu: i32 = Functions::multi_3(player, npc, &arr!([s("What is this place?"), s("What are you guarding?")])).await;
                        if last_menu == 0 {
                            self.mercenary_dialogue(player, npc, TouristTrapMercenary::PLACE_SECOND).await;
                        } else if last_menu == 1 {
                            self.mercenary_dialogue(player, npc, TouristTrapMercenary::GUARDING_SECOND).await;
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn mercenary_captain_dialogue<'a>(&'a self, player: &'a Player, npc: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::MERCENARY_CAPTAIN.id() {
                if c_id == -1 {
                    match player.get_quest_stage_questinterface(&self.up()) {
                        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | -1 => {
                            if player.get_carried_items().has_catalog_id_2(ItemId::METAL_KEY.id(), &Optional::of(&Some(false))) {
                                Functions::npcsay(player, npc, &arr!([s("Move along now...we've had enough of your sort!")])).await;
                                return;
                            }
                            player.message(&s("You approach the Mercenary Captain."));
                            let menu: i32 = Functions::multi_3(player, npc, &arr!([s("Hello."), s("You there!"), s("Hey ugly!")])).await;
                            if menu == 0 {
                                Functions::npcsay(player, npc, &arr!([s("Be off Effendi, you are not wanted around here.")])).await;
                                let be: i32 = Functions::multi_3(player, npc, &arr!([s("That's rude, I ought to teach you some manners."), s("I 'll offer you something in return for your time.")])).await;
                                if be == 0 {
                                    Functions::npcsay(player, npc, &arr!([s("Oh yes! How might you do that?"), s("You seem little more than a gutter dweller."), s("How could you teach me manners?")])).await;
                                    let manners: i32 = Functions::multi_4(player, npc, false, &arr!([s("With my right fist and a good deal of force."), s("Err, sorry, I thought I was talking to someone else.")])).await;
                                    if manners == 0 {
                                        Functions::say_3(player, npc, &arr!([s("With my good right arm and a good deal of force.")])).await;
                                        Functions::npcsay(player, npc, &arr!([s("Oh yes, ready your weapon then!"), s("I'm sure you won't mind if my men join in?"), s("Har, har, har!"), s("Guards, kill this gutter dwelling slime.")])).await;
                                        self.captain_want_to_throw_player(player, npc).await;
                                    } else if manners == 1 {
                                        Functions::say_3(player, npc, &arr!([s("Err, sorry, I thought I was talking to someone else.")])).await;
                                        Functions::npcsay(player, npc, &arr!([s("Well, Effendi, you do need to be carefull of what you say to people."), s("Or they may take it the wrong way."), s("Thankfully, I'm very understanding."), s("I'll just let me guards deal with you."), s("Guards, teach this desert weed some manners.")])).await;
                                        self.captain_want_to_throw_player(player, npc).await;
                                    }
                                } else if be == 1 {
                                    Functions::npcsay(player, npc, &arr!([s("Hmmm, oh yes, what might that be?")])).await;
                                    let menus: i32 = Functions::multi_3(player, npc, &arr!([s("I have some gold."), s("There must be something that I can do for you?")])).await;
                                    if menus == 0 {
                                        Functions::npcsay(player, npc, &arr!([s("Ha, ha, ha! You come to a mining camp and offer us gold!"), s("Thanks effendi, but we have all the gold that we'll ever need."), s("Now be off with you,"), s("before we reduce you to a bloody mess on the sand.")])).await;
                                        let option: i32 = Functions::multi_3(player, npc, &arr!([s("There must be something that I can do for you?"), s("You don't scare me!")])).await;
                                        if option == 0 {
                                            self.mercenary_captain_dialogue(player, npc, TouristTrapMercenaryCaptain::MUSTBESOMETHINGICANDO).await;
                                        } else if option == 1 {
                                            self.mercenary_captain_dialogue(player, npc, TouristTrapMercenaryCaptain::DONTSCAREME).await;
                                        }
                                    } else if menus == 1 {
                                        self.mercenary_captain_dialogue(player, npc, TouristTrapMercenaryCaptain::MUSTBESOMETHINGICANDO).await;
                                    }
                                }
                            } else if menu == 1 {
                                Functions::npcsay(player, npc, &arr!([s("How dare you talk to me like that!"), s("Explain your business quickly..."), s("or my guards will slay you where you stand.")])).await;
                                player.message(&s("Some guards close in around you."));
                                let third_menu: i32 = Functions::multi_3(player, npc, &arr!([s("I'm lost, can you help me?"), s("What are you guarding?")])).await;
                                if third_menu == 0 {
                                    Functions::mes(&arr!([s("The captain smiles broadly and with a sickening voice says.")]));
                                    Functions::delay_1(3).await;
                                    Functions::npcsay(player, npc, &arr!([s("We are not a charity effendi,"), s("Be off with you before I have your head removed from your body.")])).await;
                                    let lost_menu: i32 = Functions::multi_3(player, npc, &arr!([s("What are you guarding?"), s("You don't scare me!")])).await;
                                    if lost_menu == 0 {
                                        self.mercenary_captain_dialogue(player, npc, TouristTrapMercenaryCaptain::GUARDING).await;
                                    } else if lost_menu == 1 {
                                        self.mercenary_captain_dialogue(player, npc, TouristTrapMercenaryCaptain::DONTSCAREME).await;
                                    }
                                } else if third_menu == 1 {
                                    self.mercenary_captain_dialogue(player, npc, TouristTrapMercenaryCaptain::GUARDING).await;
                                }
                            } else if menu == 2 {
                                Functions::npcsay(player, npc, &arr!([s("I will not tolerate such insults.."), player.get_text(&s("TouristTrapMercenaryCaptainGuardsKillThem"))])).await;
                                Functions::mes(&arr!([s("The captain marches away in disgust leaving his guards to tackle you.")]));
                                Functions::delay_1(3).await;
                                self.captain_want_to_throw_player(player, npc).await;
                            }
                        }
                        _ => {}
                    }
                }
                match c_id {
                    TouristTrapMercenaryCaptain::GUARDING => {
                        Functions::npcsay(player, npc, &arr!([s("Effendi..."), s("For just one second, imagine that it's none of your business!"), s("Also imagine having your limbs pulled from your body one at a time."), s("Now, what was the question again?")])).await;
                        let fourth_menu: i32 = Functions::multi_3(player, npc, &arr!([s("Do you have sand in your ears, I said, 'What are you guarding?'"), s("You don't scare me!")])).await;
                        if fourth_menu == 0 {
                            Functions::npcsay(player, npc, &arr!([s("Why....you ignorant, rude and eternally damned infidel,")])).await;
                            player.message(&s("The captain seems very agitated with what you just said."));
                            Functions::npcsay(player, npc, &arr!([s("Guards, kill this infidel!")])).await;
                            self.captain_want_to_throw_player(player, npc).await;
                        } else if fourth_menu == 1 {
                            self.mercenary_captain_dialogue(player, npc, TouristTrapMercenaryCaptain::DONTSCAREME).await;
                        }
                    }
                    TouristTrapMercenaryCaptain::DONTSCAREME => {
                        Functions::npcsay(player, npc, &arr!([s("Well, perhaps I can try a little harder."), s("Guards, kill this infidel.")])).await;
                        self.captain_want_to_throw_player(player, npc).await;
                    }
                    TouristTrapMercenaryCaptain::MUSTBESOMETHINGICANDO => {
                        player.message(&s("The Captain ponders a moment and then looks at you critically."));
                        Functions::npcsay(player, npc, &arr!([s("You could bring me the head of Al Zaba Bhasim."), s("He is the leader of the notorius desert bandits, they plague us daily."), s("You should find them west of here."), s("You should have no problem in finishing them all off."), s("Do this for me and maybe I will consider helping you.")])).await;
                        if !player.get_cache().has_key(&s("find_al_bhasim")) {
                            player.get_cache().store(&s("find_al_bhasim"), Some(true));
                        }
                        let do_this: i32 = Functions::multi_3(player, npc, &arr!([s("Consider it done."), s("I don't think I can do that.")])).await;
                        if do_this == 0 {
                            Functions::npcsay(player, npc, &arr!([s("Good...run along then."), s("You stand around flapping your tongue chatting like an insane camel.")])).await;
                        } else if do_this == 1 {
                            Functions::npcsay(player, npc, &arr!([s("Hmm, well yes, I did consider that you might not be right for the job."), s("Be off with you then before I turn my men loose on you.")])).await;
                            let no: i32 = Functions::multi_4(player, npc, false, &arr!([s("I guess you can't fight your own battles then?"), s("Ok, I'll move on.")])).await;
                            if no == 0 {
                                Functions::say_3(player, npc, &arr!([s("I guess you can't fight your own battles then?")])).await;
                                player.message(&s("The men around you fall silent and the Captain silently fumes."));
                                Functions::delay_1(3).await;
                                player.message(&s("All eyes turn to the Captain..."));
                                Functions::npcsay(player, npc, &arr!([s("Very well, if you're challenging me, let's get on with it!")])).await;
                                player.message(&s("The guards gather around to watch the fight."));
                                npc.set_chasing(player);
                            } else if no == 1 {
                                Functions::say_3(player, npc, &arr!([s("Ok, I'll be moving along then.")])).await;
                                Functions::npcsay(player, npc, &arr!([s("Effendi, I think you'll find that is the "), s("wisest decision you have made today.")])).await;
                            }
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn slave_dialogue<'a>(&'a self, player: &'a Player, npc: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::MINING_SLAVE.id() {
                if c_id == -1 {
                    match player.get_quest_stage_questinterface(&self.up()) {
                        0 | 1 => {
                            Functions::npcsay(player, npc, &arr!([s("You look like a new 'recruit'."), s("How long have you been here?")])).await;
                            let menu: i32 = Functions::multi_3(player, npc, &arr!([s("I've just arrived."), s("Oh, I've been here ages.")])).await;
                            if menu == 0 {
                                Functions::npcsay(player, npc, &arr!([s("Yeah, it looks like it as well.")])).await;
                                self.slave_dialogue(player, npc, TouristTrapSlave::NEWRECRUIT).await;
                            } else if menu == 1 {
                                Functions::npcsay(player, npc, &arr!([s("That's funny, I haven't seen you around here before."), s("You're clothes look too clean for you to have been here ages.")])).await;
                                let second_menu: i32 = Functions::multi_3(player, npc, &arr!([s("Ok, you caught me out."), s("The guards allow me to clean my clothes.")])).await;
                                if second_menu == 0 {
                                    Functions::npcsay(player, npc, &arr!([s("Ah ha! I knew it! A new recruit then?")])).await;
                                    self.slave_dialogue(player, npc, TouristTrapSlave::NEWRECRUIT).await;
                                } else if second_menu == 1 {
                                    Functions::npcsay(player, npc, &arr!([s("Oh, a special relationship with the guards heh?"), s("How very nice of them."), s("Maybe you could persuade them to let me out of here?")])).await;
                                    Functions::mes(&arr!([s("The slave swaggers of with a sarcastic smirk on his face.")]));
                                    Functions::delay_1(3).await;
                                }
                            }
                        }
                        2 => {
                            Functions::npcsay(player, npc, &arr!([s("Hello again, are you ready to unlock my chains?")])).await;
                            let opt: i32 = Functions::multi_3(player, npc, &arr!([s("Yeah, Ok, let's give it a go."), s("I need to do some other things first.")])).await;
                            if opt == 0 {
                                self.slave_dialogue(player, npc, TouristTrapSlave::GIVEITAGO).await;
                            } else if opt == 1 {
                                Functions::npcsay(player, npc, &arr!([s("Ok, fair enough, let me know when you want to give it another go.")])).await;
                            }
                        }
                        3 => {
                            Functions::npcsay(player, npc, &arr!([s("Do you have the Desert Clothes yet?")])).await;
                            self.necessary_stuff_slave(player, npc).await;
                        }
                        4 | 5 | 6 | 7 | 8 | 9 | 10 | -1 => {
                            if player.get_location().in_tourist_trap_cave() {
                                Functions::npcsay(player, npc, &arr!([s("Can't you see I'm busy?")])).await;
                                if (!player.get_carried_items().get_equipment().has_equipped(ItemId::SLAVES_ROBE_BOTTOM.id()) || !player.get_carried_items().get_equipment().has_equipped(ItemId::SLAVES_ROBE_TOP.id())) && player.get_quest_stage_questinterface(&self.up()) != -1 {
                                    player.message(&s("A guard notices you and starts running after you."));
                                    let mut npc_n: Npc = Functions::ifnearvisnpc(player, NpcId::MERCENARY.id(), 10);
                                    if npc_n.is_null() {
                                        npc_n = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::MERCENARY.id(), player.get_x(), player.get_y(), 60000);
                                        Functions::delay_1(2).await;
                                    }
                                    Functions::npcsay(player, &npc_n, &arr!([s("Hey! You're no slave!")])).await;
                                    npc_n.start_combat(player);
                                    Functions::mes(&arr!([s("The Guards search you!")]));
                                    Functions::delay_1(3).await;
                                    if player.get_carried_items().has_catalog_id_2(ItemId::CELL_DOOR_KEY.id(), &Optional::of(&Some(false))) {
                                        player.message(&s("The guards find the cell door key and remove it!"));
                                        player.get_carried_items().remove(&Item::new(ItemId::CELL_DOOR_KEY.id()));
                                    }
                                    Functions::mes(&arr!([s("Some guards rush to help their comrade.")]));
                                    Functions::delay_1(3).await;
                                    Functions::mes(&arr!([s("You are roughed up a bit by the guards as you're manhandlded into a cell.")]));
                                    Functions::delay_1(3).await;
                                    Functions::npcsay(player, &npc_n, &arr!([s("Into the cell you go! I hope this teaches you a lesson.")])).await;
                                    if player.get_quest_stage_questinterface(&self.up()) >= 9 {
                                        player.teleport(74, 3626);
                                    } else {
                                        player.teleport(89, 801);
                                    }
                                }
                            } else if player.get_carried_items().has_catalog_id_2(ItemId::SLAVES_ROBE_BOTTOM.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::SLAVES_ROBE_TOP.id(), &Optional::of(&Some(false))) {
                                Functions::npcsay(player, npc, &arr!([s("Not much to do here but mine all day long.")])).await;
                            } else {
                                Functions::npcsay(player, npc, &arr!([s("Oh bother, I was caught by the guards again..."), s("Listen, if you can get me some Desert Clothes,"), s(" I'll trade you for my slaves clothes again.."), s("Do you want to trade?")])).await;
                                let trade: i32 = Functions::multi_3(player, npc, &arr!([s("Yes, I'll trade."), s("No thanks...")])).await;
                                if trade == 0 {
                                    self.necessary_stuff_slave(player, npc).await;
                                } else if trade == 1 {
                                    Functions::npcsay(player, npc, &arr!([s("Ok, fair enough, let me know if you change your mind though.")])).await;
                                }
                            }
                        }
                        _ => {}
                    }
                }
                match c_id {
                    TouristTrapSlave::NEWRECRUIT => {
                        Functions::npcsay(player, npc, &arr!([s("It's a shame that I won't be around long enough to get to know you."), s("I'm making a break for it today."), s("I have a plan to get out of here!"), s("It's amazing in it's sophistication.")])).await;
                        let third_menu: i32 = Functions::multi_3(player, npc, &arr!([s("What are those big wooden doors in the corner of the compound?"), s("Oh yes, that sounds interesting.")])).await;
                        if third_menu == 0 {
                            Functions::npcsay(player, npc, &arr!([s("They lead to an underground mine,"), s("but you really don't want to go down there."), s("I've only seen slaves and guards go down there,"), s("I never see the slaves come back up."), s("At least up here you have a nice view and a bit of sun.")])).await;
                            Functions::mes(&arr!([s("The slave smiles at you happily and then goes back to his work.")]));
                            Functions::delay_1(3).await;
                        } else if third_menu == 1 {
                            Functions::npcsay(player, npc, &arr!([s("Yes, it is actually."), s("I have all the details figured out except for one.")])).await;
                            let four: i32 = Functions::multi_4(player, npc, false, &arr!([s("What's that then?"), s("Oh, that's a shame.")])).await;
                            if four == 0 {
                                Functions::say_3(player, npc, &arr!([s("What's that then?")])).await;
                                Functions::mes(&arr!([s("The slave shakes his arms and the chains rattle loudly.")]));
                                Functions::delay_1(3).await;
                                Functions::npcsay(player, npc, &arr!([s("These bracelets, I can't seem to get them off."), s("If I could get them off, I'd be able to climb my way"), s("out of here.")])).await;
                                let five: i32 = Functions::multi_3(player, npc, &arr!([s("I can try to undo them for you."), s("That's ridiculous, you're talking rubbish.")])).await;
                                if five == 0 {
                                    self.slave_dialogue(player, npc, TouristTrapSlave::UNDOTHEM).await;
                                } else if five == 1 {
                                    Functions::npcsay(player, npc, &arr!([s("No, it's true, I can make a break for it"), s("If I can just get these bracelets off.")])).await;
                                    let six: i32 = Functions::multi_3(player, npc, &arr!([s("Good luck!"), s("I can try to undo them for you.")])).await;
                                    if six == 0 {
                                        Functions::npcsay(player, npc, &arr!([s("Thanks...same to you.")])).await;
                                    } else if six == 1 {
                                        self.slave_dialogue(player, npc, TouristTrapSlave::UNDOTHEM).await;
                                    }
                                }
                            } else if four == 1 {
                                Functions::say_3(player, npc, &arr!([s("Oh, that's a shame..."), s("Still, 'worse things happen at sea right?'")])).await;
                                Functions::npcsay(player, npc, &arr!([s("You've obviously never worked as a slave"), s("...in a mining camp..."), s("...in the middle of the desert")])).await;
                                Functions::say_3(player, npc, &arr!([s("Well I suppose I'd better be getting on my way now...")])).await;
                                player.message(&s("The slave nods in agreement and goes back to work."));
                            }
                        }
                    }
                    TouristTrapSlave::UNDOTHEM => {
                        Functions::npcsay(player, npc, &arr!([s("Really, that would be great...")])).await;
                        Functions::mes(&arr!([s("The slave looks at you strangely.")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, npc, &arr!([s("Hang on a minute...I suppose you want something for doing this?"), s("The last time I did a trade in this place,"), s("I nearly lost the shirt from my back!")])).await;
                        let trade: i32 = Functions::multi_4(player, npc, false, &arr!([s("It's funny you should say that..."), s("That sounds awful.")])).await;
                        if trade == 0 {
                            Functions::say_3(player, npc, &arr!([s("It's funny you should say that actually.")])).await;
                            Functions::mes(&arr!([s("The slave looks at you blankly.")]));
                            Functions::delay_1(3).await;
                            Functions::npcsay(player, npc, &arr!([s("Yeah, go on!")])).await;
                            Functions::say_3(player, npc, &arr!([s("If I can get the chains off, you have to give me something, ok?")])).await;
                            Functions::npcsay(player, npc, &arr!([s("Sure, what do you want?")])).await;
                            Functions::say_3(player, npc, &arr!([s("I want your clothes!"), s("I can dress like a slave and gain access to the mine area to scout it out.")])).await;
                            Functions::npcsay(player, npc, &arr!([s("Blimey! You're either incredibly brave or incredibly stupid."), s("But what would I wear if you take my clothes?"), s("Get me some nice desert clothes and I'll think about it?"), s("Do you still want to try and undo the locks for me?")])).await;
                            player.update_quest_stage_questinterface_int(&self.up(), 2);
                            player.get_cache().remove(&s("first_kill_captn"));
                            player.get_cache().remove(&s("mercenary_bet"));
                            let go: i32 = Functions::multi_3(player, npc, &arr!([s("Yeah, Ok, let's give it a go."), s("I need to do some other things first.")])).await;
                            if go == 0 {
                                self.slave_dialogue(player, npc, TouristTrapSlave::GIVEITAGO).await;
                            } else if go == 1 {
                                Functions::npcsay(player, npc, &arr!([s("Ok, fair enough, let me know when you want to give it another go.")])).await;
                            }
                        } else if trade == 1 {
                            Functions::say_3(player, npc, &arr!([s("That sounds awful.")])).await;
                            Functions::npcsay(player, npc, &arr!([s("Yeah, bunch of no hopers, tried to rob me blind."), s("But I guess that's what you get when you deal with convicts.")])).await;
                        }
                    }
                    TouristTrapSlave::GIVEITAGO => {
                        Functions::npcsay(player, npc, &arr!([s("Great!")])).await;
                        Functions::mes(&arr!([s("You use some nearby bits of wood and wire to try and pick the lock.")]));
                        Functions::delay_1(3).await;
                        let attempt1: i32 = DataConversions::random(0, 1);
                        if attempt1 == 0 {
                            Functions::mes(&arr!([s("You fail!")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("You didn't manage to pick the lock this time, would you like another go?")]));
                            Functions::delay_1(3).await;
                            let another_go: i32 = Functions::multi(player, &arr!([s("Yeah, I'll give it another go."), s("I'll try something different instead.")])).await;
                            if another_go == 0 {
                                Functions::mes(&arr!([s("You use some nearby bits of wood and wire to try and pick the lock.")]));
                                Functions::delay_1(3).await;
                                let attempt2: i32 = DataConversions::random(0, 1);
                                if attempt2 == 0 {
                                    Functions::mes(&arr!([s("You fail!")]));
                                    Functions::delay_1(3).await;
                                    let mercenary: Npc = Functions::ifnearvisnpc(player, NpcId::MERCENARY.id(), 15);
                                    if !mercenary.is_null() {
                                        Functions::mes(&arr!([s("A nearby guard spots you!")]));
                                        Functions::delay_1(3).await;
                                        Functions::npcsay(player, npc, &arr!([s("Oh oh!")])).await;
                                        Functions::npcsay(player, &mercenary, &arr!([s("Oi, what are you two doing?")])).await;
                                        mercenary.set_chasing(player);
                                        Functions::mes(&arr!([s("The Guards search you!")]));
                                        Functions::delay_1(3).await;
                                        Functions::mes(&arr!([s("More guards rush to catch you.")]));
                                        Functions::delay_1(3).await;
                                        Functions::mes(&arr!([s("You are roughed up a bit by the guards as you're manhandlded to a cell.")]));
                                        Functions::delay_1(3).await;
                                        Functions::npcsay(player, &mercenary, &arr!([s("Into the cell you go! I hope this teaches you a lesson.")])).await;
                                        player.teleport(89, 801);
                                    }
                                } else {
                                    self.succeed_free_slave(player, npc).await;
                                }
                            } else if another_go == 1 {
                                Functions::mes(&arr!([s("You decide to try something else.")]));
                                Functions::delay_1(3).await;
                                Functions::npcsay(player, npc, &arr!([s("Are you givin in already?")])).await;
                                Functions::say_3(player, npc, &arr!([s("I just want to try something else.")])).await;
                                Functions::npcsay(player, npc, &arr!([s("Ok, if you want to try again, let me know.")])).await;
                            }
                        } else {
                            self.succeed_free_slave(player, npc).await;
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn succeed_free_slave<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("You hear a satisfying 'click' as you tumble the lock mechanism.")]));
            Functions::delay_1(3).await;
            Functions::npcsay(player, npc, &arr!([s("Great! You did it!")])).await;
            self.necessary_stuff_slave(player, npc).await;
        })
    }
    pub fn necessary_stuff_slave<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_carried_items().has_catalog_id_2(ItemId::DESERT_SHIRT.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::DESERT_ROBE.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::DESERT_BOOTS.id(), &Optional::of(&Some(false))) {
                Functions::npcsay(player, npc, &arr!([s("Great! You have the Desert Clothes!")])).await;
                Functions::mes(&arr!([s("The slave starts getting undressed right in front of you.")]));
                Functions::delay_1(3).await;
                Functions::npcsay(player, npc, &arr!([s("Ok, here's the clothes, I won't need them anymore.")])).await;
                Functions::mes(&arr!([s("The slave gives you his dirty, flea infested robe.")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("The slave gives you his muddy, sweat soaked shirt.")]));
                Functions::delay_1(3).await;
                player.get_carried_items().remove(&Item::new(ItemId::DESERT_ROBE.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::SLAVES_ROBE_BOTTOM.id()));
                player.get_carried_items().remove(&Item::new(ItemId::DESERT_SHIRT.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::SLAVES_ROBE_TOP.id()));
                player.get_carried_items().remove(&Item::new(ItemId::DESERT_BOOTS.id()));
                let new_slave: Npc = Functions::changenpc(npc, NpcId::ESCAPING_MINING_SLAVE.id(), true);
                Functions::delay_1(2).await;
                self.delayed_return_slave(player, &new_slave);
                Functions::npcsay(player, &new_slave, &arr!([s("Right, I'm off! Good luck!")])).await;
                Functions::say_3(player, &new_slave, &arr!([s("Yeah, good luck to you too!")])).await;
                if player.get_quest_stage_questinterface(&self.up()) == 2 || player.get_quest_stage_questinterface(&self.up()) == 3 {
                    player.update_quest_stage_questinterface_int(&self.up(), 4);
                }
                return;
            }
            if !player.get_carried_items().has_catalog_id_2(ItemId::DESERT_SHIRT.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::DESERT_ROBE.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::DESERT_BOOTS.id(), &Optional::of(&Some(false))) {
                Functions::npcsay(player, npc, &arr!([s("I need a desert shirt, robe and boots if you want these clothes off me.")])).await;
            } else if !player.get_carried_items().has_catalog_id_2(ItemId::DESERT_SHIRT.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::DESERT_ROBE.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::DESERT_BOOTS.id(), &Optional::of(&Some(false))) {
                Functions::npcsay(player, npc, &arr!([s("I need desert robe and shirt if you want these clothes off me.")])).await;
            } else if !player.get_carried_items().has_catalog_id_2(ItemId::DESERT_SHIRT.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::DESERT_ROBE.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::DESERT_BOOTS.id(), &Optional::of(&Some(false))) {
                Functions::npcsay(player, npc, &arr!([s("I need a desert shirt and boots if you want these clothes off me.")])).await;
            } else if player.get_carried_items().has_catalog_id_2(ItemId::DESERT_SHIRT.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::DESERT_ROBE.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::DESERT_BOOTS.id(), &Optional::of(&Some(false))) {
                Functions::npcsay(player, npc, &arr!([s("I need desert robe and boots if you want these clothes off me.")])).await;
            } else if !player.get_carried_items().has_catalog_id_2(ItemId::DESERT_SHIRT.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::DESERT_ROBE.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::DESERT_BOOTS.id(), &Optional::of(&Some(false))) {
                Functions::npcsay(player, npc, &arr!([s("I need a desert shirt if you want these clothes off me.")])).await;
            } else if player.get_carried_items().has_catalog_id_2(ItemId::DESERT_SHIRT.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::DESERT_ROBE.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::DESERT_BOOTS.id(), &Optional::of(&Some(false))) {
                Functions::npcsay(player, npc, &arr!([s("I need desert robe if you want these clothes off me.")])).await;
            } else if player.get_carried_items().has_catalog_id_2(ItemId::DESERT_SHIRT.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::DESERT_ROBE.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::DESERT_BOOTS.id(), &Optional::of(&Some(false))) {
                Functions::npcsay(player, npc, &arr!([s("I need desert boots if you want these clothes off me.")])).await;
            }
            if player.get_quest_stage_questinterface(&self.up()) == 2 {
                player.update_quest_stage_questinterface_int(&self.up(), 3);
            }
        })
    }
    pub fn escaping_slave_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Hey, I'm trying to escape!"), s("You're attracting too much attention to me!"), s("See ya!")])).await;
        })
    }
    pub fn mercenary_inside_dialogue<'a>(&'a self, player: &'a Player, npc: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::MERCENARY_ESCAPEGATES.id() {
                if c_id == -1 {
                    if player.get_location().in_tourist_trap_cave() {
                        if !player.get_carried_items().get_equipment().has_equipped(ItemId::SLAVES_ROBE_BOTTOM.id()) || !player.get_carried_items().get_equipment().has_equipped(ItemId::SLAVES_ROBE_TOP.id()) {
                            player.message(&s("This guard looks as if he's been down here a while."));
                            Functions::npcsay(player, npc, &arr!([s("Hey, you're no slave!"), s("What are you doing down here?")])).await;
                            npc.set_chasing(player);
                            if player.get_quest_stage_questinterface(&self.up()) != -1 {
                                Functions::mes(&arr!([s("More guards rush to catch you.")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("You are roughed up a bit by the guards as you're manhandlded to a cell.")]));
                                Functions::delay_1(3).await;
                                Functions::npcsay(player, npc, &arr!([s("Into the cell you go! I hope this teaches you a lesson.")])).await;
                                player.teleport(89, 801);
                            }
                            return;
                        }
                        if player.get_quest_stage_questinterface(&self.up()) >= 9 || player.get_quest_stage_questinterface(&self.up()) == -1 {
                            player.message(&s("This guard looks as if he's been down here a while."));
                            Functions::npcsay(player, npc, &arr!([s("That pineapple was just delicious, many thanks."), s("I don't suppose you could get me another?")])).await;
                            player.message(&s("The guard looks at you pleadingly."));
                            return;
                        }
                        player.message(&s("This guard looks as if he's been down here a while."));
                        Functions::npcsay(player, npc, &arr!([s("Yeah, what do you want?")])).await;
                        let mama: i32 = Functions::multi_3(player, npc, &arr!([s("Er nothing really."), s("I'd like to mine in a different area.")])).await;
                        if mama == 0 {
                            Functions::npcsay(player, npc, &arr!([s("Ok...so move along and get on with your work.")])).await;
                        } else if mama == 1 {
                            Functions::npcsay(player, npc, &arr!([s("Oh, so you want to work in another area of the mine heh?")])).await;
                            Functions::mes(&arr!([s("The guard seems quite pleased with his rhetorical question.")]));
                            Functions::delay_1(3).await;
                            Functions::npcsay(player, npc, &arr!([s("Well, I can understand that, a change is as good as a rest they say.")])).await;
                            let menu: i32 = Functions::multi_3(player, npc, &arr!([s("Huh, fat chance of a rest for me."), s("Yes sir, you're quite right sir.")])).await;
                            if menu == 0 {
                                Functions::npcsay(player, npc, &arr!([s("You miserable whelp!"), s("Get back to work!")])).await;
                                player.damage(2);
                                player.message(&s("The guard cuffs you around head."));
                            } else if menu == 1 {
                                Functions::npcsay(player, npc, &arr!([s("Of course I'm right..."), s("And what goes around comes around as they say."), s("And it's been absolutely ages since I've had anything different to eat."), s("What I wouldn't give for some ripe and juicy pineapple for a change."), s("And those Tenti's have the best pineapple in this entire area.")])).await;
                                player.message(&s("The guard winks at you."));
                                Functions::npcsay(player, npc, &arr!([s("I'm sure you get my meaning...")])).await;
                                let pus: i32 = Functions::multi_3(player, npc, &arr!([s("How am I going to get some pineapples around here?"), s("Yes sir, we understand each other perfectly."), s("What are the 'Tenti's'?")])).await;
                                if pus == 0 {
                                    self.mercenary_inside_dialogue(player, npc, TouristTrapMercenaryInside::PINEAPPLES).await;
                                } else if pus == 1 {
                                    self.mercenary_inside_dialogue(player, npc, TouristTrapMercenaryInside::UNDERSTAND).await;
                                } else if pus == 2 {
                                    Functions::npcsay(player, npc, &arr!([s("Well, you really don't come from around here do you?"), s("The tenti's are what we call the nomadic people west of here."), s("They live in tents, so we call them the tenti's"), s("They have great pineapples!"), s("I'm sure you get my meaning...")])).await;
                                    let pus2: i32 = Functions::multi_3(player, npc, &arr!([s("How am I going to get some pineapples around here?"), s("Yes sir, we understand each other perfectly.")])).await;
                                    if pus2 == 0 {
                                        self.mercenary_inside_dialogue(player, npc, TouristTrapMercenaryInside::PINEAPPLES).await;
                                    } else if pus2 == 1 {
                                        self.mercenary_inside_dialogue(player, npc, TouristTrapMercenaryInside::UNDERSTAND).await;
                                    }
                                }
                            }
                        }
                        return;
                    }
                    player.message(&s("This guard looks as if he's been in the sun for a while."));
                    Functions::npcsay(player, npc, &arr!([s("Move along now...")])).await;
                }
                match c_id {
                    TouristTrapMercenaryInside::PINEAPPLES => {
                        if player.get_quest_stage_questinterface(&self.up()) == 4 {
                            player.update_quest_stage_questinterface_int(&self.up(), 5);
                        }
                        Functions::npcsay(player, npc, &arr!([s("Well, that's not my problem is it?"), s("Also, I know that you slaves trade your items down here."), s("I'm sure that if you're resourceful enough, you'll come up with the goods."), s("Now, get along and do some work, before we're both in for it.")])).await;
                    }
                    TouristTrapMercenaryInside::UNDERSTAND => {
                        if player.get_quest_stage_questinterface(&self.up()) == 4 {
                            player.update_quest_stage_questinterface_int(&self.up(), 5);
                        }
                        Functions::npcsay(player, npc, &arr!([s("Ok, good then.")])).await;
                        player.message(&s("The guard moves back to his post and winks at you knowingly."));
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn bedabin_nomad_dialogue<'a>(&'a self, player: &'a Player, npc: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::BEDABIN_NOMAD.id() {
                if c_id == -1 {
                    Functions::npcsay(player, npc, &arr!([s("Hello Effendi!"), s("How can I help you?")])).await;
                    let menu: i32 = Functions::multi_4(player, npc, false, &arr!([s("What is this place?"), s("Where is the Shantay Pass?"), s("Buy a jug of water - 5 Gold Pieces."), s("Buy a full waterskin - 20 Gold Pieces."), s("Buy a bucket of water - 20 Gold Pieces.")])).await;
                    if menu == 0 {
                        Functions::say_3(player, npc, &arr!([s("What is this place?")])).await;
                        self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::PLACE).await;
                    } else if menu == 1 {
                        Functions::say_3(player, npc, &arr!([s("Where is the Shantay Pass.")])).await;
                        self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::SHANTAYPASS).await;
                    } else if menu == 2 {
                        Functions::say_3(player, npc, &arr!([s("Buy a jug of water - 5 Gold Pieces.")])).await;
                        self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::JUGOFWATER).await;
                    } else if menu == 3 {
                        Functions::say_3(player, npc, &arr!([s("Buy a full waterskin - 25 Gold Pieces.")])).await;
                        self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::FULLWATERSKIN).await;
                    } else if menu == 4 {
                        Functions::say_3(player, npc, &arr!([s("Buy a bucket of water - 20 Gold Pieces.")])).await;
                        self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::BUCKETOFWATER).await;
                    }
                }
                match c_id {
                    TouristTrapBedabinNomad::BUCKETOFWATER => {
                        if Functions::ifheld_3(player, ItemId::COINS.id(), 20) {
                            Functions::mes(&arr!([s("You hand over 20 gold pieces.")]));
                            Functions::delay_1(3).await;
                            player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 20));
                            Functions::npcsay(player, npc, &arr!([s("Very well Effendi!")])).await;
                            Functions::mes(&arr!([s("You recieve a bucket of water.")]));
                            Functions::delay_1(3).await;
                            Functions::give(player, ItemId::BUCKET_OF_WATER.id(), 1);
                        } else {
                            Functions::mes(&arr!([s("Sorry Effendi, you don't seem to have the money.")]));
                            Functions::delay_1(3).await;
                        }
                        Functions::npcsay(player, npc, &arr!([s("How can I help you?")])).await;
                        let new_menu: i32 = Functions::multi_3(player, npc, &arr!([s("What is this place?"), s("Where is the Shantay Pass."), s("Buy a jug of water - 5 Gold Pieces."), s("Buy a full waterskin - 25 Gold Pieces."), s("Buy a bucket of water - 20 Gold Pieces.")])).await;
                        if new_menu == 0 {
                            self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::PLACE).await;
                        } else if new_menu == 1 {
                            self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::SHANTAYPASS).await;
                        } else if new_menu == 2 {
                            self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::JUGOFWATER).await;
                        } else if new_menu == 3 {
                            self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::FULLWATERSKIN).await;
                        } else if new_menu == 4 {
                            self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::BUCKETOFWATER).await;
                        }
                    }
                    TouristTrapBedabinNomad::FULLWATERSKIN => {
                        if Functions::ifheld_3(player, ItemId::COINS.id(), 25) {
                            Functions::mes(&arr!([s("You hand over 25 gold pieces.")]));
                            Functions::delay_1(3).await;
                            player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 25));
                            Functions::npcsay(player, npc, &arr!([s("Very well Effendi!")])).await;
                            Functions::mes(&arr!([s("You recieve a full waterskin.")]));
                            Functions::delay_1(3).await;
                            Functions::give(player, ItemId::FULL_WATER_SKIN.id(), 1);
                        } else {
                            Functions::mes(&arr!([s("Sorry Effendi, you don't seem to have the money.")]));
                            Functions::delay_1(3).await;
                        }
                        Functions::npcsay(player, npc, &arr!([s("How can I help you?")])).await;
                        let option: i32 = Functions::multi_3(player, npc, &arr!([s("What is this place?"), s("Where is the Shantay Pass."), s("Buy a jug of water - 5 Gold Pieces."), s("Buy a full waterskin - 25 Gold Pieces."), s("Buy a bucket of water - 20 Gold Pieces.")])).await;
                        if option == 0 {
                            self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::PLACE).await;
                        } else if option == 1 {
                            self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::SHANTAYPASS).await;
                        } else if option == 2 {
                            self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::JUGOFWATER).await;
                        } else if option == 3 {
                            self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::FULLWATERSKIN).await;
                        } else if option == 4 {
                            self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::BUCKETOFWATER).await;
                        }
                    }
                    TouristTrapBedabinNomad::JUGOFWATER => {
                        if Functions::ifheld_3(player, ItemId::COINS.id(), 5) {
                            Functions::mes(&arr!([s("You hand over 5 gold pieces.")]));
                            Functions::delay_1(3).await;
                            player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 5));
                            Functions::npcsay(player, npc, &arr!([s("Very well Effendi!")])).await;
                            Functions::mes(&arr!([s("You recieve a jug full or water.")]));
                            Functions::delay_1(3).await;
                            Functions::give(player, ItemId::JUG_OF_WATER.id(), 1);
                        } else {
                            Functions::mes(&arr!([s("Sorry Effendi, you don't seem to have the money.")]));
                            Functions::delay_1(3).await;
                        }
                        Functions::npcsay(player, npc, &arr!([s("How can I help you?")])).await;
                        let optiony: i32 = Functions::multi_3(player, npc, &arr!([s("What is this place?"), s("Where is the Shantay Pass."), s("Buy a jug of water - 5 Gold Pieces."), s("Buy a full waterskin - 25 Gold Pieces."), s("Buy a bucket of water - 20 Gold Pieces.")])).await;
                        if optiony == 0 {
                            self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::PLACE).await;
                        } else if optiony == 1 {
                            self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::SHANTAYPASS).await;
                        } else if optiony == 2 {
                            self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::JUGOFWATER).await;
                        } else if optiony == 3 {
                            self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::FULLWATERSKIN).await;
                        } else if optiony == 4 {
                            self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::BUCKETOFWATER).await;
                        }
                    }
                    TouristTrapBedabinNomad::PLACE => {
                        Functions::npcsay(player, npc, &arr!([s("This is the camp of the Bedabin."), s("Talk to our leader, Al Shabim, he'll be happy to chat.")])).await;
                        player.message(&s("We can sell you very reasonably priced water..."));
                        Functions::npcsay(player, npc, &arr!([s("How can I help you?")])).await;
                        let opt: i32 = Functions::multi_3(player, npc, &arr!([s("Where is the Shantay Pass."), s("Buy a jug of water - 5 Gold Pieces."), s("Buy a full waterskin - 25 Gold Pieces."), s("Buy a bucket of water - 20 Gold Pieces.")])).await;
                        if opt == 0 {
                            self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::SHANTAYPASS).await;
                        } else if opt == 1 {
                            self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::JUGOFWATER).await;
                        } else if opt == 2 {
                            self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::FULLWATERSKIN).await;
                        } else if opt == 3 {
                            self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::BUCKETOFWATER).await;
                        }
                    }
                    TouristTrapBedabinNomad::SHANTAYPASS => {
                        Functions::npcsay(player, npc, &arr!([s("It is North East of here effendi, across the trackless desert."), s("It will be a thirsty trip, can I interest you in a drink?"), s("How can I help you?")])).await;
                        let options: i32 = Functions::multi_3(player, npc, &arr!([s("Buy a jug of water - 5 Gold Pieces."), s("What is this place?"), s("Buy a full waterskin - 25 Gold Pieces."), s("Buy a bucket of water - 20 Gold Pieces.")])).await;
                        if options == 0 {
                            self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::JUGOFWATER).await;
                        } else if options == 1 {
                            self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::PLACE).await;
                        } else if options == 2 {
                            self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::FULLWATERSKIN).await;
                        } else if options == 3 {
                            self.bedabin_nomad_dialogue(player, npc, TouristTrapBedabinNomad::BUCKETOFWATER).await;
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn al_shabim_dialogue<'a>(player: &'a Player, npc: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::AL_SHABIM.id() {
                if c_id == -1 {
                    match player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) {
                        0 => {
                            Functions::npcsay(player, npc, &arr!([s("Hello Effendi!"), s("I am Al Shabim, greetings on behalf of the Bedabin nomads.")])).await;
                            let menu: i32 = Functions::multi_3(player, npc, &arr!([s("What is this place?"), s("Goodbye!")])).await;
                            if menu == 0 {
                                TouristTrap::al_shabim_dialogue(player, npc, TouristTrapAlShabim::WHATISTHISPLACE).await;
                            } else if menu == 1 {
                                Functions::npcsay(player, npc, &arr!([s("Very well, good day Effendi!")])).await;
                            }
                        }
                        1 | 2 | 3 | 4 => {
                            Functions::npcsay(player, npc, &arr!([s("Hello Effendi!"), s("I am Al Shabim, greetings on behalf of the Bedabin nomads.")])).await;
                            let mut menu_o: i32 = 0;
                            if player.get_cache().has_key(&s("find_al_bhasim")) && !player.get_carried_items().has_catalog_id_2(ItemId::METAL_KEY.id(), &Optional::of(&Some(false))) {
                                menu_o = Functions::multi_3(player, npc, &arr!([s("I am looking for Al Zaba Bhasim."), s("What is this place?")])).await;
                                if menu_o == 0 {
                                    Functions::npcsay(player, npc, &arr!([s("Huh! You have been talking to the guards at the mining camp."), s("Or worse, that cowardly mercenary captain."), s("Al Zaba Bhasim does not exist, he is a figment of their imagination!"), s("Go back and tell this captain that if he wants to find this man"), s("he should search for him personally."), s("See how much of his own time he would like to waste.")])).await;
                                } else if menu_o == 1 {
                                    TouristTrap::al_shabim_dialogue(player, npc, TouristTrapAlShabim::WHATISTHISPLACE).await;
                                }
                            } else {
                                menu_o = Functions::multi_3(player, npc, &arr!([s("What is this place?"), s("Goodbye!")])).await;
                                if menu_o == 0 {
                                    TouristTrap::al_shabim_dialogue(player, npc, TouristTrapAlShabim::WHATISTHISPLACE).await;
                                } else if menu_o == 1 {
                                    Functions::npcsay(player, npc, &arr!([s("Very well, good day Effendi!")])).await;
                                }
                            }
                        }
                        5 => {
                            Functions::npcsay(player, npc, &arr!([s("Hello Effendi!"), s("I am Al Shabim, greetings on behalf of the Bedabin nomads.")])).await;
                            let option: i32 = Functions::multi_3(player, npc, &arr!([s("I am looking for a pineapple."), s("What is this place?")])).await;
                            if option == 0 {
                                Functions::npcsay(player, npc, &arr!([s("Oh yes, well that is interesting."), s("Our sweet pineapples are renowned throughout the whole of Kharid !"), s("And I'll give you one if you do me a favour?")])).await;
                                Functions::say_3(player, npc, &arr!([s("Yes ?")])).await;
                                Functions::npcsay(player, npc, &arr!([s("Captain Siad at the mining camp is holding some secret information."), s("It is very important to us and we would like you to get it for us."), s("It gives details of an interesting, yet ancient weapon."), s("We would gladly share this information with you."), s("All you have to do is gain access to his private room upstairs."), s("We have a key for the chest that contains this information."), s("Are you interested in our deal?")])).await;
                                let opt: i32 = Functions::multi_3(player, npc, &arr!([s("Yes, I'm interested."), s("Not at the moment.")])).await;
                                if opt == 0 {
                                    Functions::npcsay(player, npc, &arr!([s("That's great Effendi!"), s("Here is a copy of the key that should give you access to the chest."), s("Bring us back the plans inside the chest, they should be sealed."), s("All haste to you Effendi!")])).await;
                                    Functions::give(player, ItemId::BEDOBIN_COPY_KEY.id(), 1);
                                    player.update_quest_stage(ServerConstantsQuests::TOURIST_TRAP, 6);
                                } else if opt == 1 {
                                    Functions::npcsay(player, npc, &arr!([s("Very well Effendi!")])).await;
                                }
                            } else if option == 1 {
                                TouristTrap::al_shabim_dialogue(player, npc, TouristTrapAlShabim::WHATISTHISPLACE).await;
                            }
                        }
                        6 | 7 => {
                            Functions::npcsay(player, npc, &arr!([s("Hello Effendi!")])).await;
                            if player.get_carried_items().has_catalog_id_2(ItemId::PROTOTYPE_THROWING_DART.id(), &Optional::of(&Some(false))) {
                                TouristTrap::al_shabim_dialogue(player, npc, TouristTrapAlShabim::MADE_WEAPON).await;
                            } else if player.get_carried_items().has_catalog_id_2(ItemId::TECHNICAL_PLANS.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::PROTOTYPE_THROWING_DART.id(), &Optional::of(&Some(false))) {
                                TouristTrap::al_shabim_dialogue(player, npc, TouristTrapAlShabim::HAVE_PLANS).await;
                            } else if player.get_carried_items().has_catalog_id_2(ItemId::BEDOBIN_COPY_KEY.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::TECHNICAL_PLANS.id(), &Optional::of(&Some(false))) {
                                Functions::npcsay(player, npc, &arr!([s("How are things going Effendi?")])).await;
                                let dede: i32 = Functions::multi_3(player, npc, &arr!([s("Very well thanks!"), s("Not so good actually!"), s("What is this place?"), s("Goodbye!")])).await;
                                if dede == 0 {
                                    if !player.get_cache().has_key(&s("tech_plans")) {
                                        Functions::npcsay(player, npc, &arr!([s("Well, hurry along and get those plans for me.")])).await;
                                    } else {
                                        Functions::npcsay(player, npc, &arr!([s("I really need those plans!")])).await;
                                    }
                                } else if dede == 1 {
                                    if !player.get_cache().has_key(&s("tech_plans")) {
                                        Functions::npcsay(player, npc, &arr!([s("Well, first you need to get those plans from Captain Siad.")])).await;
                                    } else {
                                        Functions::npcsay(player, npc, &arr!([s("Bring me the plans from Captain Siad's office...they're in a chest.")])).await;
                                    }
                                } else if dede == 2 {
                                    TouristTrap::al_shabim_dialogue(player, npc, TouristTrapAlShabim::WHATISTHISPLACE).await;
                                } else if dede == 3 {
                                    Functions::npcsay(player, npc, &arr!([s("Very well, good day Effendi!")])).await;
                                }
                            } else if player.get_cache().has_key(&s("tech_plans")) {
                                let keke: i32 = Functions::multi_3(player, npc, &arr!([s("I've lost the key and the plans!"), s("What is this place?"), s("Goodbye!")])).await;
                                if keke == 0 {
                                    Functions::npcsay(player, npc, &arr!([s("How very careless of you!")])).await;
                                    player.message(&s("Al Shabim thinks for a moment."));
                                    Functions::npcsay(player, npc, &arr!([s("The Captain may have some new plans drawn up."), s("Go back and see if you can collect them."), s("Here is the key you'll need for the chest!")])).await;
                                    player.message(&s("Al Shabim gives you another key."));
                                    Functions::give(player, ItemId::BEDOBIN_COPY_KEY.id(), 1);
                                } else if keke == 1 {
                                    TouristTrap::al_shabim_dialogue(player, npc, TouristTrapAlShabim::WHATISTHISPLACE).await;
                                } else if keke == 2 {
                                    Functions::npcsay(player, npc, &arr!([s("Very well, good day Effendi!")])).await;
                                }
                            } else {
                                let kaka: i32 = Functions::multi_3(player, npc, &arr!([s("I've lost the key!"), s("What is this place?"), s("Goodbye!")])).await;
                                if kaka == 0 {
                                    Functions::npcsay(player, npc, &arr!([s("How very careless of you!"), s("Here is another key, don't lose it this time !")])).await;
                                    player.message(&s("Al Shabim gives you another key."));
                                    Functions::give(player, ItemId::BEDOBIN_COPY_KEY.id(), 1);
                                } else if kaka == 1 {
                                    TouristTrap::al_shabim_dialogue(player, npc, TouristTrapAlShabim::WHATISTHISPLACE).await;
                                } else if kaka == 2 {
                                    Functions::npcsay(player, npc, &arr!([s("Very well, good day Effendi!")])).await;
                                }
                            }
                        }
                        8 | 9 | 10 | -1 => {
                            if player.get_carried_items().has_catalog_id_2(ItemId::PROTOTYPE_THROWING_DART.id(), &Optional::of(&Some(false))) {
                                Functions::npcsay(player, npc, &arr!([s("Hello Effendi!"), s("Wonderful, I see you have made the new weapon!"), s("Where did you get this from Effendi!"), s("I'll have to confiscate this for your own safety!")])).await;
                                player.get_carried_items().remove(&Item::new(ItemId::PROTOTYPE_THROWING_DART.id()));
                                return;
                            }
                            if player.get_carried_items().has_catalog_id_2(ItemId::TECHNICAL_PLANS.id(), &Optional::of(&Some(false))) {
                                Functions::npcsay(player, npc, &arr!([s("Hello Effendi!")])).await;
                                TouristTrap::al_shabim_dialogue(player, npc, TouristTrapAlShabim::HAVE_PLANS).await;
                                return;
                            }
                            if player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) == 8 {
                                Functions::npcsay(player, npc, &arr!([s("Hello Effendi!"), s("Many thanks with your help previously Effendi!")])).await;
                                if player.get_carried_items().has_catalog_id_2(ItemId::TENTI_PINEAPPLE.id(), &Optional::of(&Some(false))) {
                                    let mopt: i32 = Functions::multi_3(player, npc, &arr!([s("What is this place?"), s("Goodbye!")])).await;
                                    if mopt == 0 {
                                        TouristTrap::al_shabim_dialogue(player, npc, TouristTrapAlShabim::WHATISTHISPLACE).await;
                                    } else if mopt == 1 {
                                        Functions::npcsay(player, npc, &arr!([s("Very well, good day Effendi!")])).await;
                                    }
                                } else {
                                    let mopt: i32 = Functions::multi_3(player, npc, &arr!([s("I am looking for a pineapple."), s("What is this place?")])).await;
                                    if mopt == 0 {
                                        Functions::npcsay(player, npc, &arr!([s("Here is another pineapple, try not to lose this one.")])).await;
                                        player.message(&s("Al Shabim gives you another pineapple."));
                                        Functions::give(player, ItemId::TENTI_PINEAPPLE.id(), 1);
                                    } else if mopt == 1 {
                                        TouristTrap::al_shabim_dialogue(player, npc, TouristTrapAlShabim::WHATISTHISPLACE).await;
                                    }
                                }
                            } else {
                                Functions::npcsay(player, npc, &arr!([s("Hello Effendi!"), s("Many thanks with your help previously Effendi!"), s("I am Al Shabim, greetings on behalf of the Bedabin nomads.")])).await;
                                let mopt: i32 = Functions::multi_3(player, npc, &arr!([s("What is this place?"), s("Goodbye!")])).await;
                                if mopt == 0 {
                                    TouristTrap::al_shabim_dialogue(player, npc, TouristTrapAlShabim::WHATISTHISPLACE).await;
                                } else if mopt == 1 {
                                    Functions::npcsay(player, npc, &arr!([s("Very well, good day Effendi!")])).await;
                                }
                            }
                        }
                        _ => {}
                    }
                }
                match c_id {
                    TouristTrapAlShabim::WHATISTHISPLACE => {
                        Functions::npcsay(player, npc, &arr!([s("This is the home of the Bedabin, "), s("We're a peaceful tribe of desert dwellers."), s("Some idiots call us 'Tenti's', a childish name borne of ignorance."), s("We're renowned for surviving in the harshest desert climate."), s("We also grow the 'Bedabin ambrosia.'..."), s("A pineapple of such delicious sumptiousness that it defies description."), s("Take a look around our camp if you like!")])).await;
                        let menu: i32 = Functions::multi_3(player, npc, &arr!([s("Ok Thanks!"), s("What is there to do around here?")])).await;
                        if menu == 0 {
                            Functions::npcsay(player, npc, &arr!([s("Good day Effendi!")])).await;
                        } else if menu == 1 {
                            Functions::npcsay(player, npc, &arr!([s("Well, we are all very busy most of the time tending to the pineapples."), s("They are grown in a secret location."), s("To stop thieves from raiding our most precious prize.")])).await;
                        }
                    }
                    TouristTrapAlShabim::HAVE_PLANS => {
                        Functions::npcsay(player, npc, &arr!([s("Aha! I see you have the plans."), s("This is great!"), s("However, these plans do indeed look very technical"), s("My people have further need of your skills."), s("If you can help us to manufacture this item,"), s("we will share it's secret with you."), s("Does this deal interest you effendi?")])).await;
                        let tati: i32 = Functions::multi_3(player, npc, &arr!([s("Yes, I'm very interested."), s("No, sorry.")])).await;
                        if tati == 0 {
                            if player.get_carried_items().has_catalog_id_2(ItemId::BRONZE_BAR.id(), &Optional::of(&Some(false))) && Functions::ifheld_3(player, ItemId::FEATHER.id(), 10) {
                                Functions::npcsay(player, npc, &arr!([s("Aha! I see you have the items we need!"), s("Are you still willing to help make the weapon?")])).await;
                                let make: i32 = Functions::multi_3(player, npc, &arr!([s("Yes, I'm kind of curious."), s("No,sorry.")])).await;
                                if make == 0 {
                                    Functions::npcsay(player, npc, &arr!([s("Ok Effendi, you need to follow the plans."), s("You will need some special tools for this..."), s("There is a forge in the other tent."), s("You have my permision to use it, but show the plans to the guard."), s("You have the plans and the all the items needed, "), s("You should be able to complete the item on your own."), s("Please bring me the item when it is finished.")])).await;
                                    if player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) == 6 {
                                        player.update_quest_stage(ServerConstantsQuests::TOURIST_TRAP, 7);
                                    }
                                } else if make == 1 {
                                    Functions::npcsay(player, npc, &arr!([s("As you wish effendi!"), s("Come back if you change your mind!")])).await;
                                }
                            } else {
                                Functions::npcsay(player, npc, &arr!([s("Great, we need the following items."), s("A bar of pure bronze and 10 feathers."), s("Bring them to me and we'll continue to make the item.")])).await;
                            }
                        } else if tati == 1 {
                            Functions::npcsay(player, npc, &arr!([s("As you wish effendi!"), s("Come back if you change your mind!")])).await;
                        }
                    }
                    TouristTrapAlShabim::MADE_WEAPON => {
                        Functions::npcsay(player, npc, &arr!([s("Wonderful, I see you have made the new weapon!")])).await;
                        Functions::mes(&arr!([s("You show Al Shabim the prototype dart.")]));
                        Functions::delay_1(3).await;
                        player.get_carried_items().remove(&Item::new(ItemId::PROTOTYPE_THROWING_DART.id()));
                        Functions::npcsay(player, npc, &arr!([s("This is truly fantastic Effendi!")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::TECHNICAL_PLANS.id(), &Optional::of(&Some(false))) {
                            Functions::npcsay(player, npc, &arr!([s("We will take the technical plans for the weapon as well.")])).await;
                            player.get_carried_items().remove(&Item::new(ItemId::TECHNICAL_PLANS.id()));
                            Functions::mes(&arr!([s("You hand over the technical plans for the weapon.")]));
                            Functions::delay_1(3).await;
                        }
                        Functions::npcsay(player, npc, &arr!([s("We are forever grateful for this gift."), s("My advisors have discovered some secrets which we will share with you.")])).await;
                        Functions::mes(&arr!([s("Al Shabim's advisors show you some advanced techniques for making the new weapon.")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, npc, &arr!([s("Oh, and here is your pineapple!")])).await;
                        Functions::give(player, ItemId::TENTI_PINEAPPLE.id(), 1);
                        Functions::npcsay(player, npc, &arr!([s("Please accept this selection of six bronze throwing darts"), s("as a token of our appreciation.")])).await;
                        Functions::give(player, ItemId::BRONZE_THROWING_DART.id(), 6);
                        if player.get_carried_items().has_catalog_id_2(ItemId::BEDOBIN_COPY_KEY.id(), &Optional::of(&Some(false))) {
                            Functions::npcsay(player, npc, &arr!([s("I'll take that key off your hands as well effendi!")])).await;
                            player.get_carried_items().remove(&Item::new(ItemId::BEDOBIN_COPY_KEY.id()));
                            Functions::npcsay(player, npc, &arr!([s("Many thanks!")])).await;
                        }
                        player.message(&s(""));
                        player.message(&s("********************************************************************"));
                        player.message(&s("*** You can now make a new weapon type: Throwing dart. ***"));
                        player.message(&s("********************************************************************"));
                        player.update_quest_stage(ServerConstantsQuests::TOURIST_TRAP, 8);
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn captain_siad_dialogue<'a>(&'a self, player: &'a Player, npc: &'a Npc, c_id: i32, obj: &'a GameObject) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::CAPTAIN_SIAD.id() {
                if c_id == -1 {
                    match player.get_quest_stage_questinterface(&self.up()) {
                        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | -1 => {
                            if !obj.is_null() {
                                Functions::mes(&arr!([s("The captains spots you before you manage to open the chest...")]));
                                Functions::delay_1(3).await;
                            } else {
                                Functions::mes(&arr!([s("The captain looks up from his work as you address him.")]));
                                Functions::delay_1(3).await;
                            }
                            if player.get_carried_items().has_catalog_id_2(ItemId::TECHNICAL_PLANS.id(), &Optional::of(&Some(false))) || player.get_quest_stage_questinterface(&self.up()) >= 8 || player.get_quest_stage_questinterface(&self.up()) == -1 {
                                Functions::npcsay(player, npc, &arr!([s("I don't have time to talk to you."), s("Move along please!")])).await;
                                return;
                            }
                            Functions::npcsay(player, npc, &arr!([s("What are you doing in here?")])).await;
                            let menu: i32 = Functions::multi_3(player, npc, &arr!([s("I wanted to have a chat?"), s("What's it got to do with you?"), s("Prepare to die!"), s("All the slaves have broken free!"), s("Fire!Fire!")])).await;
                            if menu == 0 {
                                Functions::npcsay(player, npc, &arr!([s("You don't belong in here, get out!")])).await;
                                let m: i32 = Functions::multi_3(player, npc, &arr!([s("But I just need two minutes of your time?"), s("Prepare to die!"), s("All the slaves have broken free!"), s("Fire!Fire!"), s("You seem to have a lot of books!")])).await;
                                if m == 0 {
                                    self.captain_siad_dialogue(player, npc, TouristTrapSiad::TWOMINUTES, &null()).await;
                                } else if m == 1 {
                                    self.captain_siad_dialogue(player, npc, TouristTrapSiad::PREPARETODIE, &null()).await;
                                } else if m == 2 {
                                    self.captain_siad_dialogue(player, npc, TouristTrapSiad::SLAVESBROKENFREE, &null()).await;
                                } else if m == 3 {
                                    self.captain_siad_dialogue(player, npc, TouristTrapSiad::FIREFIRE, &null()).await;
                                } else if m == 4 {
                                    self.captain_siad_dialogue(player, npc, TouristTrapSiad::BOOKS, &null()).await;
                                }
                            } else if menu == 1 {
                                Functions::npcsay(player, npc, &arr!([s("This happens to be my office."), s("Now explain yourself before I run you through!")])).await;
                                let keke: i32 = Functions::multi_3(player, npc, &arr!([s("The guard downstairs said you were lonely."), s("I need to service your chest.")])).await;
                                if keke == 0 {
                                    self.captain_siad_dialogue(player, npc, TouristTrapSiad::LONELY, &null()).await;
                                } else if keke == 1 {
                                    self.captain_siad_dialogue(player, npc, TouristTrapSiad::SERVICE, &null()).await;
                                }
                            } else if menu == 2 {
                                self.captain_siad_dialogue(player, npc, TouristTrapSiad::PREPARETODIE, &null()).await;
                            } else if menu == 3 {
                                self.captain_siad_dialogue(player, npc, TouristTrapSiad::SLAVESBROKENFREE, &null()).await;
                            } else if menu == 4 {
                                self.captain_siad_dialogue(player, npc, TouristTrapSiad::FIREFIRE, &null()).await;
                            }
                        }
                        _ => {}
                    }
                }
                match c_id {
                    TouristTrapSiad::PREPARETODIE => {
                        Functions::npcsay(player, npc, &arr!([s("I'll teach you a lesson!"), s("Guards! Guards!")])).await;
                        self.captain_siad_dialogue(player, npc, TouristTrapSiad::PUNISHED, &null()).await;
                    }
                    TouristTrapSiad::PUNISHED => {
                        Functions::mes(&arr!([s("The Guards search you!")]));
                        Functions::delay_1(3).await;
                        let rand: i32 = DataConversions::random(0, 3);
                        if player.get_carried_items().has_catalog_id_2(ItemId::CELL_DOOR_KEY.id(), &Optional::of(&Some(false))) && rand == 0 {
                            player.message(&s("The guards find the cell door key and remove it!"));
                            player.get_carried_items().remove(&Item::new(ItemId::CELL_DOOR_KEY.id()));
                        }
                        if player.get_carried_items().has_catalog_id_2(ItemId::METAL_KEY.id(), &Optional::of(&Some(false))) && rand == 1 {
                            player.message(&s("The guards find the main gate key and remove it!"));
                            player.get_carried_items().remove(&Item::new(ItemId::METAL_KEY.id()));
                        }
                        Functions::mes(&arr!([s("Some guards rush to help the captain.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You are roughed up a bit by the guards as you're manhandlded into a cell.")]));
                        Functions::delay_1(3).await;
                        player.damage(7);
                        Functions::mes(&arr!([s("@yel@Guards: Into the cell you go! I hope this teaches you a lesson.")]));
                        Functions::delay_1(3).await;
                        player.teleport(89, 801);
                    }
                    TouristTrapSiad::TWOMINUTES => {
                        Functions::npcsay(player, npc, &arr!([s("Well, ok, but very quickly."), s("I am a very busy person you know!")])).await;
                        let menu: i32 = Functions::multi_3(player, npc, &arr!([s("Well, er...erm, I err...."), s("Oh my, a dragon just flew straight past your window!")])).await;
                        if menu == 0 {
                            self.captain_siad_dialogue(player, npc, TouristTrapSiad::ERM, &null()).await;
                        } else if menu == 1 {
                            self.captain_siad_dialogue(player, npc, TouristTrapSiad::DRAGON, &null()).await;
                        }
                    }
                    TouristTrapSiad::SLAVESBROKENFREE => {
                        if !self.succeed_rate(player) {
                            Functions::npcsay(player, npc, &arr!([s("Don't talk rubbish, the warning siren isn't sounding."), s("Now state your business before I have you thrown out.")])).await;
                            let gay: i32 = Functions::multi_3(player, npc, &arr!([s("The guard downstairs said you were lonely."), s("I need to service your chest.")])).await;
                            if gay == 0 {
                                self.captain_siad_dialogue(player, npc, TouristTrapSiad::LONELY, &null()).await;
                            } else if gay == 1 {
                                self.captain_siad_dialogue(player, npc, TouristTrapSiad::SERVICE, &null()).await;
                            }
                        } else {
                            Functions::mes(&arr!([s("The captain seems distracted with what you just said.")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("The captain looks out of the window to see if there are any prisoners escaping.")]));
                            Functions::delay_1(3).await;
                            if !player.get_cache().has_key(&s("tourist_chest")) {
                                player.get_cache().store(&s("tourist_chest"), Some(true));
                            }
                        }
                    }
                    TouristTrapSiad::ERM => {
                        Functions::npcsay(player, npc, &arr!([s("Come on, spit it out!"), s("Right that's it!"), s("Guards!")])).await;
                        self.captain_siad_dialogue(player, npc, TouristTrapSiad::PUNISHED, &null()).await;
                    }
                    TouristTrapSiad::SERVICE => {
                        Functions::npcsay(player, npc, &arr!([s("You need to what?")])).await;
                        Functions::say_3(player, npc, &arr!([s("I need to service your chest?")])).await;
                        Functions::npcsay(player, npc, &arr!([s("There's nothing wrong with the chest, it's fine, now get out!")])).await;
                        let fire: i32 = Functions::multi_3(player, npc, &arr!([s("I'm here to take your plans, hand them over now or I'll kill you!"), s("Fire!Fire!")])).await;
                        if fire == 0 {
                            self.captain_siad_dialogue(player, npc, TouristTrapSiad::PLANS, &null()).await;
                        } else if fire == 1 {
                            self.captain_siad_dialogue(player, npc, TouristTrapSiad::FIREFIRE, &null()).await;
                        }
                    }
                    TouristTrapSiad::DRAGON => {
                        if !self.succeed_rate(player) {
                            Functions::npcsay(player, npc, &arr!([s("Really! Where?"), s("I don't see any dragons young man?"), s("Now, please get out of my office, I have work to do.")])).await;
                            player.message(&s("The Captain goes back to his work."));
                        } else {
                            self.captain_siad_dialogue(player, npc, TouristTrapSiad::SUCCEED, &null()).await;
                        }
                    }
                    TouristTrapSiad::LONELY => {
                        Functions::mes(&arr!([s("The captain gives you a puzzled look.")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, npc, &arr!([s("Well, I most certainly am not lonely!"), s("I'm an incredibly busy man you know!"), s("Now, get to the point, what do you want?")])).await;
                        let opt: i32 = Functions::multi_3(player, npc, &arr!([s("Well, er...erm, I err...."), s("I need to service your chest.")])).await;
                        if opt == 0 {
                            self.captain_siad_dialogue(player, npc, TouristTrapSiad::ERM, &null()).await;
                        } else if opt == 1 {
                            self.captain_siad_dialogue(player, npc, TouristTrapSiad::SERVICE, &null()).await;
                        }
                    }
                    TouristTrapSiad::PLANS => {
                        Functions::npcsay(player, npc, &arr!([s("Don't be silly!"), s("I'm going to teach you a lesson!"), s("Guards! Guards!")])).await;
                        self.captain_siad_dialogue(player, npc, TouristTrapSiad::PUNISHED, &null()).await;
                    }
                    TouristTrapSiad::SUCCEED => {
                        Functions::mes(&arr!([s("The captain seems distracted with what you just said.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("The captain looks out of the window for the dragon.")]));
                        Functions::delay_1(3).await;
                        if !player.get_cache().has_key(&s("tourist_chest")) {
                            player.get_cache().store(&s("tourist_chest"), Some(true));
                        }
                    }
                    TouristTrapSiad::FIREFIRE => {
                        if !self.succeed_rate(player) {
                            Functions::npcsay(player, npc, &arr!([s("Where's the fire?"), s("I don't see any fire?")])).await;
                            let fire_menu: i32 = Functions::multi_3(player, npc, &arr!([s("It's down in the lower mines, sound the alarm!"), s("Oh yes,  you're right, they must have put it out!")])).await;
                            if fire_menu == 0 {
                                Functions::npcsay(player, npc, &arr!([s("You go and sound the alarm, I can't see anything wrong with the mine."), s("Have you seen the fire yourself?")])).await;
                                let variable_f: i32 = Functions::multi_3(player, npc, &arr!([s("Yes actually!"), s("Er, no, one of the slaves told me.")])).await;
                                if variable_f == 0 {
                                    Functions::npcsay(player, npc, &arr!([s("Well, why didn't you raise the alarm?")])).await;
                                    let variable_g: i32 = Functions::multi_3(player, npc, &arr!([s("I don't know where the alarm is."), s("I was so concerned for your safety that I rushed to save you.")])).await;
                                    if variable_g == 0 {
                                        Functions::npcsay(player, npc, &arr!([s("That's the most ridiculous thing I've heard."), s("Who are you? Where do you come from?"), s("It doesn't matter...")])).await;
                                        Functions::mes(&arr!([s("The Captain shouts the guards...")]));
                                        Functions::delay_1(3).await;
                                        Functions::npcsay(player, npc, &arr!([s("Guards!"), s("Show this person out!")])).await;
                                        self.captain_siad_dialogue(player, npc, TouristTrapSiad::PUNISHED, &null()).await;
                                    } else if variable_g == 1 {
                                        Functions::npcsay(player, npc, &arr!([s("Well, that's very good of you."), s("But as you can see, I am very fine and well thanks!"), s("Now, please leave so that I can get back to my work.")])).await;
                                        player.message(&s("The Captain goes back to his desk."));
                                    }
                                } else if variable_f == 1 {
                                    Functions::npcsay(player, npc, &arr!([s("Well...you can't believe them, they're all a bunch of convicts."), s("Anyway, it doesn't look as if there is a fire down there."), s("So I'm going to get on with my work."), s("Please remove yourself from my office.")])).await;
                                    player.message(&s("The Captain goes back to his desk and starts studying."));
                                }
                            } else if fire_menu == 1 {
                                Functions::npcsay(player, npc, &arr!([s("Good, now perhaps you can leave me in peace?"), s("After all I do have some work to do.")])).await;
                                let er: i32 = Functions::multi_3(player, npc, &arr!([s("Er, yes Ok then."), s("Well, er...erm, I err....")])).await;
                                if er == 0 {
                                    Functions::npcsay(player, npc, &arr!([s("Good!"), s("Please remove yourself from my office.")])).await;
                                    player.message(&s("The Captain goes back to his desk and starts studying."));
                                } else if er == 1 {
                                    self.captain_siad_dialogue(player, npc, TouristTrapSiad::ERM, &null()).await;
                                }
                            }
                        } else {
                            Functions::mes(&arr!([s("The captain seems distracted with what you just said.")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("The captain looks out of the window to see if is a fire.")]));
                            Functions::delay_1(3).await;
                            if !player.get_cache().has_key(&s("tourist_chest")) {
                                player.get_cache().store(&s("tourist_chest"), Some(true));
                            }
                        }
                    }
                    TouristTrapSiad::BOOKS => {
                        Functions::npcsay(player, npc, &arr!([s("Yes, I do. Now please get to the point?")])).await;
                        let mut books: i32 = 0;
                        if player.get_cache().has_key(&s("sailing")) {
                            books = Functions::multi_3(player, npc, &arr!([s("How long have you been interested in books?"), s("I could get you some books!"), s("So, you're interested in sailing?")])).await;
                        } else {
                            books = Functions::multi_3(player, npc, &arr!([s("How long have you been interested in books?"), s("I could get you some books!")])).await;
                        }
                        if books == 0 {
                            Functions::npcsay(player, npc, &arr!([s("Long enough to know when someone is stalling!"), s("Ok, that's it, get out!"), s("Guards!")])).await;
                            self.captain_siad_dialogue(player, npc, TouristTrapSiad::PUNISHED, &null()).await;
                        } else if books == 1 {
                            Functions::npcsay(player, npc, &arr!([s("Oh, really!"), s("Sorry, not interested!"), s("GUARDS!")])).await;
                            self.captain_siad_dialogue(player, npc, TouristTrapSiad::PUNISHED, &null()).await;
                        } else if books == 2 {
                            player.message(&s("The captain's interest seems to perk up."));
                            Functions::npcsay(player, npc, &arr!([s("Well, yes actually..."), s("It's been a passion of mine for some years...")])).await;
                            let sail: i32 = Functions::multi_3(player, npc, &arr!([s("I could tell by the cut of your jib."), s("Not much sailing to be done around here though?")])).await;
                            if sail == 0 {
                                Functions::npcsay(player, npc, &arr!([s("Oh yes? Really?")])).await;
                                player.message(&s("The Captain looks flattered."));
                                Functions::npcsay(player, npc, &arr!([s("Well, you know, I was quite the catch in my day you know!")])).await;
                                Functions::mes(&arr!([s("The captain starts rambling on about his days as a salty sea dog.")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("He looks quite distracted...")]));
                                Functions::delay_1(3).await;
                                if !player.get_cache().has_key(&s("tourist_chest")) {
                                    player.get_cache().store(&s("tourist_chest"), Some(true));
                                }
                            } else if sail == 1 {
                                player.message(&s("The captain frowns slightly..."));
                                Functions::npcsay(player, npc, &arr!([s("Well of course there isn't, we're surrounded by desert."), s("Now, why are you here exactly?")])).await;
                                let again: i32 = Functions::multi_3(player, npc, &arr!([s("Oh my, a dragon just flew straight past your window!"), s("Well, er...erm, I err....")])).await;
                                if again == 0 {
                                    self.captain_siad_dialogue(player, npc, TouristTrapSiad::DRAGON, &null()).await;
                                } else if again == 1 {
                                    self.captain_siad_dialogue(player, npc, TouristTrapSiad::ERM, &null()).await;
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn ana_dialogue<'a>(&'a self, player: &'a Player, npc: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if c_id == -1 {
                if player.get_quest_stage_questinterface(&self.up()) == -1 {
                    player.message(&s("This slave does not appear interested in talking to you."));
                    return;
                }
                if (!player.get_carried_items().get_equipment().has_equipped(ItemId::SLAVES_ROBE_BOTTOM.id()) || !player.get_carried_items().get_equipment().has_equipped(ItemId::SLAVES_ROBE_TOP.id())) && player.get_quest_stage_questinterface(&self.up()) != -1 {
                    player.message(&s("A guard notices you and starts running after you."));
                    let mut npc_n: Npc = Functions::ifnearvisnpc(player, NpcId::MERCENARY.id(), 10);
                    if npc_n.is_null() {
                        npc_n = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::MERCENARY.id(), player.get_x(), player.get_y(), 60000);
                        Functions::delay_1(2).await;
                    }
                    Functions::npcsay(player, &npc_n, &arr!([s("Hey! You're no slave!")])).await;
                    npc_n.start_combat(player);
                    Functions::mes(&arr!([s("The Guards search you!")]));
                    Functions::delay_1(3).await;
                    if player.get_carried_items().has_catalog_id_2(ItemId::CELL_DOOR_KEY.id(), &Optional::of(&Some(false))) {
                        Functions::mes(&arr!([s("The guards find the cell door key and remove it!")]));
                        Functions::delay_1(3).await;
                        player.get_carried_items().remove(&Item::new(ItemId::CELL_DOOR_KEY.id()));
                    }
                    Functions::mes(&arr!([s("Some guards rush to help their comrade.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("You are roughed up a bit by the guards as you're manhandlded into a cell.")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, &npc_n, &arr!([s("Into the cell you go! I hope this teaches you a lesson.")])).await;
                    player.teleport(75, 3625);
                    return;
                }
                Functions::say_3(player, npc, &arr!([s("Hello!")])).await;
                Functions::npcsay(player, npc, &arr!([s("Hello there, I don't think I've seen you before.")])).await;
                let menu: i32 = Functions::multi_3(player, npc, &arr!([s("No, I'm new here!"), s("What's your name.")])).await;
                if menu == 0 {
                    Functions::npcsay(player, npc, &arr!([s("I thought so you know!"), s("How do you like the hospitality down here?"), s("Not exactly Al Kharid Inn style is it?"), s("Well, I guess I'd better get back to work."), s("Don't want to get into trouble with the guards again.")])).await;
                    let ooo: i32 = Functions::multi_3(player, npc, &arr!([s("Do you get into trouble with guards often?"), s("I want to try and get you out of here.")])).await;
                    if ooo == 0 {
                        Functions::npcsay(player, npc, &arr!([s("No, not really, because I'm usually working very hard."), s("Come to think of it, I'd better get back to work.")])).await;
                        let often: i32 = Functions::multi_3(player, npc, &arr!([s("Do you enjoy it down here?"), s("Ok, see ya!")])).await;
                        if often == 0 {
                            Functions::npcsay(player, npc, &arr!([s("Of course not!"), s("I just don't have much choice about it a the moment.")])).await;
                            let enjoy: i32 = Functions::multi_3(player, npc, &arr!([s("I want to try and get you out of here."), s("Do you have any ideas about how we can get out of here?")])).await;
                            if enjoy == 0 {
                                self.ana_dialogue(player, npc, TouristTrapAna::TRYGETYOUOUTOFHERE).await;
                            } else if enjoy == 1 {
                                Functions::npcsay(player, npc, &arr!([s("Hmmm, not really, I would have tried them already if I did."), s("The guards seem to live in the compound."), s("How did you get in there anyway?")])).await;
                                let mmm: i32 = Functions::multi_3(player, npc, &arr!([s("I managed to sneak past the guards."), s("Huh, these guards are rubbish, it was easy to sneak past them!")])).await;
                                if mmm == 0 {
                                    self.ana_dialogue(player, npc, TouristTrapAna::SNEAKEDPAST).await;
                                } else if mmm == 1 {
                                    self.ana_dialogue(player, npc, TouristTrapAna::GUARDSRUBBISH).await;
                                }
                            }
                        } else if often == 1 {
                            Functions::npcsay(player, npc, &arr!([s("Goodbye and good luck!")])).await;
                        }
                    } else if ooo == 1 {
                        self.ana_dialogue(player, npc, TouristTrapAna::TRYGETYOUOUTOFHERE).await;
                    }
                } else if menu == 1 {
                    Functions::npcsay(player, npc, &arr!([s("My name? Oh, how sweet, my name is Ana,"), s("I come from Al Kharid, thought the desert might be interesting."), s("What a surprise I got!")])).await;
                    let opt: i32 = Functions::multi_4(player, npc, false, &arr!([s("What kind of suprise did you get?"), s("Do you want to go back to Al Kharid?")])).await;
                    if opt == 0 {
                        Functions::say_3(player, npc, &arr!([s("What kind of surpise did you get?")])).await;
                        Functions::npcsay(player, npc, &arr!([s("Well, I was just touring the desert looking for the nomad tribe to west."), s("And I was set upon by these armoured men."), s("I think that the guards think I am an escaped prisoner."), s("They didn't understand that I was exploring the desert as an adventurer.")])).await;
                    } else if opt == 1 {
                        Functions::say_3(player, npc, &arr!([s("Do you want to go back to Al Kharid?")])).await;
                        Functions::npcsay(player, npc, &arr!([s("Sure, I miss my Mum, her name is Irena and she is probably waiting for me."), s("how do you propose we get out of here though?"), s("I'm sure you've noticed the many square jawed guards around here."), s("You look like you can handle yourself, "), s("but I have my doubts that you can take them all on!")])).await;
                    }
                }
            }
            match c_id {
                TouristTrapAna::TRYGETYOUOUTOFHERE => {
                    Functions::npcsay(player, npc, &arr!([s("Wow! You're brave. How do you propose we do that?"), s("In case you hadn't noticed, this place is quite well guarded.")])).await;
                    let menu: i32 = Functions::multi_3(player, npc, &arr!([s("We could try to sneak out."), s("Have you got any suggestions?")])).await;
                    if menu == 0 {
                        Functions::npcsay(player, npc, &arr!([s("That doesn't sound very likely. How did you get in here anway?"), s("Did you deliberately hand yourself over to the guards?"), s("Ha, ha ha ha! Sorry, just kidding.")])).await;
                        let last: i32 = Functions::multi_3(player, npc, &arr!([s("I managed to sneak past the guards."), s("Huh, these guards are rubbish, it was easy to sneak past them!")])).await;
                        if last == 0 {
                            self.ana_dialogue(player, npc, TouristTrapAna::SNEAKEDPAST).await;
                        } else if last == 1 {
                            self.ana_dialogue(player, npc, TouristTrapAna::GUARDSRUBBISH).await;
                        }
                    } else if menu == 1 {
                        Functions::npcsay(player, npc, &arr!([s("Hmmm, let me think..."), s("Hmmm."), s("No, sorry..."), s("The only thing that gets out of here is the rock that we mine."), s("Not even the dead get a decent funeral."), s("Bodies are just thrown down dissused mine holes."), s("It's very disrespectful...")])).await;
                        let gah: i32 = Functions::multi_3(player, npc, &arr!([s("Ok, I'll check around for another way to try and get out."), s("How does the rock get out?")])).await;
                        if gah == 0 {
                            Functions::npcsay(player, npc, &arr!([s("Good luck!")])).await;
                        } else if gah == 1 {
                            Functions::npcsay(player, npc, &arr!([s("Well, in this section we mine it, "), s("Then someone else scoops it into a barrel. "), s("The barrels are loaded onto a mine cart."), s("Then they're desposited near the surface lift."), s("I have no idea where they go from there."), s("But that's not going to help us, is it?")])).await;
                            let kaka: i32 = Functions::multi_3(player, npc, &arr!([s("Maybe? I'll come back to you when I have a plan."), s("Where would I get one of those barrels from?")])).await;
                            if kaka == 0 {
                                Functions::npcsay(player, npc, &arr!([s("Ok, well, I'm not going anywhere!")])).await;
                                player.message(&s("Ana nods at a nearby guard!"));
                                Functions::npcsay(player, npc, &arr!([s("Unless he feels generous enough to let me go!")])).await;
                                player.message(&s("The guard ignores the comment."));
                                Functions::npcsay(player, npc, &arr!([s("Oh well, I'd better get back to work, you take care!")])).await;
                            } else if kaka == 1 {
                                Functions::npcsay(player, npc, &arr!([s("Well, you would get one from around by the lift area."), s("But why would you want one of those?")])).await;
                                let tjatja: i32 = Functions::multi_3(player, npc, &arr!([s("Er no reason! Just wondering."), s("You could hide in one of those barrels and I could try to sneak you out!")])).await;
                                if tjatja == 0 {
                                    Functions::npcsay(player, npc, &arr!([s("Hmmm, just don't get any funny ideas..."), s("I am not going to get into one of those barrels!"), s("Ok, have you got that?")])).await;
                                    self.ana_dialogue(player, npc, TouristTrapAna::GOTTHAT).await;
                                } else if tjatja == 1 {
                                    Functions::npcsay(player, npc, &arr!([s("There is no way that you are getting me into a barrel."), s("No WAY! DO you understand?")])).await;
                                    self.ana_dialogue(player, npc, TouristTrapAna::GOTTHAT).await;
                                }
                            }
                        }
                    }
                }
                TouristTrapAna::GOTTHAT => {
                    let gotit: i32 = Functions::multi_3(player, npc, &arr!([s("Ok, yep, I've got that."), s("Well, we'll see, it might be the only way.")])).await;
                    if gotit == 0 {
                        Functions::npcsay(player, npc, &arr!([s("Good, just make sure you keep it in mind."), s("Anyway, I have to get back to work."), s("The guards will come along soon and give us some trouble else.")])).await;
                    } else if gotit == 1 {
                        Functions::npcsay(player, npc, &arr!([s("No, there has to be a better way!"), s("Anyway, I have to get back to work."), s("The guards will come along soon and give us some trouble else.")])).await;
                    }
                }
                TouristTrapAna::SNEAKEDPAST => {
                    Functions::npcsay(player, npc, &arr!([s("Hmm, impressive, but can you so easily sneak out again?"), s("How did you manage to get through the gate?")])).await;
                    let gosh: i32 = Functions::multi_4(player, npc, false, &arr!([s("I have a key"), s("It's a trade secret!")])).await;
                    if gosh == 0 {
                        Functions::say_3(player, npc, &arr!([s("I used a key.")])).await;
                        let guard: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::MERCENARY.id(), player.get_x(), player.get_y(), 60000);
                        if !guard.is_null() {
                            Functions::npcsay(player, &guard, &arr!([s("I heard that! So you used a key did you?! ")])).await;
                            if player.get_carried_items().has_catalog_id_2(ItemId::METAL_KEY.id(), &Optional::of(&Some(false))) {
                                Functions::npcsay(player, &guard, &arr!([s("Right, we'll have that key off you!")])).await;
                                player.get_carried_items().remove(&Item::new(ItemId::METAL_KEY.id()));
                            }
                            Functions::npcsay(player, &guard, &arr!([s("Guards! Guards!")])).await;
                            guard.start_combat(player);
                            Functions::npcsay(player, npc, &arr!([s("Oopps! See ya!")])).await;
                            Functions::mes(&arr!([s("Some guards rush to help their comrade.")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("You are roughed up a bit by the guards as you're manhandlded into a cell.")]));
                            Functions::delay_1(3).await;
                            Functions::npcsay(player, &guard, &arr!([s("Into the cell you go! I hope this teaches you a lesson.")])).await;
                            player.teleport(75, 3625);
                        }
                    } else if gosh == 1 {
                        Functions::say_3(player, npc, &arr!([s("It's a trade secret!")])).await;
                        Functions::npcsay(player, npc, &arr!([s("Oh, right, well, I guess you know what you're doing."), s("Anyway, I have to get back to work."), s("The guards will come along soon and give us some trouble else.")])).await;
                    }
                }
                TouristTrapAna::GUARDSRUBBISH => {
                    let guard: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::MERCENARY.id(), player.get_x(), player.get_y(), 60000);
                    if !guard.is_null() {
                        Functions::npcsay(player, &guard, &arr!([s("I heard that! So you managed to sneak in did you!"), s("Guards! Guards!")])).await;
                        guard.start_combat(player);
                        Functions::npcsay(player, npc, &arr!([s("Oopps! See ya!")])).await;
                        Functions::mes(&arr!([s("The Guards search you!")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("Some guards rush to help their comrade.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You are roughed up a bit by the guards as you're manhandlded into a cell.")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, &guard, &arr!([s("Into the cell you go! I hope this teaches you a lesson.")])).await;
                        player.teleport(75, 3625);
                    }
                }
                _ => {}
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::IRENA.id() {
                self.irena_dialogue(player, npc, -1).await;
            } else if npc.get_id() == NpcId::MERCENARY.id() {
                self.mercenary_dialogue(player, npc, -1).await;
            } else if npc.get_id() == NpcId::MERCENARY_CAPTAIN.id() {
                self.mercenary_captain_dialogue(player, npc, -1).await;
            } else if npc.get_id() == NpcId::MERCENARY_ESCAPEGATES.id() {
                self.mercenary_inside_dialogue(player, npc, -1).await;
            } else if npc.get_id() == NpcId::MINING_SLAVE.id() {
                self.slave_dialogue(player, npc, -1).await;
            } else if npc.get_id() == NpcId::ESCAPING_MINING_SLAVE.id() {
                self.escaping_slave_dialogue(player, npc).await;
            } else if npc.get_id() == NpcId::BEDABIN_NOMAD.id() {
                self.bedabin_nomad_dialogue(player, npc, -1).await;
            } else if npc.get_id() == NpcId::BEDABIN_NOMAD_GUARD.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    8 | 9 | 10 | -1 => {
                        Functions::npcsay(player, npc, &arr!([s("Sorry, but you can't use the tent without permission."), s("But thanks for your help to the Bedabin people.")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::TECHNICAL_PLANS.id(), &Optional::of(&Some(false))) {
                            Functions::npcsay(player, npc, &arr!([s("And we'll take those plans off your hands as well!")])).await;
                            player.get_carried_items().remove(&Item::new(ItemId::TECHNICAL_PLANS.id()));
                        }
                    }
                    _ => {
                        Functions::npcsay(player, npc, &arr!([s("Sorry, this is a private tent, no one is allowed in."), s("Orders of Al Shabim...")])).await;
                    }
                }
            } else if npc.get_id() == NpcId::AL_SHABIM.id() {
                TouristTrap::al_shabim_dialogue(player, npc, -1).await;
            } else if npc.get_id() == NpcId::CAPTAIN_SIAD.id() {
                self.captain_siad_dialogue(player, npc, -1, &null()).await;
            } else if npc.get_id() == NpcId::MERCENARY_LIFTPLATFORM.id() {
                if player.get_quest_stage_questinterface(&self.up()) == -1 {
                    Functions::npcsay(player, npc, &arr!([s("Move along please, don't want any trouble today!")])).await;
                    return;
                }
                Functions::npcsay(player, npc, &arr!([s("Yes, what do you want?")])).await;
                let menu: i32 = Functions::multi_3(player, npc, &arr!([s("Nothing thanks - sorry for disturbing you."), s("Your head on a stick.")])).await;
                if menu == 0 {
                    Functions::npcsay(player, npc, &arr!([s("Well...I guess that's Ok, get on your way though.")])).await;
                } else if menu == 1 {
                    Functions::npcsay(player, npc, &arr!([s("Why you ungrateful whelp...I'll teach you some manners.")])).await;
                    if player.get_quest_stage_questinterface(&self.up()) == -1 {
                        npc.start_combat(player);
                    } else {
                        Functions::mes(&arr!([s("The guard shouts for help.")]));
                        Functions::delay_1(3).await;
                        npc.start_combat(player);
                        Functions::mes(&arr!([s("Other guards start arriving.")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, npc, &arr!([player.get_text(&s("TouristTrapMercenaryLiftPlatformGetThemMen"))])).await;
                        player.message(&s("The guards rough you up a bit and then drag you to a cell."));
                        player.teleport(76, 3625);
                    }
                }
            } else if npc.get_id() == NpcId::MERCENARY_JAILDOOR.id() {
                Functions::npcsay(player, npc, &arr!([s("Yeah, what do you want?")])).await;
                let menu: i32 = Functions::multi_3(player, npc, &arr!([s("What are you guarding?"), s("Oh, nothing sorry for disturbing you."), s("Your head on a stick.")])).await;
                if menu == 0 {
                    Functions::npcsay(player, npc, &arr!([s("I'm guarding troublesome prisoners."), s("They think they can get away with attacking the guards."), s("Well, we taught them a thing or two.")])).await;
                } else if menu == 1 {
                    Functions::npcsay(player, npc, &arr!([s("I should think so to, now get back to work.")])).await;
                } else if menu == 2 {
                    Functions::npcsay(player, npc, &arr!([s("Why you ungrateful whelp...I'll teach you some manners.")])).await;
                    if player.get_quest_stage_questinterface(&self.up()) == -1 {
                        npc.start_combat(player);
                    } else {
                        Functions::mes(&arr!([s("The guard shouts for help.")]));
                        Functions::delay_1(3).await;
                        npc.start_combat(player);
                        Functions::mes(&arr!([s("Other guards start arriving.")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, npc, &arr!([player.get_text(&s("TouristTrapMercenaryLiftPlatformGetThemMen"))])).await;
                        player.message(&s("The guards rough you up a bit and then drag you to a cell."));
                        player.teleport(76, 3625);
                    }
                }
            } else if npc.get_id() == NpcId::ANA.id() {
                self.ana_dialogue(player, npc, -1).await;
            }
        })
    }
    pub fn indirect_talkto_al_shabim<'a>(player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::AL_SHABIM.id() {
                if player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) == 6 || player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) == 7 {
                    TouristTrap::al_shabim_dialogue(player, npc, TouristTrapAlShabim::HAVE_PLANS).await;
                } else if player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) > 7 || player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) == -1 {
                    Functions::mes(&arr!([s("Al Shabim takes the technical plans off you.")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, npc, &arr!([s("Thanks for the technical plans Effendi!"), s("We've been lost without them!")])).await;
                }
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return Functions::in_array_object_objects(&obj.get_id().obj(), &arr!([TouristTrap::IRON_GATE().get().obj(), TouristTrap::ROCK_1().get().obj(), TouristTrap::WOODEN_DOORS().get().obj(), TouristTrap::DESK().get().obj(), TouristTrap::BOOKCASE().get().obj(), TouristTrap::CAPTAINS_CHEST().get().obj()])) || obj.get_id() == TouristTrap::STONE_GATE().get() && player.get_y() >= 735;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == TouristTrap::STONE_GATE().get() && player.get_y() >= 735 {
                if command.equals(&s("go through")) {
                    if !player.get_carried_items().has_catalog_id_2(ItemId::ANA_IN_A_BARREL.id(), &Optional::of(&Some(false))) {
                        player.message(&s("you go through the gate"));
                        player.teleport(62, 732);
                    } else {
                        if player.get_quest_stage_questinterface(&self.up()) == 9 {
                            Functions::mes(&arr!([s("Ana looks out of the barrel...")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("@gre@Ana: Hey great, we're at the Shantay Pass!")]));
                            Functions::delay_1(3).await;
                            player.get_carried_items().remove(&Item::new(ItemId::ANA_IN_A_BARREL.id()));
                            player.update_quest_stage_questinterface_int(&self.up(), 10);
                            let ana: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::ANA.id(), player.get_x(), player.get_y(), 60000);
                            ana.teleport(player.get_x(), player.get_y() + 1);
                            if !ana.is_null() {
                                Functions::delay().await;
                                Functions::npcsay(player, &ana, &arr!([s("Great! Thanks for getting me out of that mine!"), s("And that barrel wasn't too bad anyway!"), s("Pop by again sometime, I'm sure we'll have a barrel of laughs!"), s("Oh! I nearly forgot, here's a key I found in the tunnels."), s("It might be of some use to you, not sure what it opens.")])).await;
                                Functions::give(player, ItemId::WROUGHT_IRON_KEY.id(), 1);
                                Functions::mes(&arr!([s("Ana spots Irena and waves...")]));
                                Functions::delay_1(3).await;
                                Functions::npcsay(player, &ana, &arr!([s("Hi Mum!"), s("Sorry, I have to go now!")])).await;
                                ana.remove();
                            }
                            let irena: Npc = Functions::ifnearvisnpc(player, NpcId::IRENA.id(), 15);
                            if !irena.is_null() {
                                Functions::npcsay(player, &irena, &arr!([s("Hi Ana!")])).await;
                                self.reward_menu(player, &irena, true).await;
                                player.get_cache().remove(&s("tried_ana_barrel"));
                            }
                        } else {
                            player.get_carried_items().remove(&Item::new(ItemId::ANA_IN_A_BARREL.id()));
                        }
                    }
                } else if command.equals(&s("look")) {
                    Functions::mes(&arr!([s("You look at the huge Stone Gate.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("On the gate is a large poster, it reads.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("@gre@The Desert is a VERY Dangerous place...do not enter if you are scared of dying.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("@gre@Beware of high temperatures, sand storms, robbers, and slavers...")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("@gre@No responsibility is taken by Shantay ")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("@gre@If anything bad should happen to you in any circumstances whatsoever.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Despite this warning lots of people seem to pass through the gate.")]));
                    Functions::delay_1(3).await;
                }
            } else if obj.get_id() == TouristTrap::IRON_GATE().get() {
                if command.equals(&s("open")) {
                    if player.get_carried_items().has_catalog_id_2(ItemId::ANA_IN_A_BARREL.id(), &Optional::of(&Some(false))) {
                        self.fail_escape_ana_in_barrel(player, &null()).await;
                        return;
                    } else if !player.get_carried_items().has_catalog_id_2(ItemId::METAL_KEY.id(), &Optional::of(&Some(false))) {
                        player.message(&s("This gate is locked, you'll need a key to open it."));
                    } else {
                        let armed_val: TouristTrapArmed = self.player_armed(player);
                        if player.get_carried_items().get_equipment().has_equipped(ItemId::SLAVES_ROBE_BOTTOM.id()) && player.get_carried_items().get_equipment().has_equipped(ItemId::SLAVES_ROBE_TOP.id()) && armed_val == TouristTrapArmed::NONE {
                            let guard: Npc = Functions::ifnearvisnpc(player, NpcId::MERCENARY.id(), 5);
                            if !guard.is_null() {
                                player.message(&s("A guard notices you as you try to slip past..."));
                                Functions::npcsay(player, &guard, &arr!([s("Hey! Where do you think you're going?")])).await;
                                guard.set_chasing(player);
                                Functions::npcsay(player, &guard, &arr!([s("Guards! Slave escaping!")])).await;
                                if player.get_quest_stage_questinterface(&self.up()) == -1 {
                                    player.message(&s("No other guards come to the rescue."));
                                    return;
                                }
                                if player.get_x() <= 91 {
                                    self.mercenary_dialogue(player, &guard, TouristTrapMercenary::THROW_PRISON).await;
                                } else {
                                    self.mercenary_dialogue(player, &guard, TouristTrapMercenary::LEAVE_DESERT).await;
                                }
                            }
                            return;
                        }
                        Functions::mes(&arr!([s("You use the metal key to unlock the gates.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You manage to sneak past the guards!.")]));
                        Functions::delay_1(3).await;
                        Functions::do_gate(player, obj).await;
                        player.message(&s("The gate swings open."));
                        Functions::delay_1(2).await;
                        player.message(&s("The gates close behind you."));
                        let n: Npc = Functions::ifnearvisnpc(player, NpcId::MERCENARY_ESCAPEGATES.id(), 15);
                        if !n.is_null() {
                            if player.get_quest_stage_questinterface(&self.up()) == -1 {
                            } else {
                                if armed_val != TouristTrapArmed::NONE {
                                    match armed_val.checked() {
                                        TouristTrapArmed::WEAPON => {
                                            Functions::npcsay(player, &n, &arr!([s("Oi You with the weapon, what are you doing?")])).await;
                                        }
                                        TouristTrapArmed::ARMOUR => {
                                            Functions::npcsay(player, &n, &arr!([s("Oi You with the armour on, what are you doing?")])).await;
                                        }
                                        _ => {
                                            Functions::npcsay(player, &n, &arr!([s("Oi You with the weapon and armour, what are you doing?")])).await;
                                        }
                                    }
                                    Functions::npcsay(player, &n, &arr!([s("You don't belong in here!")])).await;
                                    player.message(&s("More guards come to arrest you."));
                                    n.start_combat(player);
                                    Functions::npcsay(player, &n, &arr!([s("Right, you're going in the cell!")])).await;
                                    Functions::mes(&arr!([s("You're outnumbered by all the guards.")]));
                                    Functions::delay_1(3).await;
                                    Functions::mes(&arr!([s("They man-handle you into a cell.")]));
                                    Functions::delay_1(3).await;
                                    player.teleport(89, 801);
                                }
                            }
                        }
                    }
                } else if command.equals(&s("search")) {
                    Functions::mes(&arr!([s("You search the gate.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Inside the compound you can see that there are lots of slaves mining away.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("They all seem to be dressed in dirty disgusting desert rags.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("And equiped only with a mining pick.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Each slave is chained to a rock where they seemingly mine all day long.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Guards patrol the area extensively.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("But you might be able to sneak past them if you try to blend in.")]));
                    Functions::delay_1(3).await;
                }
            } else if obj.get_id() == TouristTrap::ROCK_1().get() {
                player.message(&s("You start climbing the rocky elevation."));
                if !self.succeed_rate(player) {
                    player.message(&s("You slip a little and tumble the rest of the way down the slope."));
                    player.damage(7);
                }
                player.teleport(93, 799);
            } else if obj.get_id() == TouristTrap::WOODEN_DOORS().get() {
                if command.equals(&s("open")) {
                    Functions::mes(&arr!([s("You push the door.")]));
                    Functions::delay_1(3).await;
                    Functions::say_3(player, &null(), &arr!([s("Ugh!")])).await;
                    if player.get_carried_items().get_equipment().has_equipped(ItemId::SLAVES_ROBE_BOTTOM.id()) && player.get_carried_items().get_equipment().has_equipped(ItemId::SLAVES_ROBE_TOP.id()) {
                        Functions::mes(&arr!([s("The door opens with some effort ")]));
                        Functions::delay_1(3).await;
                        if obj.get_x() == 81 && obj.get_y() == 3633 {
                            player.teleport(82, 802);
                            return;
                        }
                        player.teleport(82, 3630);
                        Functions::mes(&arr!([s("The huge doors open into a dark, dank and smelly tunnel.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("The associated smells of a hundred sweaty miners greets your nostrils.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("And your ears ring with the 'CLANG CLANG CLANG' as metal hits rock.")]));
                        Functions::delay_1(3).await;
                    } else {
                        let n: Npc = Functions::addnpc(&player.get_world(), NpcId::DRAFT_MERCENARY_GUARD.id(), player.get_x(), player.get_y());
                        player.get_world().get_server().get_game_event_handler().add(&TouristTrapSingleEvent1::new(self, player, &n, &player.get_world(), &null(), 640 * 50, &s("Draft Mercenary Talk Delay")));
                        Functions::delay_1(2).await;
                        Functions::npcsay(player, &n, &arr!([s("Oi You!")])).await;
                        Functions::mes(&arr!([s("A guard notices you and approaches...")]));
                        Functions::delay_1(3).await;
                        n.start_combat(player);
                        Functions::npcsay(player, &n, &arr!([s("Hey, you're no slave, where do you think you're going!")])).await;
                        Functions::npcsay(player, &n, &arr!([s("Guards, guards!")])).await;
                        if player.get_quest_stage_questinterface(&self.up()) == -1 {
                            player.message(&s("No other guards come to the rescue."));
                            return;
                        }
                        self.mercenary_dialogue(player, &n, TouristTrapMercenary::THROW_PRISON).await;
                    }
                } else if command.equals(&s("watch")) {
                    if obj.get_x() == 81 && obj.get_y() == 3633 {
                        player.message(&s("Nothing much seems to happen."));
                    } else {
                        Functions::mes(&arr!([s("You watch the doors for some time.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You notice that only slaves seem to go down there.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You might be able to sneak down if you pass as a slave.")]));
                        Functions::delay_1(3).await;
                    }
                }
            } else if obj.get_id() == TouristTrap::DESK().get() {
                Functions::mes(&arr!([s("You search the captains desk while he's not looking.")]));
                Functions::delay_1(3).await;
                if player.get_carried_items().has_catalog_id_2(ItemId::CELL_DOOR_KEY.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::METAL_KEY.id(), &Optional::of(&Some(false))) && (player.get_quest_stage_questinterface(&self.up()) >= 0 && player.get_quest_stage_questinterface(&self.up()) <= 9 || player.get_carried_items().has_catalog_id_2(ItemId::WROUGHT_IRON_KEY.id(), &Optional::of(&Some(false)))) {
                    Functions::mes(&arr!([s("...but you find nothing of interest.")]));
                    Functions::delay_1(3).await;
                    return;
                }
                if !player.get_carried_items().has_catalog_id_2(ItemId::CELL_DOOR_KEY.id(), &Optional::of(&Some(false))) {
                    Functions::mes(&arr!([s("You find a cell door key.")]));
                    Functions::delay_1(3).await;
                    Functions::give(player, ItemId::CELL_DOOR_KEY.id(), 1);
                }
                if !player.get_carried_items().has_catalog_id_2(ItemId::METAL_KEY.id(), &Optional::of(&Some(false))) {
                    Functions::mes(&arr!([s("You find a large metalic key.")]));
                    Functions::delay_1(3).await;
                    Functions::give(player, ItemId::METAL_KEY.id(), 1);
                }
                if !(player.get_quest_stage_questinterface(&self.up()) >= 0 && player.get_quest_stage_questinterface(&self.up()) <= 9) && !player.get_carried_items().has_catalog_id_2(ItemId::WROUGHT_IRON_KEY.id(), &Optional::of(&Some(false))) {
                    Functions::mes(&arr!([s("You find a large wrought iron key.")]));
                    Functions::delay_1(3).await;
                    Functions::give(player, ItemId::WROUGHT_IRON_KEY.id(), 1);
                }
            } else if obj.get_id() == TouristTrap::BOOKCASE().get() {
                if command.equals(&s("search")) {
                    player.message(&s("You notice several books on the subject of Sailing."));
                    if !player.get_cache().has_key(&s("sailing")) {
                        player.get_cache().store(&s("sailing"), Some(true));
                    }
                } else if command.equals(&s("look")) {
                    player.message(&s("The captain seems to collect lots of books!"));
                }
            } else if obj.get_id() == TouristTrap::CAPTAINS_CHEST().get() {
                if player.get_cache().has_key(&s("tourist_chest")) || player.get_quest_stage_questinterface(&self.up()) == -1 {
                    if player.get_carried_items().has_catalog_id_2(ItemId::BEDOBIN_COPY_KEY.id(), &Optional::of(&Some(false))) {
                        if !player.get_carried_items().has_catalog_id_2(ItemId::TECHNICAL_PLANS.id(), &Optional::of(&Some(false))) {
                            Functions::mes(&arr!([s("While the Captain's distracted, you quickly unlock the chest.")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("You use the Bedobin Copy Key to open the chest.")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("You open the chest and take out the plans.")]));
                            Functions::delay_1(3).await;
                            Functions::give(player, ItemId::TECHNICAL_PLANS.id(), 1);
                            if !player.get_cache().has_key(&s("tech_plans")) {
                                player.get_cache().store(&s("tech_plans"), Some(true));
                            }
                        } else {
                            player.message(&s("The chest is empty."));
                        }
                        if player.get_cache().has_key(&s("sailing")) {
                            player.get_cache().remove(&s("sailing"));
                        }
                        if player.get_cache().has_key(&s("tourist_chest")) {
                            player.get_cache().remove(&s("tourist_chest"));
                        }
                    } else {
                        if player.get_cache().has_key(&s("sailing")) {
                            player.get_cache().remove(&s("sailing"));
                        }
                        if player.get_cache().has_key(&s("tourist_chest")) {
                            player.get_cache().remove(&s("tourist_chest"));
                        }
                        player.message(&s("This chest needs a key!"));
                    }
                } else {
                    let mut n: Npc = Functions::ifnearvisnpc(player, NpcId::CAPTAIN_SIAD.id(), 5);
                    if n.is_null() {
                        let npc: Npc = Functions::addnpc(&player.get_world(), NpcId::CAPTAIN_SIAD.id(), 85, 1745);
                        player.get_world().get_server().get_game_event_handler().add(&TouristTrapSingleEvent3::new(self, player, &npc, &player.get_world(), &null(), 640 * 490, &s("Captain Siad Despawn Delay")));
                        n = npc.clone();
                        Functions::delay_1(2).await;
                    }
                    self.captain_siad_dialogue(player, &n, -1, obj).await;
                }
            }
        })
    }
    pub fn block_op_npc(&self, player: &Player, npc: &Npc, command: &Str) -> bool {
        return npc.get_id() == NpcId::MERCENARY_CAPTAIN.id() && command.equals_ignore_case(&s("watch"));
    }
    pub fn on_op_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::MERCENARY_CAPTAIN.id() && command.equals_ignore_case(&s("watch")) {
                Functions::mes(&arr!([s("You watch the Mercenary Captain for some time.")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("He has a large metal key attached to his belt.")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("You notice that he usually gets his men to do his dirty work.")]));
                Functions::delay_1(3).await;
            }
        })
    }
    pub fn block_kill_npc(&self, player: &Player, npc: &Npc) -> bool {
        return npc.get_id() == NpcId::MERCENARY_CAPTAIN.id();
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::MERCENARY_CAPTAIN.id() {
                player.message(&s("You kill the captain!"));
                if player.get_quest_stage_questinterface(&self.up()) == 1 && !player.get_cache().has_key(&s("first_kill_captn")) {
                    player.get_cache().store(&s("first_kill_captn"), Some(true));
                }
                if !player.get_carried_items().has_catalog_id_2(ItemId::METAL_KEY.id(), &Optional::of(&Some(false))) {
                    Functions::give(player, ItemId::METAL_KEY.id(), 1);
                    Functions::mes(&arr!([s("The mercenary captain drops a metal key on the floor.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("You quickly grab the key and add it to your inventory.")]));
                    Functions::delay_1(3).await;
                }
            }
        })
    }
    pub fn block_attack_npc(&self, player: &Player, npc: &Npc) -> bool {
        return player.get_quest_stage_questinterface(&self.up()) >= 0 && (npc.get_id() == NpcId::CAPTAIN_SIAD.id() || npc.get_id() == NpcId::MERCENARY.id() || npc.get_id() == NpcId::MERCENARY_ESCAPEGATES.id() || npc.get_id() == NpcId::MERCENARY_LIFTPLATFORM.id() || npc.get_id() == NpcId::MERCENARY_JAILDOOR.id() || npc.get_id() == NpcId::MERCENARY_CAPTAIN.id() && player.get_carried_items().get_inventory().count_id(ItemId::METAL_KEY.id()) < 1);
    }
    pub fn on_attack_npc<'a>(&'a self, player: &'a Player, affectedmob: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            self.try_to_attack_mercenarys(player, affectedmob).await;
        })
    }
    pub fn block_player_range_npc(&self, player: &Player, npc: &Npc) -> bool {
        return player.get_quest_stage_questinterface(&self.up()) >= 0 && (npc.get_id() == NpcId::CAPTAIN_SIAD.id() || npc.get_id() == NpcId::MERCENARY.id() || npc.get_id() == NpcId::MERCENARY_ESCAPEGATES.id() || npc.get_id() == NpcId::MERCENARY_LIFTPLATFORM.id() || npc.get_id() == NpcId::MERCENARY_JAILDOOR.id() || npc.get_id() == NpcId::MERCENARY_CAPTAIN.id() && player.get_carried_items().get_inventory().count_id(ItemId::METAL_KEY.id()) < 1);
    }
    pub fn on_player_range_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            self.try_to_attack_mercenarys(player, npc).await;
        })
    }
    pub fn block_spell_npc(&self, player: &Player, npc: &Npc) -> bool {
        let quest_stage: bool = player.get_quest_stage_questinterface(&self.up()) >= 0;
        let is_merc: bool = npc.get_id() == NpcId::CAPTAIN_SIAD.id() || npc.get_id() == NpcId::MERCENARY.id() || npc.get_id() == NpcId::MERCENARY_ESCAPEGATES.id() || npc.get_id() == NpcId::MERCENARY_LIFTPLATFORM.id() || npc.get_id() == NpcId::MERCENARY_JAILDOOR.id();
        let is_merc_captain: bool = npc.get_id() == NpcId::MERCENARY_CAPTAIN.id() && player.get_carried_items().get_inventory().count_id(ItemId::METAL_KEY.id()) < 1;
        if player.in_combat() {
            let mut victim: Npc = null();
            if player.get_combat_event().get_attacker().is_npc() {
                victim = player.get_combat_event().get_attacker().cast::<Npc>();
            } else if player.get_combat_event().get_victim().is_npc() {
                victim = player.get_combat_event().get_victim().cast::<Npc>();
            }
            if !victim.is_null() && victim.get_uuid().same(&npc.get_uuid()) {
                return false;
            }
        }
        return quest_stage && (is_merc || is_merc_captain);
    }
    pub fn on_spell_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            self.try_to_attack_mercenarys(player, n).await;
        })
    }
    pub fn try_to_attack_mercenarys<'a>(&'a self, player: &'a Player, affectedmob: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let mut affectedmob = affectedmob.clone();
            if player.in_combat() {
                return;
            }
            if affectedmob.get_id() == NpcId::CAPTAIN_SIAD.id() {
                player.message(&s("Captain Siad looks pretty aggressive."));
                player.message(&s("Are you sure you want to attack him?"));
                let menu: i32 = Functions::multi(player, &arr!([s("Yes, I want to attack him."), s("Nope, I've changed my mind.")])).await;
                if menu == 0 {
                    Functions::npcsay(player, &affectedmob, &arr!([s("Guards! Guards!")])).await;
                    affectedmob.start_combat(player);
                    self.captain_siad_dialogue(player, &affectedmob, TouristTrapSiad::PUNISHED, &null()).await;
                } else if menu == 1 {
                    player.message(&s("You change your mind about attacking the Captain."));
                }
            } else if affectedmob.get_id() == NpcId::MERCENARY_CAPTAIN.id() || affectedmob.get_id() == NpcId::MERCENARY.id() || affectedmob.get_id() == NpcId::MERCENARY_ESCAPEGATES.id() {
                player.message(&s("This guard looks fearsome and very aggressive."));
                player.message(&s("Are you sure you want to attack him?"));
                let menu: i32 = Functions::multi(player, &arr!([s("Yes, I want to attack him."), s("Nope, I've changed my mind.")])).await;
                if menu == 0 {
                    player.message(&s("You decide to attack the guard."));
                    Functions::npcsay(player, &affectedmob, &arr!([s("Guards! Guards!")])).await;
                    if affectedmob.get_id() == NpcId::MERCENARY_CAPTAIN.id() {
                        let helpermob: Npc = Functions::ifnearvisnpc(player, NpcId::MERCENARY.id(), 10);
                        if !helpermob.is_null() {
                            affectedmob = helpermob.clone();
                        }
                    }
                    affectedmob.start_combat(player);
                    if affectedmob.get_id() == NpcId::MERCENARY_ESCAPEGATES.id() {
                        player.message(&s("More guards rush to catch you."));
                        Functions::mes(&arr!([s("You are roughed up a bit by the guards as you're manhandlded to a cell.")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, &affectedmob, &arr!([s("Into the cell you go! I hope this teaches you a lesson.")])).await;
                        player.teleport(89, 801);
                    } else {
                        Functions::npcsay(player, &affectedmob, &arr!([s("Guards, guards!")])).await;
                        Functions::mes(&arr!([s("Nearby guards quickly grab you and rough you up a bit.")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, &affectedmob, &arr!([s("Let's see how good you are with desert survival techniques!")])).await;
                        Functions::mes(&arr!([s("You're bundled into the back of a cart and blindfolded...")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("Sometime later you wake up in the desert.")]));
                        Functions::delay_1(3).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::BOWL_OF_WATER.id(), &Optional::of(&Some(false))) {
                            Functions::npcsay(player, &affectedmob, &arr!([s("You won't be needing that water any more!")])).await;
                            Functions::mes(&arr!([s("The guards throw your water away...")]));
                            Functions::delay_1(3).await;
                            player.get_carried_items().remove(&Item::new(ItemId::BOWL_OF_WATER.id()));
                        }
                        Functions::mes(&arr!([s("The guards move off in the cart leaving you stranded in the desert.")]));
                        Functions::delay_1(3).await;
                        let desert_loc: Point = self.f().desert_tp_points.get().at(DataConversions::get_random().below(self.f().desert_tp_points.get().len()));
                        player.teleport(desert_loc.get_x(), desert_loc.get_y());
                    }
                } else if menu == 1 {
                    player.message(&s("You decide not to attack the guard."));
                }
            } else if affectedmob.get_id() == NpcId::MERCENARY_LIFTPLATFORM.id() || affectedmob.get_id() == NpcId::MERCENARY_JAILDOOR.id() {
                player.message(&s("This guard looks fearsome and very aggressive."));
                player.message(&s("Are you sure you want to attack him?"));
                let menu: i32 = Functions::multi(player, &arr!([s("Yes, I want to attack him."), s("Nope, I've changed my mind.")])).await;
                if menu == 0 {
                    player.message(&s("You decide to attack the guard."));
                    Functions::npcsay(player, &affectedmob, &arr!([s("Guards! Guards!")])).await;
                    affectedmob.start_combat(player);
                    if player.get_carried_items().has_catalog_id_2(ItemId::ANA_IN_A_BARREL.id(), &Optional::of(&Some(false))) {
                        Functions::npcsay(player, &affectedmob, &arr!([s("Hey, what's in this barrel?"), s("Right...we'll take that off your hands!")])).await;
                        Functions::mes(&arr!([s("The guards drag Ana into the distance...")]));
                        Functions::delay_1(3).await;
                        player.get_carried_items().remove(&Item::new(ItemId::ANA_IN_A_BARREL.id()));
                    }
                    Functions::mes(&arr!([s("Some guards rush to help their comrade.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("You are roughed up a bit by the guards as you're manhandlded into a cell.")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, &affectedmob, &arr!([s("Into the cell you go! I hope this teaches you a lesson.")])).await;
                    player.teleport(74, 3626);
                } else if menu == 1 {
                    player.message(&s("You decide not to attack the guard."));
                }
            }
        })
    }
    pub fn captain_want_to_throw_player<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let mut n = n.clone();
            n = Functions::ifnearvisnpc(player, NpcId::MERCENARY.id(), 10);
            if !n.is_null() {
                let punishment: i32 = DataConversions::random(0, 3);
                if punishment == 0 {
                    player.message(&s("A guard approaches you and pretends to start hiting you."));
                    Functions::npcsay(player, &n, &arr!([s("Take that you infidel!")])).await;
                    player.message(&s("The guard leans closer to you and says in a low voice."));
                    Functions::npcsay(player, &n, &arr!([s("We're sick of having to kill every lunatic that comes along"), s("and insults the captain, it makes such a mess."), s("Thankfully, he's a bit decrepid so he doesn't notice"), s("so please, buzz off and don't come here again.")])).await;
                } else if punishment == 1 {
                    player.message(&s("The guard approaches you again kicks you slightly."));
                    Functions::say_3(player, &n, &arr!([s("Ow!")])).await;
                    Functions::npcsay(player, &n, &arr!([s("Take that you mad child of a dog!")])).await;
                    player.message(&s("The guard leans closer to you and says in a low voice."));
                    Functions::npcsay(player, &n, &arr!([s("What are you doing here again?"), s("Didn't I tell you to get out of here!"), s("Now get lost, properly this time!"), s("Or we may be forced to see his orders through properly.")])).await;
                } else if punishment == 2 {
                    player.message(&s("A guard approaches you and looks very angry, he slaps you across the face."));
                    Functions::npcsay(player, &n, &arr!([s("Prepare to die effendi!")])).await;
                    player.message(&s("The guard leans close and whispers"));
                    Functions::npcsay(player, &n, &arr!([s("Are you mad effendi!"), s("This is your last chance."), s("Leave now and never come back."), s("Or I'll introduce you to my friend.")])).await;
                    player.message(&s("The guard half draws his fearsome looking scimitar."));
                    Functions::npcsay(player, &n, &arr!([s("And we'll be pleased to clean the mess up after you've been dispatched.")])).await;
                } else {
                    player.message(&s("An angry guard approaches you and whips out his sword."));
                    Functions::npcsay(player, &n, &arr!([cat!(if DataConversions::get_random().next_boolean() { s("Guard: ") } else { s("") }, "Ok, that does it!"), s("You're in serious trouble now!")])).await;
                    if DataConversions::get_random().next_boolean() {
                        Functions::npcsay(player, &n, &arr!([player.get_text(&s("TouristTrapCaptainWantsToThrowPlayerOkMenWeNeedToTeachThis")), s("about desert survival techniques.")])).await;
                        Functions::mes(&arr!([s("The guards grab you and beat you up.")]));
                        Functions::delay_1(3).await;
                    } else {
                        Functions::npcsay(player, &n, &arr!([s("Ok men, we need to teach this person a thing or two"), s("about desert survival techniques.")])).await;
                        Functions::mes(&arr!([s("The guards grab you and rough you up a bit.")]));
                        Functions::delay_1(3).await;
                    }
                    player.damage(DataConversions::random(4, 7));
                    Functions::mes(&arr!([s("You're grabed and manhandled onto a cart.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Sometime later you're dumped in the middle of the desert.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("The guards move off in the cart leaving you stranded in the desert.")]));
                    Functions::delay_1(3).await;
                    let desert_loc: Point = self.f().desert_tp_points.get().at(DataConversions::get_random().below(self.f().desert_tp_points.get().len()));
                    player.teleport(desert_loc.get_x(), desert_loc.get_y());
                }
            }
        })
    }
    pub fn fail_escape_ana_in_barrel<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let mut n = n.clone();
            if player.get_carried_items().has_catalog_id_2(ItemId::ANA_IN_A_BARREL.id(), &Optional::of(&Some(false))) {
                n = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::MERCENARY.id(), player.get_x(), player.get_y(), 60000);
                Functions::delay().await;
                Functions::npcsay(player, &n, &arr!([s("Hey, where d'ya think you're going with that barrel?"), s("You should know that they go out on the cart!"), s("We'd better check this out!")])).await;
                player.message(&s("The guards prize the lid off the barrel."));
                player.get_carried_items().remove(&Item::new(ItemId::ANA_IN_A_BARREL.id()));
                Functions::npcsay(player, &n, &arr!([s("Blimey! It's a jail break!"), s("They're making a break for it!")])).await;
                let ana: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::ANA.id(), player.get_x(), player.get_y(), 30000);
                Functions::delay().await;
                Functions::npcsay(player, &ana, &arr!([s("I could have told you we wouldn't get away with it!"), s("Now look at the mess you've caused!")])).await;
                player.message(&s("The guards grab Ana and drag her away."));
                if !ana.is_null() {
                    ana.remove();
                }
                Functions::mes(&arr!([s("@gre@Ana: Hey, watch it with the hands buster.")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("@gre@Ana: These are the upper market slaves clothes doncha know!")]));
                Functions::delay_1(3).await;
                Functions::npcsay(player, &n, &arr!([s("Right, we'd better teach you a lesson as well!")])).await;
                Functions::mes(&arr!([s("The guards rough you up a bit.")]));
                Functions::delay_1(3).await;
                Functions::npcsay(player, &n, &arr!([player.get_text(&s("TouristTrapFailEscapeAnaInBarrelRightLadsStuff")), s("Specially for our most honoured guests.")])).await;
                player.message(&s("The guards drag you away to a cell."));
                Functions::mes(&arr!([s("@yel@Guards: There you go, we hope you 'dig' you're stay here.")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("@yel@Guards: Har! Har! Har!")]));
                Functions::delay_1(3).await;
                if !n.is_null() {
                    n.remove();
                }
                player.teleport(75, 3626);
            }
        })
    }
    pub fn fail_window_ana_in_barrel<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_carried_items().has_catalog_id_2(ItemId::ANA_IN_A_BARREL.id(), &Optional::of(&Some(false))) {
                Functions::mes(&arr!([s("You focus all of your strength on the bar. Your muscles ripple!")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("You manage to bend the bars on the window .")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("You'll never get Ana in the Barrel through the window.")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("The barrel is just too big.")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("@gre@Ana: Don't think for one minute ...")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("@gre@Ana: you're gonna get me through that window!")]));
                Functions::delay_1(3).await;
            }
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return obj.get_id() == TouristTrap::JAIL_DOOR().get() && obj.get_x() == 88 && obj.get_y() == 801 || obj.get_id() == TouristTrap::WINDOW().get() && (obj.get_x() == 90 || obj.get_x() == 89) && obj.get_y() == 802 || obj.get_id() == TouristTrap::TENT_DOOR_1().get() || obj.get_id() == TouristTrap::TENT_DOOR_2().get() || obj.get_id() == TouristTrap::CAVE_JAIL_DOOR().get() || obj.get_id() == TouristTrap::STURDY_IRON_GATE().get();
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == TouristTrap::WINDOW().get() && (obj.get_x() == 90 || obj.get_x() == 89) && obj.get_y() == 802 {
                Functions::mes(&arr!([s("You search the window.")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("After some time you find that one of the bars looks weak,  ")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("you may be able to bend one of the bars. ")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Would you like to try ?")]));
                Functions::delay_1(3).await;
                let menu: i32 = Functions::multi(player, &arr!([s("Yes, I'll bend the bar."), s("No, I'd better stay here.")])).await;
                if menu == 0 {
                    self.attempt_bend_bar(player).await;
                } else if menu == 1 {
                    Functions::mes(&arr!([s("You decide to stay in the cell.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Maybe they'll let you out soon?")]));
                    Functions::delay_1(3).await;
                }
            } else if obj.get_id() == TouristTrap::JAIL_DOOR().get() && obj.get_x() == 88 && obj.get_y() == 801 {
                if player.get_carried_items().has_catalog_id_2(ItemId::CELL_DOOR_KEY.id(), &Optional::of(&Some(false))) {
                    player.message(&s("You unlock the door and walk through."));
                    Functions::do_door(obj, player);
                } else {
                    Functions::mes(&arr!([s("You need a key to unlock this door,")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("And you don't seem to have one that fits.")]));
                    Functions::delay_1(3).await;
                }
            } else if obj.get_id() == TouristTrap::TENT_DOOR_1().get() {
                if player.get_y() <= 793 {
                    player.teleport(171, 795);
                } else {
                    let mut n: Npc = Functions::ifnearvisnpc(player, NpcId::BEDABIN_NOMAD_GUARD.id(), 5);
                    if n.is_null() {
                        n = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::BEDABIN_NOMAD_GUARD.id(), player.get_x(), player.get_y(), 60000);
                        Functions::delay().await;
                    }
                    n.teleport(170, 794);
                    match player.get_quest_stage_questinterface(&self.up()) {
                        8 | 9 | 10 | -1 => {
                            Functions::npcsay(player, &n, &arr!([s("Sorry, but you can't use the tent without permission."), s("But thanks for your help to the Bedabin people.")])).await;
                            if player.get_carried_items().has_catalog_id_2(ItemId::TECHNICAL_PLANS.id(), &Optional::of(&Some(false))) {
                                Functions::npcsay(player, &n, &arr!([s("And we'll take those plans off your hands as well!")])).await;
                                player.get_carried_items().remove(&Item::new(ItemId::TECHNICAL_PLANS.id()));
                            }
                        }
                        _ => {
                            Functions::npcsay(player, &n, &arr!([s("Sorry, this is a private tent, no one is allowed in."), s("Orders of Al Shabim...")])).await;
                        }
                    }
                }
            } else if obj.get_id() == TouristTrap::TENT_DOOR_2().get() {
                Functions::do_tent_door(obj, player);
            } else if obj.get_id() == TouristTrap::CAVE_JAIL_DOOR().get() {
                let n: Npc = Functions::ifnearvisnpc(player, NpcId::MERCENARY_JAILDOOR.id(), 5);
                if !n.is_null() {
                    if player.get_x() >= 72 {
                        if !Functions::ifheld_3(player, ItemId::ROCKS.id(), 15) {
                            Functions::npcsay(player, &n, &arr!([s("Hey, move away from the gate."), s("If you wanna get out, you're gonna have to mine for it."), s("You're gonna have to bring me 15 loads of rocks - in one go!"), s("And then I'll let you out."), s("You can go back and work with the other slaves then!")])).await;
                        } else {
                            Functions::say_3(player, &n, &arr!([s("Hey, I have your rocks here, let me out.")])).await;
                            for i in 0..15 {
                                player.get_carried_items().remove(&Item::new(ItemId::ROCKS.id()));
                            }
                            Functions::npcsay(player, &n, &arr!([s("Ok, ok, come on out.")])).await;
                            player.teleport(71, 3626);
                            player.message(&s("The guard unlocks the gate and lets you out."));
                            player.teleport(69, 3625);
                        }
                    } else {
                        Functions::npcsay(player, &n, &arr!([s("Hey, move away from that gate!")])).await;
                    }
                }
            } else if obj.get_id() == TouristTrap::STURDY_IRON_GATE().get() {
                if player.get_y() >= 3617 {
                    if player.get_carried_items().has_catalog_id_2(ItemId::WROUGHT_IRON_KEY.id(), &Optional::of(&Some(false))) {
                        player.message(&s("You use the wrought iron key to unlock the gate."));
                        player.teleport(player.get_x(), player.get_y() - 1);
                    } else {
                        Functions::mes(&arr!([s("You need a key to unlock this door,")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("And you don't seem to have one that fits.")]));
                        Functions::delay_1(3).await;
                    }
                } else {
                    player.message(&s("You push the gate open and walk through."));
                    player.teleport(player.get_x(), player.get_y() + 1);
                }
            }
        })
    }
    pub fn attempt_bend_bar<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("You focus all of your strength on the bar. Your muscles ripple!")]));
            Functions::delay_1(3).await;
            if player.get_x() <= 89 {
                let attempt_: i32 = DataConversions::random(0, 1);
                if attempt_ == 0 {
                    Functions::mes(&arr!([s("You find it hard to bend the bar, perhaps you should try again?")]));
                    Functions::delay_1(3).await;
                    let stay: i32 = Functions::multi(player, &arr!([s("Yes, I'll try to bend the bar again."), s("No, I'm going to give up.")])).await;
                    if stay == 0 {
                        self.attempt_bend_bar(player).await;
                    } else if stay == 1 {
                        Functions::mes(&arr!([s("You decide to stay in the cell.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("Maybe they'll let you out soon?")]));
                        Functions::delay_1(3).await;
                    }
                } else {
                    if player.get_carried_items().has_catalog_id_2(ItemId::ANA_IN_A_BARREL.id(), &Optional::of(&Some(false))) {
                        self.fail_window_ana_in_barrel(player, &null()).await;
                    } else {
                        Functions::mes(&arr!([s("You manage to bend the bar and climb out of the window.")]));
                        Functions::delay_1(3).await;
                        player.inc_exp(Skill::STRENGTH().get().id().unwrap(), 40, true);
                        player.teleport(90, 802);
                        player.message(&s("You land near some rough rocks, which you may be able to climb."));
                    }
                }
            } else {
                let attempt_: i32 = DataConversions::random(0, 1);
                if attempt_ == 0 {
                    Functions::mes(&arr!([s("You find it hard to bend the bar, perhaps you should try again?")]));
                    Functions::delay_1(3).await;
                    let stay: i32 = Functions::multi(player, &arr!([s("Yes, I'll try to bend the bar again."), s("No, I'm going to give up.")])).await;
                    if stay == 0 {
                        self.attempt_bend_bar(player).await;
                    } else if stay == 1 {
                        Functions::mes(&arr!([s("You decide to stay in the cell.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("Maybe they'll let you out soon?")]));
                        Functions::delay_1(3).await;
                    }
                } else {
                    if player.get_carried_items().has_catalog_id_2(ItemId::ANA_IN_A_BARREL.id(), &Optional::of(&Some(false))) {
                        self.fail_window_ana_in_barrel(player, &null()).await;
                    } else {
                        Functions::mes(&arr!([s("You manage to bend the bar !")]));
                        Functions::delay_1(3).await;
                        player.inc_exp(Skill::STRENGTH().get().id().unwrap(), 40, true);
                        player.teleport(89, 802);
                        player.message(&s("You climb back inside the cell."));
                    }
                }
            }
        })
    }
    pub fn succeed_rate(&self, player: &Player) -> bool {
        let random: i32 = DataConversions::get_random().below(5);
        if random == 4 || random == 3 {
            return false;
        } else {
            return true;
        }
        unreachable!()
    }
    pub fn player_armed(&self, player: &Player) -> TouristTrapArmed {
        for robes in TouristTrap::allow().get().each() {
            self.f().allowed.get().add(&Some(robes));
        }
        for pos in TouristTrap::restricted().get().each() {
            self.f().wield_pos.get().add(&Some(pos));
        }
        let mut has_armour: bool = false;
        let mut has_weapon: bool = false;
        let mut wieldpos: i32 = 0;
        {
            for item in player.get_carried_items().get_inventory().get_items().each() {
                if item.is_wielded() && item.get_def(&player.get_world()).get_wield_position() > 5 && self.f().allowed.get().contains(&Some(item.get_catalog_id())) {
                    continue;
                }
                wieldpos = item.get_def(&player.get_world()).get_wield_position();
                if item.is_wielded() && self.f().wield_pos.get().contains(&Some(wieldpos)) {
                    if wieldpos == 3 {
                        if item.get_def(&player.get_world()).get_name().to_lower_case().contains(&s("shield")) {
                            has_armour = true;
                        } else {
                            has_weapon = true;
                        }
                    } else if wieldpos == 4 {
                        has_weapon = true;
                    } else {
                        has_armour = true;
                    }
                }
            }
        }
        if has_weapon && has_armour {
            return TouristTrapArmed::BOTH;
        } else if has_weapon {
            return TouristTrapArmed::WEAPON;
        } else if has_armour {
            return TouristTrapArmed::ARMOUR;
        } else {
            return TouristTrapArmed::NONE;
        }
        unreachable!()
    }
    pub fn delayed_return_slave(&self, player: &Player, n: &Npc) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            player.get_world().get_server().get_game_event_handler().add(&TouristTrapSingleEvent5::new(self, n, &player.get_world(), &null(), 640 * 50, &s("Tourist Trap Delayed Return Slave"), DuplicationStrategy::ALLOW_MULTIPLE));
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let e = thrown;
                }
            }
        }
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return item.get_catalog_id() == ItemId::PROTOTYPE_THROWING_DART.id() && npc.get_id() == NpcId::AL_SHABIM.id();
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::AL_SHABIM.id() && player.get_carried_items().has_catalog_id_2(ItemId::PROTOTYPE_THROWING_DART.id(), &Optional::of(&Some(false))) {
                if player.get_quest_stage_questinterface(&self.up()) == 7 {
                    TouristTrap::al_shabim_dialogue(player, npc, TouristTrapAlShabim::MADE_WEAPON).await;
                } else if player.get_quest_stage_questinterface(&self.up()) > 7 || player.get_quest_stage_questinterface(&self.up()) == -1 {
                    Functions::npcsay(player, npc, &arr!([s("Where did you get this from Effendi!"), s("I'll have to confiscate this for your own safety!")])).await;
                    player.get_carried_items().remove(&Item::new(ItemId::PROTOTYPE_THROWING_DART.id()));
                }
            }
        })
    }
}

class! {
    pub TouristTrapIrene(TouristTrapIreneFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.touristtrap.TouristTrap$Irene" [] {
        outer: TouristTrap,
    }
    methods {
    }
}

impl TouristTrapIrene {
    pub const WHENDIDSHEGO: i32 = 0;
    pub const WHATDIDSHEGO: i32 = 1;
    pub const REWARD: i32 = 2;
    pub const LOOKFORDAUGHTER: i32 = 3;
    pub const GETBACKDAUGHTER: i32 = 4;
    pub fn new(outer: &TouristTrap) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}

class! {
    pub TouristTrapMercenary(TouristTrapMercenaryFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.touristtrap.TouristTrap$Mercenary" [] {
        outer: TouristTrap,
    }
    methods {
    }
}

impl TouristTrapMercenary {
    pub const THROW_PLAYER: i32 = 0;
    pub const PLACE_START: i32 = 1;
    pub const PLACE_SECOND: i32 = 2;
    pub const ORDER_KILL_PEOPLE: i32 = 3;
    pub const GUARDING_FIRST: i32 = 4;
    pub const GUARDING_SECOND: i32 = 5;
    pub const ANA_FIRST: i32 = 6;
    pub const ANA_SECOND: i32 = 7;
    pub const LEAVE_DESERT: i32 = 8;
    pub const THROW_PRISON: i32 = 9;
    pub fn new(outer: &TouristTrap) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}

class! {
    pub TouristTrapMercenaryCaptain(TouristTrapMercenaryCaptainFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.touristtrap.TouristTrap$MercenaryCaptain" [] {
        outer: TouristTrap,
    }
    methods {
    }
}

impl TouristTrapMercenaryCaptain {
    pub const GUARDING: i32 = 0;
    pub const DONTSCAREME: i32 = 1;
    pub const MUSTBESOMETHINGICANDO: i32 = 2;
    pub fn new(outer: &TouristTrap) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}

class! {
    pub TouristTrapSlave(TouristTrapSlaveFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.touristtrap.TouristTrap$Slave" [] {
        outer: TouristTrap,
    }
    methods {
    }
}

impl TouristTrapSlave {
    pub const NEWRECRUIT: i32 = 0;
    pub const UNDOTHEM: i32 = 1;
    pub const GIVEITAGO: i32 = 2;
    pub fn new(outer: &TouristTrap) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}

class! {
    pub TouristTrapMercenaryInside(TouristTrapMercenaryInsideFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.touristtrap.TouristTrap$MercenaryInside" [] {
        outer: TouristTrap,
    }
    methods {
    }
}

impl TouristTrapMercenaryInside {
    pub const PINEAPPLES: i32 = 0;
    pub const UNDERSTAND: i32 = 1;
    pub fn new(outer: &TouristTrap) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}

class! {
    pub TouristTrapBedabinNomad(TouristTrapBedabinNomadFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.touristtrap.TouristTrap$BedabinNomad" [] {
        outer: TouristTrap,
    }
    methods {
    }
}

impl TouristTrapBedabinNomad {
    pub const JUGOFWATER: i32 = 0;
    pub const FULLWATERSKIN: i32 = 1;
    pub const BUCKETOFWATER: i32 = 2;
    pub const SHANTAYPASS: i32 = 3;
    pub const PLACE: i32 = 4;
    pub fn new(outer: &TouristTrap) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}

class! {
    pub TouristTrapAlShabim(TouristTrapAlShabimFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.touristtrap.TouristTrap$AlShabim" [] {
        outer: TouristTrap,
    }
    methods {
    }
}

impl TouristTrapAlShabim {
    pub const WHATISTHISPLACE: i32 = 0;
    pub const HAVE_PLANS: i32 = 1;
    pub const MADE_WEAPON: i32 = 2;
    pub fn new(outer: &TouristTrap) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}

class! {
    pub TouristTrapSiad(TouristTrapSiadFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.touristtrap.TouristTrap$Siad" [] {
        outer: TouristTrap,
    }
    methods {
    }
}

impl TouristTrapSiad {
    pub const PREPARETODIE: i32 = 0;
    pub const SLAVESBROKENFREE: i32 = 1;
    pub const FIREFIRE: i32 = 2;
    pub const TWOMINUTES: i32 = 3;
    pub const ERM: i32 = 4;
    pub const SERVICE: i32 = 5;
    pub const DRAGON: i32 = 6;
    pub const LONELY: i32 = 7;
    pub const PLANS: i32 = 8;
    pub const SUCCEED: i32 = 9;
    pub const BOOKS: i32 = 10;
    pub const PUNISHED: i32 = 11;
    pub fn new(outer: &TouristTrap) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}

class! {
    pub TouristTrapAna(TouristTrapAnaFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.touristtrap.TouristTrap$Ana" [] {
        outer: TouristTrap,
    }
    methods {
    }
}

impl TouristTrapAna {
    pub const TRYGETYOUOUTOFHERE: i32 = 0;
    pub const GOTTHAT: i32 = 1;
    pub const SNEAKEDPAST: i32 = 2;
    pub const GUARDSRUBBISH: i32 = 3;
    pub fn new(outer: &TouristTrap) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}

java_enum! {
    pub TouristTrapArmed(TouristTrapArmedFields) "com.openrsc.server.plugins.authentic.quests.members.touristtrap.TouristTrap$Armed" [] {
    }
    constants {
        NONE = 0 => |it| it.init();
        ARMOUR = 1 => |it| it.init();
        WEAPON = 2 => |it| it.init();
        BOTH = 3 => |it| it.init();
    }
}

impl TouristTrapArmed {
    pub fn init(&self) {
    }
}

class! {
    pub TouristTrapSingleEvent1(TouristTrapSingleEvent1Fields): SingleEvent, "com.openrsc.server.plugins.authentic.quests.members.touristtrap.TouristTrap$1" [] {
        outer: TouristTrap,
        c_player: Player,
        c_n: Npc,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| TouristTrapSingleEvent1::of(this).action();
    }
}

impl TouristTrapSingleEvent1 {
    pub fn new(outer: &TouristTrap, c_player: &Player, c_n: &Npc, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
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
        Functions::npc_yell(&self.f().c_player.get(), &self.f().c_n.get(), &arr!([s("Is that the time, I ought to be going.")]));
        self.get_world().get_server().get_game_event_handler().add(&TouristTrapSingleEvent2::new(self, &self.f().c_n.get(), &self.get_world(), &null(), 640 * 5, &s("Draft Mercenary Remove")));
    }
}

class! {
    pub TouristTrapSingleEvent3(TouristTrapSingleEvent3Fields): SingleEvent, "com.openrsc.server.plugins.authentic.quests.members.touristtrap.TouristTrap$2" [] {
        outer: TouristTrap,
        c_player: Player,
        c_npc: Npc,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| TouristTrapSingleEvent3::of(this).action();
    }
}

impl TouristTrapSingleEvent3 {
    pub fn new(outer: &TouristTrap, c_player: &Player, c_npc: &Npc, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_npc.set(c_npc.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        Functions::npc_yell(&self.f().c_player.get(), &self.f().c_npc.get(), &arr!([s("Ah, time for my evening snooze!")]));
        self.get_world().get_server().get_game_event_handler().add(&TouristTrapSingleEvent4::new(self, &self.f().c_npc.get(), &self.get_world(), &null(), 640 * 5, &s("Captain Siad Remove")));
    }
}

class! {
    pub TouristTrapSingleEvent5(TouristTrapSingleEvent5Fields): SingleEvent, "com.openrsc.server.plugins.authentic.quests.members.touristtrap.TouristTrap$3" [] {
        outer: TouristTrap,
        c_n: Npc,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| TouristTrapSingleEvent5::of(this).action();
    }
}

impl TouristTrapSingleEvent5 {
    pub fn new(outer: &TouristTrap, c_n: &Npc, world: &World, owner: &Player, delay: i32, descriptor: &Str, duplication_strategy: DuplicationStrategy) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_n.set(c_n.clone());
        this.init(world, owner, delay, descriptor, duplication_strategy);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str, duplication_strategy: DuplicationStrategy) {
        SingleEvent::init_5(self, world, owner, delay, descriptor, duplication_strategy);
    }
    pub fn action(&self) {
        Functions::changenpc(&self.f().c_n.get(), NpcId::MINING_SLAVE.id(), true);
    }
}

class! {
    pub TouristTrapSingleEvent2(TouristTrapSingleEvent2Fields): SingleEvent, "com.openrsc.server.plugins.authentic.quests.members.touristtrap.TouristTrap$1$1" [] {
        outer: TouristTrapSingleEvent1,
        c_n: Npc,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| TouristTrapSingleEvent2::of(this).action();
    }
}

impl TouristTrapSingleEvent2 {
    pub fn new(outer: &TouristTrapSingleEvent1, c_n: &Npc, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_n.set(c_n.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        self.f().c_n.get().remove();
    }
}

class! {
    pub TouristTrapSingleEvent4(TouristTrapSingleEvent4Fields): SingleEvent, "com.openrsc.server.plugins.authentic.quests.members.touristtrap.TouristTrap$2$1" [] {
        outer: TouristTrapSingleEvent3,
        c_npc: Npc,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| TouristTrapSingleEvent4::of(this).action();
    }
}

impl TouristTrapSingleEvent4 {
    pub fn new(outer: &TouristTrapSingleEvent3, c_npc: &Npc, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_npc.set(c_npc.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        self.f().c_npc.get().remove();
    }
}
