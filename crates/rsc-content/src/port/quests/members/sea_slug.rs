// Translated from com.openrsc.server.plugins.authentic.quests.members.SeaSlug by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SeaSlug(SeaSlugFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.SeaSlug" [QuestInterface, TalkNpcTrigger, TakeObjTrigger, OpLocTrigger, OpBoundTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| SeaSlug::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| SeaSlug::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| SeaSlug::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| SeaSlug::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| SeaSlug::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| SeaSlug::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| SeaSlug::of(this).on_talk_npc(player, n);
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, i| SeaSlug::of(this).block_take_obj(player, i);
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, i| SeaSlug::of(this).on_take_obj(player, i);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| SeaSlug::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| SeaSlug::of(this).on_op_loc(player, obj, command);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| SeaSlug::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| SeaSlug::of(this).on_op_bound(player, obj, click);
    }
}

impl SeaSlug {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::SEA_SLUG;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Sea Slug (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::SEA_SLUG().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let reward: QuestReward = Quest::SEA_SLUG().get().reward();
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            player.message(&s("well done, you have completed the sea slug quest"));
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return DataConversions::in_array(&arr!([NpcId::CAROLINE.id(), NpcId::HOLGART_LAND.id(), NpcId::HOLGART_PLATFORM.id(), NpcId::HOLGART_ISLAND.id(), NpcId::KENNITH.id(), NpcId::KENT.id(), NpcId::PLATFORM_FISHERMAN_GOLDEN.id(), NpcId::PLATFORM_FISHERMAN_PURPLE.id(), NpcId::PLATFORM_FISHERMAN_GRAY.id(), NpcId::BAILEY.id()]), n.get_id());
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::KENT.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    4 => {
                        Functions::npcsay(player, n, &arr!([s("oh thank Saradomin"), s("i thought i would be left out here forever")])).await;
                        Functions::say_3(player, n, &arr!([s("your wife sent me out to find you and your boy"), s("kennith's fine he's on the platform")])).await;
                        Functions::npcsay(player, n, &arr!([s("i knew the row boat wasn't sea worthy"), s("i couldn't risk bringing him along but you must get him of that platform")])).await;
                        Functions::say_3(player, n, &arr!([s("what's going on on there?")])).await;
                        Functions::npcsay(player, n, &arr!([s("five days ago we pulled in huge catch"), s("as well as fish we caught small slug like sea creatures, hundreds of them"), s("that's when the fishermen began to act strange"), s("it was the sea slugs, they attach themselves to your body"), s("and somehow take over the mind of the carrier"), s("i told Kennith to hide until i returned but i was washed up here"), s("please go back and get my boy"), s("you can send help for me later"), s("traveler wait!")])).await;
                        Functions::mes(&arr!([s("kent reaches behind your neck")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("slooop")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("he pulls a sea slug from under your top")]));
                        Functions::delay_1(3).await;
                        Functions::create_ground_item_delayed_remove(&GroundItem::new_6(&player.get_world(), ItemId::SEASLUG.id(), 511, 636, 1, player), 12000);
                        Functions::npcsay(player, n, &arr!([s("a few more minutes and that thing would have full control you body")])).await;
                        Functions::say_3(player, n, &arr!([s("yuck..thanks kent")])).await;
                        player.update_quest_stage(self.get_quest_id(), 5);
                    }
                    5 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("oh my"), s("i must get back to shore")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::KENNITH.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    3 => {
                        Functions::say_3(player, n, &arr!([s("are you okay young one?")])).await;
                        Functions::npcsay(player, n, &arr!([s("no i want my daddy")])).await;
                        Functions::say_3(player, n, &arr!([s("Where is your father?")])).await;
                        Functions::npcsay(player, n, &arr!([s("he went to get help days ago"), s("the nasty fisher men tried to throw me and daddy into the sea"), s("so he told me to hide in here")])).await;
                        Functions::say_3(player, n, &arr!([s("that's good advice"), s("you stay here and i'll go try and find your father")])).await;
                        player.update_quest_stage(self.get_quest_id(), 4);
                    }
                    4 => {
                        Functions::say_3(player, n, &arr!([s("are you okay?")])).await;
                        Functions::npcsay(player, n, &arr!([s("i want to see daddy")])).await;
                        Functions::say_3(player, n, &arr!([s("i'm working on it")])).await;
                    }
                    5 => {
                        if player.get_cache().has_key(&s("loose_panel")) {
                            Functions::say_3(player, n, &arr!([s("kennith i've made an opening in the wall"), s("you can come out there")])).await;
                            Functions::npcsay(player, n, &arr!([s("are their any sea slugs on the other side?")])).await;
                            Functions::say_3(player, n, &arr!([s("not one")])).await;
                            Functions::npcsay(player, n, &arr!([s("how will i get down stairs")])).await;
                            Functions::say_3(player, n, &arr!([s("i'll figure that out in a moment")])).await;
                            Functions::npcsay(player, n, &arr!([s("okay, when you have i'll come out")])).await;
                            return;
                        }
                        Functions::say_3(player, n, &arr!([s("hello kennith"), s("are you okay?")])).await;
                        Functions::npcsay(player, n, &arr!([s("no i want my daddy")])).await;
                        Functions::say_3(player, n, &arr!([s("you'll be able to see him soon"), s("first we need to get you back to land"), s("come with me to the boat")])).await;
                        Functions::npcsay(player, n, &arr!([s("no")])).await;
                        Functions::say_3(player, n, &arr!([s("what, why not?")])).await;
                        Functions::npcsay(player, n, &arr!([s("i'm scared of those nasty sea slugs"), s("i won't go near them")])).await;
                        Functions::say_3(player, n, &arr!([s("okay, you wait here and i'll figure another way to get you out")])).await;
                    }
                    6 | -1 => {
                        Functions::mes(&arr!([s("He doesn't seem interested in talking")]));
                        Functions::delay_1(3).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::BAILEY.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    3 | 4 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("well hello there"), s("what are you doing here?")])).await;
                        Functions::say_3(player, n, &arr!([s("i'm trying to find out what happened to a boy named kennith")])).await;
                        Functions::npcsay(player, n, &arr!([s("oh, you mean kent's son"), s("he's around somewhere, probably hiding")])).await;
                        Functions::say_3(player, n, &arr!([s("hiding from what?")])).await;
                        Functions::npcsay(player, n, &arr!([s("haven't you seen all those things out there?")])).await;
                        Functions::say_3(player, n, &arr!([s("the sea slugs?")])).await;
                        Functions::npcsay(player, n, &arr!([s("ever since we pulled up that haul something strange has been going on"), s("the fishermen spend all day pulling in hauls of fish"), s("only to throw back the fish and keep those nasty sea slugs"), s("what am i supposed to do with those"), s("i haven't figured out how to kill one yet"), s("if i put them near the stove they squirm and jump away")])).await;
                        Functions::say_3(player, n, &arr!([s("i doubt they would taste too good")])).await;
                    }
                    5 => {
                        if !player.get_cache().has_key(&s("lit_torch")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("oh thank god it's you"), s("they've all gone mad i tell you"), s("one of the fishermen tried to throw me into the sea")])).await;
                            Functions::say_3(player, n, &arr!([s("they're all being controlled by the sea slugs")])).await;
                            Functions::npcsay(player, n, &arr!([s("i figured as much")])).await;
                            Functions::say_3(player, n, &arr!([s("i need to get kennith of this platform but i can't get past the fishermen")])).await;
                            Functions::npcsay(player, n, &arr!([s("the sea slugs are scared of heat"), s("i figured that out when i tried to cook them")])).await;
                            if !player.get_carried_items().has_catalog_id_2(ItemId::UNLIT_TORCH.id(), &Optional::of(&Some(false))) {
                                Functions::npcsay(player, n, &arr!([s("here")])).await;
                                Functions::mes(&arr!([s("bailey gives you a torch")]));
                                Functions::delay_1(3).await;
                                Functions::give(player, ItemId::UNLIT_TORCH.id(), 1);
                                Functions::npcsay(player, n, &arr!([s("i doubt the fishermen will come near you if you can get this torch to light"), s("the only problem is all the wood and flint is damp"), s("i can't light a thing")])).await;
                            } else {
                                Functions::say_3(player, n, &arr!([s("i better figure a way to light this torch")])).await;
                            }
                        } else {
                            if player.get_carried_items().has_catalog_id_2(ItemId::LIT_TORCH.id(), &Optional::of(&Some(false))) {
                                Functions::say_3(player, n, &arr!([s("i've managed to light the torch")])).await;
                                Functions::npcsay(player, n, &arr!([s("well done traveler"), s("you better get kennith out of here soon"), s("the fishermen are becoming stranger by the minute"), s("and they keep pulling up those blasted sea slugs")])).await;
                            } else if player.get_carried_items().has_catalog_id_2(ItemId::UNLIT_TORCH.id(), &Optional::of(&Some(false))) {
                            } else {
                                Functions::say_3(player, n, &arr!([s("i've managed to lose my torch")])).await;
                                Functions::npcsay(player, n, &arr!([s("that was silly, fortunately i have another"), s("here, take it")])).await;
                                Functions::give(player, ItemId::UNLIT_TORCH.id(), 1);
                            }
                        }
                    }
                    6 => {
                        Functions::say_3(player, n, &arr!([s("hello bailey")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello again"), s("i saw you managed to get kennith of the platform"), s("well done, he wasn't safe around these slugs")])).await;
                        Functions::say_3(player, n, &arr!([s("are you going to come back with us?")])).await;
                        Functions::npcsay(player, n, &arr!([s("no, these fishermen are my friends"), s("i'm sure they can be saved"), s("i'm going to stay and try to get rid of all these slugs")])).await;
                        Functions::say_3(player, n, &arr!([s("you're braver than most"), s("take care of yourself bailey")])).await;
                        Functions::npcsay(player, n, &arr!([s("you to traveler")])).await;
                    }
                    -1 => {
                        Functions::say_3(player, n, &arr!([s("hello bailey")])).await;
                        Functions::npcsay(player, n, &arr!([s("well hello again traveler"), s("what brings you back out here")])).await;
                        Functions::say_3(player, n, &arr!([s("just looking around")])).await;
                        Functions::npcsay(player, n, &arr!([s("well don't go touching any of those blasted slugs")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::PLATFORM_FISHERMAN_PURPLE.id() || n.get_id() == NpcId::PLATFORM_FISHERMAN_GRAY.id() {
                Functions::say_3(player, n, &arr!([s("hello there")])).await;
                player.message(&s("his eyes are fixated"));
                player.message(&s("starring at the sea"));
                Functions::npcsay(player, n, &arr!([s("must find family")])).await;
                Functions::say_3(player, n, &arr!([s("what?")])).await;
                Functions::npcsay(player, n, &arr!([s("soon we'll all be together")])).await;
                Functions::say_3(player, n, &arr!([s("are you okay?")])).await;
                Functions::npcsay(player, n, &arr!([s("must find family"), s("they're all under the blue"), s("deep deep under the blue")])).await;
                Functions::say_3(player, n, &arr!([s("ermm..i'll leave you to it then")])).await;
            } else if n.get_id() == NpcId::PLATFORM_FISHERMAN_GOLDEN.id() {
                Functions::say_3(player, n, &arr!([s("hello")])).await;
                player.message(&s("his eyes are fixated"));
                player.message(&s("starring at the sea"));
                Functions::npcsay(player, n, &arr!([s("keep away human"), s("leave or face the deep blue")])).await;
                Functions::say_3(player, n, &arr!([s("pardon?")])).await;
                Functions::npcsay(player, n, &arr!([s("you'll all end up in the blue"), s("deep deep under the blue")])).await;
            } else if n.get_id() == NpcId::CAROLINE.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("is there any chance you could help me?")])).await;
                        Functions::say_3(player, n, &arr!([s("what's wrong?")])).await;
                        Functions::npcsay(player, n, &arr!([s("it's my husband, he works on a fishing platform"), s("once a month he takes our son kennith out with him"), s("they usually write to me regularly but i've heard nothing all week"), s("it's very strange")])).await;
                        Functions::say_3(player, n, &arr!([s("maybe the post was lost!")])).await;
                        Functions::npcsay(player, n, &arr!([s("maybe, but no one's heard from the other fishermen on the platform"), s("their families are becoming quite concerned"), s("is there any chance you could visit the platform and find out what's going on?")])).await;
                        let first_menu: i32 = Functions::multi_3(player, n, &arr!([s("i suppose so, how do i get there?"), s("i'm sorry i'm too busy")])).await;
                        if first_menu == 0 {
                            Functions::npcsay(player, n, &arr!([s("that's very good of you traveller"), s("my friend holgart will take you there")])).await;
                            Functions::say_3(player, n, &arr!([s("okay i'll go and see if they're ok")])).await;
                            Functions::npcsay(player, n, &arr!([s("i will reward you for your time"), s("and it'll give me great piece of mind"), s("to know kennith and my husband kent are safe")])).await;
                            player.update_quest_stage(self.get_quest_id(), 1);
                        } else if first_menu == 1 {
                            Functions::npcsay(player, n, &arr!([s("thats a shame")])).await;
                            Functions::say_3(player, n, &arr!([s("bye")])).await;
                            Functions::npcsay(player, n, &arr!([s("bye")])).await;
                        }
                    }
                    1 | 2 | 3 | 4 | 5 => {
                        Functions::say_3(player, n, &arr!([s("hello caroline")])).await;
                        Functions::npcsay(player, n, &arr!([s("brave adventurer have you any news about my son and his father?")])).await;
                        Functions::say_3(player, n, &arr!([s("i'm working on it now caroline")])).await;
                        Functions::npcsay(player, n, &arr!([s("please bring them back safe and sound")])).await;
                        Functions::say_3(player, n, &arr!([s("i'll do my best")])).await;
                    }
                    6 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("brave adventurer you've returned"), s("kennith told me about the strange going ons on the platform"), s("i had no idea it was so serious"), s("i could have lost my son and my husband if it wasn't for you")])).await;
                        Functions::say_3(player, n, &arr!([s("we found kent stranded on a island")])).await;
                        Functions::npcsay(player, n, &arr!([s("yes, holgart told me and sent a rescue party out"), s("kent's back at home now, resting with kennith"), s("i don't think he'll be doing any fishing for a while"), s("here, take these oyster pearls as a reward"), s("they're worth a fair bit"), s("and can be used to make lethal crossbow bolts")])).await;
                        player.send_quest_complete(ServerConstantsQuests::SEA_SLUG).await;
                        Functions::say_3(player, n, &arr!([s("thanks")])).await;
                        Functions::npcsay(player, n, &arr!([s("thank you"), s("take care of yourself adventurer")])).await;
                        Functions::give(player, ItemId::QUEST_OYSTER_PEARLS.id(), 1);
                    }
                    -1 => {
                        Functions::say_3(player, n, &arr!([s("hello again")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello traveler"), s("how are you?")])).await;
                        Functions::say_3(player, n, &arr!([s("not bad thanks, yourself?")])).await;
                        Functions::npcsay(player, n, &arr!([s("i'm good"), s("busy as always looking after kent and kennith but no complaints")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::HOLGART_LAND.id() || n.get_id() == NpcId::HOLGART_PLATFORM.id() || n.get_id() == NpcId::HOLGART_ISLAND.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("well hello m'laddy"), s("beautiful day isn't it")])).await;
                        Functions::say_3(player, n, &arr!([s("not bad i suppose")])).await;
                        Functions::npcsay(player, n, &arr!([s("just smell that sea air... beautiful")])).await;
                        Functions::say_3(player, n, &arr!([s("hmm...lovely!")])).await;
                    }
                    1 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello m'hearty")])).await;
                        Functions::say_3(player, n, &arr!([s("i would like a ride on your boat to the fishing platform")])).await;
                        Functions::npcsay(player, n, &arr!([s("i'm afraid it isn't sea worthy, it's full of holes"), s("to fill the holes i'll need some swamp paste")])).await;
                        Functions::say_3(player, n, &arr!([s("swamp paste?")])).await;
                        Functions::npcsay(player, n, &arr!([s("yes, swamp tar mixed with flour heated over a fire")])).await;
                        Functions::say_3(player, n, &arr!([s("where can i find swamp tar?")])).await;
                        Functions::npcsay(player, n, &arr!([s("unfortunately the only supply of swamp tar is in the swamps below lumbridge"), s("it's too far for an old man like me to travel"), s("if you can make me some swamp paste i will give you a ride on my boat")])).await;
                        Functions::say_3(player, n, &arr!([s("i'll see what i can do")])).await;
                        player.update_quest_stage(self.get_quest_id(), 2);
                    }
                    2 => {
                        Functions::say_3(player, n, &arr!([s("hello holgart")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello m'hearty"), s("did you manage to make some swamp paste?")])).await;
                        if player.get_carried_items().remove(&Item::new(ItemId::SWAMP_PASTE.id())) != -1 {
                            Functions::say_3(player, n, &arr!([s("yes i have some here")])).await;
                            player.message(&s("you give holgart the swamp paste"));
                            Functions::npcsay(player, n, &arr!([s("superb, this looks great")])).await;
                            player.message(&s("holgart smears the paste over the under side of his boat"));
                            Functions::npcsay(player, n, &arr!([s("that's done the job, now we can go"), s("jump aboard")])).await;
                            player.update_quest_stage(self.get_quest_id(), 3);
                            let boat_menu: i32 = Functions::multi_3(player, n, &arr!([s("i'll come back later"), s("okay, lets do it")])).await;
                            if boat_menu == 0 {
                                Functions::npcsay(player, n, &arr!([s("okay then"), s("i'll wait here for you")])).await;
                            } else if boat_menu == 1 {
                                Functions::npcsay(player, n, &arr!([s("hold on tight")])).await;
                                Functions::mes(&arr!([s("you board the small row boat")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("you arrive at the fishing platform")]));
                                Functions::delay_1(3).await;
                                player.teleport_3(495, 618, false);
                            }
                        } else {
                            Functions::say_3(player, n, &arr!([s("i'm afraid not")])).await;
                            Functions::npcsay(player, n, &arr!([s("to make it you need swamp tar mixed with flour heated over a fire"), s("the only supply of swamp tar is in the swamps below lumbridge"), s("i can't fix the row boat without it")])).await;
                            Functions::say_3(player, n, &arr!([s("ok, i'll try to find some")])).await;
                        }
                    }
                    3 => {
                        if player.get_location().in_ardougne() {
                            Functions::say_3(player, n, &arr!([s("hello holgart")])).await;
                            Functions::npcsay(player, n, &arr!([s("hello again land lover"), s("there's some strange going's on, on that platform i tell you")])).await;
                            let go_menu: i32 = Functions::multi_4(player, n, false, &arr!([s("will you take me there?"), s("i'm keeping away from there")])).await;
                            if go_menu == 0 {
                                Functions::say_3(player, n, &arr!([s("will you take me back there?")])).await;
                                Functions::npcsay(player, n, &arr!([s("of course m'hearty"), s("if that's what you want")])).await;
                                Functions::mes(&arr!([s("you board the small row boat")]));
                                Functions::delay_1(3).await;
                                self.check_torch_crossing(player).await;
                                Functions::mes(&arr!([s("you arrive at the fishing platform")]));
                                Functions::delay_1(3).await;
                                player.teleport_3(495, 618, false);
                            } else if go_menu == 1 {
                                Functions::say_3(player, n, &arr!([s("i'm keeping away from there")])).await;
                                Functions::npcsay(player, n, &arr!([s("fair enough m'hearty")])).await;
                            }
                        } else {
                            Functions::say_3(player, n, &arr!([s("hey holgart")])).await;
                            Functions::npcsay(player, n, &arr!([s("have you had enough of this place yet?"), s("it's scaring me")])).await;
                            let go_back: i32 = Functions::multi_3(player, n, &arr!([s("no, i'm going to stay a while"), s("okay, lets go back")])).await;
                            if go_back == 0 {
                                Functions::npcsay(player, n, &arr!([s("okay, you're the boss")])).await;
                            } else if go_back == 1 {
                                Functions::npcsay(player, n, &arr!([s("okay m'hearty jump on")])).await;
                                Functions::mes(&arr!([s("you arrive back on shore")]));
                                Functions::delay_1(3).await;
                                player.teleport_3(515, 613, false);
                            }
                        }
                    }
                    4 => {
                        if player.get_location().in_platform_area() {
                            Functions::say_3(player, n, &arr!([s("holgart, something strange is going on here")])).await;
                            Functions::npcsay(player, n, &arr!([s("you're telling me"), s("none of the sailors seem to remember who i am")])).await;
                            Functions::say_3(player, n, &arr!([s("apparently kenniths father left for help a couple of days ago")])).await;
                            Functions::npcsay(player, n, &arr!([s("that's a worry, no ones heard from him on shore"), s("come on, we better go look for him")])).await;
                            Functions::mes(&arr!([s("you board the row boat")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("you arrive on a small island")]));
                            Functions::delay_1(3).await;
                            player.teleport_3(512, 639, false);
                        } else if player.get_location().in_ardougne() {
                            Functions::say_3(player, n, &arr!([s("hello holgart")])).await;
                            Functions::npcsay(player, n, &arr!([s("hello again land lover"), s("there's some strange going's on, on that platform i tell you")])).await;
                            let go_menu: i32 = Functions::multi_4(player, n, false, &arr!([s("will you take me there?"), s("i'm keeping away from there")])).await;
                            if go_menu == 0 {
                                Functions::say_3(player, n, &arr!([s("will you take me back there?")])).await;
                                Functions::npcsay(player, n, &arr!([s("of course m'hearty"), s("if that's what you want")])).await;
                                Functions::mes(&arr!([s("you board the small row boat")]));
                                Functions::delay_1(3).await;
                                self.check_torch_crossing(player).await;
                                Functions::mes(&arr!([s("you arrive at the fishing platform")]));
                                Functions::delay_1(3).await;
                                player.teleport_3(495, 618, false);
                            } else if go_menu == 1 {
                                Functions::say_3(player, n, &arr!([s("i'm keeping away from there")])).await;
                                Functions::npcsay(player, n, &arr!([s("fair enough m'hearty")])).await;
                            }
                        } else {
                            Functions::say_3(player, n, &arr!([s("where are we?")])).await;
                            Functions::npcsay(player, n, &arr!([s("someway of mainland still"), s("you better see if old matey's okay")])).await;
                        }
                    }
                    5 => {
                        if player.get_location().in_platform_area() {
                            Functions::say_3(player, n, &arr!([s("hey holgart")])).await;
                            Functions::npcsay(player, n, &arr!([s("have you had enough of this place yet?"), s("it's scaring me")])).await;
                            let go_back: i32 = Functions::multi_3(player, n, &arr!([s("no, i'm going to stay a while"), s("okay, lets go back")])).await;
                            if go_back == 0 {
                                Functions::npcsay(player, n, &arr!([s("okay, you're the boss")])).await;
                            } else if go_back == 1 {
                                Functions::npcsay(player, n, &arr!([s("okay m'hearty jump on")])).await;
                                Functions::mes(&arr!([s("you arrive back on shore")]));
                                Functions::delay_1(3).await;
                                player.teleport_3(515, 613, false);
                            }
                        } else if player.get_location().in_ardougne() {
                            Functions::say_3(player, n, &arr!([s("hello holgart")])).await;
                            Functions::npcsay(player, n, &arr!([s("hello again land lover"), s("there's some strange going's on, on that platform i tell you")])).await;
                            let go_menu: i32 = Functions::multi_4(player, n, false, &arr!([s("will you take me there?"), s("i'm keeping away from there")])).await;
                            if go_menu == 0 {
                                Functions::say_3(player, n, &arr!([s("will you take me back there?")])).await;
                                Functions::npcsay(player, n, &arr!([s("of course m'hearty"), s("if that's what you want")])).await;
                                Functions::mes(&arr!([s("you board the small row boat")]));
                                Functions::delay_1(3).await;
                                self.check_torch_crossing(player).await;
                                Functions::mes(&arr!([s("you arrive at the fishing platform")]));
                                Functions::delay_1(3).await;
                                player.teleport_3(495, 618, false);
                            } else if go_menu == 1 {
                                Functions::say_3(player, n, &arr!([s("i'm keeping away from there")])).await;
                                Functions::npcsay(player, n, &arr!([s("fair enough m'hearty")])).await;
                            }
                        } else {
                            Functions::say_3(player, n, &arr!([s("we had better get back to the platform"), s("and see what's going on")])).await;
                            Functions::npcsay(player, n, &arr!([s("you're right"), s("it all sounds pretty creepy")])).await;
                            Functions::mes(&arr!([s("you arrive back at the fishing platform")]));
                            Functions::delay_1(3).await;
                            player.teleport_3(495, 618, false);
                        }
                    }
                    6 => {
                        if player.get_location().in_platform_area() {
                            Functions::say_3(player, n, &arr!([s("did you get the kid back to shore?")])).await;
                            Functions::npcsay(player, n, &arr!([s("yes, he's safe and sound with his parents"), s("your turn to return to land now adventurer")])).await;
                            Functions::say_3(player, n, &arr!([s("looking forward to it")])).await;
                            player.message(&s("you board the small row boat"));
                            player.message(&s("you arrive back on shore"));
                            player.teleport_3(515, 613, false);
                        } else {
                            Functions::say_3(player, n, &arr!([s("hello holgart")])).await;
                            Functions::npcsay(player, n, &arr!([s("hello again land lover"), s("there's some strange going's on, on that platform i tell you")])).await;
                            let go_menu: i32 = Functions::multi_4(player, n, false, &arr!([s("will you take me there?"), s("i'm keeping away from there")])).await;
                            if go_menu == 0 {
                                Functions::say_3(player, n, &arr!([s("will you take me back there?")])).await;
                                Functions::npcsay(player, n, &arr!([s("of course m'hearty"), s("if that's what you want")])).await;
                                Functions::mes(&arr!([s("you board the small row boat")]));
                                Functions::delay_1(3).await;
                                self.check_torch_crossing(player).await;
                                Functions::mes(&arr!([s("you arrive at the fishing platform")]));
                                Functions::delay_1(3).await;
                                player.teleport_3(495, 618, false);
                            } else if go_menu == 1 {
                                Functions::say_3(player, n, &arr!([s("i'm keeping away from there")])).await;
                                Functions::npcsay(player, n, &arr!([s("fair enough m'hearty")])).await;
                            }
                        }
                    }
                    -1 => {
                        if player.get_location().in_ardougne() {
                            Functions::say_3(player, n, &arr!([s("hello again holgart")])).await;
                            Functions::npcsay(player, n, &arr!([s("well hello again m'hearty"), s("your land loving legs getting bored?"), s("fancy some cold and wet underfoot?")])).await;
                            Functions::say_3(player, n, &arr!([s("pardon")])).await;
                            Functions::npcsay(player, n, &arr!([s("fancy going out to sea?")])).await;
                            let go_menu: i32 = Functions::multi_3(player, n, &arr!([s("i'll come back later"), s("okay lets do it")])).await;
                            if go_menu == 0 {
                                Functions::npcsay(player, n, &arr!([s("okay then"), s("i'll wait here for you")])).await;
                            }
                            if go_menu == 1 {
                                Functions::npcsay(player, n, &arr!([s("hold on tight")])).await;
                                Functions::mes(&arr!([s("you board the small row boat")]));
                                Functions::delay_1(3).await;
                                self.check_torch_crossing(player).await;
                                Functions::mes(&arr!([s("you arrive at the fishing platform")]));
                                Functions::delay_1(3).await;
                                player.teleport_3(495, 618, false);
                            }
                        } else {
                            Functions::say_3(player, n, &arr!([s("hey holgart")])).await;
                            Functions::npcsay(player, n, &arr!([s("have you had enough of this place yet?"), s("it's scaring me")])).await;
                            let go_back: i32 = Functions::multi_3(player, n, &arr!([s("no, i'm going to stay a while"), s("okay, lets go back")])).await;
                            if go_back == 0 {
                                Functions::npcsay(player, n, &arr!([s("okay, you're the boss")])).await;
                            } else if go_back == 1 {
                                Functions::npcsay(player, n, &arr!([s("okay m'hearty jump on")])).await;
                                Functions::mes(&arr!([s("you arrive back on shore")]));
                                Functions::delay_1(3).await;
                                player.teleport_3(515, 613, false);
                            }
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn check_torch_crossing<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_carried_items().has_catalog_id_2(ItemId::LIT_TORCH.id(), &Optional::of(&Some(false))) {
                player.get_carried_items().remove(&Item::new(ItemId::LIT_TORCH.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::UNLIT_TORCH.id()));
                Functions::mes(&arr!([s("your torch goes out on the crossing")]));
                Functions::delay_1(3).await;
            }
        })
    }
    pub fn block_take_obj(&self, player: &Player, i: &GroundItem) -> bool {
        return i.get_id() == ItemId::SEASLUG.id();
    }
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, i: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            if i.get_id() == ItemId::SEASLUG.id() {
                let damage: i32 = DataConversions::get_random().below(8) + 1;
                player.message(&s("you pick up the seaslug"));
                player.message(&s("it sinks its teeth deep into you hand"));
                player.damage(damage);
                Functions::say_3(player, &null(), &arr!([s("ouch")])).await;
                player.message(&s("you drop the sea slug"));
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 458 || obj.get_id() == 453;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 458 {
                if player.get_quest_stage(self.get_quest_id()) < 5 {
                    Functions::mes(&arr!([s("You climb up the ladder")]));
                    Functions::delay_1(3).await;
                    player.teleport_3(494, 1561, false);
                    return;
                }
                if player.get_quest_stage(self.get_quest_id()) >= 5 {
                    if !player.get_carried_items().has_catalog_id_2(ItemId::LIT_TORCH.id(), &Optional::of(&Some(false))) {
                        let damage: i32 = DataConversions::get_random().below(1) + 7;
                        player.message(&s("You attempt to climb up the ladder"));
                        player.message(&s("the fishermen approach you"));
                        player.message(&s("and throw you back down the ladder"));
                        player.damage(damage);
                        Functions::say_3(player, &null(), &arr!([s("ouch")])).await;
                    } else {
                        Functions::mes(&arr!([s("You climb up the ladder")]));
                        Functions::delay_1(3).await;
                        player.teleport_3(494, 1561, false);
                        player.message(&s("the fishermen seem afraid of your torch"));
                    }
                }
            } else if obj.get_id() == 453 {
                if player.get_quest_stage(self.get_quest_id()) == 5 {
                    Functions::mes(&arr!([s("you rotate the crane around")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("to the far platform")]));
                    Functions::delay_1(3).await;
                    let first_rotation: GameObject = GameObject::new_5(&obj.get_world(), &obj.get_location(), 453, 5, 0);
                    player.get_world().replace_game_object(obj, &first_rotation);
                    Functions::delay().await;
                    let second_rotation: GameObject = GameObject::new_5(&obj.get_world(), &obj.get_location(), 453, 6, 0);
                    player.get_world().replace_game_object(obj, &second_rotation);
                    Functions::say_3(player, &null(), &arr!([s("jump on kennith!")])).await;
                    player.message(&s("kennith comes out through the broken panal"));
                    let third_rotation: GameObject = GameObject::new_5(&obj.get_world(), &obj.get_location(), 453, 5, 0);
                    player.get_world().replace_game_object(obj, &third_rotation);
                    Functions::delay().await;
                    let fourth_rotation: GameObject = GameObject::new_5(&obj.get_world(), &obj.get_location(), 453, 4, 0);
                    player.get_world().replace_game_object(obj, &fourth_rotation);
                    Functions::mes(&arr!([s("he climbs onto the fishing net")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("you rotate the crane back around")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("and lower kennith to the row boat waiting below")]));
                    Functions::delay_1(3).await;
                    player.update_quest_stage(self.get_quest_id(), 6);
                    player.get_cache().remove(&s("loose_panel"));
                    player.get_cache().remove(&s("lit_torch"));
                } else if player.get_quest_stage(self.get_quest_id()) > 0 && player.get_quest_stage(self.get_quest_id()) < 5 {
                    Functions::mes(&arr!([s("you rotate the crane around")]));
                    Functions::delay_1(3).await;
                } else {
                    player.message(&s("Nothing interesting happens"));
                }
            }
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return obj.get_id() == 124;
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 124 {
                if player.get_quest_stage(self.get_quest_id()) == 5 {
                    Functions::mes(&arr!([s("you kick the loose panel")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("the wood is rotten and crumbles away")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("leaving an opening big enough for kennith to climb through")]));
                    Functions::delay_1(3).await;
                    player.get_cache().store(&s("loose_panel"), Some(true));
                } else {
                    Functions::mes(&arr!([s("you kick the loose panal")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("nothing interesting happens")]));
                    Functions::delay_1(3).await;
                }
            }
        })
    }
}
