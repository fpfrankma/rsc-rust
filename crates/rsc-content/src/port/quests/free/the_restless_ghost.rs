// Translated from com.openrsc.server.plugins.authentic.quests.free.TheRestlessGhost by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub TheRestlessGhost(TheRestlessGhostFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.TheRestlessGhost" [QuestInterface, TakeObjTrigger, TalkNpcTrigger, OpLocTrigger, UseLocTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| TheRestlessGhost::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| TheRestlessGhost::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| TheRestlessGhost::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| TheRestlessGhost::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| TheRestlessGhost::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| TheRestlessGhost::of(this).on_talk_npc(player, n);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| TheRestlessGhost::of(this).on_op_loc(player, obj, command);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| TheRestlessGhost::of(this).on_use_loc(player, obj, item);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| TheRestlessGhost::of(this).block_talk_npc(player, n);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| TheRestlessGhost::of(this).block_use_loc(player, obj, item);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| TheRestlessGhost::of(this).block_op_loc(player, obj, command);
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, i| TheRestlessGhost::of(this).block_take_obj(player, i);
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, i| TheRestlessGhost::of(this).on_take_obj(player, i);
    }
}

impl TheRestlessGhost {
    pub const GHOST_COFFIN_OPEN: i32 = 40;
    pub const GHOST_COFFIN_CLOSED: i32 = 39;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::THE_RESTLESS_GHOST;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("The restless ghost");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::THE_RESTLESS_GHOST().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("You have completed the restless ghost quest"));
            let reward: QuestReward = Quest::THE_RESTLESS_GHOST().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
        })
    }
    pub fn ghost_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::GHOST_RESTLESS.id() {
                if player.get_quest_stage_questinterface(&self.up()) == -1 {
                    player.message(&s("The ghost doesn't appear interested in talking"));
                    return;
                }
                if c_id == -1 {
                    if player.get_quest_stage_questinterface(&self.up()) == 3 {
                        Functions::say_3(player, n, &arr!([s("Hello ghost, how are you?")])).await;
                        Functions::npcsay(player, n, &arr!([s("How are you doing finding my skull?")])).await;
                        if !player.get_carried_items().has_catalog_id_2(ItemId::QUEST_SKULL.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("Sorry, I can't find it at the moment")])).await;
                            Functions::npcsay(player, n, &arr!([s("Ah well keep on looking"), s("I'm pretty sure it's somewhere in the tower south west from here"), s("There's a lot of levels to the tower, though"), s("I suppose it might take a little while to find")])).await;
                            player.get_cache().remove(&s("tried_grab_skull"));
                        } else {
                            Functions::say_3(player, n, &arr!([s("I have found it")])).await;
                            Functions::npcsay(player, n, &arr!([s("Hurrah now I can stop being a ghost"), s("You just need to put it in my coffin over there"), s("And I will be free")])).await;
                        }
                        return;
                    }
                    if player.get_quest_stage_questinterface(&self.up()) == 0 || !player.get_carried_items().get_equipment().has_equipped(ItemId::AMULET_OF_GHOSTSPEAK.id()) {
                        Functions::say_3(player, n, &arr!([s("Hello ghost, how are you?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Wooo wooo wooooo")])).await;
                        let choice: i32 = Functions::multi_3(player, n, &arr!([s("Sorry I don't speak ghost"), s("Ooh that's interesting"), s("Any hints where I can find some treasure?")])).await;
                        if choice == 0 {
                            self.ghost_dialogue(player, n, TheRestlessGhostGhost::DONTSPEAK).await;
                        } else if choice == 1 {
                            Functions::npcsay(player, n, &arr!([s("Woo wooo"), s("Woooooooooooooooooo")])).await;
                            let choice2: i32 = Functions::multi_3(player, n, &arr!([s("Did he really?"), s("Yeah that's what I thought")])).await;
                            if choice2 == 0 {
                                Functions::npcsay(player, n, &arr!([s("Woo")])).await;
                                let choice3: i32 = Functions::multi_3(player, n, &arr!([s("My brother had exactly the same problem"), s("Goodbye. Thanks for the chat")])).await;
                                if choice3 == 0 {
                                    Functions::npcsay(player, n, &arr!([s("Woo Wooooo"), s("Wooooo Woo woo woo")])).await;
                                    let choice4: i32 = Functions::multi_3(player, n, &arr!([s("Goodbye. Thanks for the chat"), s("You'll have to give me the recipe some time")])).await;
                                    if choice4 == 0 {
                                        self.ghost_dialogue(player, n, TheRestlessGhostGhost::GOODBYE).await;
                                    } else if choice4 == 1 {
                                        Functions::npcsay(player, n, &arr!([s("Wooooooo woo woooooooo")])).await;
                                        let choice6: i32 = Functions::multi_3(player, n, &arr!([s("Goodbye. Thanks for the chat"), s("Hmm I'm not sure about that")])).await;
                                        if choice6 == 0 {
                                            self.ghost_dialogue(player, n, TheRestlessGhostGhost::GOODBYE).await;
                                        } else if choice6 == 1 {
                                            self.ghost_dialogue(player, n, TheRestlessGhostGhost::NOTSURE).await;
                                        }
                                    }
                                } else if choice3 == 1 {
                                    Functions::npcsay(player, n, &arr!([s("Wooo wooo"), s("Wooo woooooooooooooooo")])).await;
                                    let choice7: i32 = Functions::multi_3(player, n, &arr!([s("Goodbye. Thanks for the chat"), s("Hmm I'm not sure about that")])).await;
                                    if choice7 == 0 {
                                        self.ghost_dialogue(player, n, TheRestlessGhostGhost::GOODBYE).await;
                                    } else if choice7 == 1 {
                                        self.ghost_dialogue(player, n, TheRestlessGhostGhost::NOTSURE).await;
                                    }
                                }
                            } else if choice2 == 1 {
                                Functions::npcsay(player, n, &arr!([s("Wooo woooooooooooooo")])).await;
                                let choice5: i32 = Functions::multi_3(player, n, &arr!([s("Goodbye. Thanks for the chat"), s("Hmm I'm not sure about that")])).await;
                                if choice5 == 0 {
                                    self.ghost_dialogue(player, n, TheRestlessGhostGhost::GOODBYE).await;
                                } else if choice5 == 1 {
                                    self.ghost_dialogue(player, n, TheRestlessGhostGhost::NOTSURE).await;
                                }
                            }
                        } else if choice == 2 {
                            Functions::npcsay(player, n, &arr!([s("Wooooooo woo!")])).await;
                            let choice8: i32 = Functions::multi_4(player, n, false, &arr!([s("Sorry I don't speak ghost"), s("Thank you. You've been very helpful")])).await;
                            if choice8 == 0 {
                                Functions::say_3(player, n, &arr!([s("Sorry I don't speak ghost")])).await;
                                self.ghost_dialogue(player, n, TheRestlessGhostGhost::DONTSPEAK).await;
                            } else if choice8 == 1 {
                                Functions::say_3(player, n, &arr!([s("Thank you. You've been very helpfull")])).await;
                                Functions::npcsay(player, n, &arr!([s("Wooooooo")])).await;
                            }
                        }
                    } else {
                        Functions::say_3(player, n, &arr!([s("Hello ghost, how are you?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Not very good actually")])).await;
                        Functions::say_3(player, n, &arr!([s("What's the problem then?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Did you just understand what I said?")])).await;
                        let choice: i32 = Functions::multi_4(player, n, false, &arr!([s("Yep, now tell me what the problem is"), s("No, you sound like you're speaking nonsense to me"), s("Wow, this amulet works")])).await;
                        if choice == 0 {
                            Functions::say_3(player, n, &arr!([s("Yep, now tell me what the problem is")])).await;
                            Functions::npcsay(player, n, &arr!([s("Wow this is incredible, I didn't expect any one to understand me again")])).await;
                            Functions::say_3(player, n, &arr!([s("Yes, yes I can understand you"), s("But have you any idea why you're doomed to be a ghost?")])).await;
                            Functions::npcsay(player, n, &arr!([s("I'm not sure")])).await;
                            Functions::say_3(player, n, &arr!([s("I've been told a certain task may need to be completed"), s("So you can rest in peace")])).await;
                            Functions::npcsay(player, n, &arr!([s("I should think it is probably because "), s("A warlock has come along and stolen my skull"), s("If you look inside my coffin there"), s("you'll find my corpse without a head on it")])).await;
                            Functions::say_3(player, n, &arr!([s("Do you know where this warlock might be now?")])).await;
                            Functions::npcsay(player, n, &arr!([s("I think it was one of the warlocks who lives in the big tower"), s("In the sea southwest from here")])).await;
                            Functions::say_3(player, n, &arr!([s("Ok I will try and get the skull back for you, so you can rest in peace.")])).await;
                            Functions::npcsay(player, n, &arr!([s("Ooh thank you. That would be such a great relief"), s("It is so dull being a ghost")])).await;
                            player.update_quest_stage(ServerConstantsQuests::THE_RESTLESS_GHOST, 3);
                        } else if choice == 1 {
                            Functions::say_3(player, n, &arr!([s("No")])).await;
                            Functions::npcsay(player, n, &arr!([s("Oh that's a pity. You got my hopes up there")])).await;
                            Functions::say_3(player, n, &arr!([s("Yeah, it is pity. Sorry")])).await;
                            Functions::npcsay(player, n, &arr!([s("Hang on a second. You can understand me")])).await;
                            let choice2: i32 = Functions::multi_3(player, n, &arr!([s("No I can't"), s("Yep clever aren't I")])).await;
                            if choice2 == 0 {
                                Functions::npcsay(player, n, &arr!([s("I don't know, the first person I can speak to in ages is a moron")])).await;
                            } else if choice2 == 1 {
                                Functions::npcsay(player, n, &arr!([s("I'm impressed"), s("You must be very powerfull"), s("I don't suppose you can stop me being a ghost?")])).await;
                                let choice3: i32 = Functions::multi_4(player, n, false, &arr!([s("Yes, Ok. Do you know why you're a ghost?"), s("No, you're scary")])).await;
                                if choice3 == 0 {
                                    Functions::say_3(player, n, &arr!([s("Yes, Ok do you know why you're a ghost?")])).await;
                                    self.ghost_dialogue(player, n, TheRestlessGhostGhost::WHY).await;
                                } else if choice3 == 1 {
                                    Functions::say_3(player, n, &arr!([s("No, you're scary")])).await;
                                    self.ghost_dialogue(player, n, TheRestlessGhostGhost::SCARY).await;
                                }
                            }
                        } else if choice == 2 {
                            Functions::say_3(player, n, &arr!([s("Wow, this amulet works")])).await;
                            Functions::npcsay(player, n, &arr!([s("Oh its your amulet that's doing it. I did wonder"), s("I don't suppose you can help me? I don't like being a ghost")])).await;
                            let choice3: i32 = Functions::multi_4(player, n, false, &arr!([s("Yes, Ok. Do you know why you're a ghost?"), s("No, you're scary")])).await;
                            if choice3 == 0 {
                                Functions::say_3(player, n, &arr!([s("Yes, Ok do you know why you're a ghost?")])).await;
                                self.ghost_dialogue(player, n, TheRestlessGhostGhost::WHY).await;
                            } else if choice3 == 1 {
                                Functions::say_3(player, n, &arr!([s("No, you're scary")])).await;
                                self.ghost_dialogue(player, n, TheRestlessGhostGhost::SCARY).await;
                            }
                        }
                    }
                    return;
                }
                match c_id {
                    TheRestlessGhostGhost::DONTSPEAK => {
                        Functions::npcsay(player, n, &arr!([s("Woo woo?")])).await;
                        Functions::say_3(player, n, &arr!([s("Nope still don't understand you")])).await;
                        Functions::npcsay(player, n, &arr!([s("Woooooooo")])).await;
                        Functions::say_3(player, n, &arr!([s("Never mind")])).await;
                    }
                    TheRestlessGhostGhost::GOODBYE => {
                        Functions::npcsay(player, n, &arr!([s("Wooo wooo")])).await;
                    }
                    TheRestlessGhostGhost::NOTSURE => {
                        Functions::npcsay(player, n, &arr!([s("Wooo woo")])).await;
                        Functions::say_3(player, n, &arr!([s("Well if you insist")])).await;
                        Functions::npcsay(player, n, &arr!([s("Wooooooooo")])).await;
                        Functions::say_3(player, n, &arr!([s("Ah well, better be off now")])).await;
                        Functions::npcsay(player, n, &arr!([s("Woo")])).await;
                        Functions::say_3(player, n, &arr!([s("Bye")])).await;
                    }
                    TheRestlessGhostGhost::WHY => {
                        Functions::npcsay(player, n, &arr!([s("No, I just know I can't do anything much like this")])).await;
                        Functions::say_3(player, n, &arr!([s("I've been told a certain task may need to be completed"), s("So you can rest in peace")])).await;
                        Functions::npcsay(player, n, &arr!([s("I should think it is probably because "), s("a warlock has come along and stolen my skull"), s("If you look inside my coffin there"), s("you'll find my corpse without a head on it")])).await;
                        Functions::say_3(player, n, &arr!([s("Do you know where this warlock might be now?")])).await;
                        Functions::npcsay(player, n, &arr!([s("I think it was one of the warlocks who lives in the big tower"), s("In the sea southwest from here")])).await;
                        Functions::say_3(player, n, &arr!([s("Ok I will try and get the skull back for you, so you can rest in peace.")])).await;
                        Functions::npcsay(player, n, &arr!([s("Ooh thank you. That would be such a great relief"), s("It is so dull being a ghost")])).await;
                        player.update_quest_stage(ServerConstantsQuests::THE_RESTLESS_GHOST, 3);
                    }
                    TheRestlessGhostGhost::SCARY => {
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::GHOST_RESTLESS.id() {
                self.ghost_dialogue(player, n, -1).await;
            }
        })
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == TheRestlessGhost::GHOST_COFFIN_OPEN || obj.get_id() == TheRestlessGhost::GHOST_COFFIN_CLOSED {
                if command.equals_ignore_case(&s("open")) {
                    Functions::open_generic_object(obj, player, TheRestlessGhost::GHOST_COFFIN_OPEN, &arr!([s("You open the coffin")]));
                } else if command.equals_ignore_case(&s("close")) {
                    Functions::close_generic_object(obj, player, TheRestlessGhost::GHOST_COFFIN_CLOSED, &arr!([s("You close the coffin")]));
                } else {
                    if player.get_quest_stage_questinterface(&self.up()) > 0 {
                        player.message(&s("There's a skeleton without a skull in here"));
                    } else if player.get_quest_stage_questinterface(&self.up()) == -1 {
                        player.message(&s("Theres a nice and complete skeleton in here!"));
                    } else {
                        player.message(&s("You search the coffin and find some human remains"));
                    }
                }
            }
        })
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == TheRestlessGhost::GHOST_COFFIN_OPEN && player.get_quest_stage_questinterface(&self.up()) == 3 && item.get_catalog_id() == ItemId::QUEST_SKULL.id() {
                Functions::mes(&arr!([s("You put the skull in the coffin")]));
                Functions::delay_1(3).await;
                player.get_carried_items().remove(&Item::new(ItemId::QUEST_SKULL.id()));
                player.get_cache().remove(&s("tried_grab_skull"));
                let npc: Npc = Functions::ifnearvisnpc(player, NpcId::GHOST_RESTLESS.id(), 8);
                if !npc.is_null() {
                    npc.remove();
                }
                Functions::mes(&arr!([s("The ghost has vanished")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("You think you hear a faint voice in the air")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Thank you")]));
                Functions::delay_1(3).await;
                player.send_quest_complete(ServerConstantsQuests::THE_RESTLESS_GHOST).await;
                return;
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::GHOST_RESTLESS.id();
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return item.get_catalog_id() == ItemId::QUEST_SKULL.id() && obj.get_id() == TheRestlessGhost::GHOST_COFFIN_OPEN;
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == TheRestlessGhost::GHOST_COFFIN_OPEN || obj.get_id() == TheRestlessGhost::GHOST_COFFIN_CLOSED;
    }
    pub fn block_take_obj(&self, player: &Player, i: &GroundItem) -> bool {
        return i.get_id() == ItemId::QUEST_SKULL.id();
    }
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, i: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            if i.get_id() == ItemId::QUEST_SKULL.id() {
                if i.get_x() == 218 && i.get_y() == 3521 {
                    if player.get_quest_stage(ServerConstantsQuests::THE_RESTLESS_GHOST) != 3 {
                        Functions::say_3(player, &null(), &arr!([s("That skull is scary"), s("I've got no reason to take it"), s("I think I'll leave it alone")])).await;
                        return;
                    } else if !player.get_cache().has_key(&s("tried_grab_skull")) {
                        player.get_cache().store(&s("tried_grab_skull"), Some(true));
                        player.get_world().unregister_item(i);
                        Functions::give(player, ItemId::QUEST_SKULL.id(), 1);
                        let mut skeleton: Npc = Functions::ifnearvisnpc(player, NpcId::SKELETON_RESTLESS.id(), 10);
                        if skeleton.is_null() {
                            player.message(&s("Out of nowhere a skeleton appears"));
                            skeleton = Functions::addnpc(&player.get_world(), NpcId::SKELETON_RESTLESS.id(), 216, 3520);
                            skeleton.set_should_respawn(false);
                            skeleton.set_chasing(player);
                        } else {
                            skeleton.set_chasing(player);
                        }
                    } else {
                        player.get_world().unregister_item(i);
                        Functions::give(player, ItemId::QUEST_SKULL.id(), 1);
                    }
                } else {
                    Functions::say_3(player, &null(), &arr!([s("That skull is scary"), s("I've got no reason to take it"), s("I think I'll leave it alone")])).await;
                    return;
                }
            }
        })
    }
}

class! {
    pub TheRestlessGhostGhost(TheRestlessGhostGhostFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.TheRestlessGhost$Ghost" [] {
        outer: TheRestlessGhost,
    }
    methods {
    }
}

impl TheRestlessGhostGhost {
    pub const DONTSPEAK: i32 = 0;
    pub const GOODBYE: i32 = 1;
    pub const NOTSURE: i32 = 2;
    pub const WHY: i32 = 3;
    pub const SCARY: i32 = 4;
    pub fn new(outer: &TheRestlessGhost) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
