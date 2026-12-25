// Translated from com.openrsc.server.plugins.authentic.quests.members.Waterfall_Quest by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WaterfallQuest(WaterfallQuestFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.Waterfall_Quest" [QuestInterface, TalkNpcTrigger, OpLocTrigger, UseLocTrigger, OpInvTrigger, OpBoundTrigger, UseBoundTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| WaterfallQuest::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| WaterfallQuest::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| WaterfallQuest::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| WaterfallQuest::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| WaterfallQuest::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| WaterfallQuest::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| WaterfallQuest::of(this).block_talk_npc(player, n);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| WaterfallQuest::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| WaterfallQuest::of(this).on_op_loc(player, obj, command);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| WaterfallQuest::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| WaterfallQuest::of(this).on_use_loc(player, obj, item);
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| WaterfallQuest::of(this).block_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, i, command| WaterfallQuest::of(this).on_op_inv(player, inv_index, i, command);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| WaterfallQuest::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| WaterfallQuest::of(this).on_op_bound(player, obj, click);
        USE_BOUND_TRIGGER_BLOCK_USE_BOUND: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| WaterfallQuest::of(this).block_use_bound(player, obj, item);
        USE_BOUND_TRIGGER_ON_USE_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| WaterfallQuest::of(this).on_use_bound(player, obj, item);
    }
}

impl WaterfallQuest {
    pub const BAXTORIAN_CUPBOARD_OPEN: i32 = 507;
    pub const BAXTORIAN_CUPBOARD_CLOSED: i32 = 506;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::WATERFALL_QUEST;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Waterfall Quest (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::WATERFALL_QUEST().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let reward: QuestReward = Quest::WATERFALL_QUEST().get().reward();
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            player.message(&s("you have completed the Baxtorian waterfall quest"));
            {
                let mut i: i32 = 473;
                while i < 478 {
                    {
                        let y: i32 = 32;
                        while i < 34 {
                            if player.get_cache().has_key(&cat!("waterfall_", i, "_", y)) {
                                player.get_cache().remove(&cat!("waterfall_", i, "_", y));
                            }
                            i += 1;
                        }
                    }
                    i += 1;
                }
            }
            Functions::give(player, ItemId::MITHRIL_SEED.id(), 40);
            Functions::give(player, ItemId::GOLD_BAR.id(), 2);
            Functions::give(player, ItemId::DIAMOND.id(), 2);
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::ALMERA.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("hello madam")])).await;
                        Functions::npcsay(player, n, &arr!([s("ah, hello there"), s("nice to see an outsider for a change"), s("are you busy young man?, i have a problem")])).await;
                        let option: i32 = Functions::multi_3(player, n, &arr!([s("i'm afraid i'm in a rush"), s("how can i help?")])).await;
                        if option == 0 {
                            Functions::npcsay(player, n, &arr!([s("oh okay, never mind")])).await;
                        } else if option == 1 {
                            Functions::npcsay(player, n, &arr!([s("it's my son hudon, he's always getting into trouble"), s("the boy's convinced there's hidden treasure in the river"), s("and i'm a bit worried about his safety"), s("the poor lad can't even swim")])).await;
                            Functions::say_3(player, n, &arr!([s("i could go and take a look for you if you like")])).await;
                            Functions::npcsay(player, n, &arr!([s("would you kind sir?"), s("you can use the small raft out back if you wish"), s("do be careful, the current down stream is very strong")])).await;
                            player.update_quest_stage_questinterface_int(&self.up(), 1);
                        }
                    }
                    1 => {
                        Functions::say_3(player, n, &arr!([s("hello almera")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello brave adventurer"), s("have you seen my boy yet?")])).await;
                        Functions::say_3(player, n, &arr!([s("i'm afraid not, but i'm sure he hasn't gone far")])).await;
                        Functions::npcsay(player, n, &arr!([s("i do hope so"), s("you can't be too careful these days")])).await;
                    }
                    2 => {
                        Functions::npcsay(player, n, &arr!([s("well hello, you're still around then")])).await;
                        Functions::say_3(player, n, &arr!([s("i saw hudon by the river but he refused to come back with me")])).await;
                        Functions::npcsay(player, n, &arr!([s("yes he told me"), s("the foolish lad came in drenched to the bone"), s("he had fallen into the waterfall, lucky he wasn't killed"), s("now he can spend the rest of the summer in his room")])).await;
                        Functions::say_3(player, n, &arr!([s("any ideas on what i could do while i'm here?")])).await;
                        Functions::npcsay(player, n, &arr!([s("why don't you visit the tourist centre south of the waterfall?")])).await;
                    }
                    3 => {
                        Functions::say_3(player, n, &arr!([s("hello again almera")])).await;
                        Functions::npcsay(player, n, &arr!([s("well hello again brave adventurer"), s("are you enjoying the tranquil scenery of these parts?")])).await;
                        Functions::say_3(player, n, &arr!([s("yes, very relaxing")])).await;
                        Functions::npcsay(player, n, &arr!([s("well i'm glad to hear it"), s("the authorities wanted to dig up this whole area for a mine"), s("but the few locals who lived here wouldn't budge and they gave up")])).await;
                        Functions::say_3(player, n, &arr!([s("good for you")])).await;
                        Functions::npcsay(player, n, &arr!([s("good for all of us")])).await;
                    }
                    4 | -1 => {
                        Functions::say_3(player, n, &arr!([s("hello almera")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello adventurer"), s("how's your treasure hunt going?")])).await;
                        Functions::say_3(player, n, &arr!([s("oh, i'm just sight seeing")])).await;
                        Functions::npcsay(player, n, &arr!([s("no adventurer stays here this long just to sight see"), s("but your business is yours alone"), s("if you need to use the raft go ahead"), s("but please try not crash it this time")])).await;
                        Functions::say_3(player, n, &arr!([s("thanks almera")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::HUDON.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("what do you want?")])).await;
                        Functions::say_3(player, n, &arr!([s("nothing, just passing by")])).await;
                    }
                    1 => {
                        Functions::say_3(player, n, &arr!([s("Hello hudon"), s("hello son, are you alright?")])).await;
                        Functions::npcsay(player, n, &arr!([s("don't play nice with me"), s("i know your looking for the treasure to")])).await;
                        Functions::say_3(player, n, &arr!([s("your mother sent me to find you hudon")])).await;
                        Functions::npcsay(player, n, &arr!([s("i'll go home when i've found the treasure"), s("i'm going to be a rich rich man")])).await;
                        Functions::say_3(player, n, &arr!([s("where is this treasure you talk of?")])).await;
                        Functions::npcsay(player, n, &arr!([s("just because i'm small doesn't mean i'm dumb"), s("if i told you, then you'd take it all for yourself")])).await;
                        Functions::say_3(player, n, &arr!([s("maybe i could help?")])).await;
                        Functions::npcsay(player, n, &arr!([s("if you want to help go and tell my mother that i won't be back for a while")])).await;
                        Functions::mes(&arr!([s("hudon is refusing to leave the waterfall")]));
                        Functions::delay_1(3).await;
                        Functions::say_3(player, n, &arr!([s("ok i'll leave you to it")])).await;
                        player.update_quest_stage_questinterface_int(&self.up(), 2);
                    }
                    2 => {
                        Functions::say_3(player, n, &arr!([s("so your still here")])).await;
                        Functions::npcsay(player, n, &arr!([s("i'll find that treasure soon"), s("just you wait and see")])).await;
                    }
                    3 => {
                        Functions::say_3(player, n, &arr!([s("hello hudon")])).await;
                        Functions::npcsay(player, n, &arr!([s("oh it's you"), s("trying to find my treasure again are you?")])).await;
                        Functions::say_3(player, n, &arr!([s("i didn't know it belonged to you")])).await;
                        Functions::npcsay(player, n, &arr!([s("it will do when i find it"), s("i just need to get into this blasted waterfall"), s("i've been washed downstream three times already")])).await;
                    }
                    4 => {
                        Functions::say_3(player, n, &arr!([s("hello again")])).await;
                        Functions::npcsay(player, n, &arr!([s("not you still, why don't you give up?")])).await;
                        Functions::say_3(player, n, &arr!([s("and miss all the fun!")])).await;
                        Functions::npcsay(player, n, &arr!([s("you do understand that anything you find you have to share it with me")])).await;
                        Functions::say_3(player, n, &arr!([s("why's that?")])).await;
                        Functions::npcsay(player, n, &arr!([s("because i told you about the treasure")])).await;
                        Functions::say_3(player, n, &arr!([s("well, i wouldn't count on it")])).await;
                        Functions::npcsay(player, n, &arr!([s("that's not fair")])).await;
                        Functions::say_3(player, n, &arr!([s("neither is life kid")])).await;
                    }
                    -1 => {
                        Functions::say_3(player, n, &arr!([s("hello again")])).await;
                        Functions::npcsay(player, n, &arr!([s("you stole my treasure i saw you")])).await;
                        Functions::say_3(player, n, &arr!([s("i'll make sure it goes to a good cause")])).await;
                        Functions::npcsay(player, n, &arr!([s("hmmmm")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::GERALD.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 0 {
                    Functions::say_3(player, n, &arr!([s("hello there")])).await;
                    Functions::npcsay(player, n, &arr!([s("good day to you traveller"), s("are you here to fish or just looking around?"), s("i've caught some beauties down here")])).await;
                    Functions::say_3(player, n, &arr!([s("really")])).await;
                    Functions::npcsay(player, n, &arr!([s("the last one was this big")])).await;
                    Functions::mes(&arr!([s("gerald stretches his arms out to full width")]));
                    Functions::delay_1(3).await;
                } else {
                    Functions::say_3(player, n, &arr!([s("hello")])).await;
                    Functions::npcsay(player, n, &arr!([s("hello traveller"), s("are you here to fish or to hunt for treasure?")])).await;
                    Functions::say_3(player, n, &arr!([s("why do you say that?")])).await;
                    Functions::npcsay(player, n, &arr!([s("adventurers pass through here every week"), s("they never find anything though")])).await;
                }
            } else if n.get_id() == NpcId::HADLEY.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 0 || player.get_quest_stage_questinterface(&self.up()) == 1 {
                    self.hadley_alt_dialogue(player, n, WaterfallQuestHADLEY::ALL).await;
                } else if player.get_carried_items().has_catalog_id_2(ItemId::BOOK_ON_BAXTORIAN.id(), &Optional::of(&Some(false))) {
                    self.hadley_book_dialogue(player, n).await;
                } else {
                    self.hadley_main_dialogue(player, n, WaterfallQuestHADLEY::ALL).await;
                }
            } else if n.get_id() == NpcId::GOLRIE.id() {
                if !player.get_carried_items().has_catalog_id_2(ItemId::GLARIALS_PEBBLE.id(), &Optional::of(&Some(false))) {
                    Functions::say_3(player, n, &arr!([s("is your name golrie?")])).await;
                    Functions::npcsay(player, n, &arr!([s("that's me"), s("i've been stuck in here for weeks"), s("those goblins are trying to steal my families heirlooms"), s("my grandad gave me all sorts of old junk")])).await;
                    Functions::say_3(player, n, &arr!([s("do you mind if i have a look?")])).await;
                    Functions::npcsay(player, n, &arr!([s("no, of course not")])).await;
                    Functions::mes(&arr!([s("mixed with the junk on the floor")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("you find glarials pebble")]));
                    Functions::delay_1(3).await;
                    Functions::give(player, ItemId::GLARIALS_PEBBLE.id(), 1);
                    Functions::say_3(player, n, &arr!([s("could i take this old pebble?")])).await;
                    Functions::npcsay(player, n, &arr!([s("oh that, yes have it"), s("it's just some old elven junk i believe")])).await;
                    player.get_carried_items().remove(&Item::new(ItemId::LARGE_KEY.id()));
                    Functions::mes(&arr!([s("you give golrie the key")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, n, &arr!([s("well thanks again for the key"), s("i think i'll wait in here until those goblins get bored and leave")])).await;
                    Functions::say_3(player, n, &arr!([s("okay, take care golrie")])).await;
                    if !player.get_cache().has_key(&s("golrie_key")) {
                        player.get_cache().store(&s("golrie_key"), Some(true));
                    }
                } else {
                    Functions::say_3(player, n, &arr!([s("is your name golrie?")])).await;
                    Functions::npcsay(player, n, &arr!([s("that's me"), s("i've been stuck in here for weeks"), s("those goblins are trying to steal my families heirlooms"), s("my grandad gave me all sorts of old junk")])).await;
                    Functions::say_3(player, n, &arr!([s("do you mind if i have a look?")])).await;
                    Functions::npcsay(player, n, &arr!([s("no, of course not")])).await;
                    player.get_carried_items().remove(&Item::new(ItemId::LARGE_KEY.id()));
                    Functions::mes(&arr!([s("you find nothing of interest")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("you give golrie the key")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, n, &arr!([s("thanks a lot for the key traveller"), s("i think i'll wait in here until those goblins get bored and leave")])).await;
                    Functions::say_3(player, n, &arr!([s("okay, take care golrie")])).await;
                    if !player.get_cache().has_key(&s("golrie_key")) {
                        player.get_cache().store(&s("golrie_key"), Some(true));
                    }
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return DataConversions::in_array(&arr!([NpcId::ALMERA.id(), NpcId::HUDON.id(), NpcId::HADLEY.id(), NpcId::GERALD.id(), NpcId::GOLRIE.id()]), n.get_id());
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return DataConversions::in_array(&arr!([492, 486, 467, 469, WaterfallQuest::BAXTORIAN_CUPBOARD_OPEN, WaterfallQuest::BAXTORIAN_CUPBOARD_CLOSED, 481, 471, 479, 470, 480, 463, 462, 482, 464]), obj.get_id());
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 464 {
                Functions::mes(&arr!([s("you board the small raft")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("and push off down stream")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("the raft is pulled down stream by strong currents")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("you crash into a small land mound")]));
                Functions::delay_1(3).await;
                player.teleport_3(662, 463, false);
                let hudon: Npc = player.get_world().get_npc_5(NpcId::HUDON.id(), 0, 2000, 0, 2000);
                if !hudon.is_null() && player.get_quest_stage_questinterface(&self.up()) == 1 {
                    Functions::say_3(player, &hudon, &arr!([s("hello son, are you okay?")])).await;
                    Functions::npcsay(player, &hudon, &arr!([s("it looks like you need the help")])).await;
                    Functions::say_3(player, &hudon, &arr!([s("your mum sent me to find you")])).await;
                    Functions::npcsay(player, &hudon, &arr!([s("don't play nice with me")])).await;
                    Functions::npcsay(player, &hudon, &arr!([s("i know your looking for the treasure")])).await;
                    Functions::say_3(player, &hudon, &arr!([s("where is this treasure you talk of?")])).await;
                    Functions::npcsay(player, &hudon, &arr!([s("just because i'm small doesn't mean i'm dumb")])).await;
                    Functions::npcsay(player, &hudon, &arr!([s("if i told you, you would take it all for yourself")])).await;
                    Functions::say_3(player, &hudon, &arr!([s("maybe i could help")])).await;
                    Functions::npcsay(player, &hudon, &arr!([s("i'm fine alone")])).await;
                    player.update_quest_stage_questinterface_int(&self.up(), 2);
                    Functions::mes(&arr!([s("hudon is refusing to leave the waterfall")]));
                    Functions::delay_1(3).await;
                }
            } else if obj.get_id() == 463 || obj.get_id() == 462 || obj.get_id() == 482 {
                if command.equals(&s("jump to next")) {
                    Functions::mes(&arr!([s("the tree is too far off to jump to")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("you need someway to pull yourself across")]));
                    Functions::delay_1(3).await;
                } else if command.equals(&s("jump off")) {
                    Functions::mes(&arr!([s("you jump into the wild rapids")]));
                    Functions::delay_1(3).await;
                    player.teleport_3(654, 485, false);
                    player.damage(DataConversions::random(4, 10));
                    Functions::say_3(player, &null(), &arr!([s("ouch!")])).await;
                    Functions::mes(&arr!([s("you tumble over the water fall")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("and are washed up by the river side")]));
                    Functions::delay_1(3).await;
                }
            } else if obj.get_id() == 469 {
                Functions::mes(&arr!([s("you jump into the wild rapids below")]));
                Functions::delay_1(3).await;
                player.teleport_3(654, 485, false);
                player.damage(DataConversions::random(4, 10));
                Functions::say_3(player, &null(), &arr!([s("ouch!")])).await;
                Functions::mes(&arr!([s("you tumble over the water fall")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("and are washed up by the river side")]));
                Functions::delay_1(3).await;
            } else if obj.get_id() == 470 {
                Functions::mes(&arr!([s("you search the bookcase")]));
                Functions::delay_1(3).await;
                if !player.get_carried_items().has_catalog_id(ItemId::BOOK_ON_BAXTORIAN.id()) {
                    Functions::mes(&arr!([s("and find a book named 'book on baxtorian'")]));
                    Functions::delay_1(3).await;
                    Functions::give(player, ItemId::BOOK_ON_BAXTORIAN.id(), 1);
                } else {
                    Functions::mes(&arr!([s("but find nothing of interest")]));
                }
                Functions::delay_1(3).await;
            } else if obj.get_id() == 481 {
                if player.get_quest_stage_questinterface(&self.up()) == 0 {
                    player.message(&s("the crate is empty"));
                    return;
                }
                Functions::mes(&arr!([s("you search the crate")]));
                Functions::delay_1(3).await;
                if !player.get_carried_items().has_catalog_id(ItemId::LARGE_KEY.id()) {
                    Functions::mes(&arr!([s("and find a large key")]));
                    Functions::delay_1(3).await;
                    Functions::give(player, ItemId::LARGE_KEY.id(), 1);
                } else {
                    player.message(&s("but find nothing"));
                }
            } else if obj.get_id() == 480 {
                let n: Npc = player.get_world().get_npc_5(NpcId::GOLRIE.id(), 663, 668, 3520, 3529);
                if player.get_quest_stage_questinterface(&self.up()) == 0 {
                    Functions::npcsay(player, &n, &arr!([s("what are you doing down here"), s("leave before you get yourself into trouble")])).await;
                    return;
                } else if player.get_location().get_y() <= 3529 {
                    Functions::do_gate(player, obj).await;
                    return;
                } else if player.get_location().get_y() >= 3530 && player.get_cache().has_key(&s("golrie_key")) || player.get_quest_stage_questinterface(&self.up()) == -1 {
                    player.message(&s("golrie has locked himself in"));
                    return;
                }
                if player.get_location().get_y() >= 3530 {
                    if !n.is_null() {
                        Functions::say_3(player, &n, &arr!([s("are you ok?")])).await;
                        Functions::npcsay(player, &n, &arr!([s("it's just those blasted hobgoblins"), s("i locked myself in here for protection"), s("but i've left the key somewhere"), s("and now i'm stuck")])).await;
                        if !player.get_carried_items().has_catalog_id(ItemId::LARGE_KEY.id()) {
                            Functions::say_3(player, &n, &arr!([s("okay, i'll have a look for a key")])).await;
                        } else {
                            Functions::say_3(player, &n, &arr!([s("i found a key")])).await;
                            Functions::npcsay(player, &n, &arr!([s("well don't wait all day"), s("give it a try")])).await;
                        }
                        return;
                    }
                }
            } else if obj.get_id() == 479 {
                Functions::mes(&arr!([s("the grave is covered in elven script")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("some of the writing is in common tongue, it reads")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("here lies glarial, wife of baxtorian")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("true friend of nature in life and death")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("may she now rest knowing")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("only visitors with peaceful intent can enter")]));
                Functions::delay_1(3).await;
            } else if obj.get_id() == WaterfallQuest::BAXTORIAN_CUPBOARD_OPEN || obj.get_id() == WaterfallQuest::BAXTORIAN_CUPBOARD_CLOSED {
                if command.equals_ignore_case(&s("open")) {
                    Functions::open_generic_object(obj, player, WaterfallQuest::BAXTORIAN_CUPBOARD_OPEN, &arr!([s("you open the cupboard")]));
                } else if command.equals_ignore_case(&s("close")) {
                    Functions::close_generic_object(obj, player, WaterfallQuest::BAXTORIAN_CUPBOARD_CLOSED, &arr!([s("you shut the cupboard")]));
                } else {
                    Functions::mes(&arr!([s("you search the cupboard")]));
                    Functions::delay_1(3).await;
                    if !player.get_carried_items().has_catalog_id_2(ItemId::GLARIALS_URN.id(), &Optional::<Option<bool>>::empty()) {
                        player.message(&s("and find a metel urn"));
                        Functions::give(player, ItemId::GLARIALS_URN.id(), 1);
                    } else {
                        player.message(&s("it's empty"));
                    }
                }
            } else if obj.get_id() == 467 {
                Functions::mes(&arr!([s("you search the coffin")]));
                Functions::delay_1(3).await;
                if !player.get_carried_items().has_catalog_id_2(ItemId::GLARIALS_AMULET.id(), &Optional::<Option<bool>>::empty()) {
                    Functions::mes(&arr!([s("inside you find a small amulet")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("you take the amulet and close the coffin")]));
                    Functions::delay_1(3).await;
                    Functions::give(player, ItemId::GLARIALS_AMULET.id(), 1);
                } else {
                    Functions::mes(&arr!([s("it's empty")]));
                    Functions::delay_1(3).await;
                }
            } else if obj.get_id() == 471 {
                Functions::mes(&arr!([s("the doors begin to open")]));
                Functions::delay_1(3).await;
                if player.get_carried_items().get_equipment().has_equipped(ItemId::GLARIALS_AMULET.id()) {
                    Functions::do_gate_3(player, obj, 63).await;
                    Functions::mes(&arr!([s("You go through the door")]));
                    Functions::delay_1(3).await;
                } else {
                    Functions::mes(&arr!([s("suddenly the corridor floods")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("flushing you back into the river")]));
                    Functions::delay_1(3).await;
                    player.teleport_3(654, 485, false);
                    player.damage(DataConversions::random(4, 10));
                    Functions::say_3(player, &null(), &arr!([s("ouch!")])).await;
                    Functions::mes(&arr!([s("you tumble over the water fall")]));
                    Functions::delay_1(3).await;
                }
            } else if obj.get_id() == 492 {
                Functions::mes(&arr!([s("you search the crate")]));
                Functions::delay_1(3).await;
                if !player.get_carried_items().has_catalog_id(ItemId::AN_OLD_KEY.id()) {
                    Functions::mes(&arr!([s("you find an old key")]));
                    Functions::delay_1(3).await;
                    Functions::give(player, ItemId::AN_OLD_KEY.id(), 1);
                } else {
                    player.message(&s("it is empty"));
                }
            } else if obj.get_id() == 135 {
                player.message(&s("the door is locked"));
            } else if obj.get_id() == 485 {
                if player.get_quest_stage_questinterface(&self.up()) == -1 {
                    Functions::mes(&arr!([s("the chalice is empty")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("it will not move")]));
                } else {
                    Functions::mes(&arr!([s("as you touch the chalice it tips over")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("it falls to the floor")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("you hear a gushing of water")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("water floods into the cavern")]));
                    Functions::delay_1(3).await;
                    player.damage(DataConversions::random(1, 10));
                    player.teleport_3(654, 485, false);
                    Functions::mes(&arr!([s("ouch!")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("you tumble over the water fall")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("and are washed up by the river side")]));
                    Functions::delay_1(3).await;
                }
            } else if obj.get_id() == 486 {
                player.message(&s("you walk through the doorway"));
                player.teleport_3(667, 3279, false);
            }
        })
    }
    pub fn hadley_book_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([s("hello there")])).await;
            Functions::npcsay(player, n, &arr!([s("i hope you're enjoying your stay"), s("there should be lots of useful infomation in that book"), s("places to go, people to see")])).await;
            let c_id: i32 = self.hadley_main_menu_options(player, n, WaterfallQuestHADLEY::ALL).await;
            if c_id >= 0 {
                self.hadley_main_dialogue(player, n, c_id).await;
            }
        })
    }
    pub fn hadley_main_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let mut c_id = c_id;
            if c_id == -1 {
                Functions::say_3(player, n, &arr!([s("hello there")])).await;
                Functions::npcsay(player, n, &arr!([s("are you on holiday?, if so you've come to the right place"), s("i'm hadley the tourist guide, anything you need to know just ask me"), s("we have some of the most unspoilt wildlife and scenery in runescape"), s("people come from miles around to fish in the clear lakes"), s("or to wander the beautiful hill sides")])).await;
                Functions::say_3(player, n, &arr!([s("it is quite pretty")])).await;
                Functions::npcsay(player, n, &arr!([s("surely pretty is an understatement kind sir"), s("beautiful, amazing or possibly life changing would be more suitable wording"), s("have your seen the baxtorian waterfall?"), s("it's named after the elf king who was buried beneath")])).await;
                c_id = self.hadley_main_menu_options(player, n, WaterfallQuestHADLEY::ALL).await;
            }
            if c_id == 0 {
                Functions::npcsay(player, n, &arr!([s("there are many myths about baxtorian"), s("One popular story is this"), s("after defending his kingdom against the invading dark forces from the west"), s("baxtorian returned to find his wife glarial had been captured by the enemy"), s("this destroyed baxtorian, after years of searching he reclused"), s("to the secret home he had made for glarial under the waterfall"), s("he never came out and it is told that only glarial could enter")])).await;
                Functions::say_3(player, n, &arr!([s("what happened to him?")])).await;
                Functions::npcsay(player, n, &arr!([s("oh, i don't know"), s("i believe we have some pages on him upstairs in our archives"), s("if you wish to look at them please be careful, they're all pretty delicate")])).await;
                c_id = self.hadley_main_menu_options(player, n, WaterfallQuestHADLEY::WHAT_HAPPENED).await;
            } else if c_id == 1 {
                Functions::npcsay(player, n, &arr!([s("there's a lovely spot for a picnic on the hill to the north east"), s("there lies a monument to the deceased elven queen glarial"), s("it really is quite pretty")])).await;
                Functions::say_3(player, n, &arr!([s("who was queen glarial?")])).await;
                Functions::npcsay(player, n, &arr!([s("baxtorians wife, the only person who could also enter the waterfall"), s("she was queen when this land was inhabited by elven kind"), s("glarial was kidnapped while buxtorian was away"), s("but they eventually recovered her body and brought her home to rest")])).await;
                Functions::say_3(player, n, &arr!([s("that's sad")])).await;
                Functions::npcsay(player, n, &arr!([s("true, i believe there's some information about her upstairs"), s("if you look at them please be careful")])).await;
                c_id = self.hadley_main_menu_options(player, n, WaterfallQuestHADLEY::WHERE_ELSE).await;
            } else if c_id == 2 {
                Functions::npcsay(player, n, &arr!([s("ha ha, another treasure hunter"), s("well if there is no one's been able to get to it"), s("they've been searching that river for decades, all to no avail")])).await;
                c_id = self.hadley_main_menu_options(player, n, WaterfallQuestHADLEY::IS_THERE_TREAS).await;
            } else if c_id == 3 {
                Functions::npcsay(player, n, &arr!([s("enjoy your visit")])).await;
                return;
            }
            if c_id >= 0 {
                self.hadley_main_dialogue(player, n, c_id).await;
            }
        })
    }
    pub fn hadley_main_menu_options<'a>(&'a self, player: &'a Player, n: &'a Npc, discard_op: i32) -> Later<'a, i32> {
        Box::pin(async move {
            let mut menu_opts: Array<Str> = null();
            let mut choice: i32 = 0;
            if discard_op == 0 {
                menu_opts = arr!([s("where else is worth visiting around here?"), s("is there treasure under the waterfall?"), s("thanks then, goodbye")]);
            } else if discard_op == 1 {
                menu_opts = arr!([s("can you tell me what happened to the elf king?"), s("is there treasure under the waterfall?"), s("thanks then, goodbye")]);
            } else if discard_op == 2 {
                menu_opts = arr!([s("can you tell me what happened to the elf king?"), s("where else is worth visiting around here?"), s("thanks then, goodbye")]);
            } else if discard_op == 3 {
                menu_opts = arr!([s("can you tell me what happened to the elf king?"), s("where else is worth visiting around here?"), s("is there treasure under the waterfall?")]);
            } else {
                menu_opts = arr!([s("can you tell me what happened to the elf king?"), s("where else is worth visiting around here?"), s("is there treasure under the waterfall?"), s("thanks then, goodbye")]);
            }
            choice = Functions::multi_3(player, n, &menu_opts).await;
            if discard_op != -1 && choice >= discard_op {
                choice = choice + 1;
            }
            return choice;
        })
    }
    pub fn hadley_alt_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let mut c_id = c_id;
            if c_id == -1 {
                Functions::say_3(player, n, &arr!([s("hello there")])).await;
                Functions::npcsay(player, n, &arr!([s("well hello, come in, come in"), s("my names hadley, i'm head of tourism here in hemenster"), s("there's some of the most unspoilt wildlife and scenery in runescape here"), s("people come from miles around to fish in the clear lakes"), s("or to wander the beautiful hill sides")])).await;
                Functions::say_3(player, n, &arr!([s("it is quite pretty")])).await;
                Functions::npcsay(player, n, &arr!([s("surely pretty is an understatement kind sir"), s("beautiful, amazing or possibly life changing would be more suitable wording"), s("have your seen the baxtorian waterfall"), s("it's quite a sight"), s("named after the elf king who was buried beneath")])).await;
                c_id = self.hadley_alt_menu_options(player, n, WaterfallQuestHADLEY::ALL).await;
            }
            if c_id == 0 {
                Functions::npcsay(player, n, &arr!([s("baxtorian, i guess he died a long long time ago"), s("it's quite sad really"), s("after defending his kingdom against the invading dark forces from the west"), s("baxtorian returned to find his beautiful wife glarial had been captured"), s("this destroyed baxtorian, after years of searching he became a recluse"), s("in the secret home he had made for glarial under the waterfall"), s("he never came out and to this day no one has managed to get in")])).await;
                Functions::say_3(player, n, &arr!([s("what happened to him?")])).await;
                Functions::npcsay(player, n, &arr!([s("no one knows")])).await;
                c_id = self.hadley_alt_menu_options(player, n, WaterfallQuestHADLEY::WHAT_HAPPENED).await;
            } else if c_id == 1 {
                Functions::npcsay(player, n, &arr!([s("well, there's a wide variety wildlife"), s("although unfortunately most of it's quite dangerous"), s("please don't feed the goblins")])).await;
                Functions::say_3(player, n, &arr!([s("ok")])).await;
                Functions::npcsay(player, n, &arr!([s("there is a lovely spot for a picnic on the hill to the north east"), s("there's a monument to the deceased elven queen glarial"), s("it really is quite pretty")])).await;
                c_id = self.hadley_alt_menu_options(player, n, WaterfallQuestHADLEY::WHERE_ELSE).await;
            } else if c_id == 2 {
                Functions::npcsay(player, n, &arr!([s("that's just silly talk")])).await;
                return;
            } else if c_id == 3 {
                Functions::npcsay(player, n, &arr!([s("enjoy your visit")])).await;
                return;
            }
            if c_id >= 0 {
                self.hadley_alt_dialogue(player, n, c_id).await;
            }
        })
    }
    pub fn hadley_alt_menu_options<'a>(&'a self, player: &'a Player, n: &'a Npc, discard_op: i32) -> Later<'a, i32> {
        Box::pin(async move {
            let mut menu_opts: Array<Str> = null();
            let mut choice: i32 = 0;
            if discard_op == 0 {
                menu_opts = arr!([s("where else is worth visiting around here?"), s("i don't like nature, it gives me a rash"), s("thanks then, goodbye")]);
            } else if discard_op == 1 {
                menu_opts = arr!([s("what happened to the elf king?"), s("i don't like nature, it gives me a rash"), s("thanks then, goodbye")]);
            } else if discard_op == 2 {
                menu_opts = arr!([s("what happened to the elf king?"), s("where else is worth visiting around here?"), s("thanks then, goodbye")]);
            } else if discard_op == 3 {
                menu_opts = arr!([s("what happened to the elf king?"), s("where else is worth visiting around here?"), s("i don't like nature, it gives me a rash")]);
            } else {
                menu_opts = arr!([s("what happened to the elf king?"), s("where else is worth visiting around here?"), s("i don't like nature, it gives me a rash"), s("thanks then, goodbye")]);
            }
            choice = Functions::multi_3(player, n, &menu_opts).await;
            if discard_op != -1 && choice >= discard_op {
                choice = choice + 1;
            }
            return choice;
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return item.get_catalog_id() == ItemId::LARGE_KEY.id() && obj.get_id() == 480 || item.get_catalog_id() == ItemId::AN_OLD_KEY.id() && obj.get_id() == 135 || (obj.get_id() == 462 || obj.get_id() == 463 || obj.get_id() == 462 || obj.get_id() == 482) && item.get_catalog_id() == ItemId::ROPE.id() || obj.get_id() == 479 && item.get_catalog_id() == ItemId::GLARIALS_PEBBLE.id() || obj.get_id() >= 473 && obj.get_id() <= 478 && (item.get_catalog_id() == ItemId::WATER_RUNE.id() || item.get_catalog_id() == ItemId::AIR_RUNE.id() || item.get_catalog_id() == ItemId::EARTH_RUNE.id()) || obj.get_id() == 483 && item.get_catalog_id() == ItemId::GLARIALS_AMULET.id() || obj.get_id() == 485 && item.get_catalog_id() == ItemId::GLARIALS_URN.id();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 480 && item.get_catalog_id() == ItemId::LARGE_KEY.id() {
                if player.get_carried_items().has_catalog_id_2(ItemId::LARGE_KEY.id(), &Optional::of(&Some(false))) {
                    Functions::do_gate(player, obj).await;
                }
            } else if obj.get_id() == 479 && item.get_catalog_id() == ItemId::GLARIALS_PEBBLE.id() {
                Functions::mes(&arr!([s("you place the pebble in the gravestones small indent")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("it fits perfectly")]));
                Functions::delay_1(3).await;
                if self.cant_go(player) {
                    Functions::mes(&arr!([s("but nothing happens")]));
                    Functions::delay_1(3).await;
                    return;
                } else {
                    Functions::mes(&arr!([s("You hear a loud creek")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("the stone slab slides back revealing a ladder down")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("you climb down to an underground passage")]));
                    Functions::delay_1(3).await;
                    player.teleport_3(631, 3305, false);
                    if player.get_quest_stage_questinterface(&self.up()) == 3 {
                        player.update_quest_stage_questinterface_int(&self.up(), 4);
                    }
                    return;
                }
            } else if obj.get_id() == 462 || obj.get_id() == 463 || obj.get_id() == 462 || obj.get_id() == 482 && item.get_catalog_id() == ItemId::ROPE.id() {
                Functions::mes(&arr!([s("you tie one end of the rope around the tree")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("you tie the other end into a loop")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("and throw it towards the other dead tree")]));
                Functions::delay_1(3).await;
                if obj.get_id() == 462 {
                    Functions::mes(&arr!([s("the rope loops around the tree")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("you lower yourself into the rapidly flowing stream")]));
                    Functions::delay_1(3).await;
                    player.teleport_3(662, 467, false);
                    Functions::mes(&arr!([s("you manage to pull yourself over to the land mound")]));
                    Functions::delay_1(3).await;
                } else if obj.get_id() == 463 {
                    Functions::mes(&arr!([s("the rope loops around the tree")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("you lower yourself into the rapidly flowing stream")]));
                    Functions::delay_1(3).await;
                    player.teleport_3(659, 471, false);
                    Functions::mes(&arr!([s("you manage to pull yourself over to the land mound")]));
                    Functions::delay_1(3).await;
                } else if obj.get_id() == 482 {
                    Functions::mes(&arr!([s("you gently drop to the rock below")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("under the waterfall there is a secret passage")]));
                    Functions::delay_1(3).await;
                    player.teleport_3(659, 3305, false);
                }
            } else if obj.get_id() == 135 && item.get_catalog_id() == ItemId::AN_OLD_KEY.id() {
                Functions::do_door(obj, player);
            } else if obj.get_id() >= 473 && obj.get_id() <= 478 && (item.get_catalog_id() == ItemId::WATER_RUNE.id() || item.get_catalog_id() == ItemId::AIR_RUNE.id() || item.get_catalog_id() == ItemId::EARTH_RUNE.id()) {
                if !player.get_cache().has_key(&cat!("waterfall_", obj.get_id(), "_", item.get_catalog_id())) {
                    player.message(&cat!("you place the ", item.get_def(&player.get_world()).get_name().to_lower_case(), " on the stand"));
                    player.message(&s("the rune stone crumbles into dust"));
                    player.get_cache().store(&cat!("waterfall_", obj.get_id(), "_", item.get_catalog_id()), Some(true));
                    player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                } else {
                    player.message(&cat!("you have already placed ", self.article(&item.get_def(&player.get_world()).get_name()), item.get_def(&player.get_world()).get_name(), " here"));
                }
            } else if obj.get_id() == 483 && item.get_catalog_id() == ItemId::GLARIALS_AMULET.id() {
                let mut flag: bool = false;
                {
                    let mut i: i32 = 473;
                    while i < 478 {
                        {
                            let y: i32 = 32;
                            while i < 34 {
                                if !player.get_cache().has_key(&cat!("waterfall_", i, "_", y)) {
                                    flag = true;
                                }
                                i += 1;
                            }
                        }
                        i += 1;
                    }
                }
                if flag {
                    Functions::mes(&arr!([s("you place the amulet around the statue")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("nothing happens")]));
                    Functions::delay_1(3).await;
                } else {
                    Functions::mes(&arr!([s("you place the amulet around the statue")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("you hear a loud rumble beneath you")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("the ground raises up before you")]));
                    Functions::delay_1(3).await;
                    player.teleport_3(647, 3267, false);
                }
            } else if obj.get_id() == 485 && item.get_catalog_id() == ItemId::GLARIALS_URN.id() {
                if player.get_quest_stage_questinterface(&self.up()) == -1 {
                    player.message(&s("You have already completed this quest"));
                    return;
                }
                Functions::mes(&arr!([s("you carefully poor the ashes in the chalice")]));
                player.get_carried_items().remove(&Item::new(ItemId::GLARIALS_URN.id()));
                Functions::delay_1(3).await;
                Functions::give(player, ItemId::GLARIALS_URN_EMPTY.id(), 1);
                Functions::mes(&arr!([s("as you remove the baxtorian treasure")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("the chalice remains standing")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("inside you find a mithril case")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("containing 40 seeds")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("two diamond's and two gold bars")]));
                Functions::delay_1(3).await;
                player.send_quest_complete(self.get_quest_id()).await;
            }
        })
    }
    pub fn article(&self, word: &Str) -> Str {
        let c: u16 = word.to_lower_case().char_at(0);
        if (c as i32) == (ch('a') as i32) || (c as i32) == (ch('e') as i32) || (c as i32) == (ch('i') as i32) || (c as i32) == (ch('o') as i32) || (c as i32) == (ch('u') as i32) {
            return s("an");
        } else {
            return s("a");
        }
        unreachable!()
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return item.get_catalog_id() == ItemId::BOOK_ON_BAXTORIAN.id() || item.get_catalog_id() == ItemId::MITHRIL_SEED.id();
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, i: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if i.get_catalog_id() == ItemId::MITHRIL_SEED.id() {
                Functions::mes(&arr!([s("you open the small mithril case")]));
                Functions::delay_1(3).await;
                if !player.get_view_area().get_game_object(&player.get_location()).is_null() {
                    player.message(&s("you can't plant a tree here"));
                    return;
                }
                player.get_carried_items().remove(&Item::new(ItemId::MITHRIL_SEED.id()));
                Functions::mes(&arr!([s("and drop a seed by your feet")]));
                Functions::delay_1(3).await;
                let object: GameObject = GameObject::new_5(&player.get_world(), &Point::location(player.get_x(), player.get_y()), 490, 0, 0);
                player.get_world().register_game_object(&object);
                player.get_world().delayed_remove_object(&object, 60000);
                player.message(&s("a tree magically sprouts around you"));
            } else if i.get_catalog_id() == ItemId::BOOK_ON_BAXTORIAN.id() {
                Functions::mes(&arr!([s("the book is old with many pages missing")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("a few are translated from elven into common tongue")]));
                Functions::delay_1(3).await;
                if player.get_quest_stage_questinterface(&self.up()) == 2 {
                    player.update_quest_stage_questinterface_int(&self.up(), 3);
                }
                let menu: i32 = Functions::multi(player, &arr!([s("the missing relics"), s("the sonnet of baxtorian"), s("the power of nature"), s("ode to eternity")])).await;
                if menu == 0 {
                    ActionSender::send_box(player, &s("@yel@The Missing Relics@whi@% %Many artifacts of elven history were lost after the second age. % The greatest loss to our collection of elf history were the hidden%treasures of Baxtorian.% %Some believe these treasures are still unclaimed, but it is more%commonly believed that dwarf miners recovered the treasure at%the beginning of the third age. % %Another great loss was Glarial's pebble a key which allowed her% ancestors to visit her tomb. The stone was stolen by a gnome% family over a century ago.% % It is believed that the gnomes ancestor Glorie still has the stonehidden in the caves of the gnome tree village."), true);
                } else if menu == 1 {
                    ActionSender::send_box(player, &s("@yel@The Sonnet of Baxtorian@whi@% %The love between Baxtorian and Glarial was said to have lasted%over a century. They lived a peaceful life learning and teaching %the laws of nature.% %When Baxtorian's kingdom was invaded by the dark forces he left%on a five year campaign. He returned to find his people%slaughtered and his wife taken by the enemy.% %After years of searching for his love he finally gave up, he%returned to the home he made for himself and Glarial under the % baxtorian waterfall. Once he entered he never returned.% % Only Glarial had the power to also enter the waterfall. Since%Baxtorian entered no one but her can follow him in, it's as if the%powers of nature still work to protect him."), true);
                } else if menu == 2 {
                    ActionSender::send_box(player, &s("@yel@The Power of Nature@whi@%Glarial and Baxtorian were masters of nature. Trees would grow,%mountains form and rivers flood all to their command. Baxtorian%in particular had perfected rune lore. It was said that he could%use the stones to control the water, earth and air."), false);
                } else if menu == 3 {
                    ActionSender::send_box(player, &s("@yel@Ode to Eternity@whi@% %@yel@A Short Piece Written by Baxtorian himself@whi@% % What care I for this mortal coil, where treasures are yet so frail,%for it is you that is my life blood, the wine to my holy grail% %and if I see the judgement day, when the gods fill the air with% dust, I'll happily choke on your memory, as my kingdom turns to rust."), true);
                }
            }
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return obj.get_id() == 135;
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 135 {
                Functions::mes(&arr!([s("the door is locked")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("you need a key")]));
                Functions::delay_1(3).await;
            }
        })
    }
    pub fn block_use_bound(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == 135 && item.get_catalog_id() == ItemId::AN_OLD_KEY.id();
    }
    pub fn on_use_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 135 && item.get_catalog_id() == ItemId::AN_OLD_KEY.id() {
                Functions::mes(&arr!([s("you open the door with the key")]));
                Functions::do_door(obj, player);
                Functions::mes(&arr!([s("You go through the door")]));
                Functions::delay_1(3).await;
            }
        })
    }
    pub fn cant_go(&self, player: &Player) -> bool {
        {
            for item in player.get_carried_items().get_inventory().get_items().each() {
                let name: Str = item.get_def(&player.get_world()).get_name().to_lower_case();
                if name.contains(&s("dagger")) || name.contains(&s("scimitar")) || name.contains(&s("bow")) || name.contains(&s("mail")) || name.contains(&s("plated")) || item.get_catalog_id() == ItemId::RUNE_SKIRT.id() || name.contains(&s("shield")) || name.contains(&s("sword")) && !name.equals_ignore_case(&s("Swordfish")) && !name.equals_ignore_case(&s("Burnt Swordfish")) && !name.equals_ignore_case(&s("Raw Swordfish")) || name.contains(&s("mace")) || name.contains(&s("helmet")) || name.contains(&s("axe")) || name.contains(&s("throwing knife")) || name.contains(&s("spear")) {
                    return true;
                }
            }
            return false;
        }
        unreachable!()
    }
}

class! {
    pub WaterfallQuestHADLEY(WaterfallQuestHADLEYFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.Waterfall_Quest$HADLEY" [] {
        outer: WaterfallQuest,
    }
    methods {
    }
}

impl WaterfallQuestHADLEY {
    pub const ALL: i32 = -1;
    pub const WHAT_HAPPENED: i32 = 0;
    pub const WHERE_ELSE: i32 = 1;
    pub const IS_THERE_TREAS: i32 = 2;
    pub fn new(outer: &WaterfallQuest) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
