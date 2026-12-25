// Translated from com.openrsc.server.plugins.authentic.quests.members.FishingContest by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub FishingContest(FishingContestFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.FishingContest" [QuestInterface, TalkNpcTrigger, OpLocTrigger, UseLocTrigger, UseNpcTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| FishingContest::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| FishingContest::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| FishingContest::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| FishingContest::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| FishingContest::of(this).handle_reward(player);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| FishingContest::of(this).block_use_loc(player, obj, item);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| FishingContest::of(this).block_op_loc(player, obj, command);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| FishingContest::of(this).block_talk_npc(player, n);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| FishingContest::of(this).on_use_loc(player, obj, item);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| FishingContest::of(this).on_op_loc(player, obj, command);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| FishingContest::of(this).on_talk_npc(player, n);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, n, i| FishingContest::of(this).block_use_npc(player, n, i);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, n, i| FishingContest::of(this).on_use_npc(player, n, i);
    }
}

impl FishingContest {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::FISHING_CONTEST;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Fishing contest (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::FISHING_CONTEST().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.update_quest_stage(ServerConstantsQuests::FISHING_CONTEST, -1);
            player.message(&s("Well done you have completed the fishing competition quest"));
            let reward: QuestReward = Quest::FISHING_CONTEST().get().reward();
            let extra_xp: i32 = if player.get_skills().get_max_stat(Skill::FISHING().get().id().unwrap()) >= 24 { 800 } else { 0 };
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp() + extra_xp), Some(xp_reward.get_var_xp()));
            }
        })
    }
    pub fn add_catch_cache(&self, player: &Player, catch_id: i32) {
        let mut catch_string: Str = s("");
        if player.get_cache().has_key(&s("contest_catches")) {
            catch_string = cat!(player.get_cache().get_string(&s("contest_catches")), "-");
        }
        catch_string = cat!(catch_string, catch_id);
        player.get_cache().store_string_string(&s("contest_catches"), &catch_string);
    }
    pub fn big_dave_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Oi whaddya think ya doin'"), s("I'm fishin' here"), s("Now beat it")])).await;
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == SceneryId::VINE_RED_FISHING_CONTEST.id() || obj.get_id() == SceneryId::PIPE_FISHING_CONTEST.id();
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == SceneryId::GATE_WOODEN_FISHING_CONTEST_CLOSED.id() || obj.get_id() == SceneryId::FISH_BAIT_FISHING_CONTEST_CARPS_SPOT.id() || obj.get_id() == SceneryId::FISH_BAIT_FISHING_CONTEST_REGULAR_SPOT.id() || obj.get_id() == SceneryId::STAIRS_STONE_WHITE_WOLF_PASS_DOWN.id() || obj.get_id() == SceneryId::FISH_BAIT_FISHING_CONTEST_DAVE_SPOT.id() || obj.get_id() == SceneryId::FISH_BAIT_FISHING_CONTEST_JOSHUA_SPOT.id();
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return DataConversions::in_array(&arr!([NpcId::MOUNTAIN_DWARF.id(), NpcId::BONZO.id(), NpcId::SINISTER_STRANGER.id(), NpcId::GRANDPA_JACK.id()]), n.get_id());
    }
    pub fn bonzo_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, is_direct_talk: bool) -> Later<'a, ()> {
        Box::pin(async move {
            let sinister: Npc = Functions::ifnearvisnpc(player, NpcId::SINISTER_STRANGER.id(), 10);
            match player.get_quest_stage_questinterface(&self.up()) {
                -1 => {
                    if !is_direct_talk {
                        Functions::mes(&arr!([s("you have already won the fishing competition")]));
                        Functions::delay_1(3).await;
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Hello champ"), s("So any hints on how to fish so well")])).await;
                        Functions::say_3(player, n, &arr!([s("I think I'll keep them to myself")])).await;
                    }
                }
                _ => {
                    if player.get_cache().has_key(&s("paid_contest_fee")) {
                        let mut catches: Array<Str> = Array::<Str>::new(0);
                        let mut has_carp: bool = false;
                        if player.get_cache().has_key(&s("contest_catches")) {
                            catches = player.get_cache().get_string(&s("contest_catches")).split(&s("-"));
                        }
                        for a_catch in catches.each() {
                            has_carp |= Integer::value_of(&a_catch).unwrap() == ItemId::RAW_GIANT_CARP.id() && player.get_carried_items().has_catalog_id_2(ItemId::RAW_GIANT_CARP.id(), &Optional::of(&Some(false)));
                        }
                        Functions::npcsay(player, n, &arr!([s("so how are you doing so far?")])).await;
                        if has_carp {
                            let contest_started_menu: i32 = Functions::multi_4(player, n, false, &arr!([s("I have this big fish,is it enough to win?"), s("I think I might still be able to find a bigger fish")])).await;
                            if contest_started_menu == 0 {
                                Functions::say_3(player, n, &arr!([s("I have this big fish"), s("Is it enough to win?")])).await;
                                Functions::npcsay(player, n, &arr!([s("Well we'll just wait till time is up")])).await;
                                player.message(&s("You wait"));
                                Functions::delay_1(3).await;
                                self.bonzo_times_up_dialogue(player, n).await;
                            } else if contest_started_menu == 1 {
                                Functions::say_3(player, n, &arr!([s("I think I might still be able to find a bigger fish")])).await;
                                Functions::npcsay(player, n, &arr!([s("Ok, good luck")])).await;
                            }
                        } else {
                            Functions::say_3(player, n, &arr!([s("I think I might still be able to find a bigger fish")])).await;
                            Functions::npcsay(player, n, &arr!([s("Ok, good luck")])).await;
                        }
                        return;
                    } else {
                        if player.get_carried_items().has_catalog_id_2(ItemId::HEMENSTER_FISHING_TROPHY.id(), &Optional::of(&Some(false))) {
                            Functions::npcsay(player, n, &arr!([s("Hello champ"), s("So any hints on how to fish so well")])).await;
                            Functions::say_3(player, n, &arr!([s("I think I'll keep them to myself")])).await;
                            return;
                        }
                        if is_direct_talk {
                            Functions::npcsay(player, n, &arr!([s("Roll up, roll up"), s("Enter the great Hemenster fishing competition"), s("only 5gp entrance fee")])).await;
                        } else {
                            Functions::npcsay(player, n, &arr!([s("Hey you need to pay to join the competition first"), s("only 5gp entrance fee")])).await;
                        }
                        let first: i32 = Functions::multi_3(player, n, &arr!([s("I'll give that a go then"), s("No thanks, I'll just watch the fun")])).await;
                        if first == 0 {
                            Functions::npcsay(player, n, &arr!([s("Marvelous")])).await;
                            if player.get_carried_items().get_inventory().count_id(ItemId::COINS.id()) >= 5 {
                                player.message(&s("You pay bonzo 5 coins"));
                                player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 5));
                                Functions::npcsay(player, n, &arr!([s("Ok we've got all the fishermen"), s("It's time to roll"), s("Ok nearly everyone is in there place already"), s("You fish in the spot by the oak tree"), s("And the Sinister stranger you fish by the pipes")])).await;
                                if !player.get_cache().has_key(&s("garlic_activated")) {
                                    player.message(&s("Your fishing competition spot is beside the oak tree"));
                                } else {
                                    if !sinister.is_null() {
                                        Functions::npcsay(player, &sinister, &arr!([s("Arrgh what is that ghastly smell"), s("I think I will move over here instead")])).await;
                                        sinister.teleport(570, 495);
                                    }
                                    Functions::npcsay(player, n, &arr!([s("Hmm you'd better go and take the area by the pipes then")])).await;
                                    player.message(&s("Your fishing competition spot is beside the pipes"));
                                }
                                player.get_cache().store(&s("paid_contest_fee"), Some(true));
                            } else {
                                Functions::mes(&arr!([s("I don't have the 5gp though")]));
                                Functions::delay_1(3).await;
                                Functions::npcsay(player, n, &arr!([s("No pay, no play")])).await;
                            }
                        } else if first == 1 {
                        }
                    }
                }
            }
        })
    }
    pub fn bonzo_times_up_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let mut catches: Array<Str> = Array::<Str>::new(0);
            let mut had_carp: bool = false;
            if player.get_cache().has_key(&s("contest_catches")) {
                catches = player.get_cache().get_string(&s("contest_catches")).split(&s("-"));
            }
            Functions::npcsay(player, n, &arr!([s("Okay folks times up"), s("Lets see who caught the biggest fish")])).await;
            Functions::mes(&arr!([s("You hand over your catch")]));
            Functions::delay_1(3).await;
            for a_catch in catches.each() {
                had_carp |= Integer::value_of(&a_catch).unwrap() == ItemId::RAW_GIANT_CARP.id() && player.get_carried_items().has_catalog_id_2(ItemId::RAW_GIANT_CARP.id(), &Optional::of(&Some(false)));
                player.get_carried_items().remove(&Item::new(Integer::value_of(&a_catch).unwrap()));
            }
            player.get_cache().remove(&s("contest_catches"));
            player.get_cache().remove(&s("paid_contest_fee"));
            if had_carp {
                Functions::npcsay(player, n, &arr!([s("We have a new winner")])).await;
                Functions::npcsay(player, n, &arr!([s("The heroic looking person"), s("who was fishing by the pipes"), s("Has caught the biggest carp"), s("I've seen since Grandpa Jack used to compete")])).await;
                player.message(&s("you are given the Hemenster fishing trophy"));
                Functions::give(player, ItemId::HEMENSTER_FISHING_TROPHY.id(), 1);
                player.update_quest_stage(self.get_quest_id(), 3);
            } else {
                let chance_stranger: i32 = 80;
                let chance_dave: i32 = 15;
                let rol: i32 = DataConversions::random(0, 100);
                Functions::npcsay(player, n, &arr!([s("And the winner is...")])).await;
                if chance_stranger > rol {
                    Functions::npcsay(player, n, &arr!([s("The stranger in black")])).await;
                } else if chance_dave > rol - 80 {
                    Functions::npcsay(player, n, &arr!([s("local favourite- Big Dave")])).await;
                } else {
                    Functions::npcsay(player, n, &arr!([s("the surprising Joshua")])).await;
                }
            }
        })
    }
    pub fn grandpa_jack_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let mut first: i32 = 0;
            match player.get_quest_stage_questinterface(&self.up()) {
                1 | 2 => {
                    Functions::npcsay(player, n, &arr!([player.get_text(&s("FishingContestGrandpaJackHelloYoungOne")), s("Come to visit old Grandpa Jack?"), s("I can tell ye stories for sure"), s("I used to be the best fisherman these parts have seen")])).await;
                    first = Functions::multi_3(player, n, &arr!([s("Tell me a story then"), s("Are you entering the fishing competition?"), s("Sorry I don't have time now")])).await;
                    if first == 0 {
                        Functions::npcsay(player, n, &arr!([s("Well when I were a young man"), s("We used to take fishing trips over to Catherby"), s("The fishing over there - now that was something"), s("Anyway we decided to do a bit of fishing with our nets"), s("I wasn't having the best of days"), s("Tuning up nothing but old boots and bits of seaweed"), s("Then my net suddenly got really heavy"), s("I pulled it up"), s("To my amazement I'd caught this little chest thing"), s("even more amazing was when I opened it"), s("It contained a diamond the size of a radish"), s("That's the best catch I've ever had!")])).await;
                    } else if first == 1 {
                        Functions::npcsay(player, n, &arr!([s("Ah the Hemenster fishing competition"), s("I know all about that"), s("I won that four years straight"), s("I'm to old for that lark now though")])).await;
                        let second: i32 = Functions::multi_4(player, n, false, &arr!([s("I don't suppose you could give me any hints?"), s("That's less competition for me then")])).await;
                        if second == 0 {
                            Functions::say_3(player, n, &arr!([s("I don't suppose you could give me any hints?")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well you sometimes get these really big fish"), s("In the water just by the outflow pipes"), s("Think they're some kind of carp"), s("try to get a spot round there"), s("The best sort of bait for them is red vine worms"), s("I used to get those from McGruber's wood, north of here"), s("dig around in the red vines up there")])).await;
                            if player.get_quest_stage(self.get_quest_id()) != 2 {
                                player.update_quest_stage(self.get_quest_id(), 2);
                            }
                        } else if second == 1 {
                            Functions::say_3(player, n, &arr!([s("That's less competition for me then\"")])).await;
                        }
                    } else if first == 2 {
                        Functions::npcsay(player, n, &arr!([s("sigh"), s("Young people - always in such a rush")])).await;
                    }
                }
                _ => {
                    Functions::npcsay(player, n, &arr!([player.get_text(&s("FishingContestGrandpaJackHelloYoungOne")), s("Come to visit old Grandpa Jack?"), s("I can tell ye stories for sure"), s("I used to be the best fisherman these parts have seen")])).await;
                    first = Functions::multi_3(player, n, &arr!([s("Tell me a story then"), s("Sorry I don't have time now")])).await;
                    if first == 0 {
                        Functions::npcsay(player, n, &arr!([s("Well when I were a young man"), s("We used to take fishing trips over to Catherby"), s("The fishing over there - now that was something"), s("Anyway we decided to do a bit of fishing with our nets"), s("I wasn't having the best of days"), s("Tuning up nothing but old boots and bits of seaweed"), s("Then my net suddenly got really heavy"), s("I pulled it up"), s("To my amazement I'd caught this little chest thing"), s("even more amazing was when I opened it"), s("It contained a diamond the size of a radish"), s("That's the best catch I've ever had!")])).await;
                    } else if first == 1 {
                        Functions::npcsay(player, n, &arr!([s("sigh"), s("Young people - always in such a rush")])).await;
                    }
                }
            }
        })
    }
    pub fn joshua_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("This is my fishing spot"), s("Ya don't wanna be fishing 'ere mate"), s("Cos I'll break your knuckles")])).await;
        })
    }
    pub fn go_down_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("This is the home of the mountain dwarves"), s("How would you like it if I wanted to take a short cut through your home")])).await;
            let third: i32 = Functions::multi_4(player, n, false, &arr!([s("Ooh is this a short cut to somewhere"), s("Oh sorry I hadn't realised it was private"), s("If you were my friend I wouldn't mind it")])).await;
            if third == 0 {
                Functions::say_3(player, n, &arr!([s("Ooh is this a short cut to somewhere?")])).await;
                Functions::npcsay(player, n, &arr!([s("Well it is easier to go this way"), s("Than through passes full of wolves")])).await;
            } else if third == 1 {
                Functions::say_3(player, n, &arr!([s("Oh sorry I hadn't realised it was private")])).await;
            } else if third == 2 {
                Functions::say_3(player, n, &arr!([s("If you were my friend I wouldn't mind")])).await;
                Functions::npcsay(player, n, &arr!([s("Yes, but I don't even know you")])).await;
                let fourth: i32 = Functions::multi_4(player, n, false, &arr!([s("Well lets be friends"), s("You're a grumpy little man aren't you?")])).await;
                if fourth == 0 {
                    Functions::say_3(player, n, &arr!([s("Well lets be friends")])).await;
                    Functions::npcsay(player, n, &arr!([s("I don't make friends easily"), s("People need to earn my trust first")])).await;
                    let fifth: i32 = Functions::multi_4(player, n, false, &arr!([s("And how am I meant to do that?"), s("You're a grumpy little man aren't you?")])).await;
                    if fifth == 0 {
                        Functions::say_3(player, n, &arr!([s("And how am I meant to do that?")])).await;
                        Functions::npcsay(player, n, &arr!([s("My we are the persistant one aren't we"), s("Well theres a certain gold artifact we're after"), s("We dwarves are big fans of gold"), s("This artifact is the first prize at the hemenster fishing competition"), s("Fortunately we have acquired a pass to enter that competition"), s("Unfortunately Dwarves don't make good fishermen")])).await;
                        let six: i32 = Functions::multi_4(player, n, false, &arr!([s("Fortunately I'm alright at fishing"), s("I'm not much of a fisherman either")])).await;
                        if six == 0 {
                            Functions::say_3(player, n, &arr!([s("fortunately I'm alright at fishing")])).await;
                            Functions::npcsay(player, n, &arr!([s("Okay I entrust you with our competition pass"), s("go to Hemenster and do us proud")])).await;
                            Functions::give(player, ItemId::FISHING_COMPETITION_PASS.id(), 1);
                            player.update_quest_stage(self.get_quest_id(), 1);
                        } else if six == 1 {
                            Functions::say_3(player, n, &arr!([s("I'm not much of a fisherman either")])).await;
                            Functions::npcsay(player, n, &arr!([s("what good are you?")])).await;
                        }
                    } else if fifth == 1 {
                        Functions::say_3(player, n, &arr!([s("You're a grumpy little man aren't you")])).await;
                        Functions::npcsay(player, n, &arr!([s(" Don't you know it")])).await;
                    }
                } else if fourth == 1 {
                    Functions::say_3(player, n, &arr!([s("You're a grumpy little man aren't you")])).await;
                    Functions::npcsay(player, n, &arr!([s(" Don't you know it")])).await;
                }
            }
        })
    }
    pub fn mountain_dwarf_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            match player.get_quest_stage_questinterface(&self.up()) {
                0 => {
                    Functions::npcsay(player, n, &arr!([s("hmmph what do you want")])).await;
                    let first: i32 = Functions::multi_4(player, n, false, &arr!([s("I was wondering what was down those stairs?"), s("I was just stopping to say hello")])).await;
                    if first == 0 {
                        Functions::say_3(player, n, &arr!([s("I was just wondering what was down those stairs?")])).await;
                        Functions::npcsay(player, n, &arr!([s("You can't go down there")])).await;
                        let second: i32 = Functions::multi_4(player, n, false, &arr!([s("I didn't want to anyway"), s("Why not?"), s("I'm bigger than you let me by")])).await;
                        if second == 0 {
                            Functions::say_3(player, n, &arr!([s("I didn't want to anyway")])).await;
                            Functions::npcsay(player, n, &arr!([s("Good")])).await;
                        } else if second == 1 {
                            Functions::say_3(player, n, &arr!([s("Why not?")])).await;
                            self.go_down_dialogue(player, n).await;
                        } else if second == 2 {
                            Functions::say_3(player, n, &arr!([s("I'm bigger than you"), s("Let me by")])).await;
                            Functions::npcsay(player, n, &arr!([s("Go away"), s("You're not going to bully your way in here")])).await;
                        }
                    } else if first == 1 {
                        Functions::say_3(player, n, &arr!([s("I was just stopping to say hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("Hello then")])).await;
                    }
                }
                1 | 2 => {
                    Functions::npcsay(player, n, &arr!([s("Have you won yet?")])).await;
                    if !Functions::ifbankorheld(player, ItemId::FISHING_COMPETITION_PASS.id()) {
                        let opts: i32 = Functions::multi_4(player, n, false, &arr!([s("No I need another competition pass"), s("No it takes preparation to win fishing competitions")])).await;
                        if opts == 0 {
                            Functions::say_3(player, n, &arr!([s("I need another competition pass")])).await;
                            Functions::npcsay(player, n, &arr!([s("Hmm its a good job they sent us spares"), s("there you go")])).await;
                            Functions::give(player, ItemId::FISHING_COMPETITION_PASS.id(), 1);
                        } else if opts == 1 {
                            Functions::say_3(player, n, &arr!([s("No it takes preparation to win fishing competitions")])).await;
                            Functions::npcsay(player, n, &arr!([s("Maybe that's where we are going wrong when we try fishing")])).await;
                        }
                    } else {
                        Functions::say_3(player, n, &arr!([s("No not yet")])).await;
                    }
                }
                3 => {
                    Functions::npcsay(player, n, &arr!([s("Have you won yet?")])).await;
                    Functions::say_3(player, n, &arr!([s("Yes I have")])).await;
                    Functions::npcsay(player, n, &arr!([s("Well done, so where is the trophy?")])).await;
                    if player.get_carried_items().has_catalog_id_2(ItemId::HEMENSTER_FISHING_TROPHY.id(), &Optional::of(&Some(false))) {
                        Functions::say_3(player, n, &arr!([s("I have it right here")])).await;
                        Functions::mes(&arr!([s("you give the trophy to the dwarf")]));
                        Functions::delay_1(3).await;
                        player.get_carried_items().remove(&Item::new(ItemId::HEMENSTER_FISHING_TROPHY.id()));
                        Functions::npcsay(player, n, &arr!([s("Okay we will let you in now")])).await;
                        player.send_quest_complete(ServerConstantsQuests::FISHING_CONTEST).await;
                    } else {
                        Functions::say_3(player, n, &arr!([s("I don't have it with me")])).await;
                    }
                }
                -1 => {
                    Functions::npcsay(player, n, &arr!([s("Welcome oh great fishing champion"), s("Feel free to pop by any time")])).await;
                }
                _ => {}
            }
        })
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == SceneryId::VINE_RED_FISHING_CONTEST.id() && item.get_catalog_id() == ItemId::SPADE.id() {
                Functions::mes(&arr!([s("you dig in amoungst the vines")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("You find a red vine worm")]));
                Functions::delay_1(3).await;
                Functions::give(player, ItemId::RED_VINE_WORMS.id(), 1);
            } else if obj.get_id() == SceneryId::PIPE_FISHING_CONTEST.id() && item.get_catalog_id() == ItemId::GARLIC.id() {
                let sinister: Npc = Functions::ifnearvisnpc(player, NpcId::SINISTER_STRANGER.id(), 10);
                let bonzo: Npc = Functions::ifnearvisnpc(player, NpcId::BONZO.id(), 15);
                Functions::mes(&arr!([s("You stash the garlic in the pipe")]));
                Functions::delay_1(3).await;
                player.get_carried_items().remove(&Item::new(ItemId::GARLIC.id()));
                if player.get_cache().has_key(&s("paid_contest_fee")) && !player.get_cache().has_key(&s("garlic_activated")) {
                    if !sinister.is_null() {
                        Functions::npcsay(player, &sinister, &arr!([s("Arrgh what is that ghastly smell"), s("I think I will move over here instead")])).await;
                        sinister.teleport(570, 495);
                    }
                    if !bonzo.is_null() {
                        Functions::npcsay(player, &bonzo, &arr!([s("Hmm you'd better go and take the area by the pipes then")])).await;
                    }
                    player.message(&s("Your fishing competition spot has been moved to beside the pipes"));
                }
                if !player.get_cache().has_key(&s("garlic_activated")) {
                    player.get_cache().store(&s("garlic_activated"), Some(true));
                }
            }
        })
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == SceneryId::GATE_WOODEN_FISHING_CONTEST_CLOSED.id() {
                let bonzo: Npc = Functions::ifnearvisnpc(player, NpcId::BONZO.id(), 15);
                let morris: Npc = Functions::ifnearvisnpc(player, NpcId::MORRIS.id(), 15);
                if player.get_x() <= 564 {
                    if !morris.is_null() {
                        Functions::npcsay(player, &morris, &arr!([s("competition pass please")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::FISHING_COMPETITION_PASS.id(), &Optional::of(&Some(false))) {
                            Functions::mes(&arr!([s("You show Morris your pass")]));
                            Functions::delay_1(3).await;
                            Functions::npcsay(player, &morris, &arr!([s("Move on through")])).await;
                            Functions::do_gate_3(player, obj, SceneryId::GATE_WOODEN_FISHING_CONTEST_KARAMJA_GLIDER_OPEN.id()).await;
                        } else {
                            let menu_options: List<Str> = List::<Str>::new();
                            menu_options.add(&s("I don't have one of them"));
                            menu_options.add(&s("What do I need that for?"));
                            let choice_options: Array<Str> = Array::<Str>::new(menu_options.size());
                            let m: i32 = Functions::multi_3(player, &morris, &menu_options.to_array_in(&choice_options)).await;
                            if m == 1 {
                                Functions::npcsay(player, &morris, &arr!([s("This is the entrance to the Hementster fishing competition")])).await;
                                Functions::npcsay(player, &morris, &arr!([s("It's a high class competition")])).await;
                                Functions::npcsay(player, &morris, &arr!([s("Invitation only")])).await;
                            } else if m == 2 && player.get_quest_stage(self.get_quest_id()) == -1 && choice_options.len() > 2 {
                                Functions::npcsay(player, &morris, &arr!([s("You are in luck champ"), s("there are currently no competitions"), s("feel free to use your usual fishing spot")])).await;
                                Functions::do_gate_3(player, obj, SceneryId::GATE_WOODEN_FISHING_CONTEST_KARAMJA_GLIDER_OPEN.id()).await;
                                if !player.get_cache().has_key(&s("usable_carp_spot")) {
                                    player.get_cache().store(&s("usable_carp_spot"), Some(true));
                                }
                            }
                        }
                    } else {
                    }
                } else if player.get_x() >= 565 {
                    if player.get_quest_stage(self.get_quest_id()) == 3 {
                        Functions::do_gate_3(player, obj, SceneryId::GATE_WOODEN_FISHING_CONTEST_KARAMJA_GLIDER_OPEN.id()).await;
                        return;
                    }
                    if !bonzo.is_null() && player.get_cache().has_key(&s("paid_contest_fee")) {
                        Functions::npcsay(player, &bonzo, &arr!([s("so you're calling it quits here for now?")])).await;
                        let leave_menu: i32 = Functions::multi_3(player, &bonzo, &arr!([s("Yes I'll compete again another day"), s("Actually I'll go back and catch some more")])).await;
                        if leave_menu == 0 {
                            player.get_cache().remove(&s("paid_contest_fee"));
                            player.get_cache().remove(&s("contest_catches"));
                            Functions::do_gate_3(player, obj, SceneryId::GATE_WOODEN_FISHING_CONTEST_KARAMJA_GLIDER_OPEN.id()).await;
                        } else if leave_menu == 1 {
                            Functions::npcsay(player, &bonzo, &arr!([s("Good luck")])).await;
                        }
                    } else {
                        Functions::do_gate_3(player, obj, SceneryId::GATE_WOODEN_FISHING_CONTEST_KARAMJA_GLIDER_OPEN.id()).await;
                        return;
                    }
                }
            }
            let sinister: Npc = Functions::ifnearvisnpc(player, NpcId::SINISTER_STRANGER.id(), 10);
            let bonzo: Npc = Functions::ifnearvisnpc(player, NpcId::BONZO.id(), 15);
            if obj.get_id() == SceneryId::FISH_BAIT_FISHING_CONTEST_REGULAR_SPOT.id() {
                if player.get_carried_items().has_catalog_id_2(ItemId::HEMENSTER_FISHING_TROPHY.id(), &Optional::of(&Some(false))) {
                    player.message(&s("you have already won the fishing competition"));
                    return;
                } else if !bonzo.is_null() && !player.get_cache().has_key(&s("paid_contest_fee")) {
                    self.bonzo_dialogue(player, &bonzo, false).await;
                    return;
                }
                if player.get_quest_stage(self.get_quest_id()) > 0 && !player.get_cache().has_key(&s("garlic_activated")) {
                    if player.get_skills().get_level(Skill::FISHING().get().id().unwrap()) < 10 {
                        player.message(&s("You need at least level 10 fishing to lure these fish"));
                    } else if !player.get_carried_items().has_catalog_id_2(ItemId::FISHING_ROD.id(), &Optional::of(&Some(false))) {
                        player.message(&s("I don't have the equipment to catch a fish"));
                    } else if !player.get_carried_items().has_catalog_id_2(ItemId::FISHING_BAIT.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::RED_VINE_WORMS.id(), &Optional::of(&Some(false))) {
                        player.message(&s("you have no bait to catch fish here"));
                    } else if player.get_carried_items().has_catalog_id_2(ItemId::RED_VINE_WORMS.id(), &Optional::of(&Some(false))) {
                        player.message(&s("You catch a sardine"));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::RAW_SARDINE.id()));
                        player.get_carried_items().remove(&Item::new(ItemId::RED_VINE_WORMS.id()));
                        self.add_catch_cache(player, ItemId::RAW_SARDINE.id());
                    } else if player.get_carried_items().has_catalog_id_2(ItemId::FISHING_BAIT.id(), &Optional::of(&Some(false))) {
                        player.message(&s("You catch some shrimps"));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::RAW_SHRIMP.id()));
                        player.get_carried_items().remove(&Item::new(ItemId::FISHING_BAIT.id()));
                        self.add_catch_cache(player, ItemId::RAW_SHRIMP.id());
                    }
                    if player.get_cache().has_key(&s("contest_catches")) {
                        let num_catches: i32 = player.get_cache().get_string(&s("contest_catches")).split(&s("-")).len();
                        if num_catches > 2 && !bonzo.is_null() {
                            self.bonzo_times_up_dialogue(player, &bonzo).await;
                        }
                    }
                } else {
                    if !sinister.is_null() {
                        Functions::npcsay(player, &sinister, &arr!([s("I think you will find that is my spot")])).await;
                    }
                }
            } else if obj.get_id() == SceneryId::FISH_BAIT_FISHING_CONTEST_CARPS_SPOT.id() {
                if !player.get_cache().has_key(&s("usable_carp_spot")) {
                    if player.get_carried_items().has_catalog_id_2(ItemId::HEMENSTER_FISHING_TROPHY.id(), &Optional::of(&Some(false))) {
                        player.message(&s("you have already won the fishing competition"));
                        return;
                    } else if !bonzo.is_null() && !player.get_cache().has_key(&s("paid_contest_fee")) {
                        self.bonzo_dialogue(player, &bonzo, false).await;
                        return;
                    }
                }
                if player.get_quest_stage(self.get_quest_id()) > 0 && player.get_cache().has_key(&s("garlic_activated")) || player.get_quest_stage(self.get_quest_id()) == -1 && player.get_cache().has_key(&s("usable_carp_spot")) {
                    if player.get_skills().get_level(Skill::FISHING().get().id().unwrap()) < 10 {
                        player.message(&s("You need at least level 10 fishing to lure these fish"));
                    } else if !player.get_carried_items().has_catalog_id_2(ItemId::FISHING_ROD.id(), &Optional::of(&Some(false))) {
                        player.message(&s("I don't have the equipment to catch a fish"));
                    } else if !player.get_carried_items().has_catalog_id_2(ItemId::FISHING_BAIT.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::RED_VINE_WORMS.id(), &Optional::of(&Some(false))) {
                        player.message(&s("you have no bait to catch fish here"));
                    } else if player.get_carried_items().has_catalog_id_2(ItemId::RED_VINE_WORMS.id(), &Optional::of(&Some(false))) {
                        player.message(&s("You catch a giant carp"));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::RAW_GIANT_CARP.id()));
                        player.get_carried_items().remove(&Item::new(ItemId::RED_VINE_WORMS.id()));
                        if player.get_quest_stage(self.get_quest_id()) > 0 {
                            self.add_catch_cache(player, ItemId::RAW_GIANT_CARP.id());
                        }
                    } else if player.get_carried_items().has_catalog_id_2(ItemId::FISHING_BAIT.id(), &Optional::of(&Some(false))) {
                        player.message(&s("You catch a sardine"));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::RAW_SARDINE.id()));
                        player.get_carried_items().remove(&Item::new(ItemId::FISHING_BAIT.id()));
                        if player.get_quest_stage(self.get_quest_id()) > 0 {
                            self.add_catch_cache(player, ItemId::RAW_SARDINE.id());
                        }
                    }
                    if player.get_quest_stage(self.get_quest_id()) > 0 && player.get_cache().has_key(&s("contest_catches")) {
                        let num_catches: i32 = player.get_cache().get_string(&s("contest_catches")).split(&s("-")).len();
                        if num_catches > 2 && !bonzo.is_null() {
                            self.bonzo_times_up_dialogue(player, &bonzo).await;
                        }
                    }
                } else if player.get_quest_stage(self.get_quest_id()) == -1 {
                    player.message(&s("you have already won the fishing competition"));
                } else {
                    Functions::npcsay(player, &sinister, &arr!([s("I think you will find that is my spot")])).await;
                    Functions::say_3(player, &sinister, &arr!([s("Can't you go to another spot?")])).await;
                    Functions::npcsay(player, &sinister, &arr!([s("I like this place"), s("I like to savour the aroma coming from these pipes")])).await;
                }
            } else if obj.get_id() == SceneryId::FISH_BAIT_FISHING_CONTEST_DAVE_SPOT.id() {
                let dave: Npc = Functions::ifnearvisnpc(player, NpcId::BIG_DAVE.id(), 10);
                if !dave.is_null() {
                    self.big_dave_dialogue(player, &dave).await;
                }
            } else if obj.get_id() == SceneryId::FISH_BAIT_FISHING_CONTEST_JOSHUA_SPOT.id() {
                let joshua: Npc = Functions::ifnearvisnpc(player, NpcId::JOSHUA.id(), 10);
                if !joshua.is_null() {
                    self.joshua_dialogue(player, &joshua).await;
                }
            } else if obj.get_id() == SceneryId::STAIRS_STONE_WHITE_WOLF_PASS_DOWN.id() {
                if player.get_quest_stage(self.get_quest_id()) == -1 {
                    player.message(&s("You go down the stairs"));
                    if obj.get_x() == 426 && obj.get_y() == 458 {
                        player.teleport_3(426, 3294, false);
                    } else {
                        player.teleport_3(385, 3301, false);
                    }
                } else {
                    let dwarf: Npc = Functions::ifnearvisnpc(player, NpcId::MOUNTAIN_DWARF.id(), 25);
                    if !dwarf.is_null() {
                        if player.get_quest_stage_questinterface(&self.up()) == 0 {
                            Functions::npcsay(player, &dwarf, &arr!([s("Hoi there, halt"), s("You can't come in here")])).await;
                            let stair_menu: i32 = Functions::multi_4(player, &dwarf, false, &arr!([s("why not?"), s("Oh sorry I hadn't realised it was private"), s("I'm bigger than you let me by")])).await;
                            if stair_menu == 0 {
                                Functions::npcsay(player, &dwarf, &arr!([s("Why not?")])).await;
                                self.go_down_dialogue(player, &dwarf).await;
                            } else if stair_menu == 1 {
                                Functions::say_3(player, &dwarf, &arr!([s("Oh sorry I hadn't realised it was private")])).await;
                            } else if stair_menu == 2 {
                                Functions::say_3(player, &dwarf, &arr!([s("I'm bigger than you"), s("Let me by")])).await;
                                Functions::npcsay(player, &dwarf, &arr!([s("Go away"), s("You're not going to bully your way in here")])).await;
                            }
                        } else {
                            self.mountain_dwarf_dialogue(player, &dwarf).await;
                        }
                    }
                }
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::MOUNTAIN_DWARF.id() {
                self.mountain_dwarf_dialogue(player, n).await;
            } else if n.get_id() == NpcId::BONZO.id() {
                self.bonzo_dialogue(player, n, true).await;
            } else if n.get_id() == NpcId::SINISTER_STRANGER.id() {
                self.sinister_dialogue(player, n, -1).await;
            } else if n.get_id() == NpcId::GRANDPA_JACK.id() {
                self.grandpa_jack_dialogue(player, n).await;
            }
        })
    }
    pub fn sinister_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if c_id == -1 {
                match player.get_quest_stage_questinterface(&self.up()) {
                    1 | 2 | 3 | -1 => {
                        Functions::npcsay(player, n, &arr!([s("..")])).await;
                        let first: i32 = Functions::multi_4(player, n, false, &arr!([s("..?"), s("Who are you?"), s("so you like fishing?")])).await;
                        if first == 0 {
                            Functions::say_3(player, n, &arr!([s("..?")])).await;
                            Functions::npcsay(player, n, &arr!([s(" ...")])).await;
                        } else if first == 1 {
                            Functions::say_3(player, n, &arr!([s("Who are you?")])).await;
                            Functions::npcsay(player, n, &arr!([s("My name is Vlad"), s("I come from far avay, vere the sun is not so bright")])).await;
                            let second: i32 = Functions::multi_3(player, n, &arr!([s("You're a vampire aren't you?"), s("Is it nice there?")])).await;
                            if second == 0 {
                                self.sinister_dialogue(player, n, FishingContestSINISTER::VAMPIRE).await;
                            } else if second == 1 {
                                Functions::npcsay(player, n, &arr!([s("It is vonderful"), s("the vomen are beautiful"), s("and the nights are long")])).await;
                                let third: i32 = Functions::multi_4(player, n, false, &arr!([s("You're a vampire aren't you?"), s("So you like fishing?"), s("Well good luck with the fishing")])).await;
                                if third == 0 {
                                    Functions::say_3(player, n, &arr!([s("You're a vampire aren't you?")])).await;
                                    self.sinister_dialogue(player, n, FishingContestSINISTER::VAMPIRE).await;
                                } else if third == 1 {
                                    Functions::say_3(player, n, &arr!([s("So you like fishing")])).await;
                                    self.sinister_dialogue(player, n, FishingContestSINISTER::FISHING).await;
                                } else if third == 2 {
                                    Functions::say_3(player, n, &arr!([s("Well good luck with the fishing")])).await;
                                    Functions::npcsay(player, n, &arr!([s("Luck has nothing to do vith it"), s("It is all in the technique")])).await;
                                }
                            }
                        } else if first == 2 {
                            Functions::say_3(player, n, &arr!([s("So you like fishing")])).await;
                            self.sinister_dialogue(player, n, FishingContestSINISTER::FISHING).await;
                        }
                    }
                    _ => {}
                }
            }
            match c_id {
                FishingContestSINISTER::VAMPIRE => {
                    Functions::npcsay(player, n, &arr!([s("Just because I can't stand the smell of garlic"), s("and I don't like bright sunlight"), s("Doesn't necessarily mean I'm a vampire")])).await;
                }
                FishingContestSINISTER::FISHING => {
                    Functions::npcsay(player, n, &arr!([s("My doctor told be to take up a velaxing hobby"), s("vhen I am stressed I tend to get a little.."), s("..thirsty")])).await;
                    let third: i32 = Functions::multi_4(player, n, false, &arr!([s("You're a vampire aren't you?"), s("If you get thirsty you should drink something"), s("Well good look with the fishing")])).await;
                    if third == 0 {
                        Functions::say_3(player, n, &arr!([s("You're a vampire aren't you?")])).await;
                        self.sinister_dialogue(player, n, FishingContestSINISTER::VAMPIRE).await;
                    } else if third == 1 {
                        Functions::say_3(player, n, &arr!([s("If you get thirsty"), s("You should drink something")])).await;
                        Functions::npcsay(player, n, &arr!([s("I think I may do that soon")])).await;
                    } else if third == 2 {
                        Functions::say_3(player, n, &arr!([s("Well good luck with the fishing")])).await;
                        Functions::npcsay(player, n, &arr!([s("Luck has nothing to do vith it"), s("It is all in the technique")])).await;
                    }
                }
                _ => {}
            }
        })
    }
    pub fn block_use_npc(&self, player: &Player, n: &Npc, i: &Item) -> bool {
        return n.get_id() == NpcId::SINISTER_STRANGER.id() && i.get_catalog_id() == ItemId::GARLIC.id();
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, n: &'a Npc, i: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::SINISTER_STRANGER.id() && i.get_catalog_id() == ItemId::GARLIC.id() {
                Functions::npcsay(player, n, &arr!([s("urrggh get zat horrible ving avay from me"), s("How do people like to eat that stuff"), s("I can't stand even to be near it for ten seconds")])).await;
            }
        })
    }
}

class! {
    pub FishingContestSINISTER(FishingContestSINISTERFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.FishingContest$SINISTER" [] {
        outer: FishingContest,
    }
    methods {
    }
}

impl FishingContestSINISTER {
    pub const FISHING: i32 = 0;
    pub const VAMPIRE: i32 = 1;
    pub fn new(outer: &FishingContest) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
