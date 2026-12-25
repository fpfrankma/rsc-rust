// Translated from com.openrsc.server.plugins.authentic.quests.members.grandtree.GrandTree by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GrandTree(GrandTreeFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.grandtree.GrandTree" [QuestInterface, TalkNpcTrigger, OpLocTrigger, AttackNpcTrigger, KillNpcTrigger, UseLocTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| GrandTree::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| GrandTree::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| GrandTree::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| GrandTree::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| GrandTree::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| GrandTree::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| GrandTree::of(this).on_talk_npc(player, n);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| GrandTree::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| GrandTree::of(this).on_op_loc(player, obj, command);
        ATTACK_NPC_TRIGGER_BLOCK_ATTACK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| GrandTree::of(this).block_attack_npc(player, n);
        ATTACK_NPC_TRIGGER_ON_ATTACK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, affectedmob| GrandTree::of(this).on_attack_npc(player, affectedmob);
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| GrandTree::of(this).block_kill_npc(player, n);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| GrandTree::of(this).on_kill_npc(player, n);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| GrandTree::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| GrandTree::of(this).on_use_loc(player, obj, item);
    }
}

impl GrandTree {
    pub const GLOUGHS_CUPBOARD_OPEN: i32 = 620;
    pub const GLOUGHS_CUPBOARD_CLOSED: i32 = 619;
    pub const GLOUGH_CHEST_OPEN: i32 = 631;
    pub const GLOUGH_CHEST_CLOSED: i32 = 632;
    pub const TREE_LADDER_UP: i32 = 585;
    pub const TREE_LADDER_DOWN: i32 = 586;
    pub const SHIPYARD_GATE: i32 = 624;
    pub const STRONGHOLD_GATE: i32 = 626;
    pub const WATCH_TOWER_UP: i32 = 635;
    pub const WATCH_TOWER_DOWN: i32 = 646;
    pub const WATCH_TOWER_STONE_STAND: i32 = 634;
    pub const ROOT_ONE: i32 = 609;
    pub const ROOT_TWO: i32 = 610;
    pub const ROOT_THREE: i32 = 637;
    pub const PUSH_ROOT: i32 = 638;
    pub const PUSH_ROOT_BACK: i32 = 639;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::GRAND_TREE;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Grand tree (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::GRAND_TREE().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("well done you have completed the grand tree quest"));
            let reward: QuestReward = Quest::GRAND_TREE().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return DataConversions::in_array(&arr!([NpcId::KING_NARNODE_SHAREEN.id(), NpcId::KING_NARNODE_SHAREEN_UNDERGROUND.id(), NpcId::HAZELMERE.id(), NpcId::GLOUGH.id(), NpcId::CHARLIE.id(), NpcId::SHIPYARD_WORKER_WHITE.id(), NpcId::SHIPYARD_WORKER_BLACK.id(), NpcId::SHIPYARD_FOREMAN.id(), NpcId::SHIPYARD_FOREMAN_HUT.id(), NpcId::FEMI.id(), NpcId::FEMI_STRONGHOLD.id(), NpcId::ANITA.id()]), n.get_id());
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let mut n = n.clone();
            if n.get_id() == NpcId::KING_NARNODE_SHAREEN.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::say_3(player, &n, &arr!([s("hello there")])).await;
                        Functions::npcsay(player, &n, &arr!([s("hello traveller, i'm king shareem, welcome"), s("it's nice to see an outsider")])).await;
                        Functions::say_3(player, &n, &arr!([s("it seems to be quite a busy settlement")])).await;
                        Functions::npcsay(player, &n, &arr!([s("for now it is, thankfully")])).await;
                        player.message(&s("King shareem seems troubled"));
                        let option: i32 = Functions::multi_3(player, &n, &arr!([s("you seem worried, what's wrong?"), s("well, i'll be on my way")])).await;
                        if option == 0 {
                            Functions::npcsay(player, &n, &arr!([s("adventurer, can i speak to you in the strictest confidence")])).await;
                            Functions::say_3(player, &n, &arr!([s("of course narnode")])).await;
                            Functions::npcsay(player, &n, &arr!([s("not here, follow me")])).await;
                            player.message(&s("king shareem bends down and places his hands on the stone tile"));
                            Functions::mes(&arr!([s("you here a creak as he turns the tile clockwise")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("the tile slides away, revealing a small tunnel")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("you follow king shareem down")]));
                            Functions::delay_1(3).await;
                            Functions::teleport(player, 703, 3284);
                            n = Functions::ifnearvisnpc(player, NpcId::KING_NARNODE_SHAREEN_UNDERGROUND.id(), 15);
                            if !n.is_null() {
                                Functions::say_3(player, &n, &arr!([s("so what is this place?")])).await;
                                Functions::npcsay(player, &n, &arr!([s("these my friend, are the foundations of the stronghold")])).await;
                                Functions::say_3(player, &n, &arr!([s("they just look like roots")])).await;
                                Functions::npcsay(player, &n, &arr!([s("not any roots traveller"), s("these were conjured in the past age by gnome mages"), s("since then, they have grown into our mighty stronghold")])).await;
                                Functions::say_3(player, &n, &arr!([s("impressive, but what exactly is the problem?")])).await;
                                Functions::npcsay(player, &n, &arr!([s("in the last two months our tree guardians have reported..."), s("...continuing deterioration of the grand trees health"), s("i've never seen this before, it could mean the end for all of us")])).await;
                                Functions::say_3(player, &n, &arr!([s("you mean the tree is ill")])).await;
                                Functions::npcsay(player, &n, &arr!([s("in a magical sense yes"), s("would you be willing to help us discover the cause of this illness")])).await;
                                let op: i32 = Functions::multi_3(player, &n, &arr!([s("i'm sorry i don't want to get involved"), s("i'd be happy to help")])).await;
                                if op == 0 {
                                    Functions::npcsay(player, &n, &arr!([s("i understand traveller"), s("please keep this to yourself")])).await;
                                    Functions::say_3(player, &n, &arr!([s("of course")])).await;
                                    Functions::npcsay(player, &n, &arr!([s("i'll show you the way back up")])).await;
                                    player.message(&s("you follow king shareem up the ladder"));
                                    player.teleport(415, 163);
                                } else if op == 1 {
                                    Functions::npcsay(player, &n, &arr!([s("thank guthix for you arrival"), s("the first task is to find out what's killing my tree")])).await;
                                    Functions::say_3(player, &n, &arr!([s("have you any ideas?")])).await;
                                    Functions::npcsay(player, &n, &arr!([s("my top tree guardian, glough, believes it's human sabotage"), s("i'm not so sure"), s("the only way to really know, is to talk to Hazelmere")])).await;
                                    Functions::say_3(player, &n, &arr!([s("who's hazelmere?")])).await;
                                    Functions::npcsay(player, &n, &arr!([s("a once all powerful mage who created the grand tree"), s("one of the only survivors of the old age"), s("take this bark sample to him, he should be able to help"), s("the mage only talks in the old tongue, you'll need this")])).await;
                                    Functions::say_3(player, &n, &arr!([s("what is it?")])).await;
                                    Functions::npcsay(player, &n, &arr!([s("a translation book, translate carefully, his words may save us all"), s("you'll find his dwellings high upon a towering hill.."), s("..on a island south of the khazard fight arena")])).await;
                                    player.message(&s("king shareem gives you a book and a bark sample"));
                                    Functions::give(player, ItemId::TREE_GNOME_TRANSLATION.id(), 1);
                                    Functions::give(player, ItemId::BARK_SAMPLE.id(), 1);
                                    Functions::npcsay(player, &n, &arr!([s("i'll show you the way back up")])).await;
                                    player.message(&s("you follow king shareem up the ladder"));
                                    Functions::teleport(player, 415, 163);
                                    player.update_quest_stage_questinterface_int(&self.up(), 1);
                                }
                            }
                        } else if option == 1 {
                            Functions::npcsay(player, &n, &arr!([s("ok then, enjoy your stay with us"), s("there's many shops and sights to see")])).await;
                        }
                    }
                    1 => {
                        Functions::say_3(player, &n, &arr!([s("hello king shareem")])).await;
                        Functions::npcsay(player, &n, &arr!([s("traveller, you've returned"), s("any word from hazelmere?")])).await;
                        Functions::say_3(player, &n, &arr!([s("not yet i'm afraid")])).await;
                        if !player.get_carried_items().has_catalog_id_2(ItemId::TREE_GNOME_TRANSLATION.id(), &Optional::of(&Some(false))) || !player.get_carried_items().has_catalog_id_2(ItemId::BARK_SAMPLE.id(), &Optional::of(&Some(false))) {
                            if !player.get_carried_items().has_catalog_id_2(ItemId::BARK_SAMPLE.id(), &Optional::of(&Some(false))) {
                                Functions::say_3(player, &n, &arr!([s("but i've lost the bark sample")])).await;
                                Functions::npcsay(player, &n, &arr!([s("here take another and try to hang on to it")])).await;
                                player.message(&s("king shareem gives you another bark sample"));
                                Functions::give(player, ItemId::BARK_SAMPLE.id(), 1);
                            }
                            if !player.get_carried_items().has_catalog_id_2(ItemId::TREE_GNOME_TRANSLATION.id(), &Optional::of(&Some(false))) {
                                Functions::say_3(player, &n, &arr!([s("but i've lost the book you gave me")])).await;
                                Functions::npcsay(player, &n, &arr!([s("don't worry i have more"), s("here you go")])).await;
                                player.message(&s("king shareem gives you a translation book"));
                                Functions::give(player, ItemId::TREE_GNOME_TRANSLATION.id(), 1);
                            }
                        } else {
                            Functions::npcsay(player, &n, &arr!([s("hazalmere lives on a island just south of the fight arena"), s("give him the sample and translate his reply"), s("i just hope he can help in our hour of need")])).await;
                        }
                    }
                    2 => {
                        Functions::say_3(player, &n, &arr!([s("hello again king shareem")])).await;
                        Functions::npcsay(player, &n, &arr!([s("well hello traveller, did you speak to hazelmere?")])).await;
                        Functions::say_3(player, &n, &arr!([s("yes, i managed to find him")])).await;
                        Functions::npcsay(player, &n, &arr!([s("and do you know what he said?")])).await;
                        let menu: i32 = Functions::multi_3(player, &n, &arr!([s("i think so"), s("no, i need to go back")])).await;
                        if menu == 0 {
                            Functions::npcsay(player, &n, &arr!([s("so what did he say?")])).await;
                            let qmenu: i32 = Functions::multi(player, &arr!([s("hello there traveller"), s("king shareem must be stopped"), s("praise to the great zamorak"), s("have you any bread"), s("none of the above")])).await;
                            if qmenu == 0 {
                                self.question_menu2(player, &n).await;
                            } else if qmenu == 1 {
                                self.question_menu2(player, &n).await;
                            } else if qmenu == 2 {
                                self.question_menu2(player, &n).await;
                            } else if qmenu == 3 {
                                self.question_menu2(player, &n).await;
                            } else if qmenu == 4 {
                                if !player.get_cache().has_key(&s("gt_q1")) {
                                    player.get_cache().store(&s("gt_q1"), Some(true));
                                }
                                self.question_menu2(player, &n).await;
                            }
                        } else if menu == 1 {
                            if !player.get_carried_items().has_catalog_id_2(ItemId::TREE_GNOME_TRANSLATION.id(), &Optional::of(&Some(false))) || !player.get_carried_items().has_catalog_id_2(ItemId::BARK_SAMPLE.id(), &Optional::of(&Some(false))) {
                                if !player.get_carried_items().has_catalog_id_2(ItemId::BARK_SAMPLE.id(), &Optional::of(&Some(false))) {
                                    Functions::say_3(player, &n, &arr!([s("but i've lost the bark sample")])).await;
                                    Functions::npcsay(player, &n, &arr!([s("here take another and try to hang on to it")])).await;
                                    player.message(&s("king shareem gives you another bark sample"));
                                    Functions::give(player, ItemId::BARK_SAMPLE.id(), 1);
                                }
                                if !player.get_carried_items().has_catalog_id_2(ItemId::TREE_GNOME_TRANSLATION.id(), &Optional::of(&Some(false))) {
                                    Functions::say_3(player, &n, &arr!([s("but i've lost the book you gave me")])).await;
                                    Functions::npcsay(player, &n, &arr!([s("don't worry i have more"), s("here you go")])).await;
                                    player.message(&s("king shareem gives you a translation book"));
                                    Functions::give(player, ItemId::TREE_GNOME_TRANSLATION.id(), 1);
                                }
                            }
                            Functions::npcsay(player, &n, &arr!([s("time is of the essence adventurer")])).await;
                        }
                    }
                    3 => {
                        Functions::say_3(player, &n, &arr!([s("hello narnode")])).await;
                        Functions::npcsay(player, &n, &arr!([s("hello traveller, did you speak to glough?")])).await;
                        Functions::say_3(player, &n, &arr!([s("not yet")])).await;
                        Functions::npcsay(player, &n, &arr!([s("ok, he lives just in front of the grand tree"), s("let me know once you've spoken to him")])).await;
                    }
                    4 => {
                        Functions::say_3(player, &n, &arr!([s("hello king shareem"), s("have you any news on the daconia stones?")])).await;
                        Functions::npcsay(player, &n, &arr!([s("it's ok traveller, thank's to glough"), s("he found a human sneaking around..."), s("...with three daconia stones in his satchel")])).await;
                        Functions::say_3(player, &n, &arr!([s("i'm amazed that you retrieved them so easily")])).await;
                        Functions::npcsay(player, &n, &arr!([s("yes, glough must really know what he's doing"), s("the human has been detained until we know who's involved"), s("maybe glough was right, maybe humans are invading")])).await;
                        Functions::say_3(player, &n, &arr!([s("i doubt it, can i speak to the prisoner")])).await;
                        Functions::npcsay(player, &n, &arr!([s("certainly, he's on the top level of the grand tree"), s("be careful up there, it's a long way down")])).await;
                        player.update_quest_stage_questinterface_int(&self.up(), 5);
                    }
                    5 => {
                        Functions::say_3(player, &n, &arr!([s("hi narnode")])).await;
                        Functions::npcsay(player, &n, &arr!([s("hello traveller"), s("if you wish to talk to the prisoner"), s("go to the top tree level"), s("you'll find him there")])).await;
                        Functions::say_3(player, &n, &arr!([s("thanks")])).await;
                    }
                    6 => {
                        Functions::say_3(player, &n, &arr!([s("king shareem")])).await;
                        Functions::npcsay(player, &n, &arr!([s("hello adventurer, so did you speak to the culprit?")])).await;
                        Functions::say_3(player, &n, &arr!([s("yes i did and something's not right")])).await;
                        Functions::npcsay(player, &n, &arr!([s("what do you mean?")])).await;
                        Functions::say_3(player, &n, &arr!([s("the prisoner claims he was paid by glough to get the stones")])).await;
                        Functions::npcsay(player, &n, &arr!([s("that's an absurd story, he's just trying to save himself"), s("since glough's wife died he has been a little strange"), s("but he would never wrongly imprison someone"), s("now the culprit's locked up we can all relax"), s("it's sad but i think glough was right"), s("humans are planning to invade and wipe us tree gnomes out")])).await;
                        Functions::say_3(player, &n, &arr!([s("but why?")])).await;
                        Functions::npcsay(player, &n, &arr!([s("who knows? but you may have to leave soon adventurer"), s("i trust you, but the local gnomes are getting paranoid")])).await;
                        Functions::say_3(player, &n, &arr!([s("that's a shame")])).await;
                        Functions::npcsay(player, &n, &arr!([s("hopefully i can keep my people calm, we'll see")])).await;
                    }
                    7 => {
                        Functions::say_3(player, &n, &arr!([s("king shareem, i'm concerned about glough")])).await;
                        Functions::npcsay(player, &n, &arr!([s("why, don't worry yourself about him"), s("now the culprit has been caught..."), s("..i'm sure glough's resentment of humans will die away")])).await;
                        Functions::say_3(player, &n, &arr!([s("i'm not so sure")])).await;
                        Functions::npcsay(player, &n, &arr!([s("he just has an active imagination"), s("if your really concerned, speak to him")])).await;
                    }
                    8 | 9 => {
                        Functions::say_3(player, &n, &arr!([s("hello narnode")])).await;
                        Functions::npcsay(player, &n, &arr!([s("traveller, haven't you heard"), s("glough has set a warrant for your arrest"), s("he has guards at the exit"), s("i shouldn't have told you this"), s("but i can see your a good person"), s("please take the glider and leave before it's too late")])).await;
                        Functions::say_3(player, &n, &arr!([s("all the best narnode")])).await;
                    }
                    10 => {
                        Functions::say_3(player, &n, &arr!([s("king shareem,i need to talk")])).await;
                        Functions::npcsay(player, &n, &arr!([s("traveller, what are you doing here?"), s("the stronghold has been put on full alert"), s("it's not safe for you here")])).await;
                        Functions::say_3(player, &n, &arr!([s("narnode, i believe glough is killing the trees"), s("in order to make a mass fleet of warships")])).await;
                        Functions::npcsay(player, &n, &arr!([s("that's an absurd accusation")])).await;
                        Functions::say_3(player, &n, &arr!([s("his hatred for humanity is stronger than you know")])).await;
                        Functions::npcsay(player, &n, &arr!([s("that's enough traveller, you sound as paranoid as him"), s("traveller please leave"), s("it's bad enough having one human locked up")])).await;
                    }
                    11 => {
                        Functions::say_3(player, &n, &arr!([s("hello narnode")])).await;
                        Functions::npcsay(player, &n, &arr!([s("please traveller, if the gnomes see me talking to you"), s("they'll revolt against me")])).await;
                        Functions::say_3(player, &n, &arr!([s("that's crazy")])).await;
                        Functions::npcsay(player, &n, &arr!([s("glough's scared the whole town"), s("he expects the humans to attack any day"), s("he's even began to recuit hundreds of gnome soldiers")])).await;
                        Functions::say_3(player, &n, &arr!([s("don't you understand he's creating his own army")])).await;
                        Functions::npcsay(player, &n, &arr!([s("please traveller, just leave before it's too late")])).await;
                    }
                    12 => {
                        Functions::say_3(player, &n, &arr!([s("hi narnode, did you think about what i said?")])).await;
                        Functions::npcsay(player, &n, &arr!([s("look, if you're right about glough i would have him arrested"), s("but there's no reason for me to think he's lying")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::GLOUGHS_NOTES.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, &n, &arr!([s("look, i found this at glough's home")])).await;
                            Functions::mes(&arr!([s("you give the king the strategic notes")]));
                            Functions::delay_1(3).await;
                            player.get_carried_items().remove(&Item::new(ItemId::GLOUGHS_NOTES.id()));
                            Functions::npcsay(player, &n, &arr!([s("hmmm, these are interesting"), s("but it's not proof, any one could have made these"), s("traveller, i understand your concern"), s("i had guards search glough's house"), s("but they found nothing suspicious"), s("just these old pebbles")])).await;
                            Functions::mes(&arr!([s("narnode gives you four old pebbles")]));
                            Functions::delay_1(3).await;
                            Functions::give(player, ItemId::PEBBLE_3.id(), 1);
                            Functions::give(player, ItemId::PEBBLE_2.id(), 1);
                            Functions::give(player, ItemId::PEBBLE_4.id(), 1);
                            Functions::give(player, ItemId::PEBBLE_1.id(), 1);
                            Functions::npcsay(player, &n, &arr!([s("on the other hand, if glough's right about the humans"), s("we will need an army of gnomes to protect ourselves"), s("so i've decided to allow glough to raise a mighty gnome army"), s("the grand tree's still slowly dying, if it is human sabotage"), s("we must respond")])).await;
                            player.update_quest_stage_questinterface_int(&self.up(), 13);
                        }
                    }
                    13 => {
                        Functions::say_3(player, &n, &arr!([s("hello again narnode")])).await;
                        Functions::npcsay(player, &n, &arr!([s("please traveller, take my advice and leave")])).await;
                        if !player.get_carried_items().has_catalog_id_2(ItemId::PEBBLE_3.id(), &Optional::of(&Some(false))) || !player.get_carried_items().has_catalog_id_2(ItemId::PEBBLE_2.id(), &Optional::of(&Some(false))) || !player.get_carried_items().has_catalog_id_2(ItemId::PEBBLE_4.id(), &Optional::of(&Some(false))) || !player.get_carried_items().has_catalog_id_2(ItemId::PEBBLE_1.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, &n, &arr!([s("have you any more of those pebbles")])).await;
                            Functions::npcsay(player, &n, &arr!([s("well, yes as it goes, why?")])).await;
                            Functions::say_3(player, &n, &arr!([s("i lost some")])).await;
                            Functions::npcsay(player, &n, &arr!([s("here take these, i don't see how it will help though")])).await;
                            Functions::mes(&arr!([s("narnode replaces your lost pebbles")]));
                            Functions::delay_1(3).await;
                            if player.get_cache().has_key(&s("pebble_1")) {
                                player.get_cache().remove(&s("pebble_1"));
                            }
                            if player.get_cache().has_key(&s("pebble_2")) {
                                player.get_cache().remove(&s("pebble_2"));
                            }
                            if player.get_cache().has_key(&s("pebble_3")) {
                                player.get_cache().remove(&s("pebble_3"));
                            }
                            if player.get_cache().has_key(&s("pebble_4")) {
                                player.get_cache().remove(&s("pebble_4"));
                            }
                            if !player.get_carried_items().has_catalog_id_2(ItemId::PEBBLE_3.id(), &Optional::of(&Some(false))) {
                                Functions::give(player, ItemId::PEBBLE_3.id(), 1);
                            }
                            if !player.get_carried_items().has_catalog_id_2(ItemId::PEBBLE_2.id(), &Optional::of(&Some(false))) {
                                Functions::give(player, ItemId::PEBBLE_2.id(), 1);
                            }
                            if !player.get_carried_items().has_catalog_id_2(ItemId::PEBBLE_4.id(), &Optional::of(&Some(false))) {
                                Functions::give(player, ItemId::PEBBLE_4.id(), 1);
                            }
                            if !player.get_carried_items().has_catalog_id_2(ItemId::PEBBLE_1.id(), &Optional::of(&Some(false))) {
                                Functions::give(player, ItemId::PEBBLE_1.id(), 1);
                            }
                        } else if player.get_carried_items().has_catalog_id_2(ItemId::PEBBLE_3.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::PEBBLE_2.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::PEBBLE_4.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::PEBBLE_1.id(), &Optional::of(&Some(false))) {
                            Functions::npcsay(player, &n, &arr!([s("it's not safe for you here")])).await;
                        }
                    }
                    14 => {
                        Functions::say_3(player, &n, &arr!([s("narnode, it's true about glough i tell you"), s("he's planning to take over runescape")])).await;
                        Functions::npcsay(player, &n, &arr!([s("i'm sorry traveller but it's just not realistic"), s("how could glough- even with a gnome army- take over?")])).await;
                        Functions::say_3(player, &n, &arr!([if DataConversions::get_random().next_boolean() { s("he plans to make a fleet of warships from the grand trees' wood") } else { s("he plans to make a fleet of warships from the grand tree's wood") }])).await;
                        Functions::npcsay(player, &n, &arr!([s("that's enough traveller, i've no time for make believe"), s("the tree's still dying, i must get to the truth of this")])).await;
                    }
                    -1 => {
                        Functions::say_3(player, &n, &arr!([s("hello narnode")])).await;
                        Functions::npcsay(player, &n, &arr!([s("well hello again adventurer"), s("how are you?")])).await;
                        Functions::say_3(player, &n, &arr!([s("i'm good thanks, how's the tree?")])).await;
                        Functions::npcsay(player, &n, &arr!([s("better than ever, thanks for asking")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::HAZELMERE.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::mes(&arr!([s("the mage mumbles in an ancient tounge")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("you can't understand a word")]));
                        Functions::delay_1(3).await;
                    }
                    1 => {
                        Functions::say_3(player, &n, &arr!([s("hello")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::BARK_SAMPLE.id(), &Optional::of(&Some(false))) {
                            Functions::mes(&arr!([s("you give the mage the bark sample")]));
                            Functions::delay_1(3).await;
                            player.get_carried_items().remove(&Item::new(ItemId::BARK_SAMPLE.id()));
                            Functions::mes(&arr!([s("the mage speaks in a strange ancient tongue")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("he says....")]));
                            Functions::delay_1(3).await;
                            self.strange_translation_box(player);
                            player.update_quest_stage_questinterface_int(&self.up(), 2);
                        } else {
                            Functions::mes(&arr!([s("the mage mumbles in an ancient tounge")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("you can't understand a word")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("you need to give him the bark sample")]));
                            Functions::delay_1(3).await;
                        }
                    }
                    2 => {
                        Functions::mes(&arr!([s("the mage speaks in a strange ancient tongue")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("he says....")]));
                        Functions::delay_1(3).await;
                        self.strange_translation_box(player);
                    }
                    3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | -1 => {
                        player.message(&s("the mage mumbles in an ancient tounge"));
                        player.message(&s("you can't understand a word"));
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::GLOUGH.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 1 | 2 | 4 | 5 | 6 | 8 | 9 | 12 | 13 | 14 | 15 | 16 | -1 => {
                        Functions::say_3(player, &n, &arr!([s("hello there")])).await;
                        Functions::npcsay(player, &n, &arr!([s("you shouldn't be here human")])).await;
                        Functions::say_3(player, &n, &arr!([s("what do you mean?")])).await;
                        Functions::npcsay(player, &n, &arr!([s("the gnome stronghold is for gnomes alone")])).await;
                        Functions::say_3(player, &n, &arr!([s("surely not!")])).await;
                        Functions::npcsay(player, &n, &arr!([s("we don't need you're sort around here")])).await;
                        Functions::mes(&arr!([s("he doesn't seem very nice")]));
                        Functions::delay_1(3).await;
                    }
                    3 => {
                        Functions::say_3(player, &n, &arr!([s("hello")])).await;
                        Functions::mes(&arr!([s("the gnome is munching on a worm hole")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, &n, &arr!([s("can i help human, can't you see i'm eating?"), s("these are my favourite")])).await;
                        Functions::mes(&arr!([s("the gnome continues to eat")]));
                        Functions::delay_1(3).await;
                        Functions::say_3(player, &n, &arr!([s("the king asked me to inform you..."), s("that the daconia rocks have been taken")])).await;
                        Functions::npcsay(player, &n, &arr!([s("surley not!")])).await;
                        Functions::say_3(player, &n, &arr!([s("apparently a human took them from hazelmere"), s("he had a permission note with the king's seal")])).await;
                        Functions::npcsay(player, &n, &arr!([s("i should have known, the humans are going to invade")])).await;
                        Functions::say_3(player, &n, &arr!([s("never")])).await;
                        Functions::npcsay(player, &n, &arr!([s("your type can't be trusted"), s("i'll take care of this, you go back to the king")])).await;
                        player.update_quest_stage_questinterface_int(&self.up(), 4);
                    }
                    7 => {
                        Functions::say_3(player, &n, &arr!([s("glough, i don't know what you're up to..."), s("...but i know you paid charlie to get those rocks")])).await;
                        Functions::npcsay(player, &n, &arr!([s("you're a fool human"), s("you have no idea whats going on")])).await;
                        Functions::say_3(player, &n, &arr!([s("i know the grand tree's dying"), s("and i think you're part of the reason")])).await;
                        Functions::npcsay(player, &n, &arr!([s("how dare you accuse me, i'm the head tree guardian"), s("guards...guards")])).await;
                        player.message(&s("gnome guards hurry up the ladder"));
                        let gnome_guard: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::GNOME_GUARD_PRISON.id(), 714, 1421, TimeUnit::SECONDS.to_millis(12) as i32);
                        Functions::npcsay(player, &n, &arr!([s("take him away")])).await;
                        player.face(&gnome_guard);
                        gnome_guard.face(player);
                        Functions::say_3(player, &n, &arr!([s("what for?")])).await;
                        Functions::npcsay(player, &n, &arr!([s("grand treason against his majesty king shareem"), s("this man is a human spy")])).await;
                        gnome_guard.remove();
                        Functions::npcsay(player, &n, &arr!([s("lock him up")])).await;
                        Functions::mes(&arr!([s("the gnome guards take you to the top of the grand tree")]));
                        Functions::delay_1(3).await;
                        player.teleport(419, 2992);
                        Functions::delay_1(8).await;
                        let jail_charlie: Npc = Functions::ifnearvisnpc(player, NpcId::CHARLIE.id(), 5);
                        if !jail_charlie.is_null() {
                            Functions::npcsay(player, &jail_charlie, &arr!([s("so, they've got you as well")])).await;
                            Functions::say_3(player, &jail_charlie, &arr!([s("it's glough, he's trying to cover something up")])).await;
                            Functions::npcsay(player, &jail_charlie, &arr!([s("i shouldn't tell you this adventurer"), s("but if you want to get to the bottom of this"), s("you should go and talk to the karamja foreman")])).await;
                            Functions::say_3(player, &jail_charlie, &arr!([s("why?")])).await;
                            Functions::npcsay(player, &jail_charlie, &arr!([s("glough sent me to karamja to meet him"), s("i delivered a large amount of gold"), s("for what i do not know"), s("but he may be able to tell you what glough's up to"), s("that's if you can get out of here"), s("you'll find him in a ship yard south of birmhaven"), s("be careful, if he discovers that you're not..."), s("...working for glough there'll be trouble"), s("the sea men use the pass word ka-lu-min")])).await;
                            Functions::say_3(player, &jail_charlie, &arr!([s("thanks charlie")])).await;
                            Functions::delay_1(8).await;
                            let narnode: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::KING_NARNODE_SHAREEN.id(), 419, 2993, TimeUnit::SECONDS.to_millis(36) as i32);
                            Functions::npcsay(player, &narnode, &arr!([s("adventurer please accept my apologies"), s("glough had no right to arrest you"), s("i just think he's scared of humans"), s("let me get you out of there")])).await;
                            Functions::mes(&arr!([s("king shareem opens the cage")]));
                            Functions::delay_1(3).await;
                            player.teleport(418, 2993);
                            Functions::say_3(player, &narnode, &arr!([s("i don't think you can trust glough, narnode"), s("he seems to have a unatural hatred for humans")])).await;
                            Functions::npcsay(player, &narnode, &arr!([s("i know he can seem a little extreme at times"), s("but he's the best tree guardian i have"), s("he has however caused much fear towards humans"), s("i'm afraid he's placed guards on the front gate..."), s("...to stop you escaping"), s("let my glider pilot fly you away"), s("untill things calm down around here")])).await;
                            Functions::say_3(player, &narnode, &arr!([s("well, if that's how you feel")])).await;
                            narnode.remove();
                            player.update_quest_stage_questinterface_int(&self.up(), 8);
                        }
                    }
                    10 => {
                        Functions::say_3(player, &n, &arr!([s("I know what you're up to glough")])).await;
                        Functions::npcsay(player, &n, &arr!([s("you have no idea human")])).await;
                        Functions::say_3(player, &n, &arr!([s("you may be able to make a fleet"), s("but the tree gnomes will never follow you into battle")])).await;
                        Functions::npcsay(player, &n, &arr!([s("so, you know more than i thought, i'm impressed"), s("the gnomes fear humanity more than any other race"), s("i just need to give them a push in the right direction"), s("there's nothing you can do traveller"), s("leave before it's too late"), s("soon all of runescape will feel the wrath of glough")])).await;
                        Functions::say_3(player, &n, &arr!([s("king shareem won't allow it")])).await;
                        Functions::npcsay(player, &n, &arr!([s("the king's a fool and a coward, he'll soon bow to me"), s("and you'll soon be back in that cage")])).await;
                    }
                    11 => {
                        Functions::say_3(player, &n, &arr!([s("i'm going to stop you glough")])).await;
                        Functions::npcsay(player, &n, &arr!([s("you're becoming quite annoying traveller")])).await;
                        Functions::mes(&arr!([s("glough is searching his pockets")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("he seems very uptight")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, &n, &arr!([s("damn keys"), s("leave human, before i have you put in the cage")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::CHARLIE.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 1 | 2 | 3 | 4 | 12 | 13 | 14 | 15 | 16 | -1 => {
                        player.message(&s("the prisoner is in no mood to talk"));
                    }
                    5 => {
                        Functions::say_3(player, &n, &arr!([s("tell me,why would you want to kill the grand tree?")])).await;
                        Functions::npcsay(player, &n, &arr!([s("what do you mean?")])).await;
                        Functions::say_3(player, &n, &arr!([s("don't tell me, you just happened to be caught carrying daconia rocks!")])).await;
                        Functions::npcsay(player, &n, &arr!([s("all i know, is that i did what i was asked")])).await;
                        Functions::say_3(player, &n, &arr!([s("i don't understand?")])).await;
                        Functions::npcsay(player, &n, &arr!([s("glough paid me to go see this gnome on a hill"), s("i gave the gnome a letter glough gave me"), s("and he gave me some rocks to give glough"), s("i've been doing it for weeks, it's just this time.."), s("...when i returned glough locked me up here"), s("i just don't understand it")])).await;
                        Functions::say_3(player, &n, &arr!([s("sounds like glough's hiding something")])).await;
                        Functions::npcsay(player, &n, &arr!([s("i don't know what he's up to"), s("but if you want to find out..."), s("..you better search his home")])).await;
                        Functions::say_3(player, &n, &arr!([s("ok, thanks charlie")])).await;
                        Functions::npcsay(player, &n, &arr!([s("good luck")])).await;
                        player.update_quest_stage_questinterface_int(&self.up(), 6);
                    }
                    6 | 7 => {
                        Functions::say_3(player, &n, &arr!([s("hello charlie")])).await;
                        Functions::npcsay(player, &n, &arr!([s("hello adventurer, have you figured out what's going on?")])).await;
                        Functions::say_3(player, &n, &arr!([s("no idea")])).await;
                        Functions::npcsay(player, &n, &arr!([s("to get to the bottom of this you'll need to search glough's home")])).await;
                    }
                    8 | 9 => {
                        Functions::say_3(player, &n, &arr!([s("i can't figure this out charlie")])).await;
                        Functions::npcsay(player, &n, &arr!([s("go and see a forman in west karamja"), s("there's a shipyard there,you might find some clues"), s("don't forget the password's ka-lu-min"), s("if they realise that you're not working for glough..."), s("...there'll be trouble")])).await;
                    }
                    10 | 11 => {
                        Functions::say_3(player, &n, &arr!([s("how are you doing charlie")])).await;
                        Functions::npcsay(player, &n, &arr!([s("i've been better")])).await;
                        Functions::say_3(player, &n, &arr!([s("glough has some plan to rule runescape")])).await;
                        Functions::npcsay(player, &n, &arr!([s("i wouldn't put it past him, the gnome's crazy")])).await;
                        Functions::say_3(player, &n, &arr!([s("i need some proof to convince the king")])).await;
                        Functions::npcsay(player, &n, &arr!([s("hmmm, you could be in luck"), s("before glough had me locked up i heard him mention.."), s("..that he'd left his chest lock keys at his girlfriends")])).await;
                        Functions::say_3(player, &n, &arr!([s("where does she live?")])).await;
                        Functions::npcsay(player, &n, &arr!([s("just west of the toad swamp")])).await;
                        Functions::say_3(player, &n, &arr!([s("okay, i'll see what i can find")])).await;
                        if player.get_quest_stage_questinterface(&self.up()) == 10 {
                            player.update_quest_stage_questinterface_int(&self.up(), 11);
                        }
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::SHIPYARD_WORKER_WHITE.id() || n.get_id() == NpcId::SHIPYARD_WORKER_BLACK.id() {
                let selected: i32 = DataConversions::get_random().below(14);
                let is_alternative: bool = n.get_id() == NpcId::SHIPYARD_WORKER_BLACK.id();
                Functions::say_3(player, &n, &arr!([s("hello")])).await;
                if selected == 0 {
                    Functions::npcsay(player, &n, &arr!([s("ouch")])).await;
                    Functions::say_3(player, &n, &arr!([s("what's wrong?")])).await;
                    Functions::npcsay(player, &n, &arr!([s("i cut my finger"), s("do you have a bandage?")])).await;
                    Functions::say_3(player, &n, &arr!([s("i'm afraid not")])).await;
                    Functions::npcsay(player, &n, &arr!([s("that's ok, i'll use my shirt")])).await;
                } else if selected == 1 {
                    Functions::say_3(player, &n, &arr!([s("you look busy")])).await;
                    Functions::npcsay(player, &n, &arr!([s("we need double the men to get.."), s("...this order out on time")])).await;
                } else if selected == 2 {
                    Functions::npcsay(player, &n, &arr!([s("hello matey")])).await;
                    Functions::say_3(player, &n, &arr!([s("how are you?")])).await;
                    Functions::npcsay(player, &n, &arr!([s("tired")])).await;
                    Functions::say_3(player, &n, &arr!([s("you shouldn't work so hard")])).await;
                } else if selected == 3 {
                    Functions::say_3(player, &n, &arr!([s("what are you building?")])).await;
                    Functions::npcsay(player, &n, &arr!([s("are you serious?")])).await;
                    Functions::say_3(player, &n, &arr!([s("of course not"), s("you're obviously building a boat")])).await;
                } else if selected == 4 {
                    Functions::say_3(player, &n, &arr!([s("looks like hard work")])).await;
                    Functions::npcsay(player, &n, &arr!([s("i like to keep busy")])).await;
                } else if selected == 5 {
                    Functions::npcsay(player, &n, &arr!([s("no time to talk"), s("we've a fleet to build")])).await;
                } else if selected == 6 {
                    Functions::say_3(player, &n, &arr!([s("quite an impressive set up")])).await;
                    Functions::npcsay(player, &n, &arr!([s("it needs to be..."), s("..there's no other way to build a fleet of this size")])).await;
                } else if selected == 7 {
                    Functions::say_3(player, &n, &arr!([s("quite a few ships you're building")])).await;
                    Functions::npcsay(player, &n, &arr!([s("this is just the start"), s("the completed fleet will be awesome")])).await;
                } else if selected == 8 {
                    Functions::say_3(player, &n, &arr!([s("so where are you sailing?")])).await;
                    Functions::npcsay(player, &n, &arr!([s("what do you mean?")])).await;
                    Functions::say_3(player, &n, &arr!([s("don't worry, just kidding!")])).await;
                } else if selected == 9 {
                    Functions::say_3(player, &n, &arr!([s("how are you?")])).await;
                    Functions::npcsay(player, &n, &arr!([s("too busy to waste time gossiping")])).await;
                    Functions::say_3(player, &n, &arr!([s("touchy")])).await;
                } else if selected == 10 {
                    Functions::npcsay(player, &n, &arr!([s("can i help you")])).await;
                    Functions::say_3(player, &n, &arr!([s("i'm just looking around")])).await;
                    Functions::npcsay(player, &n, &arr!([s("well there's plenty of work to be done"), s("so if you don't mind...")])).await;
                    Functions::say_3(player, &n, &arr!([s("of course, sorry to have disturbed you")])).await;
                } else if selected == 11 {
                    Functions::npcsay(player, &n, &arr!([s("hello there"), s("are you too lazy to work as well")])).await;
                    Functions::say_3(player, &n, &arr!([s("something like that")])).await;
                    Functions::npcsay(player, &n, &arr!([s("i'm just sun bathing")])).await;
                } else if selected == 12 {
                    Functions::npcsay(player, &n, &arr!([s("hello there")])).await;
                    Functions::npcsay(player, &n, &arr!([s("i haven't seen you before")])).await;
                    Functions::say_3(player, &n, &arr!([s("i'm new")])).await;
                    Functions::npcsay(player, &n, &arr!([s("well it's hard work, but the pay is good")])).await;
                } else if selected == 13 {
                    Functions::npcsay(player, &n, &arr!([s("what do you want?")])).await;
                    Functions::say_3(player, &n, &arr!([if is_alternative { s("is that anyway to talk to your new superior?") } else { s("is that any way to talk to your new superior?") }])).await;
                    Functions::npcsay(player, &n, &arr!([s("oh, i'm sorry, i didn't realise")])).await;
                }
            } else if n.get_id() == NpcId::SHIPYARD_FOREMAN.id() {
                if player.get_quest_stage_questinterface(&self.up()) >= 10 {
                    player.message(&s("the forman is too busy to talk"));
                    return;
                }
                Functions::say_3(player, &n, &arr!([s("hello, are you in charge?")])).await;
                Functions::npcsay(player, &n, &arr!([s("that's right, and you are?")])).await;
                Functions::say_3(player, &n, &arr!([s("glough sent me to check up on things")])).await;
                Functions::npcsay(player, &n, &arr!([s("is that right, glough sent a human")])).await;
                Functions::say_3(player, &n, &arr!([s("his gnomes were all busy")])).await;
                Functions::npcsay(player, &n, &arr!([s("ok, we had better go inside, follow me")])).await;
                player.teleport(408, 753);
                if player.get_quest_stage_questinterface(&self.up()) == 8 {
                    player.message(&s("you follow the foreman into the wooden hut"));
                    let hut_foreman: Npc = Functions::ifnearvisnpc(player, NpcId::SHIPYARD_FOREMAN_HUT.id(), 4);
                    if hut_foreman.is_null() {
                        return;
                    }
                    Functions::npcsay(player, &hut_foreman, &arr!([s("so tell me again why you're here")])).await;
                    Functions::say_3(player, &hut_foreman, &arr!([s("erm...glough sent me?")])).await;
                    Functions::npcsay(player, &hut_foreman, &arr!([s("ok and how is glough..still with his wife?")])).await;
                    let menu: i32 = Functions::multi_3(player, &hut_foreman, &arr!([s("yes, they're both getting on great"), s("always arguing as usual"), s("his wife is no longer with us")])).await;
                    if menu == 0 || menu == 1 {
                        player.update_quest_stage_questinterface_int(&self.up(), 9);
                        Functions::npcsay(player, &hut_foreman, &arr!([s("really..."), s("..that's strange, considering she died last year"), s("die imposter")])).await;
                        hut_foreman.set_chasing(player);
                    } else if menu == 2 {
                        Functions::npcsay(player, &hut_foreman, &arr!([s("right answear, i have to watch out for imposters"), s("if really know glough..."), s("you know his favourite gnome dish")])).await;
                        let menu2: i32 = Functions::multi_3(player, &hut_foreman, &arr!([s("he loves tangled toads legs"), s("he loves worm holes"), s("he loves choc bombs")])).await;
                        if menu2 == 0 || menu2 == 2 {
                            player.update_quest_stage_questinterface_int(&self.up(), 9);
                            Functions::npcsay(player, &hut_foreman, &arr!([s("he hates them"), s("die imposter")])).await;
                            hut_foreman.set_chasing(player);
                        } else if menu2 == 1 {
                            Functions::npcsay(player, &hut_foreman, &arr!([s("ok, one more question"), s("what's the name of his new girlfriend")])).await;
                            let menu3: i32 = Functions::multi_4(player, &hut_foreman, false, &arr!([s("Alia"), s("Anita"), s("Elena")])).await;
                            if menu3 == 0 || menu3 == 2 {
                                player.update_quest_stage_questinterface_int(&self.up(), 9);
                                if menu3 == 0 {
                                    Functions::say_3(player, &hut_foreman, &arr!([s("alia")])).await;
                                } else if menu3 == 2 {
                                    Functions::say_3(player, &hut_foreman, &arr!([s("elena")])).await;
                                }
                                Functions::npcsay(player, &hut_foreman, &arr!([s("you almost fooled me"), s("die imposter")])).await;
                                hut_foreman.set_chasing(player);
                            } else if menu3 == 1 {
                                Functions::say_3(player, &hut_foreman, &arr!([s("anita")])).await;
                                Functions::npcsay(player, &hut_foreman, &arr!([s("well, well ,well, you do know glough"), s("sorry for the interrogation but i'm sure you understand")])).await;
                                Functions::say_3(player, &hut_foreman, &arr!([s("of course, security is paramount")])).await;
                                Functions::npcsay(player, &hut_foreman, &arr!([s("as you can see the ship builders are ready")])).await;
                                Functions::say_3(player, &hut_foreman, &arr!([s("indeed")])).await;
                                Functions::npcsay(player, &hut_foreman, &arr!([s("when i was asked to build a fleet large enough..."), s("..to invade port sarim and carry 300 gnome troops..."), s("..i said if anyone can, i can")])).await;
                                Functions::say_3(player, &hut_foreman, &arr!([s("that's a lot of troops")])).await;
                                Functions::npcsay(player, &hut_foreman, &arr!([s("true but if the gnomes are really going to.."), s("..take over runescape, they'll need at least that")])).await;
                                Functions::say_3(player, &hut_foreman, &arr!([s("take over?")])).await;
                                Functions::npcsay(player, &hut_foreman, &arr!([s("of course, why else would glough want 30 battleships"), s("between you and me, i don't think he stands a chance")])).await;
                                Functions::say_3(player, &hut_foreman, &arr!([s("no")])).await;
                                Functions::npcsay(player, &hut_foreman, &arr!([s("i mean, for the kind of battleships glough's ordered.."), s("..i'll need ton's and ton's of timber"), s("more than any forest i can think of could supply"), s("still, if he say's he can supply the wood i'm sure he can"), s("any way, here's the invoice")])).await;
                                Functions::say_3(player, &hut_foreman, &arr!([s("ok, thanks")])).await;
                                Functions::npcsay(player, &hut_foreman, &arr!([s("i'll need the wood as soon as possible"), s("if the orders going to be finished in time")])).await;
                                Functions::say_3(player, &hut_foreman, &arr!([s("ok i'll tell glough")])).await;
                                Functions::mes(&arr!([s("the foreman hands you the invoice")]));
                                Functions::delay_1(3).await;
                                Functions::give(player, ItemId::INVOICE.id(), 1);
                                player.update_quest_stage_questinterface_int(&self.up(), 10);
                            }
                        }
                    }
                } else if player.get_quest_stage_questinterface(&self.up()) == 9 {
                    let hut_foreman: Npc = Functions::ifnearvisnpc(player, NpcId::SHIPYARD_FOREMAN_HUT.id(), 4);
                    if hut_foreman.is_null() {
                        return;
                    }
                    Functions::npc_yell(player, &n, &arr!([s("die imposter")]));
                    hut_foreman.set_chasing(player);
                }
            } else if n.get_id() == NpcId::SHIPYARD_FOREMAN_HUT.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 10 {
                    player.message(&s("the forman is too busy to talk"));
                    return;
                }
                Functions::npc_yell(player, &n, &arr!([s("die imposter")]));
                n.set_chasing(player);
            } else if n.get_id() == NpcId::FEMI.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    10 => {
                        let mut smuggled: bool = false;
                        let mut favor: bool = false;
                        Functions::say_3(player, &n, &arr!([s("i can't believe they won't let me in")])).await;
                        Functions::npcsay(player, &n, &arr!([s("i don't believe all this rubbish about an invasion"), s("if mankind wanted to, they could have invaded before now")])).await;
                        Functions::say_3(player, &n, &arr!([s("i really need to see king shareem"), s("could you help sneak me in")])).await;
                        if player.get_cache().has_key(&s("helped_femi")) && player.get_cache().get_boolean(&s("helped_femi")).unwrap() {
                            Functions::npcsay(player, &n, &arr!([s("well, as you helped me i suppose i could"), s("we'll have to be careful"), s("if i get caught i'll be in the cage")])).await;
                            Functions::say_3(player, &n, &arr!([s("ok, what should i do")])).await;
                            Functions::npcsay(player, &n, &arr!([s("jump in the back of the cart"), s("it's a food delivery, we should be fine")])).await;
                            Functions::mes(&arr!([s("you hide in the cart")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("femi covers you with a sheet...")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("...and drags the cart to the gate")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("femi pulls you into the stronghold")]));
                            Functions::delay_1(3).await;
                            smuggled = true;
                            favor = true;
                        } else {
                            Functions::npcsay(player, &n, &arr!([s("why should i help you, you wouldn't help me")])).await;
                            Functions::say_3(player, &n, &arr!([s("erm i know, but this is an emergency")])).await;
                            Functions::npcsay(player, &n, &arr!([s("so was lifting that barrel"), s("tell you what, let's call it a round 1000 gold piece's")])).await;
                            Functions::say_3(player, &n, &arr!([s("1000 gold pieces")])).await;
                            Functions::npcsay(player, &n, &arr!([s("that's right 1000 and i'll sneak you in")])).await;
                            let option: i32 = Functions::multi_3(player, &n, &arr!([s("no chance"), s("ok then, here you go")])).await;
                            if option == 0 {
                            } else if option == 1 {
                                if player.get_carried_items().get_inventory().count_id(ItemId::COINS.id()) >= 1000 {
                                    Functions::npcsay(player, &n, &arr!([s("alright, jump in the back of the cart"), s("it's a food delivery, we should be fine")])).await;
                                    Functions::mes(&arr!([s("you hide in the cart")]));
                                    Functions::delay_1(3).await;
                                    Functions::mes(&arr!([s("femi covers you with a sheet...")]));
                                    Functions::delay_1(3).await;
                                    Functions::mes(&arr!([s("...and drags the cart to the gate")]));
                                    Functions::delay_1(3).await;
                                    Functions::mes(&arr!([s("you give femi 1000 gold coins")]));
                                    Functions::delay_1(3).await;
                                    player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 1000));
                                    Functions::mes(&arr!([s("femi pulls you into the stronghold")]));
                                    Functions::delay_1(3).await;
                                    smuggled = true;
                                } else {
                                    Functions::say_3(player, &n, &arr!([s("Oh dear I don't seem to have enough money")])).await;
                                }
                            }
                        }
                        if smuggled {
                            player.teleport(708, 510);
                            let femi: Npc = Functions::ifnearvisnpc(player, NpcId::FEMI_STRONGHOLD.id(), 2);
                            if !femi.is_null() {
                                Functions::npcsay(player, &femi, &arr!([s("ok traveller, you'd better get going")])).await;
                                if favor {
                                    Functions::say_3(player, &femi, &arr!([s("thanks again femi")])).await;
                                    Functions::npcsay(player, &femi, &arr!([s("that's ok, all the best")])).await;
                                }
                            }
                        }
                    }
                    _ => {
                        player.message(&s("the little gnome is too busy to talk"));
                    }
                }
            } else if n.get_id() == NpcId::FEMI_STRONGHOLD.id() {
                player.message(&s("the little gnome is too busy to talk"));
            } else if n.get_id() == NpcId::ANITA.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    11 => {
                        Functions::say_3(player, &n, &arr!([s("hello there")])).await;
                        Functions::npcsay(player, &n, &arr!([s("oh hello, i've seen you with the king")])).await;
                        Functions::say_3(player, &n, &arr!([s("yes, i'm helping him with a problem")])).await;
                        Functions::npcsay(player, &n, &arr!([s("you must know my boy friend glough then")])).await;
                        Functions::say_3(player, &n, &arr!([s("indeed!")])).await;
                        Functions::npcsay(player, &n, &arr!([s("could you do me a favour?")])).await;
                        Functions::say_3(player, &n, &arr!([s("i suppose so")])).await;
                        Functions::npcsay(player, &n, &arr!([s("give this key to glough"), s("he left it here last night")])).await;
                        Functions::mes(&arr!([s("anita gives you a key")]));
                        Functions::delay_1(3).await;
                        Functions::give(player, ItemId::GLOUGHS_KEY.id(), 1);
                        Functions::npcsay(player, &n, &arr!([s("thanks a lot")])).await;
                        Functions::say_3(player, &n, &arr!([s("no, thankyou")])).await;
                    }
                    _ => {
                        player.message(&s("anita is to busy cleaning to talk"));
                    }
                }
            } else if n.get_id() == NpcId::KING_NARNODE_SHAREEN_UNDERGROUND.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    15 => {
                        Functions::npcsay(player, &n, &arr!([s("traveller you're wounded, what happened?")])).await;
                        Functions::say_3(player, &n, &arr!([s("it's glough, he set a demon on me")])).await;
                        Functions::npcsay(player, &n, &arr!([s("what, glough, with a demon?")])).await;
                        Functions::say_3(player, &n, &arr!([s("glough has a store of daconia rocks further up the passage way"), s("he's been accessing the roots from a secret passage at his home")])).await;
                        Functions::npcsay(player, &n, &arr!([s("never, not glough, he's a good gnome at heart"), s("guard, go and check out that passage way")])).await;
                        Functions::mes(&arr!([s("one of the king's guards runs of up the passage")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, &n, &arr!([s("look, maybe it's stress playing with your mind")])).await;
                        Functions::mes(&arr!([s("the gnome guard returns")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("and talks to the king")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, &n, &arr!([s("what?, never, why that little..."), s("they found glough hiding under a horde of daconia rocks..")])).await;
                        Functions::say_3(player, &n, &arr!([s("that's what i've been trying to tell you"), s("glough's been fooling you")])).await;
                        Functions::npcsay(player, &n, &arr!([s("i..i don't know what to say"), s("how could i have been so blind")])).await;
                        Functions::mes(&arr!([s("king shareem calls out to another guard")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, &n, &arr!([s("guard, call off the military training"), s("the humans are not attacking"), s("you have my full apologies traveller, and my gratitude"), s("a reward will have to wait though, the tree is still dying"), s("the guards are clearing glough's rock supply now"), s("but there must be more daconia hidden somewhere in the roots"), s("please traveller help us search, we have little time")])).await;
                        player.update_quest_stage_questinterface_int(&self.up(), 16);
                    }
                    16 => {
                        Functions::npcsay(player, &n, &arr!([s("traveller, have you managed to find the rock"), s("i think there's only one")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::DACONIA_ROCK.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, &n, &arr!([s("is this it?")])).await;
                            Functions::npcsay(player, &n, &arr!([s("yes, excellent, well done")])).await;
                            Functions::mes(&arr!([s("you give king shareem the daconia rock")]));
                            Functions::delay_1(3).await;
                            player.get_carried_items().remove(&Item::new(ItemId::DACONIA_ROCK.id()));
                            Functions::npcsay(player, &n, &arr!([s("it's incredible, the tree's health is improving already"), s("i don't what to say, we owe you so much"), s("to think glough had me fooled all along")])).await;
                            Functions::say_3(player, &n, &arr!([s("all that matters now is that man..."), s("...and gnome can live together in peace")])).await;
                            Functions::npcsay(player, &n, &arr!([s("i'll drink to that")])).await;
                            player.send_quest_complete(ServerConstantsQuests::GRAND_TREE).await;
                            Functions::npcsay(player, &n, &arr!([s("from now on i vow to make this stronghold"), s("a welcome place for all no matter what their creed"), s("i'll grant you access to all our facilities")])).await;
                            Functions::say_3(player, &n, &arr!([s("thanks, i think")])).await;
                            Functions::npcsay(player, &n, &arr!([s("it should make your stay here easier"), s("you can use the spirit tree to transport yourself"), s("..as well as the gnome glider"), s("i also give you access to our mine")])).await;
                            Functions::say_3(player, &n, &arr!([s("mine?")])).await;
                            Functions::npcsay(player, &n, &arr!([s("very few know of the secret mine under the grand tree"), s("if you push on the roots just to my north"), s("the grand tree will take you there")])).await;
                            Functions::say_3(player, &n, &arr!([s("strange")])).await;
                            Functions::npcsay(player, &n, &arr!([s("that's magic trees for you"), s("all the best traveller and thanks again")])).await;
                            Functions::say_3(player, &n, &arr!([s("you too narnode")])).await;
                        } else {
                            Functions::say_3(player, &n, &arr!([s("no sign of it so far")])).await;
                            Functions::npcsay(player, &n, &arr!([s("the tree will still die if we don't find it"), s("it could be anywhere")])).await;
                            Functions::say_3(player, &n, &arr!([s("don't worry narnode, we'll find it")])).await;
                        }
                    }
                    -1 => {
                        Functions::say_3(player, &n, &arr!([s("hello narnode")])).await;
                        Functions::npcsay(player, &n, &arr!([s("well hello again adventurer"), s("how are you?")])).await;
                        Functions::say_3(player, &n, &arr!([s("i'm good thanks, how's the tree?")])).await;
                        if DataConversions::get_random().next_boolean() {
                            Functions::npcsay(player, &n, &arr!([s("better than ever, thanks to you")])).await;
                        } else {
                            Functions::npcsay(player, &n, &arr!([s("better than ever, thanks for asking")])).await;
                        }
                    }
                    _ => {
                    }
                }
            }
        })
    }
    pub fn hazelmere_translate(&self, messages: &Array<Str>) -> Array<Str> {
        let translated_messages: Array<Str> = Array::<Str>::new(messages.len());
        {
            let mut i: i32 = 0;
            while i < messages.len() {
                let new_string: StringBuilder = StringBuilder::new();
                for mut c in messages.at(i).to_char_array().each() {
                    if Character::is_letter(c) {
                        c = Character::to_lower_case(c);
                    }
                    match c {
                        97 => {
                            new_string.append(":v");
                        }
                        98 => {
                            new_string.append("x:");
                        }
                        99 => {
                            new_string.append("za");
                        }
                        100 => {
                            new_string.append("qe");
                        }
                        101 => {
                            new_string.append(":::");
                        }
                        102 => {
                            new_string.append("hb");
                        }
                        103 => {
                            new_string.append("qa");
                        }
                        104 => {
                            new_string.append("x");
                        }
                        105 => {
                            new_string.append("xa");
                        }
                        106 => {
                            new_string.append("ve");
                        }
                        107 => {
                            new_string.append("vo");
                        }
                        108 => {
                            new_string.append("va");
                        }
                        109 => {
                            new_string.append("ql");
                        }
                        110 => {
                            new_string.append("ha");
                        }
                        111 => {
                            new_string.append("ho");
                        }
                        112 => {
                            new_string.append("ni");
                        }
                        113 => {
                            new_string.append("na");
                        }
                        114 => {
                            new_string.append("qi");
                        }
                        115 => {
                            new_string.append("sol");
                        }
                        116 => {
                            new_string.append("lat");
                        }
                        117 => {
                            new_string.append("z");
                        }
                        118 => {
                            new_string.append("::");
                        }
                        119 => {
                            new_string.append("h:");
                        }
                        120 => {
                            new_string.append(":i:");
                        }
                        121 => {
                            new_string.append("im");
                        }
                        122 => {
                            new_string.append("dim");
                        }
                        _ => {
                            new_string.append(&c);
                        }
                    }
                }
                translated_messages.set(i, new_string.text());
                i += 1;
            }
        }
        return translated_messages.clone();
    }
    pub fn question_menu2<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let menu: i32 = Functions::multi(player, &arr!([s("you must warn the gnomes"), s("soon the eternal night will come"), s("the seven must reunite"), s("only one the fifth night"), s("none of the above")])).await;
            if menu == 0 {
                self.question_menu3(player, n).await;
            } else if menu == 1 {
                self.question_menu3(player, n).await;
            } else if menu == 2 {
                self.question_menu3(player, n).await;
            } else if menu == 3 {
                self.question_menu3(player, n).await;
            } else if menu == 4 {
                if !player.get_cache().has_key(&s("gt_q2")) && player.get_cache().has_key(&s("gt_q1")) {
                    player.get_cache().store(&s("gt_q2"), Some(true));
                }
                self.question_menu3(player, n).await;
            }
        })
    }
    pub fn question_menu3<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let menu: i32 = Functions::multi(player, &arr!([s("all shall peril"), s("chicken, it must be chicken"), s("and then you will know"), s("the tree will live"), s("none of the above")])).await;
            if menu == 0 {
                self.wrong_question_menu(player, n).await;
            } else if menu == 1 {
                self.wrong_question_menu(player, n).await;
            } else if menu == 2 {
                self.wrong_question_menu(player, n).await;
            } else if menu == 3 {
                self.wrong_question_menu(player, n).await;
            } else if menu == 4 {
                if player.get_cache().has_key(&s("gt_q1")) && player.get_cache().has_key(&s("gt_q2")) {
                    player.get_cache().remove(&s("gt_q1"));
                    player.get_cache().remove(&s("gt_q2"));
                    let real_question_menu: i32 = Functions::multi(player, &arr!([s("monster came with king's sword"), s("giant left with tree stone"), s("ogre came with king's head"), s("human came with king's seal"), s("fairy came with eternal flower")])).await;
                    if real_question_menu == 0 {
                        self.wrong_question_menu(player, n).await;
                    } else if real_question_menu == 1 {
                        self.wrong_question_menu(player, n).await;
                    } else if real_question_menu == 2 {
                        self.wrong_question_menu(player, n).await;
                    } else if real_question_menu == 3 {
                        let real_question_menu2: i32 = Functions::multi(player, &arr!([s("gave the ever-light to human"), s("gave human daconia rock"), s("gave human rock to daconia"), s("human attacked by daconia"), s("human destroyed daconia rock")])).await;
                        if real_question_menu2 == 0 {
                            self.wrong_question_menu(player, n).await;
                        } else if real_question_menu2 == 1 {
                            let real_question_menu3: i32 = Functions::multi(player, &arr!([s("daconia rocks will save tree"), s("daconia will fall to gnome kingdom"), s("gnome kingdom will fall to daconia"), s("daconia rocks will kill tree"), s("daconia rocks killed human")])).await;
                            if real_question_menu3 == 0 {
                                self.wrong_question_menu(player, n).await;
                            } else if real_question_menu3 == 1 {
                                self.wrong_question_menu(player, n).await;
                            } else if real_question_menu3 == 2 {
                                self.wrong_question_menu(player, n).await;
                            } else if real_question_menu3 == 3 {
                                Functions::say_3(player, n, &arr!([s("he said a human came to him with the king's seal"), s("hazelmere gave the man daconia rocks"), s("and daconia rocks will kill the tree")])).await;
                                Functions::npcsay(player, n, &arr!([s("of course, i should have known"), s("some one must have forged my royal seal"), s("and convinced hazelmere that i sent for the daconia stones")])).await;
                                Functions::say_3(player, n, &arr!([s("what are daconia stones?")])).await;
                                Functions::npcsay(player, n, &arr!([s("hazelmere created the daconia stones"), s("they were a safty measure, in case the tree grew out of control"), s("they're the only thing that can kill the tree"), s("this is terrible, those stones must be retrieved")])).await;
                                Functions::say_3(player, n, &arr!([s("can i help?")])).await;
                                Functions::npcsay(player, n, &arr!([s("first i must warn the tree guardians"), s("please, could you tell the chief tree guardian glough"), s("he lives in a tree house just in front of the grand tree"), s("if he's not there he will be at anita's, his girlfriend"), s("meet me back here once you've told him")])).await;
                                Functions::say_3(player, n, &arr!([s("ok, i'll be back soon")])).await;
                                player.update_quest_stage_questinterface_int(&self.up(), 3);
                            } else if real_question_menu3 == 4 {
                                self.wrong_question_menu(player, n).await;
                            }
                        } else if real_question_menu2 == 2 {
                            self.wrong_question_menu(player, n).await;
                        } else if real_question_menu2 == 3 {
                            self.wrong_question_menu(player, n).await;
                        } else if real_question_menu2 == 4 {
                            self.wrong_question_menu(player, n).await;
                        }
                    } else if real_question_menu == 4 {
                        self.wrong_question_menu(player, n).await;
                    }
                } else {
                    self.wrong_question_menu(player, n).await;
                }
            }
        })
    }
    pub fn wrong_question_menu<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("wait a minute, that doesn't sound like hazelmere"), s("are you sure you translated correctly?")])).await;
            Functions::say_3(player, n, &arr!([s("erm...i think so")])).await;
            Functions::npcsay(player, n, &arr!([s("i'm sorry traveller but this is no good"), s("the translation must be perfect or the infomation's no use"), s("please come back when you know exactly what hazelmere said")])).await;
            if player.get_cache().has_key(&s("gt_q1")) {
                player.get_cache().remove(&s("gt_q1"));
            }
            if player.get_cache().has_key(&s("gt_q2")) {
                player.get_cache().remove(&s("gt_q2"));
            }
        })
    }
    pub fn shipyard_password_menu2<'a>(&'a self, player: &'a Player, worker: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let menu: i32 = Functions::multi(player, &arr!([s("lo"), s("lu"), s("le")])).await;
            if menu == 0 {
                self.shipyard_password_menu3(player, worker).await;
            } else if menu == 1 {
                if !player.get_cache().has_key(&s("gt_shipyard_q2")) && player.get_cache().has_key(&s("gt_shipyard_q1")) {
                    player.get_cache().store(&s("gt_shipyard_q2"), Some(true));
                }
                self.shipyard_password_menu3(player, worker).await;
            } else if menu == 2 {
                self.shipyard_password_menu3(player, worker).await;
            }
        })
    }
    pub fn wrong_shipyard_password<'a>(&'a self, player: &'a Player, worker: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, worker, &arr!([s("you have no idea")])).await;
            worker.set_chasing(player);
            if player.get_cache().has_key(&s("gt_shipyard_q1")) {
                player.get_cache().remove(&s("gt_shipyard_q1"));
            }
            if player.get_cache().has_key(&s("gt_shipyard_q2")) {
                player.get_cache().remove(&s("gt_shipyard_q2"));
            }
        })
    }
    pub fn shipyard_password_menu3<'a>(&'a self, player: &'a Player, worker: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let menu: i32 = Functions::multi(player, &arr!([s("mon"), s("min"), s("men")])).await;
            if menu == 0 {
                self.wrong_shipyard_password(player, worker).await;
            } else if menu == 1 {
                if player.get_cache().has_key(&s("gt_shipyard_q1")) && player.get_cache().has_key(&s("gt_shipyard_q2")) {
                    player.get_cache().remove(&s("gt_q1"));
                    player.get_cache().remove(&s("gt_q2"));
                    Functions::say_3(player, worker, &arr!([s("ka lu min")])).await;
                    Functions::npcsay(player, worker, &arr!([s("i'm sorry to have kept you"), s("but obviously high security is essential")])).await;
                    player.teleport(402, 760);
                    player.message(&s("the worker opens the gate"));
                    player.message(&s("you walk through"));
                    Functions::npcsay(player, worker, &arr!([s("you'll need to speak to the foreman"), s("he's on the pier, it'll give you a chance.."), s("...to see the fleet")])).await;
                }
            } else if menu == 2 {
                self.wrong_shipyard_password(player, worker).await;
            }
        })
    }
    pub fn strange_translation_box(&self, player: &Player) {
        ActionSender::send_box(player, &s("@yel@x@red@z@yel@ql@red@:v@yel@ha @red@za@yel@:v@red@ql@yel@::: @red@h:@yel@xa@red@lat@yel@x @red@vo@yel@xa@red@ha@yel@qa@red@sol @yel@sol@red@:::@yel@:v@red@va% %@yel@qa@red@:v@yel@::@red@::: @yel@x@red@z@yel@ql@red@:v@yel@ha @red@qe@yel@:v@red@ha @yel@qe@red@:v@yel@za@red@ho@yel@ha@red@xa@yel@:v @red@qi@yel@ho@red@za@yel@vo% %@red@qe@yel@:v@red@za@yel@ho@red@ha@yel@xa@red@:v @yel@qi@red@ho@yel@za@red@vo@yel@sol @red@h:@yel@xa@red@va@yel@va @red@vo@yel@xa@red@va@yel@va @yel@lat@red@qi@yel@:::@red@:::"), true);
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return DataConversions::in_array(&arr!([GrandTree::GLOUGHS_CUPBOARD_OPEN, GrandTree::GLOUGHS_CUPBOARD_CLOSED, GrandTree::TREE_LADDER_UP, GrandTree::TREE_LADDER_DOWN, GrandTree::SHIPYARD_GATE, GrandTree::GLOUGH_CHEST_CLOSED, GrandTree::WATCH_TOWER_UP, GrandTree::WATCH_TOWER_DOWN, GrandTree::WATCH_TOWER_STONE_STAND, GrandTree::ROOT_ONE, GrandTree::ROOT_TWO, GrandTree::ROOT_THREE, GrandTree::PUSH_ROOT, GrandTree::PUSH_ROOT_BACK]), obj.get_id()) || obj.get_id() == GrandTree::STRONGHOLD_GATE && player.get_quest_stage_questinterface(&self.up()) == 0;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == GrandTree::GLOUGHS_CUPBOARD_OPEN || obj.get_id() == GrandTree::GLOUGHS_CUPBOARD_CLOSED {
                if command.equals_ignore_case(&s("open")) {
                    Functions::open_cupboard(obj, player, GrandTree::GLOUGHS_CUPBOARD_OPEN);
                } else if command.equals_ignore_case(&s("close")) {
                    Functions::close_cupboard(obj, player, GrandTree::GLOUGHS_CUPBOARD_CLOSED);
                } else {
                    Functions::mes(&arr!([s("you search the cupboard")]));
                    Functions::delay_1(3).await;
                    if player.get_quest_stage_questinterface(&self.up()) == 6 {
                        Functions::mes(&arr!([s("inside you find glough's journal")]));
                        Functions::delay_1(3).await;
                        Functions::give(player, ItemId::GLOUGHS_JOURNAL.id(), 1);
                        player.update_quest_stage_questinterface_int(&self.up(), 7);
                    } else {
                        Functions::mes(&arr!([s("but find nothing of interest")]));
                        Functions::delay_1(3).await;
                    }
                }
            } else if obj.get_id() == GrandTree::TREE_LADDER_UP {
                player.message(&s("you climb up the ladder"));
                player.teleport_3(417, 2994, false);
            } else if obj.get_id() == GrandTree::TREE_LADDER_DOWN {
                player.message(&s("you climb down the ladder"));
                player.teleport_3(415, 2051, false);
            } else if obj.get_id() == GrandTree::SHIPYARD_GATE {
                if player.get_y() >= 762 {
                    if player.get_quest_stage_questinterface(&self.up()) >= 8 && player.get_quest_stage_questinterface(&self.up()) <= 9 {
                        Functions::mes(&arr!([s("the gate is locked")]));
                        Functions::delay_1(3).await;
                        let worker: Npc = Functions::ifnearvisnpc(player, NpcId::SHIPYARD_WORKER_ENTRANCE.id(), 5);
                        if !worker.is_null() {
                            Functions::npcsay(player, &worker, &arr!([s("hey you, what are you up to?")])).await;
                            Functions::say_3(player, &worker, &arr!([s("i'm trying to open the gate")])).await;
                            Functions::npcsay(player, &worker, &arr!([s("i can see that, but why?")])).await;
                            let options: List<Str> = List::<Str>::new();
                            let option_check_working: Str = s("i've come to check that you're working safley");
                            options.add(&option_check_working);
                            let option_quest: Str = s("glough sent me");
                            if player.get_quest_stage_questinterface(&self.up()) == 8 {
                                options.add(&option_quest);
                            }
                            let option_just_looking: Str = s("i just fancied looking around");
                            options.add(&option_just_looking);
                            let final_options: Array<Str> = Array::<Str>::new(options.size());
                            let option: i32 = Functions::multi_3(player, &worker, &options.to_array_in(&final_options)).await;
                            if option == -1 {
                                return;
                            }
                            if options.get(option).equals_ignore_case(&option_check_working) {
                                Functions::npcsay(player, &worker, &arr!([s("what business is that of yours?")])).await;
                                Functions::say_3(player, &worker, &arr!([s("as a runescape resident i have a right to know")])).await;
                                Functions::npcsay(player, &worker, &arr!([s("get out of here before you get a beating")])).await;
                                Functions::say_3(player, &worker, &arr!([s("that's not very friendly")])).await;
                                Functions::npcsay(player, &worker, &arr!([s("right, i'll show you friendly")])).await;
                                worker.set_chasing(player);
                            } else if options.get(option).equals_ignore_case(&option_quest) {
                                Functions::npcsay(player, &worker, &arr!([s("hmm, really, what for?")])).await;
                                Functions::say_3(player, &worker, &arr!([s("your wasting my time, take me to your superior")])).await;
                                Functions::npcsay(player, &worker, &arr!([s("ok, i can let you in but i need the password")])).await;
                                let menu: i32 = Functions::multi(player, &arr!([s("Ka"), s("ko"), s("ke")])).await;
                                if menu == 0 {
                                    if !player.get_cache().has_key(&s("gt_shipyard_q1")) {
                                        player.get_cache().store(&s("gt_shipyard_q1"), Some(true));
                                    }
                                    self.shipyard_password_menu2(player, &worker).await;
                                } else if menu == 1 {
                                    self.shipyard_password_menu2(player, &worker).await;
                                } else if menu == 2 {
                                    self.shipyard_password_menu2(player, &worker).await;
                                }
                            } else if options.get(option).equals_ignore_case(&option_just_looking) {
                                Functions::npcsay(player, &worker, &arr!([s("this isn't a museum"), s("leave now")])).await;
                                Functions::say_3(player, &worker, &arr!([s("i'll leave when i choose")])).await;
                                Functions::npcsay(player, &worker, &arr!([s("we'll see")])).await;
                                worker.set_chasing(player);
                            }
                        } else {
                            Functions::mes(&arr!([s("the gate is locked")]));
                            Functions::delay_1(3).await;
                        }
                    } else {
                        Functions::mes(&arr!([s("the gate is locked")]));
                        Functions::delay_1(3).await;
                    }
                } else {
                    player.message(&s("you open the gate"));
                    player.message(&s("and walk through"));
                    Functions::do_gate_3(player, obj, 623).await;
                    player.teleport(401, 763);
                }
            } else if obj.get_id() == GrandTree::STRONGHOLD_GATE {
                if player.get_y() <= 531 || player.get_quest_stage_questinterface(&self.up()) != 0 {
                    Functions::do_gate_3(player, obj, 181).await;
                } else {
                    if player.get_cache().has_key(&s("helped_femi")) {
                        Functions::do_gate_3(player, obj, 181).await;
                    } else {
                        let femi: Npc = Functions::ifnearvisnpc(player, NpcId::FEMI.id(), 10);
                        if !femi.is_null() {
                            Functions::npcsay(player, &femi, &arr!([s("hello there")])).await;
                            Functions::say_3(player, &femi, &arr!([s("hi")])).await;
                            Functions::npcsay(player, &femi, &arr!([s("could you help me lift this barrel"), s("it's really heavy")])).await;
                            let menu: i32 = Functions::multi_3(player, &femi, &arr!([s("sorry i'm a bit busy"), s("ok then")])).await;
                            if menu == 0 {
                                Functions::npcsay(player, &femi, &arr!([s("oh, ok, i'll do it myself")])).await;
                                player.get_cache().store(&s("helped_femi"), Some(false));
                            } else if menu == 1 {
                                Functions::npcsay(player, &femi, &arr!([s("thanks traveller")])).await;
                                Functions::mes(&arr!([s("you help the gnome lift the barrel")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("it's very heavy and quite hard work")]));
                                Functions::delay_1(3).await;
                                Functions::npcsay(player, &femi, &arr!([s("thanks again friend")])).await;
                                player.get_cache().store(&s("helped_femi"), Some(true));
                            }
                        } else {
                            player.message(&s("the little gnome is busy at the moment"));
                        }
                    }
                }
            } else if obj.get_id() == GrandTree::GLOUGH_CHEST_CLOSED {
                Functions::mes(&arr!([s("the chest is locked...")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("...you need a key")]));
                Functions::delay_1(3).await;
            } else if obj.get_id() == GrandTree::WATCH_TOWER_UP {
                if player.get_fatigue() >= 150000 {
                    player.message(&s("you are too tired to climb up the tower"));
                } else if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) >= 25 {
                    player.message(&s("you jump up and grab hold of the platform"));
                    player.teleport(710, 2364);
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 30, true);
                    Functions::delay_1(5).await;
                    player.message(&s("and pull yourself up"));
                } else {
                    player.message(&s("You need an agility level of 25 to climb up the platform"));
                }
            } else if obj.get_id() == GrandTree::WATCH_TOWER_DOWN {
                Functions::mes(&arr!([s("you climb down the tower")]));
                Functions::delay_1(3).await;
                player.teleport(712, 1420);
                Functions::mes(&arr!([s("and drop to the platform below")]));
                Functions::delay_1(3).await;
            } else if obj.get_id() == GrandTree::WATCH_TOWER_STONE_STAND {
                if player.get_quest_stage_questinterface(&self.up()) == 15 || player.get_quest_stage_questinterface(&self.up()) == 16 || player.get_quest_stage_questinterface(&self.up()) == -1 {
                    Functions::mes(&arr!([s("you squeeze down the inner of the tree trunk")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("you drop out of the bottom onto a mud floor")]));
                    Functions::delay_1(3).await;
                    player.teleport(711, 3306);
                    return;
                }
                Functions::mes(&arr!([s("you push down on the pillar")]));
                Functions::delay_1(3).await;
                player.message(&s("you feel it shift downwards slightly"));
                Functions::delay_1(4).await;
                if player.get_cache().has_key(&s("pebble_1")) && player.get_cache().has_key(&s("pebble_2")) && player.get_cache().has_key(&s("pebble_3")) && player.get_cache().has_key(&s("pebble_4")) || player.get_quest_stage_questinterface(&self.up()) == 14 {
                    if player.get_cache().has_key(&s("pebble_1")) {
                        player.get_cache().remove(&s("pebble_1"));
                    }
                    if player.get_cache().has_key(&s("pebble_2")) {
                        player.get_cache().remove(&s("pebble_2"));
                    }
                    if player.get_cache().has_key(&s("pebble_3")) {
                        player.get_cache().remove(&s("pebble_3"));
                    }
                    if player.get_cache().has_key(&s("pebble_4")) {
                        player.get_cache().remove(&s("pebble_4"));
                    }
                    if player.get_quest_stage_questinterface(&self.up()) == 13 {
                        player.update_quest_stage_questinterface_int(&self.up(), 14);
                    }
                    player.message(&s("the pillar shifts back revealing a ladder"));
                    Functions::delay_1(4).await;
                    Functions::mes(&arr!([s("it seems to lead down through the tree trunk")]));
                    Functions::delay_1(3).await;
                    let menu: i32 = Functions::multi(player, &arr!([s("climb down"), s("come back later")])).await;
                    if menu == 0 {
                        Functions::mes(&arr!([s("you squeeze down the inner of the tree trunk")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("you drop out of the bottom onto a mud floor")]));
                        Functions::delay_1(3).await;
                        player.teleport(711, 3306);
                        Functions::mes(&arr!([s("around you, you can see piles of strange looking rocks")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("you here the sound of small footsteps coming from the darkness")]));
                        Functions::delay_1(3).await;
                        let n: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::GLOUGH_UNDERGROUND.id(), 709, 3306, TimeUnit::SECONDS.to_millis(63) as i32);
                        Functions::npcsay(player, &n, &arr!([s("you really are becoming a headache"), s("well, at least now you can die knowing you were right"), s("it will save me having to hunt you down"), s("like all the over human filth of runescape")])).await;
                        Functions::say_3(player, &n, &arr!([s("you're crazy glough")])).await;
                        Functions::npcsay(player, &n, &arr!([s("i'm angry, you think you're so special"), s("well, soon you'll see, the gnome's are ready to fight"), s("in three weeks this tree will be dead wood"), s("in ten weeks it will be 30 battleships"), s("ready to finally rid the world of the disease called humanity")])).await;
                        Functions::say_3(player, &n, &arr!([s("what makes you think i'll let you get away with it?")])).await;
                        Functions::npcsay(player, &n, &arr!([s("ha, do you think i would challange you humans alone"), s("fool.....meet my little friend")])).await;
                        Functions::mes(&arr!([s("from the darkness you hear a deep growl")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("and the sound of heavy footsteps")]));
                        Functions::delay_1(3).await;
                        let demon: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::BLACK_DEMON_GRANDTREE.id(), 709, 3306, TimeUnit::SECONDS.to_millis(250) as i32);
                        if !demon.is_null() {
                            Functions::npc_yell(player, &demon, &arr!([s("grrrrr")]));
                            demon.set_chasing(player);
                        }
                    } else if menu == 1 {
                        player.message(&s("you decide to come back later"));
                    }
                } else {
                    player.message(&s("you here some noise below the pillar..."));
                    player.message(&s("...but nothing seems to happen"));
                }
            } else if obj.get_id() == GrandTree::ROOT_ONE || obj.get_id() == GrandTree::ROOT_TWO || obj.get_id() == GrandTree::ROOT_THREE {
                Functions::mes(&arr!([s("you search the root...")]));
                Functions::delay_1(3).await;
                if obj.get_id() == GrandTree::ROOT_THREE {
                    if player.get_quest_stage_questinterface(&self.up()) == 16 {
                        if !player.get_carried_items().has_catalog_id_2(ItemId::DACONIA_ROCK.id(), &Optional::<Option<bool>>::empty()) {
                            Functions::mes(&arr!([s("and find a small glowing rock")]));
                            Functions::delay_1(3).await;
                            Functions::give(player, ItemId::DACONIA_ROCK.id(), 1);
                        } else {
                            Functions::mes(&arr!([s("but find nothing")]));
                            Functions::delay_1(3).await;
                        }
                    } else {
                        Functions::mes(&arr!([s("...but find nothing")]));
                        Functions::delay_1(3).await;
                    }
                } else {
                    Functions::mes(&arr!([s("...but find nothing")]));
                    Functions::delay_1(3).await;
                }
            } else if obj.get_id() == GrandTree::PUSH_ROOT || obj.get_id() == GrandTree::PUSH_ROOT_BACK {
                Functions::mes(&arr!([s("you push the roots")]));
                Functions::delay_1(3).await;
                if player.get_quest_stage_questinterface(&self.up()) == -1 {
                    Functions::mes(&arr!([s("they wrap around your arms")]));
                    Functions::delay_1(3).await;
                    player.message(&s("and drag you deeper forwards"));
                    if obj.get_id() == GrandTree::PUSH_ROOT_BACK {
                        player.teleport(700, 3280);
                    } else {
                        player.teleport(701, 3278);
                    }
                } else {
                    Functions::mes(&arr!([s("they don't seem to mind")]));
                    Functions::delay_1(3).await;
                }
            }
        })
    }
    pub fn block_attack_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::CHARLIE.id() || n.get_id() == NpcId::SHIPYARD_FOREMAN_HUT.id() && player.get_quest_stage_questinterface(&self.up()) == 10;
    }
    pub fn on_attack_npc<'a>(&'a self, player: &'a Player, affectedmob: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if affectedmob.get_id() == NpcId::CHARLIE.id() {
                player.message(&s("you can't attack through the bars"));
            } else if affectedmob.get_id() == NpcId::SHIPYARD_FOREMAN_HUT.id() && player.get_quest_stage_questinterface(&self.up()) == 10 {
                player.message(&s("the forman is too busy to talk"));
            }
        })
    }
    pub fn block_kill_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::SHIPYARD_FOREMAN_HUT.id() || n.get_id() == NpcId::BLACK_DEMON_GRANDTREE.id();
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::SHIPYARD_FOREMAN_HUT.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 9 {
                    Functions::mes(&arr!([s("you kill the foreman")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("inside his pocket you find an invoice..")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("it seems to be an order for timber")]));
                    Functions::delay_1(3).await;
                    Functions::give(player, ItemId::INVOICE.id(), 1);
                    player.update_quest_stage_questinterface_int(&self.up(), 10);
                }
            } else if n.get_id() == NpcId::BLACK_DEMON_GRANDTREE.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 14 {
                    Functions::mes(&arr!([s("the beast slumps to the floor")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("glough has fled")]));
                    Functions::delay_1(3).await;
                    player.update_quest_stage_questinterface_int(&self.up(), 15);
                    let flee_glough: Npc = Functions::ifnearvisnpc(player, NpcId::GLOUGH_UNDERGROUND.id(), 15);
                    if !flee_glough.is_null() {
                        flee_glough.remove();
                    }
                }
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == GrandTree::GLOUGH_CHEST_CLOSED && item.get_catalog_id() == ItemId::GLOUGHS_KEY.id() || obj.get_id() == GrandTree::WATCH_TOWER_STONE_STAND && (item.get_catalog_id() == ItemId::PEBBLE_3.id() || item.get_catalog_id() == ItemId::PEBBLE_2.id() || item.get_catalog_id() == ItemId::PEBBLE_4.id() || item.get_catalog_id() == ItemId::PEBBLE_1.id());
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == GrandTree::GLOUGH_CHEST_CLOSED && item.get_catalog_id() == ItemId::GLOUGHS_KEY.id() {
                Functions::mes(&arr!([s("the key fits the chest")]));
                Functions::delay_1(3).await;
                player.message(&s("you open the chest"));
                player.message(&s("and search it..."));
                Functions::changeloc_3(obj, 640 * 5, GrandTree::GLOUGH_CHEST_OPEN);
                Functions::mes(&arr!([s("inside you find some paper work")]));
                Functions::delay_1(3).await;
                player.message(&s("and an old gnome tongue translation book"));
                Functions::give(player, ItemId::GLOUGHS_NOTES.id(), 1);
                Functions::give(player, ItemId::TREE_GNOME_TRANSLATION.id(), 1);
                if player.get_quest_stage_questinterface(&self.up()) == 11 {
                    player.update_quest_stage_questinterface_int(&self.up(), 12);
                }
                Functions::mes(&arr!([s("you close the chest")]));
                Functions::delay_1(3).await;
                if player.get_cache().has_key(&s("helped_femi")) && player.get_quest_stage_questinterface(&self.up()) > 10 {
                    player.get_cache().remove(&s("helped_femi"));
                }
            } else if obj.get_id() == GrandTree::WATCH_TOWER_STONE_STAND && (item.get_catalog_id() == ItemId::PEBBLE_3.id() || item.get_catalog_id() == ItemId::PEBBLE_2.id() || item.get_catalog_id() == ItemId::PEBBLE_4.id() || item.get_catalog_id() == ItemId::PEBBLE_1.id()) {
                Functions::mes(&arr!([s("on top are four pebble size indents")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("they span from left to right")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("you place the pebble...")]));
                Functions::delay_1(3).await;
                let menu: i32 = Functions::multi(player, &arr!([s("To the far left"), s("Centre left"), s("Centre right"), s("To the far right")])).await;
                if menu == 0 {
                    Functions::mes(&arr!([s("you place the pebble in the indent")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("it crumbles into dust")]));
                    Functions::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                    if item.get_catalog_id() == ItemId::PEBBLE_1.id() {
                        if !player.get_cache().has_key(&s("pebble_1")) {
                            player.get_cache().store(&s("pebble_1"), Some(true));
                        }
                    }
                } else if menu == 1 {
                    Functions::mes(&arr!([s("you place the pebble in the indent")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("it crumbles into dust")]));
                    Functions::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                    if item.get_catalog_id() == ItemId::PEBBLE_2.id() {
                        if !player.get_cache().has_key(&s("pebble_2")) {
                            player.get_cache().store(&s("pebble_2"), Some(true));
                        }
                    }
                } else if menu == 2 {
                    Functions::mes(&arr!([s("you place the pebble in the indent")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("it crumbles into dust")]));
                    Functions::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                    if item.get_catalog_id() == ItemId::PEBBLE_3.id() {
                        if !player.get_cache().has_key(&s("pebble_3")) {
                            player.get_cache().store(&s("pebble_3"), Some(true));
                        }
                    }
                } else if menu == 3 {
                    Functions::mes(&arr!([s("you place the pebble in the indent")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("it crumbles into dust")]));
                    Functions::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                    if item.get_catalog_id() == ItemId::PEBBLE_4.id() {
                        if !player.get_cache().has_key(&s("pebble_4")) {
                            player.get_cache().store(&s("pebble_4"), Some(true));
                        }
                    }
                }
            }
        })
    }
}
