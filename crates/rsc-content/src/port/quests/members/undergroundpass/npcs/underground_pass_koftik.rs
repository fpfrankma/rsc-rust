// Translated from com.openrsc.server.plugins.authentic.quests.members.undergroundpass.npcs.UndergroundPassKoftik by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub UndergroundPassKoftik(UndergroundPassKoftikFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.undergroundpass.npcs.UndergroundPassKoftik" [QuestInterface, TalkNpcTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| UndergroundPassKoftik::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| UndergroundPassKoftik::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| UndergroundPassKoftik::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| UndergroundPassKoftik::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| UndergroundPassKoftik::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| UndergroundPassKoftik::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| UndergroundPassKoftik::of(this).on_talk_npc(player, n);
    }
}

impl UndergroundPassKoftik {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::UNDERGROUND_PASS;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Underground pass (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::UNDERGROUND_PASS().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let reward: QuestReward = Quest::UNDERGROUND_PASS().get().reward();
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            player.message(&s("you have completed the underground pass quest"));
            player.get_cache().set(&s("Iban blast_casts"), 25);
            player.get_cache().remove(&s("advised_koftik"));
        })
    }
    pub fn koftik_enter_cave_dialogue<'a>(player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([s("hello there, are you the kings scout?")])).await;
            Functions::npcsay(player, n, &arr!([s("that i am brave adventurer"), s("King lathas informed me that you need to cross these mountains"), s("i'm afraid you'll have to go through the ancient underground pass")])).await;
            Functions::say_3(player, n, &arr!([s("That's ok, i've travelled through many a cave in my time")])).await;
            Functions::npcsay(player, n, &arr!([s("these caves are different..they're filled with the spirit of Zamorak"), s("You can feel it as you wind your way round the stalactites.."), s("an icy chill that penetrate's the very fabric of your being"), s("not so many travellers come down here these days..."), s("...but there are some who are still foolhardy enough")])).await;
            player.update_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS, 2);
            let menu: i32 = Functions::multi_3(player, n, &arr!([s("i'll take my chances"), s("tell me more")])).await;
            if menu == 0 {
                Functions::npcsay(player, n, &arr!([s("ok traveller, i'll catch up with you by the bridge")])).await;
            } else if menu == 1 {
                Functions::npcsay(player, n, &arr!([s("I remember seeing one such warrior. Going by the name of Randas..."), s("..he stood tall and proud like an elven king..."), s("..that same pride made him vulnerable to Zamorak's calls..."), s("..Randas' worthy desire to be a great and mighty warrior..."), s("..also made him corruptible to Zamorak's promises of glory"), s("..Zamorak showed him a way to achieve his goals, by appealing..."), s("..to that most base and dark nature that resides in all of us")])).await;
                Functions::say_3(player, n, &arr!([s("what happened to him?")])).await;
                Functions::npcsay(player, n, &arr!([s("no one knows")])).await;
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return Functions::in_array_object_objects(&n.get_id().obj(), &arr!([NpcId::KOFTIK_ARDOUGNE.id().obj(), NpcId::KOFTIK_CAVE1.id().obj(), NpcId::KOFTIK_CAVE2.id().obj(), NpcId::KOFTIK_CAVE3.id().obj(), NpcId::KOFTIK_CAVE4.id().obj(), NpcId::KOFTIK_RECOVERED.id().obj()]));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::KOFTIK_ARDOUGNE.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        player.message(&s("koftik doesn't seem interested in talking"));
                    }
                    1 => {
                        UndergroundPassKoftik::koftik_enter_cave_dialogue(player, n).await;
                    }
                    2 => {
                        Functions::npcsay(player, n, &arr!([s("i know it's scary in there"), s("but you'll have to go in alone"), s("i'll catch up as soon as i can")])).await;
                    }
                    3 | 4 => {
                        Functions::say_3(player, n, &arr!([s("hello koftik")])).await;
                        if player.get_cache().has_key(&s("orb_of_light1")) && player.get_cache().has_key(&s("orb_of_light2")) && player.get_cache().has_key(&s("orb_of_light3")) && player.get_cache().has_key(&s("orb_of_light4")) || player.get_quest_stage_questinterface(&self.up()) == 4 {
                            Functions::npcsay(player, n, &arr!([s("it scares me in there"), s("the voices, don't you hear them?")])).await;
                            Functions::say_3(player, n, &arr!([s("you'll be ok koftik")])).await;
                            return;
                        }
                        Functions::npcsay(player, n, &arr!([s("once your over the bridge keep going..."), s("..straight ahead, i'll meet you further up")])).await;
                    }
                    5 | 6 | 7 => {
                        player.message(&s("koftik doesn't seem interested in talking"));
                    }
                    8 => {
                        Functions::say_3(player, n, &arr!([s("thanks for getting me out koftik")])).await;
                        Functions::npcsay(player, n, &arr!([s("always a pleasure squire"), s("have you informed the king about iban?")])).await;
                        let menu: i32 = Functions::multi_3(player, n, &arr!([s("no, not yet"), s("yes, i've told him")])).await;
                        if menu == 0 {
                            Functions::npcsay(player, n, &arr!([s("traveller this is no time to linger"), s("the king must know that ibans dead"), s("this is a truly historical moment for ardounge")])).await;
                        } else if menu == 1 {
                            Functions::npcsay(player, n, &arr!([s("good to hear, the sooner we find king Tyras.."), s("the better")])).await;
                        }
                    }
                    -1 => {
                        Functions::say_3(player, n, &arr!([s("hello koftik")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello adventurer, how's things?")])).await;
                        Functions::say_3(player, n, &arr!([s("not bad, yourself?")])).await;
                        Functions::npcsay(player, n, &arr!([s("im good, just keeping an eye out")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::KOFTIK_CAVE1.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    2 => {
                        Functions::say_3(player, n, &arr!([s("koftik, how can we cross the bridge?")])).await;
                        Functions::npcsay(player, n, &arr!([s("i'm not sure, seems as if others were here before us though")])).await;
                        if !player.get_carried_items().has_catalog_id_2(ItemId::DAMP_CLOTH.id(), &Optional::<Option<bool>>::empty()) {
                            Functions::npcsay(player, n, &arr!([s("i found this cloth amongst the charred remains of arrows")])).await;
                            Functions::say_3(player, n, &arr!([s("charred arrows?")])).await;
                            Functions::npcsay(player, n, &arr!([s("they must have been trying to burn something")])).await;
                            Functions::say_3(player, n, &arr!([s("or someone!")])).await;
                            Functions::give(player, ItemId::DAMP_CLOTH.id(), 1);
                        }
                        Functions::say_3(player, n, &arr!([s("interesting, we better keep our eyes open")])).await;
                        Functions::npcsay(player, n, &arr!([s("There also seems to the remains of a diary")])).await;
                        let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("not to worry, probably just kid litter"), s("what does it say?")])).await;
                        if menu == 0 {
                            Functions::say_3(player, n, &arr!([s("not to worry, probably just litter")])).await;
                            Functions::npcsay(player, n, &arr!([s("well..maybe?")])).await;
                        } else if menu == 1 {
                            Functions::say_3(player, n, &arr!([s("what does it say?")])).await;
                            Functions::mes(&arr!([s("@red@it seems to be written by the adventurer Randas, it reads...")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("@red@It began as a whisper in my ears. Dismissing the sounds...")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("@red@..as the whistling of the wind, I steeled myself against...")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("@red@..these forces and continued on my way")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("@red@But the whispers became moans...")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("@red@at once fearsome and enticing like the call of some beautiful siren")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("@red@Join us! The voices cried, Join us!")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("@red@Your greatness lies within you, but only Zamorak can unlock your potential..")]));
                            Functions::delay_1(3).await;
                            Functions::say_3(player, n, &arr!([s("it sounds like randas was losing it")])).await;
                        }
                    }
                    3 | 4 | 5 | 6 | 7 | -1 => {
                        Functions::say_3(player, n, &arr!([s("hi koftik")])).await;
                        if !player.get_carried_items().has_catalog_id_2(ItemId::DAMP_CLOTH.id(), &Optional::<Option<bool>>::empty()) {
                            Functions::give(player, ItemId::DAMP_CLOTH.id(), 1);
                            player.message(&s("koftik gives you a damp cloth"));
                        }
                    }
                    8 => {
                        Functions::say_3(player, n, &arr!([s("thanks for getting me out koftik")])).await;
                        Functions::npcsay(player, n, &arr!([s("always a pleasure squire")])).await;
                        if !player.get_carried_items().has_catalog_id_2(ItemId::DAMP_CLOTH.id(), &Optional::<Option<bool>>::empty()) {
                            Functions::give(player, ItemId::DAMP_CLOTH.id(), 1);
                            player.message(&s("koftik gives you a damp cloth"));
                        }
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::KOFTIK_CAVE2.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    3 | 4 => {
                        Functions::say_3(player, n, &arr!([s("hello koftik")])).await;
                        Functions::npcsay(player, n, &arr!([s("how are you bearing adventurer?")])).await;
                        Functions::say_3(player, n, &arr!([s("i'm still alive, and you?")])).await;
                        Functions::npcsay(player, n, &arr!([s("cold, i can feel it in my blood, so cold")])).await;
                        player.message(&s("koftik seems to be poorly"));
                        Functions::say_3(player, n, &arr!([s("where do we go now koftik?")])).await;
                        Functions::npcsay(player, n, &arr!([s("straight on again, more winding passages"), s("more lethal traps, more blood and more pain"), s("blood..pain.. hee hee,  more blood.. hee hee")])).await;
                        Functions::say_3(player, n, &arr!([s("are you sure you're ok?")])).await;
                        Functions::npcsay(player, n, &arr!([s("erm..yes..i'll be fine, just go ahead i'll catch up")])).await;
                    }
                    5 | 6 | 7 => {
                        player.message(&s("koftik doesn't seem interested in talking"));
                    }
                    8 => {
                        Functions::say_3(player, n, &arr!([s("thanks for getting me out koftik")])).await;
                        Functions::npcsay(player, n, &arr!([s("always a pleasure squire")])).await;
                    }
                    -1 => {
                        Functions::say_3(player, n, &arr!([s("hello koftik")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello adventurer, how's things?")])).await;
                        Functions::say_3(player, n, &arr!([s("not bad, yourself?")])).await;
                        Functions::npcsay(player, n, &arr!([s("im good, just keeping an eye out")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::KOFTIK_CAVE3.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    3 | 4 => {
                        Functions::say_3(player, n, &arr!([s("hello koftik")])).await;
                        if player.get_quest_stage_questinterface(&self.up()) == 4 {
                            Functions::npcsay(player, n, &arr!([s("are you ok?, i heard a rumble further down the cavern"), s("i thought the whole place was going to cave in")])).await;
                            Functions::say_3(player, n, &arr!([s("im fine")])).await;
                            Functions::npcsay(player, n, &arr!([s("i assumed you were dead, or worse")])).await;
                            Functions::say_3(player, n, &arr!([s("i've managed to survive so far")])).await;
                            Functions::npcsay(player, n, &arr!([s("the passsage ahead's blocked ,but you should be able to get through"), s("i'll follow behind"), s("aaaaaarrgghhh")])).await;
                            Functions::say_3(player, n, &arr!([s("what's wrong?")])).await;
                            Functions::npcsay(player, n, &arr!([s("it's the voices, can't you hear them"), s("they wont leave me be"), s("i feel him calling to me")])).await;
                        } else {
                            Functions::npcsay(player, n, &arr!([s("keep back foul beast of the nigh.. ,wait, it's you!")])).await;
                            Functions::say_3(player, n, &arr!([s("as far as i know")])).await;
                            Functions::npcsay(player, n, &arr!([s("i assumed you were dead, or worse")])).await;
                            Functions::say_3(player, n, &arr!([s("i've managed to survive so far")])).await;
                            Functions::npcsay(player, n, &arr!([s("the passsage ahead's blocked ,but you should be able to get through"), s("i'll follow behind"), s("aaaaaarrgghhh")])).await;
                            Functions::say_3(player, n, &arr!([s("what's wrong?")])).await;
                            Functions::npcsay(player, n, &arr!([s("it's the voices, can't you hear them?"), s("they wont leave be"), s("i feel him calling to me")])).await;
                        }
                    }
                    5 | 6 | 7 => {
                        player.message(&s("koftik doesn't seem interested in talking"));
                    }
                    8 => {
                        Functions::say_3(player, n, &arr!([s("thanks for getting me out koftik")])).await;
                        Functions::npcsay(player, n, &arr!([s("always a pleasure squire")])).await;
                    }
                    -1 => {
                        Functions::say_3(player, n, &arr!([s("hello koftik")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello adventurer, how's things?")])).await;
                        Functions::say_3(player, n, &arr!([s("not bad, yourself?")])).await;
                        Functions::npcsay(player, n, &arr!([s("im good, just keeping an eye out")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::KOFTIK_CAVE4.id() {
                player.message(&s("The Koftik does not appear interested in talking"));
            } else if n.get_id() == NpcId::KOFTIK_RECOVERED.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    8 => {
                        Functions::npcsay(player, n, &arr!([s("traveller, where am i?, i can't remeber a thing")])).await;
                        Functions::say_3(player, n, &arr!([s("we were losing you to ibans influence")])).await;
                        Functions::npcsay(player, n, &arr!([s("what?..of corse, the voices"), s("but they've stopped, what happened?")])).await;
                        Functions::say_3(player, n, &arr!([s("ibans dead, i destroyed him")])).await;
                        Functions::npcsay(player, n, &arr!([s("you've done well, now we must inform the king"), s("he'll have to send in some high mages to..."), s("reserrect the well of voyage"), s("follow me, i'll lead you out")])).await;
                        Functions::say_3(player, n, &arr!([s("at last!, i've had enough of caves")])).await;
                        Functions::mes(&arr!([s("koftik leads you back up through the winding caverns")]));
                        Functions::delay_1(3).await;
                        player.teleport(714, 581);
                        player.message(&s("and back to the cave entrance"));
                    }
                    _ => {}
                }
            }
        })
    }
}
