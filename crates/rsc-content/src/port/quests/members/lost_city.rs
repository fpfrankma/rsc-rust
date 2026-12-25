// Translated from com.openrsc.server.plugins.authentic.quests.members.LostCity by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LostCity(LostCityFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.LostCity" [QuestInterface, TalkNpcTrigger, OpLocTrigger, KillNpcTrigger, UseInvTrigger, OpBoundTrigger, AttackNpcTrigger] {
        leprochaun_tree: i32,
        entrana_ladder: i32,
        dramen_tree: i32,
        magic_door: i32,
        zanaris_door: i32,
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| LostCity::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| LostCity::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| LostCity::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| LostCity::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| LostCity::of(this).handle_reward(player);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| LostCity::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| LostCity::of(this).on_op_loc(player, obj, command);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LostCity::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| LostCity::of(this).on_talk_npc(player, n);
        ATTACK_NPC_TRIGGER_ON_ATTACK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, affectedmob| LostCity::of(this).on_attack_npc(player, affectedmob);
        ATTACK_NPC_TRIGGER_BLOCK_ATTACK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LostCity::of(this).block_attack_npc(player, n);
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LostCity::of(this).block_kill_npc(player, n);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| LostCity::of(this).on_kill_npc(player, n);
        USE_INV_TRIGGER_BLOCK_USE_INV: fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool = |this, player, inv_index, item1, item2| LostCity::of(this).block_use_inv(player, inv_index, item1, item2);
        USE_INV_TRIGGER_ON_USE_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()> = |this, player, inv_index, item1, item2| LostCity::of(this).on_use_inv(player, inv_index, item1, item2);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| LostCity::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| LostCity::of(this).on_op_bound(player, obj, click);
    }
}

impl LostCity {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().leprochaun_tree.set(237);
        self.f().entrana_ladder.set(244);
        self.f().dramen_tree.set(245);
        self.f().magic_door.set(65);
        self.f().zanaris_door.set(66);
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::LOST_CITY;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Lost City (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::LOST_CITY().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let reward: QuestReward = Quest::LOST_CITY().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            player.message(&s("Well done you have completed the Lost City of Zanaris quest"));
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return Functions::in_array_object_objects(&obj.get_id().obj(), &arr!([Object::from(237_i32), Object::from(244_i32), Object::from(245_i32)]));
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            match obj.get_id() {
                244 => {
                    let monk: Npc = Functions::ifnearvisnpc(player, NpcId::MONK_OF_ENTRANA_ENTRANA.id(), 10);
                    if !monk.is_null() {
                        monk.initialize_talk_script(player);
                    }
                }
                237 => {
                    if Functions::at_quest_stage_player_questinterface_int(player, &self.up(), 0) || !player.get_world().get_server().get_config().f().member_world.get() {
                        player.message(&s("There is nothing in this tree"));
                    } else if Functions::get_quest_stage_player_questinterface(player, &self.up()) >= 1 && Functions::get_quest_stage_player_questinterface(player, &self.up()) <= 3 {
                        let leprechaun: Npc = Functions::ifnearvisnpc(player, NpcId::LEPRECHAUN.id(), 15);
                        if !leprechaun.is_null() {
                            player.message(&s("There is nothing in this tree"));
                        } else {
                            player.message(&s("A Leprechaun jumps down from the tree and runs off"));
                            let lepr: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::LEPRECHAUN.id(), 172, 661, TimeUnit::SECONDS.to_millis(180) as i32);
                            lepr.walk(173, 661);
                            let result2: Result<Flow<()>, Throwable> = attempt_later(async {
                                Functions::delay().await;
                                lepr.walk(177, 661 + DataConversions::random(0, 10) - 5);
                                Flow::Next
                            }).await;
                            match result2 {
                                Ok(Flow::Next) => {}
                                Ok(_) => unreachable!(),
                                Err(thrown) => {
                                    {
                                        let e = thrown;
                                    }
                                }
                            }
                        }
                    } else {
                        player.message(&s("There is nothing in this tree"));
                    }
                }
                245 => {
                    if Functions::at_quest_stages_player_questinterface_ints(player, &self.up(), &arr!([4, 3, 2, -1])) {
                        if Functions::get_current_level(player, Skill::WOODCUTTING().get().id().unwrap()) < 36 {
                            Functions::mes(&arr!([s("You are not a high enough woodcutting level to chop down this tree")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("You need a woodcutting level of 36")]));
                            Functions::delay_1(3).await;
                            return;
                        }
                        if LostCity::get_woodcut_axe(player) == -1 {
                            player.message(&s("You need an axe to chop down this tree"));
                            return;
                        }
                        if Functions::at_quest_stages_player_questinterface_ints(player, &self.up(), &arr!([4, -1])) {
                            Functions::mes(&arr!([s("You cut a branch from the Dramen tree")]));
                            Functions::delay_1(3).await;
                            Functions::give(player, ItemId::DRAMEN_BRANCH.id(), 1);
                            return;
                        }
                        let spawned_tree_spirit: Npc = Functions::ifnearvisnpc(player, NpcId::TREE_SPIRIT.id(), 15);
                        if Functions::at_quest_stages_player_questinterface_ints(player, &self.up(), &arr!([2])) {
                            Functions::set_quest_stage(player, &self.up(), 3);
                        }
                        if !spawned_tree_spirit.is_null() {
                            Functions::npcsay(player, &spawned_tree_spirit, &arr!([s("Stop"), s("I am the spirit of the Dramen Tree"), s("You must come through me before touching that tree")])).await;
                            return;
                        }
                        let tree_spirit: Npc = Functions::addnpc(&player.get_world(), NpcId::TREE_SPIRIT.id(), 412, 3403);
                        if tree_spirit.is_null() {
                            return;
                        }
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, &tree_spirit, &arr!([s("Stop"), s("I am the spirit of the Dramen Tree"), s("You must come through me before touching that tree")])).await;
                    } else {
                        Functions::mes(&arr!([s("the tree seems to have a ominous aura to it"), s("you do not feel like chopping it down")]));
                        Functions::delay_1(3).await;
                    }
                }
                _ => {}
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return DataConversions::in_array(&arr!([NpcId::ADVENTURER_ARCHER.id(), NpcId::ADVENTURER_CLERIC.id(), NpcId::ADVENTURER_WARRIOR.id(), NpcId::ADVENTURER_WIZARD.id(), NpcId::LEPRECHAUN.id(), NpcId::MONK_OF_ENTRANA_ENTRANA.id()]), n.get_id());
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if !player.get_world().get_server().get_config().f().member_world.get() {
                self.free_player_dialogue(player, n).await;
                return;
            }
            if n.get_id() == NpcId::LEPRECHAUN.id() {
                if Functions::at_quest_stage_player_questinterface_int(player, &self.up(), 0) {
                    Functions::npcsay(player, n, &arr!([s("Ay you big elephant"), s("You have caught me"), s("What would you be wanting with old Shamus then?")])).await;
                    Functions::say_3(player, n, &arr!([s("I'm not sure")])).await;
                    Functions::npcsay(player, n, &arr!([s("Well you'll have to catch me again when you are")])).await;
                    player.message(&s("The leprechaun magically disapeers"));
                    n.remove();
                } else if Functions::at_quest_stage_player_questinterface_int(player, &self.up(), 1) {
                    Functions::npcsay(player, n, &arr!([s("Ay you big elephant"), s("You have caught me"), s("What would you be wanting with old Shamus then?")])).await;
                    Functions::say_3(player, n, &arr!([s("I want to find Zanaris")])).await;
                    Functions::npcsay(player, n, &arr!([s("Zanaris?"), s("You need to go in the funny little shed"), s("in the middle of the swamp")])).await;
                    Functions::say_3(player, n, &arr!([s("Oh I thought Zanaris was a city")])).await;
                    Functions::npcsay(player, n, &arr!([s("It is")])).await;
                    let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("How does it fit in a shed then?"), s("I've been in that shed, I didn't see a city")])).await;
                    if menu == 0 {
                        Functions::say_3(player, n, &arr!([s("How does it fit in a shed then?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Silly person"), s("The city isn't in the shed"), s("The shed is a portal to Zanaris")])).await;
                        Functions::say_3(player, n, &arr!([s("So I just walk into the shed and end up in Zanaris?")])).await;
                    } else if menu == 1 {
                        Functions::say_3(player, n, &arr!([s("I've been in that shed"), s("I didn't see a city")])).await;
                    }
                    Functions::npcsay(player, n, &arr!([s("Oh didn't I say?"), s("You need to be carrying a Dramenwood staff"), s("Otherwise you do just end up in a shed")])).await;
                    Functions::say_3(player, n, &arr!([s("So where would I get a staff?")])).await;
                    Functions::npcsay(player, n, &arr!([s("Dramenwood staffs are crafted from branches"), s("These staffs are cut from the Dramen tree"), s("located somewhere in a cave on the island of Entrana"), s("I believe the monks of Entrana have recetnly"), s("Started running a ship from port sarim to Entrana")])).await;
                    Functions::set_quest_stage(player, &self.up(), 2);
                    player.message(&s("The leprechaun magically disapeers"));
                    n.remove();
                } else if Functions::at_quest_stages_player_questinterface_ints(player, &self.up(), &arr!([4, 3, 2, -1])) {
                    Functions::npcsay(player, n, &arr!([s("Ay you big elephant"), s("You have caught me"), s("What would you be wanting with old Shamus then?")])).await;
                    let menu: i32 = Functions::multi_3(player, n, &arr!([s("I'm not sure"), s("How do I get to Zanaris again?")])).await;
                    if menu == 0 {
                        Functions::npcsay(player, n, &arr!([s("I dunno, what stupid people"), s("Who go to all the trouble to catch leprechaun's"), s("When they don't even know what they want")])).await;
                        player.message(&s("The leprechaun magically disapeers"));
                        n.remove();
                    } else if menu == 1 {
                        Functions::npcsay(player, n, &arr!([s("You need to enter the shed in the middle of the swamp"), s("While holding a dramenwood staff"), s("Made from a branch"), s("Cut from the dramen tree on the island of Entrana")])).await;
                        player.message(&s("The leprechaun magically disapeers"));
                        n.remove();
                    }
                }
            } else if DataConversions::in_array(&arr!([NpcId::ADVENTURER_ARCHER.id(), NpcId::ADVENTURER_CLERIC.id(), NpcId::ADVENTURER_WARRIOR.id(), NpcId::ADVENTURER_WIZARD.id()]), n.get_id()) {
                if Functions::at_quest_stage_player_questinterface_int(player, &self.up(), 0) {
                    Functions::npcsay(player, n, &arr!([s("hello traveller")])).await;
                    let option: i32 = Functions::multi_4(player, n, false, &arr!([s("What are you camped out here for?"), s("Do you know any good adventures I can go on?")])).await;
                    if option == 0 {
                        Functions::say_3(player, n, &arr!([s("What are you camped here for?")])).await;
                        Functions::npcsay(player, n, &arr!([s("We're looking for Zanaris")])).await;
                        let sub_option: i32 = Functions::multi_4(player, n, false, &arr!([s("Who's Zanaris?"), s("what's Zanaris?"), s("What makes you think it's out here")])).await;
                        if sub_option == 0 || sub_option == 2 {
                            if sub_option == 0 {
                                Functions::say_3(player, n, &arr!([s("Who's Zanaris?")])).await;
                                Functions::npcsay(player, n, &arr!([s("hehe Zanaris isn't a person"), s("It's a magical hidden city")])).await;
                            } else {
                                Functions::say_3(player, n, &arr!([s("what makes you think it's out here?")])).await;
                                Functions::npcsay(player, n, &arr!([s("Don't you know the legends?"), s("Of the magical city, hidden in the swamp")])).await;
                            }
                            self.zanaris_menu(player, n).await;
                        } else if sub_option == 1 {
                            Functions::say_3(player, n, &arr!([s("what's Zanaris?")])).await;
                            Functions::npcsay(player, n, &arr!([s("I don't think we want other people competing with us to find it")])).await;
                            let next_option: i32 = Functions::multi_3(player, n, &arr!([s("Please tell me"), s("Oh well never mind")])).await;
                            if next_option == 0 {
                                Functions::npcsay(player, n, &arr!([s("No")])).await;
                            }
                        }
                    } else if option == 1 {
                        Functions::say_3(player, n, &arr!([s("Do you know any good adventures I can go on")])).await;
                        Functions::npcsay(player, n, &arr!([s("Well we're on an adventure now"), s("Mind you this is our adventure"), s("We don't want to share it - find your own")])).await;
                        let insist: i32 = Functions::multi_3(player, n, &arr!([s("Please tell me"), s("I don't think you've found a good adventure at all")])).await;
                        if insist == 0 {
                            Functions::npcsay(player, n, &arr!([s("No")])).await;
                        } else if insist == 1 {
                            Functions::npcsay(player, n, &arr!([s("We're on one of the greatest adventures I'll have you know"), s("Searching for Zanaris isn't a walk in the park")])).await;
                            let sub_option: i32 = Functions::multi_4(player, n, false, &arr!([s("Who's Zanaris?"), s("what's Zanaris?"), s("What makes you think it's out here")])).await;
                            if sub_option == 0 || sub_option == 2 {
                                if sub_option == 0 {
                                    Functions::npcsay(player, n, &arr!([s("hehe Zanaris isn't a person"), s("It's a magical hidden city")])).await;
                                } else {
                                    Functions::npcsay(player, n, &arr!([s("Don't you know the legends?"), s("Of the magical city, hidden in the swamp")])).await;
                                }
                                self.zanaris_menu(player, n).await;
                            } else if sub_option == 1 {
                                Functions::say_3(player, n, &arr!([s("what's Zanaris?")])).await;
                                Functions::npcsay(player, n, &arr!([s("I don't think we want other people competing with us to find it")])).await;
                                let next_option: i32 = Functions::multi_3(player, n, &arr!([s("Please tell me"), s("Oh well never mind")])).await;
                                if next_option == 0 {
                                    Functions::npcsay(player, n, &arr!([s("No")])).await;
                                }
                            }
                        }
                    }
                } else if Functions::at_quest_stage_player_questinterface_int(player, &self.up(), 1) {
                    Functions::say_3(player, n, &arr!([s("So let me get this straight"), s("I need to search the trees near here for a leprechaun?"), s("And he will tell me where Zanaris is?")])).await;
                    Functions::npcsay(player, n, &arr!([s("That is what the legends and rumours are,yes")])).await;
                } else if Functions::at_quest_stages_player_questinterface_ints(player, &self.up(), &arr!([4, 3, 2, -1])) {
                    Functions::say_3(player, n, &arr!([s("thankyou for your information"), s("It has helped me a lot in my quest to find Zanaris")])).await;
                    Functions::npcsay(player, n, &arr!([s("So what have you found out?"), s("Where is Zanaris?")])).await;
                    Functions::say_3(player, n, &arr!([s("I think I will keep that to myself")])).await;
                }
            } else if n.get_id() == NpcId::MONK_OF_ENTRANA_ENTRANA.id() {
                Functions::npcsay(player, n, &arr!([s("Be careful going in there"), s("You are unarmed, and there is much evilness lurking down there"), s("The evilness seems to block off our contact with our gods"), s("Our prayers seem to have less effect down there"), s("Oh also you won't be able to come back this way"), s("This ladder only goes one way"), s("The only way out is a portal which leads deep into the wilderness")])).await;
                let option: i32 = Functions::multi_3(player, n, &arr!([s("I don't think I'm strong enough to enter then"), s("Well that is a risk I will have to take")])).await;
                if option == 1 {
                    player.message(&s("You climb down the ladder"));
                    Functions::delay_1(2).await;
                    RuneScript::changeleveldown();
                    if Functions::get_current_level(player, Skill::PRAYER().get().id().unwrap()) <= 3 {
                        Functions::set_current_level(player, Skill::PRAYER().get().id().unwrap(), 1);
                    } else if Functions::get_current_level(player, Skill::PRAYER().get().id().unwrap()) <= 39 {
                        Functions::set_current_level(player, Skill::PRAYER().get().id().unwrap(), 2);
                    } else {
                        Functions::set_current_level(player, Skill::PRAYER().get().id().unwrap(), 3);
                    }
                }
            }
        })
    }
    pub fn free_player_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if DataConversions::in_array(&arr!([NpcId::ADVENTURER_ARCHER.id(), NpcId::ADVENTURER_CLERIC.id(), NpcId::ADVENTURER_WARRIOR.id(), NpcId::ADVENTURER_WIZARD.id()]), n.get_id()) {
                Functions::npcsay(player, n, &arr!([s("hello adventurer"), s("can't talk here"), s("meet me in a members world so we can talk")])).await;
            }
        })
    }
    pub fn zanaris_menu<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let next_option: i32 = Functions::multi_3(player, n, &arr!([s("If it's hidden how are you planning to find it"), s("There's no such thing")])).await;
            if next_option == 0 {
                Functions::npcsay(player, n, &arr!([s("Well we don't want to tell others that"), s("We want all the glory of finding it for ourselves")])).await;
                let after_option: i32 = Functions::multi_4(player, n, false, &arr!([s("please tell me"), s("looks like you don't know either if you're sitting around here")])).await;
                if after_option == 0 {
                    Functions::say_3(player, n, &arr!([s("Please tell me")])).await;
                    Functions::npcsay(player, n, &arr!([s("No")])).await;
                } else if after_option == 1 {
                    Functions::say_3(player, n, &arr!([s("looks like you don't know either if you're sitting around here")])).await;
                    Functions::npcsay(player, n, &arr!([s("Of course we know"), s("We haven't worked out which tree the stupid leprechaun is in yet"), s("Oops I didn't mean to tell you that")])).await;
                    Functions::say_3(player, n, &arr!([s("So a Leprechaun knows where Zanaris is?")])).await;
                    Functions::npcsay(player, n, &arr!([s("Eerm"), s("yes")])).await;
                    Functions::say_3(player, n, &arr!([s("And he's in a tree somewhere around here"), s("thankyou very much")])).await;
                    Functions::set_quest_stage(player, &self.up(), 1);
                }
            } else if next_option == 1 {
                Functions::npcsay(player, n, &arr!([s("Well when we find which tree the leprechaun is in"), s("You can eat those words"), s("Oops I didn't mean to tell you that")])).await;
                Functions::say_3(player, n, &arr!([s("So a Leprechaun knows where Zanaris is?")])).await;
                Functions::npcsay(player, n, &arr!([s("Eerm"), s("yes")])).await;
                Functions::say_3(player, n, &arr!([s("And he's in a tree somewhere around here"), s("thankyou very much")])).await;
                Functions::set_quest_stage(player, &self.up(), 1);
            }
        })
    }
    pub fn on_attack_npc<'a>(&'a self, player: &'a Player, affectedmob: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_attack_npc(&self, player: &Player, n: &Npc) -> bool {
        if n.get_id() == NpcId::TREE_SPIRIT.id() && !Functions::at_quest_stage_player_questinterface_int(player, &self.up(), 3) {
            return true;
        }
        return false;
    }
    pub fn block_kill_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::TREE_SPIRIT.id();
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::at_quest_stage_player_questinterface_int(player, &self.up(), 3) {
                Functions::set_quest_stage(player, &self.up(), 4);
            }
        })
    }
    pub fn block_use_inv(&self, player: &Player, inv_index: Option<i32>, item1: &Item, item2: &Item) -> bool {
        return Functions::compare_items_ids(item1, item2, ItemId::KNIFE.id(), ItemId::DRAMEN_BRANCH.id());
    }
    pub fn on_use_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item1: &'a Item, item2: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_carried_items().has_catalog_id_2(ItemId::DRAMEN_BRANCH.id(), &Optional::of(&Some(false))) {
                if Functions::get_current_level(player, Skill::CRAFTING().get().id().unwrap()) < 31 {
                    Functions::mes(&arr!([s("You are not a high enough crafting level to craft this staff")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("You need a crafting level of 31")]));
                    Functions::delay_1(3).await;
                    return;
                }
                player.get_carried_items().remove(&Item::new(ItemId::DRAMEN_BRANCH.id()));
                Functions::mes(&arr!([s("you carve the branch into a staff")]));
                Functions::delay_1(3).await;
                Functions::give(player, ItemId::DRAMEN_STAFF.id(), 1);
            }
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return Functions::in_array_object_objects(&obj.get_id().obj(), &arr!([Object::from(65_i32), Object::from(66_i32)]));
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 65 {
                player.teleport_3(109, 245, true);
                Functions::delay().await;
                player.message(&s("you go through the door and find yourself somewhere else"));
            } else if obj.get_id() == 66 {
                if player.get_carried_items().get_equipment().has_equipped(ItemId::DRAMEN_STAFF.id()) && Functions::at_quest_stages_player_questinterface_ints(player, &self.up(), &arr!([4, -1])) && player.get_world().get_server().get_config().f().member_world.get() {
                    Functions::mes(&arr!([s("The world starts to shimmer")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("You find yourself in different surroundings")]));
                    Functions::delay_1(3).await;
                    if Functions::get_quest_stage_player_questinterface(player, &self.up()) != -1 {
                        Functions::teleport(player, 126, 3518);
                        Functions::complete_quest(player, &self.up()).await;
                    } else {
                        Functions::teleport(player, 126, 3518);
                    }
                } else {
                    Functions::do_door(obj, player);
                    player.message(&s("you go through the door and find yourself in a shed."));
                }
            }
        })
    }
    pub fn get_woodcut_axe(player: &Player) -> i32 {
        let mut axe_id: i32 = -1;
        for a in Formulae::woodcuttingAxeIDs().get().each() {
            if player.get_carried_items().get_inventory().count_id(a) > 0 {
                axe_id = a;
                break;
            }
        }
        return axe_id;
    }
}
