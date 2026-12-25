// Translated from com.openrsc.server.plugins.authentic.quests.members.GertrudesCat by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GertrudesCat(GertrudesCatFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.GertrudesCat" [QuestInterface, TalkNpcTrigger, OpBoundTrigger, TakeObjTrigger, UseObjTrigger, UseInvTrigger, OpLocTrigger, DropObjTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| GertrudesCat::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| GertrudesCat::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| GertrudesCat::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| GertrudesCat::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| GertrudesCat::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| GertrudesCat::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| GertrudesCat::of(this).on_talk_npc(player, n);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| GertrudesCat::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| GertrudesCat::of(this).on_op_bound(player, obj, click);
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, i| GertrudesCat::of(this).block_take_obj(player, i);
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, i| GertrudesCat::of(this).on_take_obj(player, i);
        USE_OBJ_TRIGGER_BLOCK_USE_OBJ: fn(&Obj, &Player, &GroundItem, &Item) -> bool = |this, player, item, my_item| GertrudesCat::of(this).block_use_obj(player, item, my_item);
        USE_OBJ_TRIGGER_ON_USE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem, &'b Item) -> Later<'b, ()> = |this, player, item, my_item| GertrudesCat::of(this).on_use_obj(player, item, my_item);
        USE_INV_TRIGGER_BLOCK_USE_INV: fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool = |this, player, inv_index, item1, item2| GertrudesCat::of(this).block_use_inv(player, inv_index, item1, item2);
        USE_INV_TRIGGER_ON_USE_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()> = |this, player, inv_index, item1, item2| GertrudesCat::of(this).on_use_inv(player, inv_index, item1, item2);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| GertrudesCat::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| GertrudesCat::of(this).on_op_loc(player, obj, command);
        DROP_OBJ_TRIGGER_BLOCK_DROP_OBJ: fn(&Obj, &Player, Option<i32>, &Item, Option<bool>) -> bool = |this, player, inv_index, item, from_inventory| GertrudesCat::of(this).block_drop_obj(player, inv_index, item, from_inventory);
        DROP_OBJ_TRIGGER_ON_DROP_OBJ: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, Option<bool>) -> Later<'b, ()> = |this, player, inv_index, item, from_inventory| GertrudesCat::of(this).on_drop_obj(player, inv_index, item, from_inventory);
    }
}

impl GertrudesCat {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::GERTRUDES_CAT;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Gertrude's Cat (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::GERTRUDES_CAT().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let reward: QuestReward = Quest::GERTRUDES_CAT().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            player.message(&s("well done, you have completed gertrudes cat quest"));
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return DataConversions::in_array(&arr!([NpcId::GERTRUDE.id(), NpcId::SHILOP.id(), NpcId::WILOUGH.id(), NpcId::KANEL.id(), NpcId::PHILOP.id()]), n.get_id());
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if !player.get_world().get_server().get_config().f().member_world.get() {
                self.free_player_dialogue(player, n).await;
                return;
            }
            if n.get_id() == NpcId::KANEL.id() || n.get_id() == NpcId::PHILOP.id() {
                player.message(&s("The boy's busy playing"));
            } else if n.get_id() == NpcId::GERTRUDE.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("hello, are you ok?")])).await;
                        Functions::npcsay(player, n, &arr!([s("do i look ok?...those kids drive me crazy"), s("...i'm sorry,  it's just, ive lost her")])).await;
                        Functions::say_3(player, n, &arr!([s("lost who?")])).await;
                        Functions::npcsay(player, n, &arr!([s("fluffs, poor fluffs, she never hurt anyone")])).await;
                        Functions::say_3(player, n, &arr!([s("who's fluffs")])).await;
                        Functions::npcsay(player, n, &arr!([s("my beloved feline friend fluffs"), s("she's been purring by my side for almost a decade"), s("please, could you go search for her..."), s("...while i look over the kids?")])).await;
                        let first: i32 = Functions::multi_3(player, n, &arr!([s("well, i suppose i could"), s("what's in it for me?"), s("sorry, i'm too busy to play pet rescue")])).await;
                        if first == 0 {
                            Functions::npcsay(player, n, &arr!([s("really?, thank you so much"), s("i really have no idea where she could be"), s("i think my sons, shilop and Wilough, saw the cat last"), s("they'll be out in the market place")])).await;
                            Functions::say_3(player, n, &arr!([s("alright then, i'll see what i can do")])).await;
                            player.update_quest_stage(self.get_quest_id(), 1);
                        } else if first == 1 {
                            Functions::npcsay(player, n, &arr!([s("i'm sorry, i'm too poor to pay you anything"), s("the best i could offer is a warm meal"), s("so, can you help?")])).await;
                            let second: i32 = Functions::multi_3(player, n, &arr!([s("well, i suppose i could"), s("sorry, i'm too busy to play pet rescue")])).await;
                            if second == 0 {
                                Functions::npcsay(player, n, &arr!([s("really?, thank you so much"), s("i really have no idea where she could be"), s("i think my sons, shilop and Wilough, saw the cat last"), s("they'll be out in the market place")])).await;
                                Functions::say_3(player, n, &arr!([s("alright then, i'll see what i can do")])).await;
                                player.update_quest_stage(self.get_quest_id(), 1);
                            } else if second == 1 {
                                Functions::npcsay(player, n, &arr!([s(" well, ok then, i'll have to find someone else")])).await;
                            }
                        } else if first == 2 {
                            Functions::npcsay(player, n, &arr!([s(" well, ok then, i'll have to find someone else")])).await;
                        }
                    }
                    1 => {
                        Functions::say_3(player, n, &arr!([s("hello gertrude")])).await;
                        Functions::npcsay(player, n, &arr!([s("have you seen my poor fluffs?")])).await;
                        Functions::say_3(player, n, &arr!([s("i'm afraid not")])).await;
                        Functions::npcsay(player, n, &arr!([s("what about shilop?")])).await;
                        Functions::say_3(player, n, &arr!([s("no sign of him either")])).await;
                        Functions::npcsay(player, n, &arr!([s("hmmm...strange, he should be at the market")])).await;
                    }
                    2 => {
                        if !player.get_cache().has_key(&s("cat_milk")) && !player.get_cache().has_key(&s("cat_sardine")) {
                            Functions::say_3(player, n, &arr!([s("hello gertrude")])).await;
                            Functions::npcsay(player, n, &arr!([s("hello again, did you manage to find shilop?"), s("i can't keep an eye on him for the life of me")])).await;
                            Functions::say_3(player, n, &arr!([s("he does seem quite a handfull")])).await;
                            Functions::npcsay(player, n, &arr!([s("you have no idea!.... did he help at all?")])).await;
                            Functions::say_3(player, n, &arr!([s("i think so, i'm just going to look now")])).await;
                            Functions::npcsay(player, n, &arr!([s("thanks again adventurer")])).await;
                        } else if player.get_cache().has_key(&s("cat_milk")) && !player.get_cache().has_key(&s("cat_sardine")) {
                            Functions::say_3(player, n, &arr!([s("hello again")])).await;
                            Functions::npcsay(player, n, &arr!([s("hello, how's it going?, any luck?")])).await;
                            Functions::say_3(player, n, &arr!([s("yes, i've found fluffs")])).await;
                            Functions::npcsay(player, n, &arr!([s("well well, you are clever, did you bring her back?")])).await;
                            Functions::say_3(player, n, &arr!([s("well, that's the thing, she refuses to leave")])).await;
                            Functions::npcsay(player, n, &arr!([s("oh dear, oh dear, maybe she's just hungry"), s("she loves doogle sardines but i'm all out")])).await;
                            Functions::say_3(player, n, &arr!([s("doogle sardines?")])).await;
                            Functions::npcsay(player, n, &arr!([s("yes, raw sardines seasoned with doogle leaves"), s("unfortunatly i've used all my doogle leaves"), s("but you may find some in the woods out back")])).await;
                        } else if player.get_cache().has_key(&s("cat_sardine")) {
                            Functions::say_3(player, n, &arr!([s("hi")])).await;
                            Functions::npcsay(player, n, &arr!([s("hey traveller, did fluffs eat the sardines?")])).await;
                            Functions::say_3(player, n, &arr!([s("yeah, she loved them, but she still won't leave")])).await;
                            Functions::npcsay(player, n, &arr!([s("well that is strange, there must be a reason!")])).await;
                        }
                    }
                    3 => {
                        Functions::say_3(player, n, &arr!([s("hello gertrude"), s("fluffs ran off with her two kittens")])).await;
                        Functions::npcsay(player, n, &arr!([s("you're back , thank you, thank you"), s("fluffs just came back, i think she was just upset..."), s("...as she couldn't find her kittens")])).await;
                        Functions::mes(&arr!([s("gertrude gives you a hug")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, n, &arr!([s("if you hadn't found her kittens they'd have died out there")])).await;
                        Functions::say_3(player, n, &arr!([s("that's ok, i like to do my bit")])).await;
                        Functions::npcsay(player, n, &arr!([s("i don't know how to thank you"), s("I have no real material possessions..but i do have kittens"), s("..i can only really look after one")])).await;
                        Functions::say_3(player, n, &arr!([s("well, if it needs a home")])).await;
                        Functions::npcsay(player, n, &arr!([s("i would sell it to my cousin in west ardounge.."), s("i hear there's a rat epidemic there..but it's too far"), s("here you go, look after her and thank you again")])).await;
                        Functions::mes(&arr!([s("gertrude gives you a kitten...")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("...and some food")]));
                        Functions::delay_1(3).await;
                        Functions::give(player, ItemId::KITTEN.id(), 1);
                        Functions::give(player, ItemId::CHOCOLATE_CAKE.id(), 1);
                        Functions::give(player, ItemId::STEW.id(), 1);
                        player.send_quest_complete(ServerConstantsQuests::GERTRUDES_CAT).await;
                    }
                    -1 => {
                        Functions::say_3(player, n, &arr!([s("hello again gertrude")])).await;
                        Functions::npcsay(player, n, &arr!([s("well hello adventurer, how are you?")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::KITTEN.id(), &Optional::<Option<bool>>::empty()) || player.get_bank().has_item_id(ItemId::KITTEN.id()) {
                            Functions::say_3(player, n, &arr!([s("pretty good thanks, yourself?")])).await;
                            Functions::npcsay(player, n, &arr!([s("same old, running after shilob most of the time")])).await;
                            Functions::say_3(player, n, &arr!([s("never mind, i'm sure he'll calm down with age")])).await;
                        } else {
                            Functions::say_3(player, n, &arr!([s("i'm ok, but i lost my kitten")])).await;
                            Functions::npcsay(player, n, &arr!([s("that is a shame..as it goes fluffs just had more"), s("i'm selling them at 100 coins each..."), s("...it was shilop's idea")])).await;
                            Functions::say_3(player, n, &arr!([s("!")])).await;
                            Functions::npcsay(player, n, &arr!([s("would you like one")])).await;
                            let menu: i32 = Functions::multi_3(player, n, &arr!([s("yes please"), s("no thanks, i've paid that boy enough already")])).await;
                            if menu == 0 {
                                Functions::npcsay(player, n, &arr!([s("ok then, here you go")])).await;
                                if player.get_carried_items().get_inventory().count_id(ItemId::COINS.id()) >= 100 {
                                    Functions::say_3(player, n, &arr!([s("thanks")])).await;
                                    Functions::mes(&arr!([s("gertrude gives you another kitten")]));
                                    Functions::delay_1(3).await;
                                    player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 100));
                                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::KITTEN.id()));
                                } else {
                                    Functions::say_3(player, n, &arr!([s("oops, looks like i'm a bit short"), s("i'll have to come back later")])).await;
                                }
                            } else if menu == 1 {
                            }
                        }
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::SHILOP.id() || n.get_id() == NpcId::WILOUGH.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("hello youngster")])).await;
                        Functions::npcsay(player, n, &arr!([s("i don't talk to strange old people")])).await;
                    }
                    1 => {
                        Functions::say_3(player, n, &arr!([s("hello there, i've been looking for you")])).await;
                        Functions::npcsay(player, n, &arr!([s("i didn't mean to take it!, i just forgot to pay")])).await;
                        Functions::say_3(player, n, &arr!([s("what?...i'm trying to help your mum find fluffs")])).await;
                        Functions::npcsay(player, n, &arr!([s("ohh..., well, in that case i might be able to help"), s("fluffs followed me to my secret play area.."), s("i haven't seen him since")])).await;
                        Functions::say_3(player, n, &arr!([s("and where is this play area?")])).await;
                        Functions::npcsay(player, n, &arr!([s("if i told you that, it wouldn't be a secret")])).await;
                        let first: i32 = Functions::multi_4(player, n, false, &arr!([s("tell me sonny, or i will hurt you"), s("what will make you tell me?"), s("well never mind, fluffs' loss")])).await;
                        if first == 0 {
                            Functions::say_3(player, n, &arr!([s("tell me sonny, or i will hurt you")])).await;
                            Functions::npcsay(player, n, &arr!([s("w..w..what? y..you wouldn't, a young lad like me"), s("i'd have you behind bars before nightfall")])).await;
                            Functions::mes(&arr!([s("you decide it's best not to hurt the boy")]));
                            Functions::delay_1(3).await;
                        } else if first == 1 {
                            Functions::say_3(player, n, &arr!([s("what will make you tell me?")])).await;
                            Functions::npcsay(player, n, &arr!([s("well...now you ask, i am a bit short on cash")])).await;
                            Functions::say_3(player, n, &arr!([s("how much?")])).await;
                            Functions::npcsay(player, n, &arr!([s("100 coins should cover it")])).await;
                            Functions::say_3(player, n, &arr!([s("100 coins!, why should i pay you?")])).await;
                            Functions::npcsay(player, n, &arr!([s("you shouldn't, but i won't help otherwise"), s("i never liked that cat any way, so what do you say?")])).await;
                            let second: i32 = Functions::multi_3(player, n, &arr!([s("i'm not paying you a penny"), s("ok then, i'll pay")])).await;
                            if second == 0 {
                                Functions::npcsay(player, n, &arr!([s("ok then, i find another way to make money")])).await;
                            } else if second == 1 {
                                if player.get_carried_items().get_inventory().count_id(ItemId::COINS.id()) >= 100 {
                                    Functions::say_3(player, n, &arr!([s("there you go, now where did you see fluffs?")])).await;
                                    Functions::npcsay(player, n, &arr!([s("i play at an abandoned lumber mill to the north.."), s("just beyond the jolly boar inn..."), s("i saw fluffs running around in there")])).await;
                                    Functions::say_3(player, n, &arr!([s("anything else?")])).await;
                                    Functions::npcsay(player, n, &arr!([s("well, you'll have to find a broken fence to get in"), s("i'm sure you can manage that")])).await;
                                    Functions::mes(&arr!([s("you give the lad 100 coins")]));
                                    Functions::delay_1(3).await;
                                    player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 100));
                                    player.update_quest_stage(self.get_quest_id(), 2);
                                } else {
                                    Functions::say_3(player, n, &arr!([s("but i'll have to get some money first")])).await;
                                    Functions::npcsay(player, n, &arr!([s("i'll be waiting")])).await;
                                }
                            }
                        } else if first == 2 {
                            Functions::say_3(player, n, &arr!([s("well, never mind, fluffs' loss")])).await;
                            Functions::npcsay(player, n, &arr!([s("i'm sure my mum will get over it")])).await;
                        }
                    }
                    2 | 3 => {
                        Functions::say_3(player, n, &arr!([s("where did you say you saw fluffs?")])).await;
                        Functions::npcsay(player, n, &arr!([s("weren't you listerning?, i saw the flee bag..."), s("...in the old lumber mill just north east of here"), s("just walk past the jolly boar inn and you should find it")])).await;
                    }
                    -1 => {
                        Functions::say_3(player, n, &arr!([s("hello again")])).await;
                        Functions::npcsay(player, n, &arr!([s("you think you're tough do you?")])).await;
                        Functions::say_3(player, n, &arr!([s("pardon?")])).await;
                        Functions::npcsay(player, n, &arr!([s("i can beat anyone up")])).await;
                        Functions::say_3(player, n, &arr!([s("really")])).await;
                        Functions::mes(&arr!([s("the boy begins to jump around with his fists up")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("you decide it's best not to kill him just yet")]));
                        Functions::delay_1(3).await;
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn free_player_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::GERTRUDE.id() {
                Functions::npcsay(player, n, &arr!([s("Hello again, adventurer"), s("i'm a bit busy now"), s("come back another time, please")])).await;
            } else if n.get_id() == NpcId::SHILOP.id() || n.get_id() == NpcId::WILOUGH.id() {
                Functions::npcsay(player, n, &arr!([s("i'm busy"), s("don't bother me around")])).await;
            } else if n.get_id() == NpcId::KANEL.id() || n.get_id() == NpcId::PHILOP.id() {
            }
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return obj.get_id() == 199 && obj.get_y() == 438;
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 199 && obj.get_y() == 438 {
                if player.get_quest_stage(ServerConstantsQuests::GERTRUDES_CAT) >= 2 || player.get_quest_stage(ServerConstantsQuests::GERTRUDES_CAT) == -1 {
                    player.message(&s("you find a crack in the fence"));
                    player.message(&s("you walk through"));
                    if player.get_x() <= 50 {
                        player.teleport_3(51, 438, false);
                    } else {
                        player.teleport_3(50, 438, false);
                    }
                } else {
                    player.message(&s("you search the fence"));
                    player.message(&s("but can't see a way through"));
                }
            }
        })
    }
    pub fn block_take_obj(&self, player: &Player, i: &GroundItem) -> bool {
        return i.get_id() == ItemId::GERTRUDES_CAT.id() && i.get_y() == 2327;
    }
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, i: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            if i.get_id() == ItemId::GERTRUDES_CAT.id() && i.get_y() == 2327 {
                let damage: i32 = DataConversions::get_random().below(2) + 1;
                Functions::mes(&arr!([s("you attempt to pick up the cat")]));
                Functions::delay_1(3).await;
                player.message(&s("but the cat scratches you"));
                player.damage(damage);
                Functions::say_3(player, &null(), &arr!([s("ouch")])).await;
                if player.get_quest_stage(ServerConstantsQuests::GERTRUDES_CAT) >= 3 || player.get_quest_stage(ServerConstantsQuests::GERTRUDES_CAT) == -1 {
                    return;
                }
                if player.get_cache().has_key(&s("cat_sardine")) && player.get_cache().has_key(&s("cat_milk")) {
                    Functions::mes(&arr!([s("the cats seems afraid to leave")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("she keeps meowing")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("in the distance you hear kittens purring")]));
                    Functions::delay_1(3).await;
                }
                if !player.get_cache().has_key(&s("cat_milk")) {
                    player.message(&s("the cats seems to be thirsty"));
                }
                if player.get_cache().has_key(&s("cat_milk")) && !player.get_cache().has_key(&s("cat_sardine")) {
                    player.message(&s("the cats seems to be hungry"));
                }
            }
        })
    }
    pub fn block_use_obj(&self, player: &Player, item: &GroundItem, my_item: &Item) -> bool {
        return (my_item.get_catalog_id() == ItemId::MILK.id() || my_item.get_catalog_id() == ItemId::SEASONED_SARDINE.id() || my_item.get_catalog_id() == ItemId::KITTENS.id()) && item.get_id() == ItemId::GERTRUDES_CAT.id();
    }
    pub fn on_use_obj<'a>(&'a self, player: &'a Player, item: &'a GroundItem, my_item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_quest_stage(self.get_quest_id()) != 2 {
                if my_item.get_catalog_id() == ItemId::MILK.id() && item.get_id() == ItemId::GERTRUDES_CAT.id() {
                    player.message(&s("the cat doesn't seem to be thirsty"));
                } else if my_item.get_catalog_id() == ItemId::SEASONED_SARDINE.id() && item.get_id() == ItemId::GERTRUDES_CAT.id() {
                    player.message(&s("the cat doesn't seem to be hungry"));
                } else if my_item.get_catalog_id() == ItemId::KITTENS.id() && item.get_id() == ItemId::GERTRUDES_CAT.id() {
                    player.message(&s("the cat doesn't seem to be lonely"));
                }
                return;
            }
            if my_item.get_catalog_id() == ItemId::MILK.id() && item.get_id() == ItemId::GERTRUDES_CAT.id() {
                Functions::mes(&arr!([s("you give the cat some milk")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("she really enjoys it")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("but she now seems to be hungry")]));
                Functions::delay_1(3).await;
                player.get_cache().store(&s("cat_milk"), Some(true));
                player.get_carried_items().remove(&Item::new(ItemId::MILK.id()));
            } else if my_item.get_catalog_id() == ItemId::SEASONED_SARDINE.id() && item.get_id() == ItemId::GERTRUDES_CAT.id() {
                if player.get_cache().has_key(&s("cat_milk")) {
                    Functions::mes(&arr!([s("you give the cat the sardine")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("the cat gobbles it up")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("she still seems scared of leaving")]));
                    Functions::delay_1(3).await;
                    player.get_cache().store(&s("cat_sardine"), Some(true));
                    player.get_carried_items().remove(&Item::new(ItemId::SEASONED_SARDINE.id()));
                }
            } else if my_item.get_catalog_id() == ItemId::KITTENS.id() && item.get_id() == ItemId::GERTRUDES_CAT.id() {
                Functions::mes(&arr!([s("you place the kittens by their mother")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("she purrs at you appreciatively")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("and then runs off home with her kittens")]));
                Functions::delay_1(3).await;
                player.get_carried_items().remove(&Item::new(ItemId::KITTENS.id()));
                player.update_quest_stage(self.get_quest_id(), 3);
                player.get_cache().remove(&s("cat_milk"));
                player.get_cache().remove(&s("cat_sardine"));
                player.get_world().unregister_item(item);
            }
        })
    }
    pub fn block_use_inv(&self, player: &Player, inv_index: Option<i32>, item1: &Item, item2: &Item) -> bool {
        return Functions::compare_items_ids(item1, item2, ItemId::RAW_SARDINE.id(), ItemId::DOOGLE_LEAVES.id());
    }
    pub fn on_use_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item1: &'a Item, item2: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::compare_items_ids(item1, item2, ItemId::RAW_SARDINE.id(), ItemId::DOOGLE_LEAVES.id()) {
                Functions::mes(&arr!([s("you rub the doogle leaves over the sardine")]));
                Functions::delay_1(3).await;
                player.get_carried_items().remove(&Item::new(ItemId::DOOGLE_LEAVES.id()));
                player.get_carried_items().remove(&Item::new(ItemId::RAW_SARDINE.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::SEASONED_SARDINE.id()));
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 1039 || obj.get_id() == 1041 || obj.get_id() == 1040;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 1039 {
                Functions::mes(&arr!([s("you search the crate...")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("...but find nothing...")]));
                Functions::delay_1(3).await;
                if player.get_carried_items().has_catalog_id_2(ItemId::KITTENS.id(), &Optional::<Option<bool>>::empty()) || !player.get_cache().has_key(&s("cat_sardine")) || player.get_quest_stage(self.get_quest_id()) >= 3 || player.get_quest_stage(self.get_quest_id()) == -1 {
                } else {
                    Functions::mes(&arr!([s("...you hear a cat's purring close by")]));
                    Functions::delay_1(3).await;
                }
            } else if obj.get_id() == 1041 {
                Functions::mes(&arr!([s("you search the barrel...")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("...but find nothing...")]));
                Functions::delay_1(3).await;
                if player.get_carried_items().has_catalog_id_2(ItemId::KITTENS.id(), &Optional::<Option<bool>>::empty()) || !player.get_cache().has_key(&s("cat_sardine")) || player.get_quest_stage(self.get_quest_id()) >= 3 || player.get_quest_stage(self.get_quest_id()) == -1 {
                } else {
                    Functions::mes(&arr!([s("...you hear a cat's purring close by")]));
                    Functions::delay_1(3).await;
                }
            } else if obj.get_id() == 1040 {
                Functions::mes(&arr!([s("you search the crate...")]));
                Functions::delay_1(3).await;
                if player.get_carried_items().has_catalog_id_2(ItemId::KITTENS.id(), &Optional::<Option<bool>>::empty()) || !player.get_cache().has_key(&s("cat_sardine")) || player.get_quest_stage(self.get_quest_id()) >= 3 || player.get_quest_stage(self.get_quest_id()) == -1 {
                    Functions::mes(&arr!([s("you find nothing...")]));
                    Functions::delay_1(3).await;
                } else {
                    Functions::mes(&arr!([s("...and find two kittens")]));
                    Functions::delay_1(3).await;
                    Functions::give(player, ItemId::KITTENS.id(), 1);
                }
            }
        })
    }
    pub fn block_drop_obj(&self, player: &Player, inv_index: Option<i32>, item: &Item, from_inventory: Option<bool>) -> bool {
        return item.get_catalog_id() == ItemId::KITTENS.id();
    }
    pub fn on_drop_obj<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, from_inventory: Option<bool>) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::KITTENS.id() {
                Functions::mes(&arr!([s("you drop the kittens")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("they run back to the crate")]));
                Functions::delay_1(3).await;
                player.get_carried_items().remove(&Item::new(ItemId::KITTENS.id()));
            }
        })
    }
}
