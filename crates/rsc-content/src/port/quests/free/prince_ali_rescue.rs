// Translated from com.openrsc.server.plugins.authentic.quests.free.PrinceAliRescue by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PrinceAliRescue(PrinceAliRescueFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.PrinceAliRescue" [QuestInterface, OpBoundTrigger, UseNpcTrigger, TalkNpcTrigger, UseBoundTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| PrinceAliRescue::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| PrinceAliRescue::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| PrinceAliRescue::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| PrinceAliRescue::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| PrinceAliRescue::of(this).handle_reward(player);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| PrinceAliRescue::of(this).block_use_npc(player, npc, item);
        USE_BOUND_TRIGGER_BLOCK_USE_BOUND: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| PrinceAliRescue::of(this).block_use_bound(player, obj, item);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| PrinceAliRescue::of(this).block_talk_npc(player, n);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| PrinceAliRescue::of(this).block_op_bound(player, obj, click);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, npc, item| PrinceAliRescue::of(this).on_use_npc(player, npc, item);
        USE_BOUND_TRIGGER_ON_USE_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| PrinceAliRescue::of(this).on_use_bound(player, obj, item);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| PrinceAliRescue::of(this).on_talk_npc(player, n);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| PrinceAliRescue::of(this).on_op_bound(player, obj, click);
    }
}

impl PrinceAliRescue {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::PRINCE_ALI_RESCUE;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Prince Ali rescue");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::PRINCE_ALI_RESCUE().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_cache().has_key(&s("pre_paid")) {
                Functions::mes(&arr!([s("The chancellor pays you 620 coins")]));
                Functions::delay_1(3).await;
                Functions::give(player, ItemId::COINS.id(), 620);
                player.get_cache().remove(&s("pre_paid"));
            } else {
                Functions::mes(&arr!([s("The chancellor pays you 700 coins")]));
                Functions::delay_1(3).await;
                Functions::give(player, ItemId::COINS.id(), 700);
            }
            player.message(&s("You have completed the quest of the Prince of Al Kharid"));
            let reward: QuestReward = Quest::PRINCE_ALI_RESCUE().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
        })
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return npc.get_id() == NpcId::LADY_KELI.id() && item.get_catalog_id() == ItemId::ROPE.id();
    }
    pub fn block_use_bound(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == 45 && obj.get_y() == 640 && item.get_catalog_id() == ItemId::BRONZE_KEY.id();
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return DataConversions::in_array(&arr!([NpcId::LADY_KELI.id(), NpcId::HASSAN.id(), NpcId::OSMAN.id(), NpcId::JOE.id(), NpcId::LEELA.id(), NpcId::PRINCE_ALI.id(), NpcId::JAILGUARD.id()]), n.get_id());
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return obj.get_id() == 45 && obj.get_y() == 640;
    }
    pub fn hassan_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            match player.get_quest_stage_questinterface(&self.up()) {
                0 => {
                    Functions::npcsay(player, n, &arr!([s("Greetings. I am Hassan, Chancellor to the Emir of Al Kharid")])).await;
                    let choice: i32 = Functions::multi_4(player, n, false, &arr!([s("Can I help you? You must need some help here in the desert."), s("Its just too hot here. How can you stand it?"), s("Do you mind if I just kill your Warriors?")])).await;
                    if choice == 0 {
                        Functions::say_3(player, n, &arr!([s("Can I help you? You must need some help here in the desert.")])).await;
                        Functions::npcsay(player, n, &arr!([s("I need the services of someone, yes."), s("If you are interested, see the spymaster, Osman"), s("I manage the finances here. come to me when you need payment")])).await;
                        player.update_quest_stage_questinterface_int(&self.up(), 1);
                    } else if choice == 1 {
                        Functions::say_3(player, n, &arr!([s("Its just too hot here. How can you stand it?")])).await;
                        Functions::npcsay(player, n, &arr!([s("We manage, in our humble way. We are a wealthy town"), s("And we have water. It cures many thirsts")])).await;
                        player.message(&s("The chancellor hands you some water"));
                        Functions::give(player, ItemId::BUCKET_OF_WATER.id(), 1);
                    } else if choice == 2 {
                        Functions::say_3(player, n, &arr!([s("Do you mind if I just kill your warriors?")])).await;
                        Functions::npcsay(player, n, &arr!([s("You are welcome. They are not expensive."), s("We have them here to stop the elite guard being bothered"), s("They are a little harder to kill.")])).await;
                    }
                }
                1 => {
                    Functions::npcsay(player, n, &arr!([s("Have you found the spymaster, Osman, Yet?"), s("You cannot proceed in your task without reporting to him")])).await;
                }
                2 => {
                    if !player.get_cache().has_key(&s("key_made")) {
                        Functions::npcsay(player, n, &arr!([s("I understand the Spymaster has hired you"), s("I will pay the reward only when the Prince is rescued"), s("I can pay some expenses once the spymaster approves it")])).await;
                    } else {
                        if !player.get_cache().has_key(&s("pre_paid")) {
                            Functions::npcsay(player, n, &arr!([s("You have proved your services useful to us"), s("Here is 80 coins for the work you have already done")])).await;
                            Functions::mes(&arr!([s("The chancellor hands you 80 coins")]));
                            Functions::delay_1(3).await;
                            Functions::give(player, ItemId::COINS.id(), 80);
                            player.get_cache().store(&s("pre_paid"), Some(true));
                        } else {
                            Functions::npcsay(player, n, &arr!([s("Hello again adventurer"), s("You have received payment for your tasks so far"), s("No more will be paid until the Prince is rescued")])).await;
                        }
                    }
                }
                3 => {
                    if player.get_cache().has_key(&s("key_made")) {
                        player.get_cache().remove(&s("key_made"));
                    }
                    if player.get_cache().has_key(&s("pre_paid")) {
                        Functions::npcsay(player, n, &arr!([s("You have the eternal gratitude of the Emir for rescuing his son"), s("I am authorised to pay you 700 coins"), s("80 was put aside for the key. that leaves 620")])).await;
                    } else {
                        Functions::npcsay(player, n, &arr!([s("You have the eternal gratitude of the Emir for rescuing his son"), s("I am authorised to pay you 700 coins")])).await;
                    }
                    player.send_quest_complete(self.get_quest_id()).await;
                }
                -1 => {
                    Functions::npcsay(player, n, &arr!([s("You are a friend of the town of Al Kharid"), s("If we have more tasks to complete, we will ask you."), s("Please, keep in contact. Good employees are not easy to find")])).await;
                }
                _ => {}
            }
        })
    }
    pub fn jail_guard_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([s("Hi, who are you guarding here?")])).await;
            Functions::npcsay(player, n, &arr!([s("Can't say, all very secret. you should get out of here"), s("I am not supposed to talk while I guard")])).await;
            let choice: i32 = Functions::multi_3(player, n, &arr!([s("Hey, chill out, I won't cause you trouble"), s("I had better leave, I don't want trouble")])).await;
            if choice == 0 {
                Functions::say_3(player, n, &arr!([s("I was just wondering what you do to relax")])).await;
                Functions::npcsay(player, n, &arr!([s("You never relax with these people, but its a good career for a young man")])).await;
            } else if choice == 1 {
                Functions::npcsay(player, n, &arr!([s("Thanks I appreciate that"), s("Talking on duty can be punishable by having your mouth stitched up"), s("These are tough people, no mistake")])).await;
            }
        })
    }
    pub fn joe_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if c_id == -1 {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::npcsay(player, n, &arr!([s("Hi, I'm Joe, door guard for Lady Keli")])).await;
                        Functions::say_3(player, n, &arr!([s("Hi, who are you guarding here?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Can't say, all very secret. you should get out of here"), s("I am not supposed to talk while I guard")])).await;
                        let choice: i32 = Functions::multi_4(player, n, false, &arr!([s("Hey, chill out, I won't cause you trouble"), s("Tell me about the life of a guard"), s("What did you want to be when you were a boy"), s("I had better leave, I don't want trouble")])).await;
                        if choice == 0 {
                            Functions::say_3(player, n, &arr!([s("Hey, chill out, I won't cause you trouble")])).await;
                            self.joe_dialogue(player, n, PrinceAliRescueJoe::CHILL).await;
                        } else if choice == 1 {
                            Functions::say_3(player, n, &arr!([s("Tell me about the life of a guard")])).await;
                            self.joe_dialogue(player, n, PrinceAliRescueJoe::LIFE).await;
                        } else if choice == 2 {
                            Functions::say_3(player, n, &arr!([s("What did you want to be when you were a boy?")])).await;
                            self.joe_dialogue(player, n, PrinceAliRescueJoe::BOY).await;
                        } else if choice == 3 {
                            Functions::say_3(player, n, &arr!([s("I had better leave, I don't want trouble")])).await;
                            self.joe_dialogue(player, n, PrinceAliRescueJoe::BETTERLEAVE).await;
                        }
                    }
                    2 => {
                        if player.get_cache().has_key(&s("joe_is_drunk")) {
                            Functions::npcsay(player, n, &arr!([s("Halt. Who goes there?")])).await;
                            Functions::say_3(player, n, &arr!([s("Hello friend, i am just rescuing the prince, is that ok?")])).await;
                            Functions::npcsay(player, n, &arr!([s("Thatsh a funny joke. You are lucky i am shober"), s("Go in peace, friend")])).await;
                            return;
                        }
                        Functions::npcsay(player, n, &arr!([s("Hi, I'm Joe, door guard for Lady Keli")])).await;
                        Functions::say_3(player, n, &arr!([s("Hi, who are you guarding here?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Can't say, all very secret, you should get out of here"), s("I am not supposed to talk while I guard")])).await;
                        let menu2: i32 = Functions::multi_4(player, n, false, &arr!([s("I have some beer here, fancy one?"), s("Tell me about the life of a guard"), s("What did you want to be when you were a boy"), s("I had better leave, I don't want trouble")])).await;
                        if menu2 == 0 {
                            Functions::say_3(player, n, &arr!([s("I have some beer here, fancy one?")])).await;
                            self.joe_dialogue(player, n, PrinceAliRescueJoe::BEER).await;
                        } else if menu2 == 1 {
                            Functions::say_3(player, n, &arr!([s("Tell me about the life of a guard")])).await;
                            self.joe_dialogue(player, n, PrinceAliRescueJoe::LIFE).await;
                        } else if menu2 == 2 {
                            Functions::say_3(player, n, &arr!([s("What did you want to be when you were a boy?")])).await;
                            self.joe_dialogue(player, n, PrinceAliRescueJoe::BOY).await;
                        } else if menu2 == 3 {
                            Functions::say_3(player, n, &arr!([s("I had better leave, I don't want trouble")])).await;
                            self.joe_dialogue(player, n, PrinceAliRescueJoe::BETTERLEAVE).await;
                        }
                    }
                    3 | -1 => {
                        Functions::npcsay(player, n, &arr!([s("Halt. Who goes there? Friend or foe?")])).await;
                        Functions::say_3(player, n, &arr!([s("Hi friend, I am just checking out things here")])).await;
                        Functions::npcsay(player, n, &arr!([s("The Prince got away, I am in trouble"), s("I better not talk to you, they are not sure I was drunk")])).await;
                        Functions::say_3(player, n, &arr!([s("I won't say anything, your secret is safe with me")])).await;
                    }
                    _ => {}
                }
                return;
            }
            match c_id {
                PrinceAliRescueJoe::BEER => {
                    if player.get_carried_items().get_inventory().count_id(ItemId::BEER.id()) == 0 {
                        Functions::npcsay(player, n, &arr!([s("Ah, that would be lovely, just one now, just to wet my throat")])).await;
                        Functions::say_3(player, n, &arr!([s("Of course, it must be tough being here without a drink"), s("Oh dear seems like I don't have any beer")])).await;
                    } else if player.get_carried_items().get_inventory().count_id(ItemId::BEER.id()) >= 1 && player.get_carried_items().get_inventory().count_id(ItemId::BEER.id()) <= 2 {
                        Functions::npcsay(player, n, &arr!([s("Ah, that would be lovely, just one now, just to wet my throat")])).await;
                        Functions::say_3(player, n, &arr!([s("Of course, it must be tough being here without a drink")])).await;
                        Functions::mes(&arr!([s("You hand a beer to the guard, he drinks it in seconds")]));
                        Functions::delay_1(3).await;
                        player.get_carried_items().remove(&Item::new(ItemId::BEER.id()));
                        Functions::npcsay(player, n, &arr!([s("Thas was perfect, i cant thank you enough")])).await;
                        Functions::say_3(player, n, &arr!([s("How are you? still ok. Not too drunk?")])).await;
                        Functions::npcsay(player, n, &arr!([s("No, I don't get drunk with only one drink"), s("You would need a few to do that, but thanks for the beer")])).await;
                    } else if player.get_carried_items().get_inventory().count_id(ItemId::BEER.id()) >= 3 {
                        Functions::npcsay(player, n, &arr!([s("Ah, that would be lovely, just one now, just to wet my throat")])).await;
                        Functions::say_3(player, n, &arr!([s("Of course, it might be tough being here without a drink")])).await;
                        Functions::mes(&arr!([s("You hand a beer to the guard, he drinks it in seconds")]));
                        Functions::delay_1(3).await;
                        player.get_carried_items().remove(&Item::new(ItemId::BEER.id()));
                        Functions::npcsay(player, n, &arr!([s("Thas was perfect, i cant thank you enough")])).await;
                        Functions::say_3(player, n, &arr!([s("Would you care for another, my friend?")])).await;
                        Functions::npcsay(player, n, &arr!([s("I better not, I don't want to be drunk on duty")])).await;
                        Functions::say_3(player, n, &arr!([s("Here, just keep these for later, I hate to see a thirsty guard")])).await;
                        Functions::mes(&arr!([s("You hand two more beers to the guard")]));
                        Functions::delay_1(3).await;
                        for i in 0..2 {
                            player.get_carried_items().remove(&Item::new(ItemId::BEER.id()));
                        }
                        Functions::mes(&arr!([s("he takes a sip of one, and then he drinks them both")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, n, &arr!([s("Franksh, that wash just what I need to shtay on guard"), s("No more beersh, i don't want to get drunk")])).await;
                        player.message(&s("The guard is drunk, and no longer a problem"));
                        Functions::delay_1(4).await;
                        player.get_cache().store(&s("joe_is_drunk"), Some(true));
                    }
                }
                PrinceAliRescueJoe::CHILL => {
                    Functions::say_3(player, n, &arr!([s("I was just wondering what you do to relax")])).await;
                    Functions::npcsay(player, n, &arr!([s("You never relax with these people, but its a good career for a young man"), s("And some of the shouting I rather like"), s("RESISTANCE IS USELESS!")])).await;
                    let choice: i32 = Functions::multi_3(player, n, &arr!([s("So what do you buy with these great wages?"), s("Tell me about the life of a guard"), s("Would you be interested in making a little more money?"), s("I had better leave, I don't want trouble")])).await;
                    if choice == 0 {
                        self.joe_dialogue(player, n, PrinceAliRescueJoe::BUYWITH).await;
                    } else if choice == 1 {
                        self.joe_dialogue(player, n, PrinceAliRescueJoe::LIFE).await;
                    } else if choice == 2 {
                        self.joe_dialogue(player, n, PrinceAliRescueJoe::MOREMONEY).await;
                    } else if choice == 3 {
                        self.joe_dialogue(player, n, PrinceAliRescueJoe::BETTERLEAVE).await;
                    }
                }
                PrinceAliRescueJoe::BUYWITH => {
                    Functions::npcsay(player, n, &arr!([s("Really, after working here, theres only time for a drink or three"), s("All us guards go to the same bar, And drink ourselves stupid"), s("Its what I enjoy these days, that fade into unconciousness"), s("I can't resist the sight of a really cold beer")])).await;
                    let choice1: i32 = Functions::multi_4(player, n, false, &arr!([s("Tell me about the life of a guard"), s("What did you want to be when you were a boy"), s("I had better leave, I don't want trouble")])).await;
                    if choice1 == 0 {
                        Functions::say_3(player, n, &arr!([s("Tell me about the life of a guard")])).await;
                        self.joe_dialogue(player, n, PrinceAliRescueJoe::LIFE).await;
                    } else if choice1 == 1 {
                        Functions::say_3(player, n, &arr!([s("What did you want to be when you were a boy?")])).await;
                        self.joe_dialogue(player, n, PrinceAliRescueJoe::BOY).await;
                    } else if choice1 == 2 {
                        Functions::say_3(player, n, &arr!([s("I had better leave, I don't want trouble")])).await;
                        self.joe_dialogue(player, n, PrinceAliRescueJoe::BETTERLEAVE).await;
                    }
                }
                PrinceAliRescueJoe::MOREMONEY => {
                    Functions::npcsay(player, n, &arr!([s("WHAT! are you trying to bribe me?"), s("I may not be a great guard, but I am loyal"), s("How DARE you try to bribe me!")])).await;
                    Functions::say_3(player, n, &arr!([s("No,no, you got the wrong idea, totally"), s("I just wondered if you wanted some part-time bodyguard work")])).await;
                    Functions::npcsay(player, n, &arr!([s("Oh. sorry. no, I don't need money"), s("As long as you were not offering me a bribe")])).await;
                    let choice11: i32 = Functions::multi_4(player, n, false, &arr!([s("Tell me about the life of a guard"), s("What did you want to be when you were a boy"), s("I had better leave, I don't want trouble")])).await;
                    if choice11 == 0 {
                        Functions::say_3(player, n, &arr!([s("Tell me about the life of a guard")])).await;
                        self.joe_dialogue(player, n, PrinceAliRescueJoe::LIFE).await;
                    } else if choice11 == 1 {
                        Functions::say_3(player, n, &arr!([s("What did you want to be when you were a boy?")])).await;
                        self.joe_dialogue(player, n, PrinceAliRescueJoe::BOY).await;
                    } else if choice11 == 2 {
                        Functions::say_3(player, n, &arr!([s("I had better leave, I don't want trouble")])).await;
                        self.joe_dialogue(player, n, PrinceAliRescueJoe::BETTERLEAVE).await;
                    }
                }
                PrinceAliRescueJoe::LIFE => {
                    Functions::npcsay(player, n, &arr!([s("Well, the hours are good....."), s(".... But most of those hours are a drag"), s("If only I had spent more time in Knight school when I was a young boy"), s("Maybe I wouldn't be here now, scared of Keli")])).await;
                    let choice2: i32 = Functions::multi_4(player, n, false, &arr!([s("Hey chill out, I won't cause you trouble"), s("What did you want to be when you were a boy"), s("I had better leave, I don't want trouble")])).await;
                    if choice2 == 0 {
                        Functions::say_3(player, n, &arr!([s("Hey chill out, I won't cause you trouble")])).await;
                        self.joe_dialogue(player, n, PrinceAliRescueJoe::CHILL).await;
                    } else if choice2 == 1 {
                        Functions::say_3(player, n, &arr!([s("What did you want to be when you were a boy?")])).await;
                        self.joe_dialogue(player, n, PrinceAliRescueJoe::BOY).await;
                    } else if choice2 == 2 {
                        Functions::say_3(player, n, &arr!([s("I had better leave, I don't want trouble")])).await;
                        self.joe_dialogue(player, n, PrinceAliRescueJoe::BETTERLEAVE).await;
                    }
                }
                PrinceAliRescueJoe::BOY => {
                    Functions::npcsay(player, n, &arr!([s("Well, I loved to sit by the lake, with my toes in the water"), s("And shoot the fish with my bow and arrow")])).await;
                    Functions::say_3(player, n, &arr!([s("That was a strange hobby for a little boy")])).await;
                    Functions::npcsay(player, n, &arr!([s("It kept us from goblin hunting, which was what most boys did"), s("What are you here for?")])).await;
                    let choice3: i32 = Functions::multi_4(player, n, false, &arr!([s("Chill out, I won't cause you trouble"), s("Tell me about the life of a guard"), s("I had better leave, I don't want trouble")])).await;
                    if choice3 == 0 {
                        Functions::say_3(player, n, &arr!([s("Hey, chill out, I won't cause you trouble")])).await;
                        self.joe_dialogue(player, n, PrinceAliRescueJoe::CHILL).await;
                    } else if choice3 == 1 {
                        Functions::say_3(player, n, &arr!([s("Tell me about the life of a guard")])).await;
                        self.joe_dialogue(player, n, PrinceAliRescueJoe::LIFE).await;
                    } else if choice3 == 2 {
                        Functions::say_3(player, n, &arr!([s("I had better leave, I don't want trouble")])).await;
                        self.joe_dialogue(player, n, PrinceAliRescueJoe::BETTERLEAVE).await;
                    }
                }
                PrinceAliRescueJoe::BETTERLEAVE => {
                    Functions::npcsay(player, n, &arr!([s("Thanks I appreciate that"), s("Talking on duty can be punishable by having your mouth stitched up"), s("These are tough people, no mistake")])).await;
                }
                _ => {}
            }
        })
    }
    pub fn keli_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if c_id == -1 {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 1 | 2 => {
                        Functions::say_3(player, n, &arr!([s("Are you the famous Lady Keli?"), s("Leader of the toughest gang of mercenary killers around?")])).await;
                        Functions::npcsay(player, n, &arr!([s("I am Keli, you have heard of me then")])).await;
                        let choice: i32 = Functions::multi_3(player, n, &arr!([s("Heard of you? you are famous in Runescape!"), s("I have heard a little, but I think Katrine is tougher"), s("I have heard rumours that you kill people"), s("No I have never really heard of you")])).await;
                        if choice == 0 {
                            self.keli_dialogue(player, n, PrinceAliRescueKeli::FAMOUS).await;
                        } else if choice == 1 {
                            self.keli_dialogue(player, n, PrinceAliRescueKeli::KATRINE).await;
                        } else if choice == 2 {
                            self.keli_dialogue(player, n, PrinceAliRescueKeli::KILLPEOPLE).await;
                        } else if choice == 3 {
                            self.keli_dialogue(player, n, PrinceAliRescueKeli::NEVERHEARD).await;
                        }
                    }
                    3 | -1 => {
                        Functions::npcsay(player, n, &arr!([s("You tricked me, and tied me up"), s("You should not stay here if you want to remain alive"), s("Guards! Guards! Kill this stranger")])).await;
                    }
                    _ => {}
                }
            }
            match c_id {
                PrinceAliRescueKeli::FAMOUS => {
                    Functions::npcsay(player, n, &arr!([s("Thats very kind of you to say. Reputations are not easily earnt"), s("I have managed to succeed where many fail")])).await;
                    let choice: i32 = Functions::multi_3(player, n, &arr!([s("I think Katrine is still tougher"), s("What is your latest plan then?"), s("You must have trained a lot for this work"), s("I should not disturb someone as tough as you")])).await;
                    if choice == 0 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::KATRINE).await;
                    } else if choice == 1 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::PLAN).await;
                    } else if choice == 2 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::TRAINED).await;
                    } else if choice == 3 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::NOT_DISTURB).await;
                    }
                }
                PrinceAliRescueKeli::KATRINE => {
                    Functions::npcsay(player, n, &arr!([s("Well you can think that all you like"), s("I know those blackarm cowards dare not leave the city"), s("Out here, I am toughest. You can tell them that!"), s("Now get out of my sight, before I call my guards")])).await;
                }
                PrinceAliRescueKeli::NOT_DISTURB => {
                    Functions::npcsay(player, n, &arr!([s("I need to do a lot of work, goodbye"), s("When you get a little tougher, maybe I will give you a job")])).await;
                }
                PrinceAliRescueKeli::PLAN => {
                    Functions::say_3(player, n, &arr!([s("Of course, you need not go into specific details")])).await;
                    Functions::npcsay(player, n, &arr!([s("Well, I can tell you, I have a valuable prisoner here in my cells"), s("I can expect a high reward to be paid very soon for this guy"), s("I can't tell you who he is, but he is a lot colder now")])).await;
                    let choice2: i32 = Functions::multi_3(player, n, &arr!([s("Ah, I see. You must have been very skilful"), s("Thats great, are you sure they will pay?"), s("Can you be sure they will not try to get him out?"), s("I should not disturb someone as tough as you")])).await;
                    if choice2 == 0 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::SKILLFUL).await;
                    } else if choice2 == 1 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::GREAT).await;
                    } else if choice2 == 2 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::BESURE).await;
                    } else if choice2 == 3 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::NOT_DISTURB).await;
                    }
                }
                PrinceAliRescueKeli::SKILLFUL => {
                    Functions::npcsay(player, n, &arr!([s("Yes, I did most of the work, we had to grab the Pr..."), s("er, we had to grab him under cover of ten of his bodyguards"), s("It was a stronke of genius")])).await;
                    let choice3: i32 = Functions::multi_3(player, n, &arr!([s("Are you sure they will pay?"), s("Can you be sure they will not try to get him out?"), s("I should not disturb someone as tough as you")])).await;
                    if choice3 == 0 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::GREAT).await;
                    } else if choice3 == 1 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::BESURE).await;
                    } else if choice3 == 2 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::NOT_DISTURB).await;
                    }
                }
                PrinceAliRescueKeli::GREAT => {
                    Functions::npcsay(player, n, &arr!([s("They will pay, or we will cut his hair off and send it to them")])).await;
                    Functions::say_3(player, n, &arr!([s("Don't you think that something tougher, maybe cut his finger off?")])).await;
                    Functions::npcsay(player, n, &arr!([s("Thats a good idea, I could use talented people like you"), s("I may call on you if I need work doing")])).await;
                    let choice4: i32 = Functions::multi_3(player, n, &arr!([s("You must have been very skilful"), s("Can you be sure they will not try to get him out?"), s("I should not disturb someone as tough as you")])).await;
                    if choice4 == 0 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::SKILLFUL).await;
                    } else if choice4 == 1 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::BESURE).await;
                    } else if choice4 == 2 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::NOT_DISTURB).await;
                    }
                }
                PrinceAliRescueKeli::BESURE => {
                    Functions::npcsay(player, n, &arr!([s("There is no way to release him"), s("The only key to the door is on a chain around my neck"), s("And the locksmith who made the lock,"), s("died suddenly when he had finished"), s("There is not another key like this in the world")])).await;
                    let choice5: i32 = Functions::multi_4(player, n, false, &arr!([s("Could I see the key please"), s("That is a good way to keep secrets"), s("I should not disturb someone as tough as you")])).await;
                    if choice5 == 0 {
                        Functions::say_3(player, n, &arr!([s("Could I see the key please, just for a moment")])).await;
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::KEYPLEASE).await;
                    } else if choice5 == 1 {
                        Functions::say_3(player, n, &arr!([s("That is a good way to keep secrets")])).await;
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::SECRETS).await;
                    } else if choice5 == 2 {
                        Functions::say_3(player, n, &arr!([s("I should not disturb someone as tough as you")])).await;
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::NOT_DISTURB).await;
                    }
                }
                PrinceAliRescueKeli::KEYPLEASE => {
                    Functions::say_3(player, n, &arr!([s("It would be something I can tell my grandchildren"), s("When you are even more famous than you are now")])).await;
                    Functions::npcsay(player, n, &arr!([s("As you put it that way, I am sure you can see it"), s("You cannot steal the key, it is on an Adamantite chain"), s("I cannot see the harm")])).await;
                    player.message(&s("Keli shows you a small key on a stronglooking chain"));
                    if player.get_quest_stage_questinterface(&self.up()) == 2 && player.get_carried_items().has_catalog_id_2(ItemId::SOFT_CLAY.id(), &Optional::of(&Some(false))) {
                        let menu1: i32 = Functions::multi_4(player, n, false, &arr!([s("Could I touch the key for a moment please"), s("I should not disturb someone as tough as you")])).await;
                        if menu1 == 0 {
                            Functions::say_3(player, n, &arr!([s("Could I touch the key a moment please")])).await;
                            Functions::npcsay(player, n, &arr!([s("Only for a moment then")])).await;
                            Functions::mes(&arr!([s("You put a piece of your soft clay in your hand")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("As you touch the key, you take an imprint of it")]));
                            Functions::delay_1(3).await;
                            player.get_carried_items().remove(&Item::new(ItemId::SOFT_CLAY.id()));
                            Functions::give(player, ItemId::KEYPRINT.id(), 1);
                            Functions::say_3(player, n, &arr!([s("Thankyou so much, you are too kind, o great Keli")])).await;
                            Functions::npcsay(player, n, &arr!([s("You are welcome, run along now, I am very busy")])).await;
                        } else if menu1 == 1 {
                            Functions::say_3(player, n, &arr!([s("I should not disturb someone as tough as you")])).await;
                            self.keli_dialogue(player, n, PrinceAliRescueKeli::NOT_DISTURB).await;
                        }
                    } else {
                        Functions::npcsay(player, n, &arr!([s("There, run along now, I am very busy")])).await;
                    }
                }
                PrinceAliRescueKeli::SECRETS => {
                    Functions::npcsay(player, n, &arr!([s("It is the best way I know"), s("Dead men tell no tales")])).await;
                    Functions::say_3(player, n, &arr!([s("I am glad I know none of your secrets, Keli")])).await;
                }
                PrinceAliRescueKeli::TRAINED => {
                    Functions::npcsay(player, n, &arr!([s("I have used a sword since I was a small girl"), s("I stabbed three people before I was 6 years old")])).await;
                    let choice6: i32 = Functions::multi_3(player, n, &arr!([s("What is your latest plan then?"), s("You must have trained a lot for this work"), s("I think Katrine is still tougher")])).await;
                    if choice6 == 0 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::PLAN).await;
                    } else if choice6 == 1 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::TRAINED).await;
                    } else if choice6 == 2 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::KATRINE).await;
                    }
                }
                PrinceAliRescueKeli::KILLPEOPLE => {
                    Functions::npcsay(player, n, &arr!([s("Theres always someone ready to spread rumours"), s("I heard a rumour the other day, that some men are wearing skirts"), s("If one of my men wore a skirt, he would wish he hadn't")])).await;
                    let choice7: i32 = Functions::multi_3(player, n, &arr!([s("I think Katrine is still tougher"), s("What is your latest plan then?"), s("You must have trained a lot for this work"), s("I should not disturb someone as tough as you")])).await;
                    if choice7 == 0 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::KATRINE).await;
                    } else if choice7 == 1 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::PLAN).await;
                    } else if choice7 == 2 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::TRAINED).await;
                    } else if choice7 == 3 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::NOT_DISTURB).await;
                    }
                }
                PrinceAliRescueKeli::NEVERHEARD => {
                    Functions::npcsay(player, n, &arr!([s("You must be new to this land then"), s("EVERYONE knows of Lady Keli and her prowess with the sword")])).await;
                    let choice8: i32 = Functions::multi_4(player, n, false, &arr!([s("No, still doesn't ring a bell"), s("Yes, of course I have heard of you"), s("You must have trained a lot for this work"), s("I should not disturb someone as tough as you")])).await;
                    if choice8 == 0 {
                        Functions::say_3(player, n, &arr!([s("No, your name still doesn't ring a bell")])).await;
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::NOBELL).await;
                    } else if choice8 == 1 {
                        Functions::say_3(player, n, &arr!([s("The great Lady Keli, of course I have heard of you")])).await;
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::OFCOURSE).await;
                    } else if choice8 == 2 {
                        Functions::say_3(player, n, &arr!([s("You must have trained a lot for this work")])).await;
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::TRAINED).await;
                    } else if choice8 == 3 {
                        Functions::say_3(player, n, &arr!([s("I should not disturb someone as tough as you")])).await;
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::NOT_DISTURB).await;
                    }
                }
                PrinceAliRescueKeli::NOBELL => {
                    Functions::npcsay(player, n, &arr!([s("Well, you know of me now"), s("I will ring your bell if you do not show respect")])).await;
                    let choice9: i32 = Functions::multi_3(player, n, &arr!([s("I do not show respect to killers and hoodlums"), s("You must have trained a lot for this work"), s("I should not disturb someone as tough as you, great lady")])).await;
                    if choice9 == 0 {
                        Functions::npcsay(player, n, &arr!([s("You should, you really should"), s("I am wealthy enough to place a bounty on your head"), s("Or just remove your head myself"), s("Now go, I am busy, too busy to fight a would-be hoodlum")])).await;
                    } else if choice9 == 1 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::TRAINED).await;
                    } else if choice9 == 2 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::NOT_DISTURB).await;
                    }
                }
                PrinceAliRescueKeli::OFCOURSE => {
                    Functions::say_3(player, n, &arr!([s("You are famous in Runescape!")])).await;
                    Functions::npcsay(player, n, &arr!([s("Thats very kind of you to say. Reputations are not easily earnt"), s("I have managed to succeed where many fail")])).await;
                    let menu: i32 = Functions::multi_3(player, n, &arr!([s("I think Katrine is still tougher"), s("What is your latest plan then?"), s("You must have trained a lot for this work"), s("I should not disturb someone as tough as you")])).await;
                    if menu == 0 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::KATRINE).await;
                    } else if menu == 1 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::PLAN).await;
                    } else if menu == 2 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::TRAINED).await;
                    } else if menu == 3 {
                        self.keli_dialogue(player, n, PrinceAliRescueKeli::NOT_DISTURB).await;
                    }
                }
                _ => {}
            }
        })
    }
    pub fn leela_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if c_id == -1 {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 1 => {
                        Functions::say_3(player, n, &arr!([s("What are you waiting here for")])).await;
                        Functions::npcsay(player, n, &arr!([s("That is no concern of yours, adventurer")])).await;
                    }
                    2 => {
                        if player.get_cache().has_key(&s("joe_is_drunk")) && player.get_carried_items().has_catalog_id_2(ItemId::BRONZE_KEY.id(), &Optional::of(&Some(false))) {
                            Functions::npcsay(player, n, &arr!([s("Great! The guard is now harmless"), s("Now you just need to use the rope on Keli to remove her"), s("Then you can go in and give everything to the prince")])).await;
                            return;
                        }
                        if player.get_cache().has_key(&s("key_sent")) && !player.get_carried_items().has_catalog_id_2(ItemId::BRONZE_KEY.id(), &Optional::of(&Some(false))) {
                            Functions::npcsay(player, n, &arr!([s("My father sent this key for you, be careful not to lose it")])).await;
                            Functions::mes(&arr!([s("Leela gives you a copy of the key to the princes door")]));
                            Functions::delay_1(3).await;
                            Functions::give(player, ItemId::BRONZE_KEY.id(), 1);
                            player.get_cache().remove(&s("key_sent"));
                            return;
                        }
                        if !player.get_cache().has_key(&s("joe_is_drunk")) && player.get_carried_items().has_catalog_id_2(ItemId::ROPE.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::PINK_SKIRT.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::PASTE.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::BLONDE_WIG.id(), &Optional::of(&Some(false))) {
                            Functions::npcsay(player, n, &arr!([s("Good, you have all the basic equipment"), s("What are your plans to stop the guard interfering?")])).await;
                            let chose: i32 = Functions::multi_3(player, n, &arr!([s("I haven't spoken to him yet"), s("I was going to attack him"), s("I hoped to get him drunk"), s("Maybe I could bribe him to leave")])).await;
                            if chose == 0 {
                                self.leela_dialogue(player, n, PrinceAliRescueLeela::HAVENT_SPOKE).await;
                            } else if chose == 1 {
                                self.leela_dialogue(player, n, PrinceAliRescueLeela::ATTACK_HIM).await;
                            } else if chose == 2 {
                                self.leela_dialogue(player, n, PrinceAliRescueLeela::DRUNK).await;
                            } else if chose == 3 {
                                self.leela_dialogue(player, n, PrinceAliRescueLeela::BRIBE).await;
                            }
                            return;
                        }
                        Functions::say_3(player, n, &arr!([s("I am here to help you free the Prince")])).await;
                        Functions::npcsay(player, n, &arr!([s("Your employment is known to me."), s("Now, do you know all that we need to make the break?")])).await;
                        let mut choices: Array<Str> = arr!([s("I must make a disguise. What do you suggest?"), s("I need to get the key made"), s("What can i do with the guards?"), s("I will go and get the rest of the escape equipment")]);
                        if player.get_carried_items().has_catalog_id_2(ItemId::BRONZE_KEY.id(), &Optional::of(&Some(false))) {
                            choices = arr!([s("I must make a disguise. What do you suggest?"), s("What can i do with the guards?"), s("I will go and get the rest of the escape equipment")]);
                        }
                        let mut choice: i32 = Functions::multi_3(player, n, &choices).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::BRONZE_KEY.id(), &Optional::of(&Some(false))) && choice > 0 {
                            choice += 1;
                        }
                        if choice == 0 {
                            self.leela_dialogue(player, n, PrinceAliRescueLeela::DISGUISE).await;
                        } else if choice == 1 {
                            self.leela_dialogue(player, n, PrinceAliRescueLeela::KEYMADE).await;
                        } else if choice == 2 {
                            self.leela_dialogue(player, n, PrinceAliRescueLeela::GUARDS).await;
                        } else if choice == 3 {
                            self.leela_dialogue(player, n, PrinceAliRescueLeela::ESCAPE).await;
                        }
                    }
                    3 | -1 => {
                        Functions::npcsay(player, n, &arr!([s("Thankyou, Al Kharid will forever owe you for your help"), s("I think that if there is ever anything that needs to be done,"), s("you will be someone they can rely on")])).await;
                    }
                    _ => {}
                }
            }
            match c_id {
                PrinceAliRescueLeela::HAVENT_SPOKE => {
                    Functions::npcsay(player, n, &arr!([s("Well, speaking to him may find a weakness he has"), s("See if theres something that could stop him bothering us"), s("Good luck with the guard. When the guard is out you can tie up Keli")])).await;
                }
                PrinceAliRescueLeela::ATTACK_HIM => {
                    Functions::npcsay(player, n, &arr!([s("I don't think you should"), s("If you do the rest of the gang and Keli would attack you"), s("The door guard should be removed first, to make it easy"), s("Good luck with the guard. When the guard is out you can tie up Keli")])).await;
                }
                PrinceAliRescueLeela::DRUNK => {
                    Functions::npcsay(player, n, &arr!([s("Well, thats possible. These guards do like a drink"), s("I would think it will take at least 3 beers to do it well"), s("You would probably have to do it all at the same time too"), s("The effects of the local beer wear of quickly"), s("Good luck with the guard. When the guard is out you can tie up Keli")])).await;
                }
                PrinceAliRescueLeela::BRIBE => {
                    Functions::npcsay(player, n, &arr!([s("You could try. I don't think the emir will pay anything towards it"), s("And we did bribe one of their guards once"), s("Keli killed him in front of the other guards, as a deterrent"), s("It would probably take a lot of gold"), s("Good luck with the guard. When the guard is out you can tie up Keli")])).await;
                }
                PrinceAliRescueLeela::DISGUISE => {
                    Functions::npcsay(player, n, &arr!([s("Only the lady Keli, can wander about outside the jail"), s("The guards will shoot to kill if they see the prince out"), s("so we need a disguise well enough to fool them at a distance")])).await;
                    if !player.get_carried_items().has_catalog_id_2(ItemId::BLONDE_WIG.id(), &Optional::of(&Some(false))) {
                        Functions::npcsay(player, n, &arr!([s("You need a wig, maybe made from wool"), s("If you find someone who can work with wool, ask them about it"), s("Then the old witch may be able to help you dye it")])).await;
                    } else {
                        Functions::npcsay(player, n, &arr!([s("The wig you have got, well done")])).await;
                    }
                    Functions::npcsay(player, n, &arr!([if !player.get_carried_items().has_catalog_id_2(ItemId::PINK_SKIRT.id(), &Optional::of(&Some(false))) { s("You will need to get a pink skirt, same as Keli's") } else { s("You have got the skirt, good") }])).await;
                    if !player.get_carried_items().has_catalog_id_2(ItemId::PASTE.id(), &Optional::of(&Some(false))) {
                        Functions::npcsay(player, n, &arr!([s("we still need something to colour the Princes skin lighter"), s("Theres an old witch close to here, she knows about many things"), s("She may know some way to make the skin lighter")])).await;
                    } else {
                        Functions::npcsay(player, n, &arr!([s("You have the skin paint, well done"), s("I thought you would struggle to make that")])).await;
                    }
                    if player.get_carried_items().has_catalog_id_2(ItemId::BLONDE_WIG.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::PINK_SKIRT.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::PASTE.id(), &Optional::of(&Some(false))) {
                        Functions::npcsay(player, n, &arr!([s("You do have everything for the disguise")])).await;
                    }
                    if !player.get_carried_items().has_catalog_id_2(ItemId::ROPE.id(), &Optional::of(&Some(false))) {
                        Functions::npcsay(player, n, &arr!([s("You will still need some rope to tie up Keli, of course"), s("I heard that there was a good ropemaker around here")])).await;
                    } else {
                        Functions::npcsay(player, n, &arr!([s("You have rope I see, tie up Keli"), s("that will be the most dangerous part of the plan")])).await;
                    }
                    let mut choices: Array<Str> = arr!([s("I need to get the key made"), s("What can i do with the guards?"), s("I will go and get the rest of the escape equipment")]);
                    if player.get_carried_items().has_catalog_id_2(ItemId::BRONZE_KEY.id(), &Optional::of(&Some(false))) {
                        choices = arr!([s("What can i do with the guards?"), s("I will go and get the rest of the escape equipment")]);
                    }
                    let mut choice: i32 = Functions::multi_3(player, n, &choices).await;
                    if player.get_carried_items().has_catalog_id_2(ItemId::BRONZE_KEY.id(), &Optional::of(&Some(false))) && choice >= 0 {
                        choice += 1;
                    }
                    if choice == 0 {
                        self.leela_dialogue(player, n, PrinceAliRescueLeela::KEYMADE).await;
                    } else if choice == 1 {
                        self.leela_dialogue(player, n, PrinceAliRescueLeela::GUARDS).await;
                    } else if choice == 2 {
                        self.leela_dialogue(player, n, PrinceAliRescueLeela::ESCAPE).await;
                    }
                }
                PrinceAliRescueLeela::KEYMADE => {
                    Functions::npcsay(player, n, &arr!([s("Yes, that is most important"), s("There is no way you can get the real key."), s("It is on a chain around Keli's neck. almost impossible to steal"), s("get some soft clay, and get her to show you the key somehow"), s("then take the print, with bronze, to my father")])).await;
                }
                PrinceAliRescueLeela::GUARDS => {
                    Functions::npcsay(player, n, &arr!([s("Most of the guards will be easy"), s("The disguise will get past them"), s("The only guard who will be a problem will be the one at the door"), s("He is talkative, try to find a weakness in him"), s("We can discuss this more when you have the rest of the escape kit")])).await;
                    let mut choices2: Array<Str> = arr!([s("I must make a disguise. What do you suggest?"), s("I need to get the key made"), s("I will go and get the rest of the escape equipment")]);
                    if player.get_carried_items().has_catalog_id_2(ItemId::BRONZE_KEY.id(), &Optional::of(&Some(false))) {
                        choices2 = arr!([s("I must make a disguise. What do you suggest?"), s("I will go and get the rest of the escape equipment")]);
                    }
                    let mut choice2: i32 = Functions::multi_3(player, n, &choices2).await;
                    if player.get_carried_items().has_catalog_id_2(ItemId::BRONZE_KEY.id(), &Optional::of(&Some(false))) && choice2 > 0 {
                        choice2 += 1;
                    }
                    if choice2 == 0 {
                        self.leela_dialogue(player, n, PrinceAliRescueLeela::DISGUISE).await;
                    } else if choice2 == 1 {
                        self.leela_dialogue(player, n, PrinceAliRescueLeela::KEYMADE).await;
                    } else if choice2 == 2 {
                        self.leela_dialogue(player, n, PrinceAliRescueLeela::ESCAPE).await;
                    }
                }
                PrinceAliRescueLeela::ESCAPE => {
                    Functions::npcsay(player, n, &arr!([s("Good, I shall await your return with everything")])).await;
                }
                _ => {}
            }
        })
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::LADY_KELI.id() && item.get_catalog_id() == ItemId::ROPE.id() {
                if player.get_cache().has_key(&s("joe_is_drunk")) && player.get_quest_stage_questinterface(&self.up()) == 2 {
                    npc.remove();
                    player.message(&s("You overpower Keli, tie her up, and put her in a cupboard"));
                } else if player.get_cache().has_key(&s("joe_is_drunk")) {
                    player.message(&s("You have rescued the prince already, you cannot use the same plan again"));
                } else {
                    player.message(&s("You cannot tie Keli up until you have all equipment and disabled the guard"));
                }
            }
        })
    }
    pub fn on_use_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 45 && item.get_catalog_id() == ItemId::BRONZE_KEY.id() {
                if obj.get_y() == 640 {
                    let keli: Npc = Functions::ifnearvisnpc(player, NpcId::LADY_KELI.id(), 20);
                    if player.get_x() <= 198 {
                        if !keli.is_null() {
                            player.message(&s("You'd better get rid of Lady Keli before trying to go through there"));
                            return;
                        } else {
                            if player.get_quest_stage_questinterface(&self.up()) == 2 {
                                player.message(&s("You unlock the door"));
                                player.message(&s("You go through the door"));
                                Functions::do_door(obj, player);
                            } else {
                                player.message(&s("I have no reason to do this"));
                            }
                        }
                    } else {
                        player.message(&s("You go through the door"));
                        Functions::do_door(obj, player);
                    }
                }
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::LADY_KELI.id() {
                self.keli_dialogue(player, n, -1).await;
            } else if n.get_id() == NpcId::HASSAN.id() {
                self.hassan_dialogue(player, n).await;
            } else if n.get_id() == NpcId::OSMAN.id() {
                self.osman_dialogue(player, n, -1).await;
            } else if n.get_id() == NpcId::JOE.id() {
                self.joe_dialogue(player, n, -1).await;
            } else if n.get_id() == NpcId::LEELA.id() {
                self.leela_dialogue(player, n, -1).await;
            } else if n.get_id() == NpcId::PRINCE_ALI.id() {
                self.prince_ali_dialogue(player, n, -1).await;
            } else if n.get_id() == NpcId::JAILGUARD.id() {
                self.jail_guard_dialogue(player, n).await;
            }
        })
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 45 {
                if obj.get_y() == 640 {
                    let keli: Npc = Functions::ifnearvisnpc(player, NpcId::LADY_KELI.id(), 20);
                    if player.get_x() <= 198 {
                        if !keli.is_null() {
                            player.message(&s("You'd better get rid of Lady Keli before trying to go through there"));
                            return;
                        }
                        player.message(&s("The door is locked"));
                        if player.get_carried_items().has_catalog_id_2(ItemId::BRONZE_KEY.id(), &Optional::of(&Some(false))) {
                            player.message(&s("Maybe you should try using your key on it"));
                        }
                    } else {
                        player.message(&s("You go through the door"));
                        Functions::do_door(obj, player);
                    }
                }
            }
        })
    }
    pub fn osman_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if c_id == -1 {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::npcsay(player, n, &arr!([s("Hello, I am Osman"), s("What can I assist you with")])).await;
                        let choice: i32 = Functions::multi_3(player, n, &arr!([s("You don't seem very tough. Who are you?"), s("I hear wild rumours about a Prince"), s("I am just being nosy.")])).await;
                        if choice == 0 {
                            Functions::npcsay(player, n, &arr!([s("I am in the employ of the Emir"), s("That is all you need to know")])).await;
                        } else if choice == 1 {
                            Functions::npcsay(player, n, &arr!([s("The prince is not here. He is... away"), s("If you can be trusted, speak to the chancellor, Hassan")])).await;
                        } else if choice == 2 {
                            Functions::npcsay(player, n, &arr!([s("That bothers me not"), s("The secrets of Al Kharid protect themselves")])).await;
                        }
                    }
                    1 => {
                        Functions::say_3(player, n, &arr!([s("The chancellor trusts me. I have come for instructions")])).await;
                        Functions::npcsay(player, n, &arr!([s("Our Prince is captive by the Lady Keli"), s("We just need to make the rescue"), s("There are three things we need you to do")])).await;
                        let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("What is first thing I must do?"), s("What is needed second?"), s("And the final thing you need?")])).await;
                        if menu == 0 {
                            Functions::say_3(player, n, &arr!([s("What is the first thing I must do?")])).await;
                            self.osman_dialogue(player, n, PrinceAliRescueOsman::FIRST).await;
                        } else if menu == 1 {
                            Functions::say_3(player, n, &arr!([s("What is needed second?")])).await;
                            self.osman_dialogue(player, n, PrinceAliRescueOsman::SECOND).await;
                        } else if menu == 2 {
                            Functions::say_3(player, n, &arr!([s("And the final thing you need?")])).await;
                            self.osman_dialogue(player, n, PrinceAliRescueOsman::FINAL).await;
                        }
                    }
                    2 => {
                        if player.get_carried_items().has_catalog_id_2(ItemId::KEYPRINT.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::BRONZE_BAR.id(), &Optional::of(&Some(false))) {
                            Functions::npcsay(player, n, &arr!([s("Well done, we can make the key now.")])).await;
                            player.message(&s("Osman takes the Key imprint and the bronze bar"));
                            player.get_carried_items().remove(&Item::new(ItemId::KEYPRINT.id()));
                            player.get_carried_items().remove(&Item::new(ItemId::BRONZE_BAR.id()));
                            player.get_cache().store(&s("key_sent"), Some(true));
                            player.get_cache().store(&s("key_made"), Some(true));
                            Functions::npcsay(player, n, &arr!([s("Pick the key up from Leela."), s("I will let you get 80 coins from the chancellor for getting this key")])).await;
                            let wutwut: i32 = Functions::multi_3(player, n, &arr!([s("Thankyou, I will try to find the other items"), s("Can you tell me what I still need to get?")])).await;
                            if wutwut == 0 {
                            } else if wutwut == 1 {
                                self.osman_dialogue(player, n, PrinceAliRescueOsman::STILL_NEED).await;
                            }
                        } else {
                            self.osman_dialogue(player, n, PrinceAliRescueOsman::STILL_NEED).await;
                        }
                    }
                    3 => {
                        Functions::npcsay(player, n, &arr!([s("The prince is safe, and on his way home with Leela")])).await;
                        Functions::npcsay(player, n, &arr!([s("You can pick up your payment from the chancellor")])).await;
                    }
                    -1 => {
                        Functions::npcsay(player, n, &arr!([s("Well done. A great rescue"), s("I will remember you if I have anything dangerous to do")])).await;
                    }
                    _ => {}
                }
                return;
            }
            match c_id {
                PrinceAliRescueOsman::FIRST => {
                    Functions::npcsay(player, n, &arr!([s("The prince is guarded by some stupid guards, and a clever woman"), s("The woman is our only way to get the prince out"), s("Only she can walk freely about the area"), s("I think you will need to tie her up"), s("one coil of rope should do for that"), s("And then disguise the prince as her to get him out without suspicion")])).await;
                    Functions::say_3(player, n, &arr!([s("How good must the disguise be?")])).await;
                    Functions::npcsay(player, n, &arr!([s("Only enough to fool the guards at a distance"), s("Get a skirt like hers. Same colour, same style"), s("We will only have a short time"), s("A blonde wig too. That is up to you to make or find"), s("Something to colour the skin of the prince."), s("My daughter and top spy, leela, can help you there")])).await;
                    let first_menu: i32 = Functions::multi_3(player, n, &arr!([s("Explain the first thing again"), s("What is needed second?"), s("And the final thing you need?"), s("Okay, I better go find some things")])).await;
                    if first_menu == 0 {
                        self.osman_dialogue(player, n, PrinceAliRescueOsman::FIRST).await;
                    } else if first_menu == 1 {
                        self.osman_dialogue(player, n, PrinceAliRescueOsman::SECOND).await;
                    } else if first_menu == 2 {
                        self.osman_dialogue(player, n, PrinceAliRescueOsman::FINAL).await;
                    } else if first_menu == 3 {
                        self.osman_dialogue(player, n, PrinceAliRescueOsman::BETTER_FIND).await;
                    }
                }
                PrinceAliRescueOsman::SECOND => {
                    Functions::npcsay(player, n, &arr!([s("We need the key, or a copy made"), s("If you can get some soft clay, then you can copy the key"), s("If you can convince Lady Keli to show it to you for a moment"), s("She is very boastful. It should not be too hard"), s("Bring the imprint to me, with a bar of bronze.")])).await;
                    let choice: i32 = Functions::multi_4(player, n, false, &arr!([s("What is first thing I must do?"), s("What exactly is needed second?"), s("And the final thing you need?"), s("Okay, I better go find some things")])).await;
                    if choice == 0 {
                        Functions::say_3(player, n, &arr!([s("What is the first thing I must do?")])).await;
                        self.osman_dialogue(player, n, PrinceAliRescueOsman::FIRST).await;
                    } else if choice == 1 {
                        Functions::say_3(player, n, &arr!([s("What exactly is needed second?")])).await;
                        self.osman_dialogue(player, n, PrinceAliRescueOsman::SECOND).await;
                    } else if choice == 2 {
                        Functions::say_3(player, n, &arr!([s("And the final thing you need?")])).await;
                        self.osman_dialogue(player, n, PrinceAliRescueOsman::FINAL).await;
                    } else if choice == 3 {
                        Functions::say_3(player, n, &arr!([s("Okay, I better go find some things")])).await;
                        self.osman_dialogue(player, n, PrinceAliRescueOsman::BETTER_FIND).await;
                    }
                }
                PrinceAliRescueOsman::FINAL => {
                    Functions::npcsay(player, n, &arr!([s("You will need to stop the guard at the door"), s("Find out if he has any weaknesses, and use them")])).await;
                    let final_choice: i32 = Functions::multi_4(player, n, false, &arr!([s("What is first thing I must do?"), s("What is needed second?"), s("Okay, I better go find some things")])).await;
                    if final_choice == 0 {
                        Functions::say_3(player, n, &arr!([s("What is the first thing I must do?")])).await;
                        self.osman_dialogue(player, n, PrinceAliRescueOsman::FIRST).await;
                    } else if final_choice == 1 {
                        Functions::say_3(player, n, &arr!([s("What is needed second?")])).await;
                        self.osman_dialogue(player, n, PrinceAliRescueOsman::SECOND).await;
                    } else if final_choice == 2 {
                        Functions::say_3(player, n, &arr!([s("Okay, I better go find some things")])).await;
                        self.osman_dialogue(player, n, PrinceAliRescueOsman::BETTER_FIND).await;
                    }
                }
                PrinceAliRescueOsman::BETTER_FIND => {
                    Functions::npcsay(player, n, &arr!([s("May good luck travel with you"), s("Don't forget to find Leela. It can't be done without her help")])).await;
                    player.update_quest_stage_questinterface_int(&self.up(), 2);
                }
                PrinceAliRescueOsman::STILL_NEED => {
                    Functions::npcsay(player, n, &arr!([s("Let me check. You need:")])).await;
                    if !player.get_carried_items().has_catalog_id_2(ItemId::BRONZE_KEY.id(), &Optional::of(&Some(false))) {
                        Functions::npcsay(player, n, &arr!([s("A print of the key in soft clay, and a bronze bar")])).await;
                        Functions::npcsay(player, n, &arr!([s("Then collect the key from Leela")])).await;
                    } else {
                        Functions::npcsay(player, n, &arr!([s("You have the key, good")])).await;
                    }
                    Functions::npcsay(player, n, &arr!([if !player.get_carried_items().has_catalog_id_2(ItemId::BLONDE_WIG.id(), &Optional::of(&Some(false))) { s("You need to make a Blonde Wig somehow. Leela may help") } else { s("The wig you have got, well done") }])).await;
                    Functions::npcsay(player, n, &arr!([if !player.get_carried_items().has_catalog_id_2(ItemId::PINK_SKIRT.id(), &Optional::of(&Some(false))) { s("A skirt the same as Keli's,") } else { s("You have the skirt, good") }])).await;
                    Functions::npcsay(player, n, &arr!([if !player.get_carried_items().has_catalog_id_2(ItemId::PASTE.id(), &Optional::of(&Some(false))) { s("Something to colour the Princes skin lighter") } else { s("You have the skin paint, well done") }, s("I thought you would struggle to make that")])).await;
                    Functions::npcsay(player, n, &arr!([if !player.get_carried_items().has_catalog_id_2(ItemId::ROPE.id(), &Optional::of(&Some(false))) { s("Rope to tie Keli up with") } else { s("Yes, you have the rope.") }])).await;
                    Functions::npcsay(player, n, &arr!([s("You still need some way to stop the guard from interfering")])).await;
                    Functions::npcsay(player, n, &arr!([s("Once you have everything, Go to Leela"), s("she must be ready to get the prince away")])).await;
                }
                _ => {}
            }
        })
    }
    pub fn prince_ali_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            match player.get_quest_stage_questinterface(&self.up()) {
                2 => {
                    Functions::say_3(player, n, &arr!([s("Prince, I come to rescue you")])).await;
                    Functions::npcsay(player, n, &arr!([s("That is very very kind of you, how do I get out?")])).await;
                    Functions::say_3(player, n, &arr!([s("With a disguise, I have removed the Lady Keli"), s("She is tied up, but will not stay tied up for long")])).await;
                    if !player.get_carried_items().has_catalog_id_2(ItemId::BLONDE_WIG.id(), &Optional::of(&Some(false))) || !player.get_carried_items().has_catalog_id_2(ItemId::PINK_SKIRT.id(), &Optional::of(&Some(false))) || !player.get_carried_items().has_catalog_id_2(ItemId::PASTE.id(), &Optional::of(&Some(false))) || !player.get_carried_items().has_catalog_id_2(ItemId::BRONZE_KEY.id(), &Optional::of(&Some(false))) {
                        return;
                    }
                    Functions::say_3(player, n, &arr!([s("Take this disguise, and this key")])).await;
                    player.get_carried_items().remove(&Item::new(ItemId::BLONDE_WIG.id()));
                    player.get_carried_items().remove(&Item::new(ItemId::PINK_SKIRT.id()));
                    player.get_carried_items().remove(&Item::new(ItemId::PASTE.id()));
                    player.get_carried_items().remove(&Item::new(ItemId::BRONZE_KEY.id()));
                    Functions::mes(&arr!([s("You hand the disguise and the key to the prince")]));
                    Functions::delay_1(3).await;
                    let lady_ali: Npc = Functions::changenpc(n, NpcId::PRINCE_ALI_DISGUISE.id(), false);
                    Functions::npcsay(player, &lady_ali, &arr!([s("Thankyou my friend, I must leave you now"), s("My father will pay you well for this")])).await;
                    Functions::say_3(player, &lady_ali, &arr!([s("Go to Leela, she is close to here")])).await;
                    lady_ali.remove();
                    Functions::mes(&arr!([s("The prince has escaped, well done!")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("You are now a friend of Al kharid")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("And may pass through the Al Kharid toll gate for free")]));
                    Functions::delay_1(2).await;
                    player.update_quest_stage_questinterface_int(&self.up(), 3);
                }
                3 | -1 => {
                    Functions::npcsay(player, n, &arr!([s("I owe you my life for that escape"), s("You cannot help me this time, they know who you are"), s("Go in peace, friend of Al Kharid")])).await;
                }
                _ => {}
            }
        })
    }
}

class! {
    pub PrinceAliRescueJoe(PrinceAliRescueJoeFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.PrinceAliRescue$Joe" [] {
        outer: PrinceAliRescue,
    }
    methods {
    }
}

impl PrinceAliRescueJoe {
    pub const BEER: i32 = 6;
    pub const BETTERLEAVE: i32 = 3;
    pub const BOY: i32 = 2;
    pub const BUYWITH: i32 = 4;
    pub const CHILL: i32 = 0;
    pub const LIFE: i32 = 1;
    pub const MOREMONEY: i32 = 5;
    pub fn new(outer: &PrinceAliRescue) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}

class! {
    pub PrinceAliRescueKeli(PrinceAliRescueKeliFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.PrinceAliRescue$Keli" [] {
        outer: PrinceAliRescue,
    }
    methods {
    }
}

impl PrinceAliRescueKeli {
    pub const BESURE: i32 = 9;
    pub const FAMOUS: i32 = 0;
    pub const GREAT: i32 = 10;
    pub const KATRINE: i32 = 1;
    pub const KEYPLEASE: i32 = 14;
    pub const KILLPEOPLE: i32 = 5;
    pub const NEVERHEARD: i32 = 7;
    pub const NOBELL: i32 = 12;
    pub const NOT_DISTURB: i32 = 2;
    pub const OFCOURSE: i32 = 13;
    pub const PLAN: i32 = 3;
    pub const SECRETS: i32 = 11;
    pub const SKILLFUL: i32 = 8;
    pub const TRAINED: i32 = 4;
    pub fn new(outer: &PrinceAliRescue) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}

class! {
    pub PrinceAliRescueLeela(PrinceAliRescueLeelaFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.PrinceAliRescue$Leela" [] {
        outer: PrinceAliRescue,
    }
    methods {
    }
}

impl PrinceAliRescueLeela {
    pub const ATTACK_HIM: i32 = 6;
    pub const BRIBE: i32 = 5;
    pub const DISGUISE: i32 = 0;
    pub const DRUNK: i32 = 4;
    pub const ESCAPE: i32 = 3;
    pub const GUARDS: i32 = 2;
    pub const HAVENT_SPOKE: i32 = 7;
    pub const KEYMADE: i32 = 1;
    pub fn new(outer: &PrinceAliRescue) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}

class! {
    pub PrinceAliRescueOsman(PrinceAliRescueOsmanFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.PrinceAliRescue$Osman" [] {
        outer: PrinceAliRescue,
    }
    methods {
    }
}

impl PrinceAliRescueOsman {
    pub const BETTER_FIND: i32 = 3;
    pub const FINAL: i32 = 2;
    pub const FIRST: i32 = 0;
    pub const SECOND: i32 = 1;
    pub const STILL_NEED: i32 = 4;
    pub fn new(outer: &PrinceAliRescue) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
