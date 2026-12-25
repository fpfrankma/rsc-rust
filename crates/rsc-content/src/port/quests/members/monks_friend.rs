// Translated from com.openrsc.server.plugins.authentic.quests.members.MonksFriend by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub MonksFriend(MonksFriendFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.MonksFriend" [QuestInterface, TalkNpcTrigger, UseNpcTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| MonksFriend::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| MonksFriend::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| MonksFriend::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| MonksFriend::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| MonksFriend::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| MonksFriend::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| MonksFriend::of(this).on_talk_npc(player, n);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| MonksFriend::of(this).block_use_npc(player, npc, item);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, npc, item| MonksFriend::of(this).on_use_npc(player, npc, item);
    }
}

impl MonksFriend {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::MONKS_FRIEND;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Monk's friend (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::MONKS_FRIEND().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("Well done you have completed the monks friend quest"));
            let reward: QuestReward = Quest::MONKS_FRIEND().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::BROTHER_CEDRIC.id() || n.get_id() == NpcId::BROTHER_OMAD.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::BROTHER_OMAD.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("...yawn...oh, hello...yawn.."), s("I'm sorry, I'm just so tired.."), s("I haven't slept in a week"), s("It's driving me mad")])).await;
                        let first_menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Why can't you sleep, what's wrong?"), s("sorry, i'm too busy to hear your problems")])).await;
                        if first_menu == 0 {
                            Functions::say_3(player, n, &arr!([s("Why can't you sleep, what's wrong?")])).await;
                            Functions::npcsay(player, n, &arr!([s("It's the brother Androe's son"), s("with his constant waaaaaah..waaaaaaaaah"), s(" Androe said it's natural, but it's just annoying")])).await;
                            Functions::say_3(player, n, &arr!([s("I suppose that's what kids do")])).await;
                            Functions::npcsay(player, n, &arr!([s("he was fine, up until last week"), s("thieves broke in"), s("They stole his favourite sleeping blanket"), s("now he won't rest until it's returned"), s("..and that means neither can I!")])).await;
                            let second_menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Can I help at all?"), s("I'm sorry to hear that, I hope you find his blanket")])).await;
                            if second_menu == 0 {
                                Functions::say_3(player, n, &arr!([s("can I help at all?")])).await;
                                Functions::npcsay(player, n, &arr!([s("please do, we are peaceful men"), s(" but you could recover the blanket from the thieves")])).await;
                                Functions::say_3(player, n, &arr!([s("where are they?")])).await;
                                Functions::npcsay(player, n, &arr!([s("they hide in a secret cave in the forest"), s("..it's hidden under a ring of stones"), s("please, bring back the blanket")])).await;
                                player.update_quest_stage(self.get_quest_id(), 1);
                            } else if second_menu == 1 {
                                Functions::say_3(player, n, &arr!([s("I'm sorry to hear that, I hope you find his blanket")])).await;
                            }
                        } else if first_menu == 1 {
                            Functions::say_3(player, n, &arr!([s("Sorry, I'm too busy to hear your problems")])).await;
                        }
                    }
                    1 => {
                        Functions::say_3(player, n, &arr!([s("Hello ")])).await;
                        Functions::npcsay(player, n, &arr!([s("...yawn...oh, hello again...yawn.."), s("..please tell me you have the blanket")])).await;
                        if player.get_carried_items().remove(&Item::new(ItemId::BLANKET.id())) != -1 {
                            Functions::say_3(player, n, &arr!([s("Yes I returned it from the clutches of the evil thieves")])).await;
                            Functions::npcsay(player, n, &arr!([s("Really, that's excellent, well done"), s("that should cheer up Androe's son"), s("and maybe I will be able to get some rest"), s("..yawn..i'm off to bed, farewell brave traveller.")])).await;
                            Functions::mes(&arr!([s("well done, you have completed part 1 of the monks friend quest")]));
                            Functions::delay_1(3).await;
                            player.update_quest_stage(self.get_quest_id(), 2);
                        } else {
                            Functions::say_3(player, n, &arr!([s("I'm afraid not")])).await;
                            Functions::npcsay(player, n, &arr!([s("I need some sleep")])).await;
                        }
                    }
                    2 => {
                        Functions::say_3(player, n, &arr!([s("Hello, how are you")])).await;
                        Functions::npcsay(player, n, &arr!([s("much better now i'm sleeping well"), s("now I can organise the party")])).await;
                        Functions::say_3(player, n, &arr!([s("what party?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Androe's son's birthday party"), s("he's going to be one year old")])).await;
                        Functions::say_3(player, n, &arr!([s("that's sweet")])).await;
                        Functions::npcsay(player, n, &arr!([s("it's also a great excuse for a drink"), s("now we just need brother Cedric to return"), s("with the wine")])).await;
                        let third_menu: i32 = Functions::multi_3(player, n, &arr!([s("who's brother Cedric?"), s("enjoy it, i'll see you soon")])).await;
                        if third_menu == 0 {
                            Functions::npcsay(player, n, &arr!([s("Cedric lives here too"), s("we sent him out three days ago"), s("to collect wine, but he didn't return"), s("he most probably got drunk"), s("and lost in the forest"), s("I don't suppose you could look for him?"), s("then we can really party")])).await;
                            let fourth_menu: i32 = Functions::multi_3(player, n, &arr!([s("I've no time for that, sorry"), s("where should I look?"), s("can I come?")])).await;
                            if fourth_menu == 0 {
                            } else if fourth_menu == 1 {
                                Functions::npcsay(player, n, &arr!([s("oh, he won't be far"), s("probably out in the forest")])).await;
                                player.update_quest_stage(self.get_quest_id(), 3);
                            } else if fourth_menu == 2 {
                                Functions::npcsay(player, n, &arr!([s("of course,"), s("but we need the wine first")])).await;
                                player.update_quest_stage(self.get_quest_id(), 3);
                            }
                        } else if third_menu == 1 {
                        }
                    }
                    3 | 4 | 5 => {
                        Functions::say_3(player, n, &arr!([s("Hi there!")])).await;
                        Functions::npcsay(player, n, &arr!([s("oh my, I need a drink"), s("where is that brother Cedric")])).await;
                    }
                    6 => {
                        Functions::say_3(player, n, &arr!([s("Hi Omad, Brother Cedric is on his way")])).await;
                        Functions::npcsay(player, n, &arr!([s("good,good,good"), s("now we can party")])).await;
                        player.send_quest_complete(ServerConstantsQuests::MONKS_FRIEND).await;
                        Functions::npcsay(player, n, &arr!([s("I have little to repay you with"), s("but please, take these runestones")])).await;
                        Functions::give(player, ItemId::LAW_RUNE.id(), 8);
                    }
                    -1 => {
                        Functions::npcsay(player, n, &arr!([s("Dum dee do la la"), s("Hiccup"), s("That's good wine")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::BROTHER_CEDRIC.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 1 | 2 => {
                        Functions::say_3(player, n, &arr!([s("Hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("honey,money,woman,wine..")])).await;
                        Functions::say_3(player, n, &arr!([s("Are you ok?")])).await;
                        Functions::npcsay(player, n, &arr!([s(" yesshh...hic up...beautiful..")])).await;
                        Functions::say_3(player, n, &arr!([s("take care old monk")])).await;
                        Functions::npcsay(player, n, &arr!([s("la..di..da..hic..up..")])).await;
                        Functions::mes(&arr!([s("The monk has had too much to drink")]));
                        Functions::delay_1(3).await;
                    }
                    3 => {
                        Functions::say_3(player, n, &arr!([s("Brother Cedric are you okay?")])).await;
                        Functions::npcsay(player, n, &arr!([s("yeesshhh, i'm very, very...."), s("..drunk..hic..up..")])).await;
                        Functions::say_3(player, n, &arr!([s("brother Omad needs the wine.."), s("..for the party")])).await;
                        Functions::npcsay(player, n, &arr!([s(" oh dear, oh dear "), s("I knew I had to do something"), s("pleashhh, find me some water"), s("once i'm sober i'll help you.."), s("..take the wine back.")])).await;
                        player.update_quest_stage(self.get_quest_id(), 4);
                    }
                    4 => {
                        Functions::say_3(player, n, &arr!([s("Are you okay?")])).await;
                        Functions::npcsay(player, n, &arr!([s("...hic up..oh my head.."), s("..I need some water.")])).await;
                    }
                    5 => {
                        Functions::say_3(player, n, &arr!([s("Hello Cedric")])).await;
                        Functions::npcsay(player, n, &arr!([s("want to help me fix the cart?")])).await;
                        let cart_menu: i32 = Functions::multi_3(player, n, &arr!([s("Yes i'd be happy to"), s("No, not really")])).await;
                        if cart_menu == 0 {
                            Functions::npcsay(player, n, &arr!([s("i need some wood")])).await;
                            if player.get_carried_items().remove(&Item::new(ItemId::LOGS.id())) != -1 {
                                Functions::say_3(player, n, &arr!([s("here you go.."), s("I've got some wood")])).await;
                                Functions::npcsay(player, n, &arr!([s("well done, now i'll fix this cart"), s("you head back to Brother Omad"), s("Tell him i'm on my way"), s("I won't be long")])).await;
                                player.update_quest_stage(self.get_quest_id(), 6);
                            }
                        } else if cart_menu == 1 {
                        }
                    }
                    6 => {
                        Functions::say_3(player, n, &arr!([s("Hello Cedric")])).await;
                        Functions::npcsay(player, n, &arr!([s("hi, i'm almost done here"), s("go tell Omad that I.."), s("..won't be long")])).await;
                    }
                    -1 => {
                        Functions::npcsay(player, n, &arr!([s("Brother Oman sends you his thanks"), s("He won't be in a fit state to thank you in person any more")])).await;
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return npc.get_id() == NpcId::BROTHER_CEDRIC.id();
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::BROTHER_CEDRIC.id() {
                if player.get_quest_stage(self.get_quest_id()) == 4 && item.get_catalog_id() == ItemId::BUCKET_OF_WATER.id() {
                    Functions::thinkbubble(item);
                    Functions::delay_1(2).await;
                    player.get_carried_items().remove(item);
                    Functions::say_3(player, npc, &arr!([s("Cedric, here, drink some water")])).await;
                    Functions::npcsay(player, npc, &arr!([s("oh yes, my head's starting to spin"), s("gulp...gulp")])).await;
                    Functions::mes(&arr!([s("Brother Cedric drinks the water")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, npc, &arr!([s("aah, that's better")])).await;
                    Functions::mes(&arr!([s("you throw the excess water over brother Cedric")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, npc, &arr!([s("now i just need to fix..."), s("..this cart.."), s("..and we can go party"), s(".could you help?")])).await;
                    player.update_quest_stage(self.get_quest_id(), 5);
                    let water_menu: i32 = Functions::multi_3(player, npc, &arr!([s("No, i've helped enough monks today"), s("Yes i'd be happy to")])).await;
                    if water_menu == 0 {
                        Functions::npcsay(player, npc, &arr!([s("in that case i'd better drink.."), s("..more wine. It help's me think.")])).await;
                    } else if water_menu == 1 {
                        Functions::npcsay(player, npc, &arr!([s("i need some wood")])).await;
                        if player.get_carried_items().remove(&Item::new(ItemId::LOGS.id())) != -1 {
                            Functions::say_3(player, npc, &arr!([s("here you go.."), s("I've got some wood")])).await;
                            Functions::npcsay(player, npc, &arr!([s("well done, now i'll fix this cart"), s("you head back to Brother Omad"), s("Tell him i'm on my way"), s("I won't be long")])).await;
                            player.update_quest_stage(self.get_quest_id(), 6);
                        }
                    }
                }
            }
        })
    }
}
