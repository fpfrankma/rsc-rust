// Translated from com.openrsc.server.plugins.authentic.quests.free.ShieldOfArrav by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ShieldOfArrav(ShieldOfArravFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.ShieldOfArrav" [QuestInterface, UseBoundTrigger, KillNpcTrigger, OpInvTrigger, TalkNpcTrigger, OpLocTrigger, OpBoundTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| ShieldOfArrav::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| ShieldOfArrav::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| ShieldOfArrav::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| ShieldOfArrav::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| ShieldOfArrav::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| ShieldOfArrav::of(this).block_talk_npc(player, n);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| ShieldOfArrav::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| ShieldOfArrav::of(this).on_op_loc(player, obj, command);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| ShieldOfArrav::of(this).on_talk_npc(player, n);
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| ShieldOfArrav::of(this).block_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| ShieldOfArrav::of(this).on_op_inv(player, inv_index, item, command);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| ShieldOfArrav::of(this).on_kill_npc(player, n);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| ShieldOfArrav::of(this).on_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| ShieldOfArrav::of(this).block_op_bound(player, obj, click);
        USE_BOUND_TRIGGER_BLOCK_USE_BOUND: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| ShieldOfArrav::of(this).block_use_bound(player, obj, item);
        USE_BOUND_TRIGGER_ON_USE_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| ShieldOfArrav::of(this).on_use_bound(player, obj, item);
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| ShieldOfArrav::of(this).block_kill_npc(player, n);
    }
}

impl ShieldOfArrav {
    pub const BLACK_ARM: i32 = 0;
    pub const PHOENIX_GANG: i32 = 1;
    pub const BLACK_ARM_COMPLETE: i32 = -2;
    pub const PHOENIX_COMPLETE: i32 = -1;
    pub const BLACKARM_MISSION: i32 = 1;
    pub const PHOENIX_MISSION: i32 = 2;
    pub const ANY_MISSION: i32 = 3;
    pub const PHOENIX_CHEST_OPEN: i32 = 81;
    pub const PHOENIX_CHEST_CLOSED: i32 = 82;
    pub const BARM_CUPBOARD_OPEN: i32 = 85;
    pub const BARM_CUPBOARD_CLOSED: i32 = 84;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::SHIELD_OF_ARRAV;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Shield of Arrav");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::SHIELD_OF_ARRAV().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("Well done, you have completed the shield of Arrav quest"));
            let reward: QuestReward = Quest::SHIELD_OF_ARRAV().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            Functions::give(player, ItemId::COINS.id(), 600);
        })
    }
    pub fn is_black_arm_gang(player: &Player) -> bool {
        return player.get_cache().has_key(&s("arrav_gang")) && player.get_cache().get_int(&s("arrav_gang")) == ShieldOfArrav::BLACK_ARM || player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) == ShieldOfArrav::BLACK_ARM_COMPLETE;
    }
    pub fn is_phoenix_gang(player: &Player) -> bool {
        return player.get_cache().has_key(&s("arrav_gang")) && player.get_cache().get_int(&s("arrav_gang")) == ShieldOfArrav::PHOENIX_GANG || player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) == ShieldOfArrav::PHOENIX_COMPLETE;
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::KATRINE.id();
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        if obj.get_id() == ShieldOfArrav::PHOENIX_CHEST_OPEN || obj.get_id() == ShieldOfArrav::PHOENIX_CHEST_CLOSED {
            return true;
        } else if obj.get_id() == ShieldOfArrav::BARM_CUPBOARD_OPEN || obj.get_id() == ShieldOfArrav::BARM_CUPBOARD_CLOSED {
            return true;
        } else if obj.get_id() == 67 {
            return true;
        }
        return false;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            match obj.get_id() {
                67 => {
                    let eligible_to_find_shield_of_arrav_book: bool = player.get_quest_stage_questinterface(&self.up()) == 1;
                    if eligible_to_find_shield_of_arrav_book {
                        Functions::say_3(player, &null(), &arr!([s("Aha the shield of Arrav")])).await;
                        Functions::say_3(player, &null(), &arr!([s("That was what I was looking for")])).await;
                        Functions::mes(&arr!([s("You take the book from the bookcase")]));
                        Functions::delay_1(3).await;
                        Functions::give(player, ItemId::BOOK.id(), 1);
                        if !player.get_cache().has_key(&s("read_arrav")) {
                            player.get_cache().store(&s("read_arrav"), Some(true));
                        }
                    } else {
                        player.message(&s("A large collection of books"));
                    }
                }
                ShieldOfArrav::PHOENIX_CHEST_OPEN | ShieldOfArrav::PHOENIX_CHEST_CLOSED => {
                    if command.equals_ignore_case(&s("open")) {
                        Functions::open_generic_object(obj, player, ShieldOfArrav::PHOENIX_CHEST_OPEN, &arr!([s("You open the chest")]));
                    } else if command.equals_ignore_case(&s("close")) {
                        Functions::close_generic_object(obj, player, ShieldOfArrav::PHOENIX_CHEST_CLOSED, &arr!([s("You close the chest")]));
                    } else {
                        if player.get_bank().contains(&Item::new(ItemId::BROKEN_SHIELD_ARRAV_1.id())) || player.get_carried_items().get_inventory().contains(&Item::new(ItemId::BROKEN_SHIELD_ARRAV_1.id())) {
                            Functions::mes(&arr!([s("You search the chest")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("The chest is empty")]));
                            Functions::delay_1(3).await;
                            return;
                        } else if ShieldOfArrav::is_phoenix_gang(player) {
                            Functions::mes(&arr!([s("You search the chest")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("You find half a shield which you take")]));
                            Functions::delay_1(3).await;
                            Functions::give(player, ItemId::BROKEN_SHIELD_ARRAV_1.id(), 1);
                        } else {
                            Functions::mes(&arr!([s("You search the chest")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("The chest is empty")]));
                            Functions::delay_1(3).await;
                        }
                    }
                }
                ShieldOfArrav::BARM_CUPBOARD_OPEN | ShieldOfArrav::BARM_CUPBOARD_CLOSED => {
                    if command.equals_ignore_case(&s("open")) {
                        Functions::open_cupboard(obj, player, ShieldOfArrav::BARM_CUPBOARD_OPEN);
                    } else if command.equals_ignore_case(&s("close")) {
                        Functions::close_cupboard(obj, player, ShieldOfArrav::BARM_CUPBOARD_CLOSED);
                    } else {
                        if player.get_bank().contains(&Item::new(ItemId::BROKEN_SHIELD_ARRAV_2.id())) || player.get_carried_items().get_inventory().contains(&Item::new(ItemId::BROKEN_SHIELD_ARRAV_2.id())) {
                            Functions::mes(&arr!([s("You search the cupboard")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("The cupboard is empty")]));
                            Functions::delay_1(3).await;
                            return;
                        } else if ShieldOfArrav::is_black_arm_gang(player) {
                            Functions::mes(&arr!([s("You search the cupboard")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("You find half a shield which you take")]));
                            Functions::delay_1(3).await;
                            Functions::give(player, ItemId::BROKEN_SHIELD_ARRAV_2.id(), 1);
                        } else {
                            Functions::mes(&arr!([s("You search the cupboard")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("The cupboard is empty")]));
                            Functions::delay_1(3).await;
                        }
                    }
                }
                _ => {}
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            match NpcId::get_by_id(Some(n.get_id())).checked() {
                NpcId::KATRINE => {
                    self.katrine_dialogue(player, n, -1).await;
                }
                _ => {
                }
            }
        })
    }
    pub fn katrine_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if c_id == -1 {
                let mut choice: i32 = 0;
                let stage: i32 = player.get_quest_stage_questinterface(&self.up());
                if stage == 4 && ShieldOfArrav::is_black_arm_gang(player) || player.get_cache().has_key(&s("arrav_mission")) && player.get_cache().get_int(&s("arrav_mission")) & 1 == ShieldOfArrav::BLACKARM_MISSION {
                    if Functions::ifheld_3(player, ItemId::PHOENIX_CROSSBOW.id(), 2) {
                        Functions::npcsay(player, n, &arr!([s("Have you got those crossbows for me yet?")])).await;
                        Functions::say_3(player, n, &arr!([s("Yes I have")])).await;
                        player.message(&s("You give the crossbows to katrine"));
                        for i in 0..2 {
                            player.get_carried_items().remove(&Item::new(ItemId::PHOENIX_CROSSBOW.id()));
                        }
                        Functions::npcsay(player, n, &arr!([s("Ok you can join our gang now"), s("Feel free to enter any the rooms of the ganghouse")])).await;
                        player.update_quest_stage_questinterface_int(&self.up(), 5);
                        if !player.get_cache().has_key(&s("arrav_gang")) {
                            player.get_cache().set(&s("arrav_gang"), ShieldOfArrav::BLACK_ARM);
                        }
                        if player.get_cache().has_key(&s("arrav_mission")) {
                            player.get_cache().remove(&s("arrav_mission"));
                        }
                        if player.get_cache().has_key(&s("spoken_tramp")) {
                            player.get_cache().remove(&s("spoken_tramp"));
                        }
                    } else if player.get_carried_items().has_catalog_id_2(ItemId::PHOENIX_CROSSBOW.id(), &Optional::of(&Some(false))) {
                        Functions::npcsay(player, n, &arr!([s("Have you got those crossbows for me yet?")])).await;
                        Functions::say_3(player, n, &arr!([s("I have one")])).await;
                        Functions::npcsay(player, n, &arr!([s("I need two"), s("Come back when you have them")])).await;
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Have you got those crossbows for me yet?")])).await;
                        Functions::say_3(player, n, &arr!([s("No I haven't found them yet")])).await;
                        Functions::npcsay(player, n, &arr!([s("I need two crossbows"), s("Stolen from the phoenix gang weapons stash"), s("which if you head east for a bit"), s("Is a building on the south side of the road")])).await;
                    }
                } else if (player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) >= 5 || player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) < 0) && ShieldOfArrav::is_black_arm_gang(player) {
                    if player.get_quest_stage(ServerConstantsQuests::HEROS_QUEST) > 0 {
                        if !player.get_carried_items().has_catalog_id_2(ItemId::MASTER_THIEF_ARMBAND.id(), &Optional::<Option<bool>>::empty()) && player.get_cache().has_key(&s("armband")) {
                            Functions::say_3(player, n, &arr!([s("I have lost my master thief armband")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well I have a spare"), s("Don't lose it again")])).await;
                            Functions::give(player, ItemId::MASTER_THIEF_ARMBAND.id(), 1);
                            return;
                        }
                        Functions::say_3(player, n, &arr!([s("Hey")])).await;
                        Functions::npcsay(player, n, &arr!([s("Hey")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::CANDLESTICK.id(), &Optional::of(&Some(false))) && player.get_cache().has_key(&s("looted_grip")) && !player.get_cache().has_key(&s("armband")) {
                            let choice3: i32 = Functions::multi_3(player, n, &arr!([s("Who are all those people in there?"), s("I have a candlestick now")])).await;
                            if choice3 == 0 {
                                Functions::npcsay(player, n, &arr!([s("They're just various rogues and thieves")])).await;
                                Functions::say_3(player, n, &arr!([s("They don't say a lot")])).await;
                                Functions::npcsay(player, n, &arr!([s("Nope")])).await;
                            } else if choice3 == 1 {
                                Functions::npcsay(player, n, &arr!([s("Wow is it really it?")])).await;
                                player.message(&s("Katrine takes hold of the candlestick and examines it"));
                                player.get_carried_items().remove(&Item::new(ItemId::CANDLESTICK.id()));
                                Functions::npcsay(player, n, &arr!([s("This really is a fine bit of thievery"), s("Thieves have been trying to get hold of this 1 for a while"), s("You wanted to be ranked as master thief didn't you?"), s("Well I guess this just about ranks as good enough")])).await;
                                player.message(&s("Katrine gives you a master thief armband"));
                                Functions::give(player, ItemId::MASTER_THIEF_ARMBAND.id(), 1);
                                player.get_cache().store(&s("armband"), Some(true));
                            }
                            return;
                        }
                        let choice2: i32 = Functions::multi_4(player, n, false, &arr!([s("Who are all those people in there?"), s("Is there anyway I can get the rank of master thief?")])).await;
                        if choice2 == 0 {
                            Functions::say_3(player, n, &arr!([s("Who are all those people in there?")])).await;
                            Functions::npcsay(player, n, &arr!([s("They're just various rogues and thieves")])).await;
                            Functions::say_3(player, n, &arr!([s("They don't say a lot")])).await;
                            Functions::npcsay(player, n, &arr!([s("Nope")])).await;
                        } else if choice2 == 1 {
                            Functions::say_3(player, n, &arr!([s("Is there any way I can get the rank of master thief?")])).await;
                            Functions::npcsay(player, n, &arr!([s("Master thief? We are the ambitious one aren't we?"), s("Well you're going to have do something pretty amazing")])).await;
                            Functions::say_3(player, n, &arr!([s("Anything you can suggest?")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well some of the most coveted prizes in thiefdom right now"), s("Are in the  pirate town of Brimhaven on Karamja"), s("The pirate leader Scarface Pete"), s("Has a pair of extremely rare valuable candlesticks"), s("His security is very good"), s("We of course have gang members in a town like Brimhaven"), s("They may be able to help you"), s("visit our hideout in the alleyway on palm street"), s("To get in you will need to tell them the word four leafed clover")])).await;
                            if !player.get_cache().has_key(&s("blackarm_mission")) {
                                player.get_cache().store(&s("blackarm_mission"), Some(true));
                            }
                        }
                    } else {
                        Functions::say_3(player, n, &arr!([s("Hey")])).await;
                        Functions::npcsay(player, n, &arr!([s("Hey")])).await;
                        let choice1: i32 = Functions::multi_3(player, n, &arr!([s("Who are all those people in there?"), s("Teach me to be a top class criminal")])).await;
                        if choice1 == 0 {
                            Functions::npcsay(player, n, &arr!([s("They're just various rogues and thieves")])).await;
                            Functions::say_3(player, n, &arr!([s("They don't say a lot")])).await;
                            Functions::npcsay(player, n, &arr!([s("Nope")])).await;
                        } else if choice1 == 1 {
                            Functions::npcsay(player, n, &arr!([s("Teach yourself")])).await;
                        }
                    }
                } else if stage == 0 {
                    Functions::say_3(player, n, &arr!([s("What is this place?")])).await;
                    Functions::npcsay(player, n, &arr!([s("It's a private business"), s("Can I help you at all?")])).await;
                    choice = Functions::multi_3(player, n, &arr!([s("What sort of business?"), s("I'm looking for fame and riches")])).await;
                    if choice == 0 {
                        Functions::npcsay(player, n, &arr!([s("A small family business"), s("We give financial advice to other companies")])).await;
                    } else if choice == 1 {
                        Functions::npcsay(player, n, &arr!([s("And you expect to find it up the backstreets of Varrock?")])).await;
                    }
                } else if stage >= 1 && stage <= 3 {
                    Functions::say_3(player, n, &arr!([s("What is this place?")])).await;
                    Functions::npcsay(player, n, &arr!([s("It's a private business"), s("Can I help you at all?")])).await;
                    if player.get_cache().has_key(&s("spoken_tramp")) {
                        choice = Functions::multi_3(player, n, &arr!([s("I've heard you're the blackarm gang"), s("What sort of business?"), s("I'm looking for fame and riches")])).await;
                    } else {
                        choice = Functions::multi_3(player, n, &arr!([s("What sort of business?"), s("I'm looking for fame and riches")])).await;
                        if choice >= 0 {
                            choice += 1;
                        }
                    }
                    if choice == 0 {
                        self.katrine_dialogue(player, n, ShieldOfArravKatrine::BLACKARM).await;
                    } else if choice == 1 {
                        Functions::npcsay(player, n, &arr!([s("A small family business"), s("We give financial advice to other companies")])).await;
                    } else if choice == 2 {
                        Functions::npcsay(player, n, &arr!([s("And you expect to find it up the backstreets of Varrock?")])).await;
                    }
                } else {
                    Functions::npcsay(player, n, &arr!([s("You've got some guts coming here"), s("Phoenix guy")])).await;
                    player.message(&s("Katrine Spits"));
                    Functions::npcsay(player, n, &arr!([s("Now go away"), s("Or I'll make sure you 'aven't got those guts anymore")])).await;
                }
                return;
            }
            match c_id {
                ShieldOfArravKatrine::BLACKARM => {
                    Functions::npcsay(player, n, &arr!([s("Who told you that?")])).await;
                    let choice: i32 = Functions::multi_4(player, n, false, &arr!([s("I'd rather not reveal my sources"), s("It was the tramp outside"), s("Everyone knows - its no great secret")])).await;
                    if choice == 0 {
                        Functions::say_3(player, n, &arr!([s("I'd rather not reveal my sources")])).await;
                        Functions::npcsay(player, n, &arr!([s("Yes, I can understand that"), s("So what do you want with us?")])).await;
                    } else if choice == 1 {
                        Functions::say_3(player, n, &arr!([s("It was the tramp outside")])).await;
                        Functions::npcsay(player, n, &arr!([s("Is that guy still out there?"), s("He's getting to be a nuisance"), s("Remind me to send someone to kill him"), s("So now you've found us"), s("What do you want?")])).await;
                    } else if choice == 2 {
                        Functions::say_3(player, n, &arr!([s("Everyone knows"), s("It's no great secret")])).await;
                        Functions::npcsay(player, n, &arr!([s("I thought we were safe back here")])).await;
                        Functions::say_3(player, n, &arr!([s("Oh no, not at all"), s("It's so obvious"), s("Even the town guard have caught on")])).await;
                        Functions::npcsay(player, n, &arr!([s("Wow we must be obvious"), s("I guess they'll be expecting bribes again soon in that case"), s("Thanks for the information"), s("Is there anything else you want to tell me?")])).await;
                    }
                    let choice1: i32 = Functions::multi_4(player, n, false, &arr!([s("I want to become a member of your gang"), s("I want some hints for becoming a thief"), s("I'm looking for the door out of here")])).await;
                    if choice1 == 0 {
                        Functions::say_3(player, n, &arr!([s("I want to become a member of your gang")])).await;
                        self.katrine_dialogue(player, n, ShieldOfArravKatrine::MEMBER).await;
                    } else if choice1 == 1 {
                        Functions::say_3(player, n, &arr!([s("I want some hints for becomming a thief")])).await;
                        Functions::npcsay(player, n, &arr!([s("Well I'm sorry luv"), s("I'm not giving away any of my secrets"), s("Not to none black arm members anyway")])).await;
                    } else if choice1 == 2 {
                        Functions::say_3(player, n, &arr!([s("I'm looking for the door out of here")])).await;
                        player.message(&s("Katrine groans"));
                        Functions::npcsay(player, n, &arr!([s("Try the one you just came in")])).await;
                    }
                }
                ShieldOfArravKatrine::MEMBER => {
                    Functions::npcsay(player, n, &arr!([s("How unusual"), s("Normally we recruit for our gang"), s("By watching local thugs and thieves in action"), s("People don't normally waltz in here"), s("Saying 'hello can I play' "), s("How can I be sure you can be trusted?")])).await;
                    let choice11: i32 = Functions::multi_3(player, n, &arr!([s("Well you can give me a try, can't you?"), s("Well people tell me I have an honest face")])).await;
                    if choice11 == 0 {
                        Functions::npcsay(player, n, &arr!([s("I'm not so sure.")])).await;
                    } else if choice11 == 1 {
                        Functions::npcsay(player, n, &arr!([s("How unusual someone honest wanting to join a gang of thieves"), s("Excuse me if i remain unconvinced")])).await;
                    }
                    self.katrine_dialogue(player, n, ShieldOfArravKatrine::GIVETRY).await;
                }
                ShieldOfArravKatrine::GIVETRY => {
                    Functions::npcsay(player, n, &arr!([s("I think I may have a solution actually"), s("Our rival gang - the phoenix gang"), s("Has a weapons stash a little east of here"), s("We're fresh out of crossbows"), s("So if you could steal a couple of crossbows for us"), s("It would be very much appreciated"), s("Then I'll be happy to call you a black arm")])).await;
                    let choice3: i32 = Functions::multi_4(player, n, false, &arr!([s("Ok no problem"), s("Sounds a little tricky got anything easier?")])).await;
                    if choice3 == 0 {
                        Functions::say_3(player, n, &arr!([s("Ok no problem")])).await;
                        if player.get_cache().has_key(&s("arrav_mission")) && player.get_cache().get_int(&s("arrav_mission")) & 1 != ShieldOfArrav::BLACKARM_MISSION {
                            player.get_cache().set(&s("arrav_mission"), ShieldOfArrav::ANY_MISSION);
                        } else if !player.get_cache().has_key(&s("arrav_mission")) {
                            player.get_cache().set(&s("arrav_mission"), ShieldOfArrav::BLACKARM_MISSION);
                        }
                    } else if choice3 == 1 {
                        Functions::say_3(player, n, &arr!([s("Sounds a little tricky"), s("Got anything easier?")])).await;
                        Functions::npcsay(player, n, &arr!([s("If you're not up to a little bit of danger"), s("I don't think you've got anything to offer our gang")])).await;
                    }
                }
                _ => {}
            }
        })
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return item.get_catalog_id() == ItemId::BOOK.id();
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            match ItemId::get_by_id(Some(item.get_catalog_id())).checked() {
                ItemId::BOOK => {
                    Functions::mes(&arr!([s("The shield of Arrav")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("By A.R.Wright")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Arrav is probably the best known hero of the 4th age.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("One surviving artifact from the 4th age is a fabulous shield.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("This shield is believed to have once belonged to Arrav")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("And is now indeed known as the shield of Arrav.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("For 150 years it was the prize piece in the royal museum of Varrock.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("However in the year 143 of the 5th age")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("A gang of thieves called the phoenix gang broke into the museum")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("And stole the shield.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("King Roald the VII put a 1200 gold reward on the return on the shield.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("The thieves who stole the shield")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Have now become the most powerful crime gang in Varrock.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("The reward for the return of the shield still stands.")]));
                    Functions::delay_1(3).await;
                }
                _ => {
                }
            }
        })
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::JONNY_THE_BEARD.id() {
                if player.get_cache().has_key(&s("arrav_mission")) && player.get_cache().get_int(&s("arrav_mission")) & 2 == ShieldOfArrav::PHOENIX_MISSION {
                    player.get_cache().set(&s("arrav_gang"), ShieldOfArrav::PHOENIX_GANG);
                    player.update_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV, 4);
                    player.get_cache().remove(&s("arrav_mission"));
                    player.get_cache().remove(&s("spoken_tramp"));
                }
            }
        })
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 21 && obj.get_y() == 533 {
                if ShieldOfArrav::is_black_arm_gang(player) && !(player.get_quest_stage_questinterface(&self.up()) >= 0 && player.get_quest_stage_questinterface(&self.up()) < 5) {
                    player.message(&s("You hear the door being unbarred"));
                    player.message(&s("You go through the door"));
                    if player.get_y() >= 533 {
                        Functions::do_door(obj, player);
                        player.teleport_3(148, 532, false);
                    } else {
                        Functions::do_door(obj, player);
                        player.teleport_3(148, 533, false);
                    }
                } else {
                    player.message(&s("The door won't open"));
                }
            } else if obj.get_id() == 19 && obj.get_y() == 3370 {
                let man: Npc = Functions::ifnearvisnpc(player, NpcId::STRAVEN.id(), 20);
                if ShieldOfArrav::is_phoenix_gang(player) {
                    if player.get_quest_stage_questinterface(&self.up()) >= 0 && player.get_quest_stage_questinterface(&self.up()) < 5 {
                        if !man.is_null() {
                            ManPhoenix::indirect_talk_to_straven(player, &man).await;
                        }
                    } else {
                        player.message(&s("The door is opened for you"));
                        player.message(&s("You go through the door"));
                        if player.get_y() <= 3369 {
                            Functions::do_door(obj, player);
                            player.teleport_3(player.get_x(), player.get_y() + 1, false);
                        } else {
                            Functions::do_door(obj, player);
                            player.teleport_3(player.get_x(), player.get_y() - 1, false);
                        }
                    }
                } else if ShieldOfArrav::is_black_arm_gang(player) {
                    if !man.is_null() {
                        Functions::npcsay(player, &man, &arr!([s("hey get away from there"), s("Black arm dog")])).await;
                        man.set_chasing(player);
                    }
                } else {
                    if !man.is_null() {
                        ManPhoenix::indirect_talk_to_straven(player, &man).await;
                    }
                }
            } else if obj.get_id() == 20 && obj.get_y() == 532 {
                player.message(&s("The door is locked"));
                if player.get_carried_items().has_catalog_id(ItemId::PHOENIX_GANG_WEAPON_KEY.id()) {
                    player.message(&s("You need to use your key to open it"));
                    return;
                }
            }
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        if obj.get_id() == 19 && obj.get_y() == 3370 {
            return true;
        }
        if obj.get_id() == 21 && obj.get_y() == 533 {
            return true;
        }
        if obj.get_id() == 20 && obj.get_y() == 532 {
            return true;
        }
        return false;
    }
    pub fn block_use_bound(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return item.get_catalog_id() == ItemId::PHOENIX_GANG_WEAPON_KEY.id() && obj.get_id() == 20 && obj.get_y() == 532 || item.get_catalog_id() == ItemId::PHOENIX_GANG_KEY.id() && obj.get_id() == 19 && obj.get_y() == 3370;
    }
    pub fn on_use_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::PHOENIX_GANG_WEAPON_KEY.id() && obj.get_id() == 20 && obj.get_y() == 532 {
                Functions::thinkbubble(item);
                Functions::mes(&arr!([s("You unlock the door")]));
                Functions::delay_1(3).await;
                Functions::do_door(obj, player);
                Functions::mes(&arr!([s("You go through the door")]));
                Functions::delay_1(3).await;
            } else if item.get_catalog_id() == ItemId::PHOENIX_GANG_KEY.id() && obj.get_id() == 19 && obj.get_y() == 3370 {
                Functions::mes(&arr!([s("This door has been replaced")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("It no longer has a keyhole")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("If you are a member of the Pheonix Gang it should open for you anyway")]));
            }
        })
    }
    pub fn block_kill_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::JONNY_THE_BEARD.id();
    }
}

class! {
    pub ShieldOfArravKatrine(ShieldOfArravKatrineFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.ShieldOfArrav$Katrine" [] {
        outer: ShieldOfArrav,
    }
    methods {
    }
}

impl ShieldOfArravKatrine {
    pub const GIVETRY: i32 = 4;
    pub const MEMBER: i32 = 3;
    pub const BLACKARM: i32 = 0;
    pub fn new(outer: &ShieldOfArrav) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
