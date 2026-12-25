// Translated from com.openrsc.server.plugins.authentic.quests.members.BioHazard by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BioHazard(BioHazardFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.BioHazard" [QuestInterface, TalkNpcTrigger, OpBoundTrigger, OpLocTrigger, UseLocTrigger, KillNpcTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| BioHazard::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| BioHazard::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| BioHazard::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| BioHazard::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| BioHazard::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| BioHazard::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| BioHazard::of(this).on_talk_npc(player, n);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| BioHazard::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| BioHazard::of(this).on_op_bound(player, obj, click);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| BioHazard::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| BioHazard::of(this).on_op_loc(player, obj, command);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| BioHazard::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| BioHazard::of(this).on_use_loc(player, obj, item);
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| BioHazard::of(this).block_kill_npc(player, n);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| BioHazard::of(this).on_kill_npc(player, n);
    }
}

impl BioHazard {
    pub const ELENAS_DOOR: i32 = 152;
    pub const JERICOS_CUPBOARD_ONE_OPEN: i32 = 71;
    pub const JERICOS_CUPBOARD_ONE_CLOSED: i32 = 56;
    pub const JERICOS_CUPBOARD_TWO_OPEN: i32 = 500;
    pub const JERICOS_CUPBOARD_TWO_CLOSED: i32 = 499;
    pub const WATCH_TOWER: i32 = 494;
    pub const VISUAL_ROPELADDER: i32 = 498;
    pub const COOKING_POT: i32 = 502;
    pub const NURSE_SARAHS_CUPBOARD_OPEN: i32 = 510;
    pub const NURSE_SARAHS_CUPBOARD_CLOSED: i32 = 509;
    pub const GET_INTO_CRATES_GATE: i32 = 504;
    pub const DISTILLATOR_CRATE: i32 = 505;
    pub const OTHER_CRATE: i32 = 290;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::BIOHAZARD;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Biohazard (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::BIOHAZARD().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let reward: QuestReward = Quest::BIOHAZARD().get().reward();
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat_5(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()), Some(true));
            }
            player.message(&s("you have completed the biohazard quest"));
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return DataConversions::in_array(&arr!([NpcId::ELENA_HOUSE.id(), NpcId::OMART.id(), NpcId::JERICO.id(), NpcId::KILRON.id(), NpcId::NURSE_SARAH.id(), NpcId::CHEMIST.id(), NpcId::CHANCY.id(), NpcId::HOPS.id(), NpcId::DEVINCI.id(), NpcId::KING_LATHAS.id(), NpcId::CHANCY_BAR.id(), NpcId::HOPS_BAR.id(), NpcId::DEVINCI_BAR.id(), NpcId::GUIDORS_WIFE.id(), NpcId::GUIDOR.id()]), n.get_id());
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if !player.get_world().get_server().get_config().f().member_world.get() {
                self.free_player_dialogue(player, n).await;
                return;
            }
            if n.get_id() == NpcId::ELENA_HOUSE.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("good to see you, elena")])).await;
                        Functions::npcsay(player, n, &arr!([s("you too, thanks for freeing me"), s("it's just a shame the mourners confiscated my equipment")])).await;
                        Functions::say_3(player, n, &arr!([s("what did they take?")])).await;
                        Functions::npcsay(player, n, &arr!([s("my distillator, I can't test any plague samples without it"), s("they're holding it in the mourner quarters in west ardounge"), s("i must somehow retrieve that distillator"), s("if i am to find a cure for this awful affliction")])).await;
                        let menu: i32 = Functions::multi_3(player, n, &arr!([s("i'll try to retrieve it for you"), s("well, good luck")])).await;
                        if menu == 0 {
                            Functions::npcsay(player, n, &arr!([s("i was hoping you would say that"), s("unfortunately they discovered the tunnel and filled it in"), s("we need another way over the wall")])).await;
                            Functions::say_3(player, n, &arr!([s("any ideas?")])).await;
                            Functions::npcsay(player, n, &arr!([s("my father's friend jerico is in communication with west ardounge"), s("he might be able to help"), s("he lives next to the chapel")])).await;
                            player.update_quest_stage_questinterface_int(&self.up(), 1);
                        } else if menu == 1 {
                            Functions::npcsay(player, n, &arr!([s("thanks traveller")])).await;
                        }
                    }
                    1 => {
                        Functions::say_3(player, n, &arr!([s("hello elena")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello brave adventurer"), s("any luck finding the distillator")])).await;
                        Functions::say_3(player, n, &arr!([s("no i'm afraid not")])).await;
                        Functions::npcsay(player, n, &arr!([s("speak to jerico, he will help you to cross the wall"), s("he lives next to the chapel")])).await;
                    }
                    2 => {
                        Functions::say_3(player, n, &arr!([s("hello elena, i've spoken to jerico")])).await;
                        Functions::npcsay(player, n, &arr!([s("was he able to help?")])).await;
                        Functions::say_3(player, n, &arr!([s("he has two friends who will help me cross the wall"), s("but first i need to distract the watch tower")])).await;
                        Functions::npcsay(player, n, &arr!([s("hmmm, could be tricky")])).await;
                    }
                    3 => {
                        Functions::say_3(player, n, &arr!([s("elena i've distracted the guards at the watch tower")])).await;
                        Functions::npcsay(player, n, &arr!([s("yes, i saw"), s("quickly meet with jerico's friends and cross the wall"), s("before the pigeons fly off")])).await;
                    }
                    4 => {
                        Functions::say_3(player, n, &arr!([s("hello again")])).await;
                        Functions::npcsay(player, n, &arr!([s("you're back, did you find the distillator?")])).await;
                        Functions::say_3(player, n, &arr!([s("i'm afraid not")])).await;
                        Functions::npcsay(player, n, &arr!([s("i can't test the samples without the distillator"), s("please don't give up until you find it")])).await;
                    }
                    5 => {
                        Functions::npcsay(player, n, &arr!([s("so, have you managed to retrieve my distillator?")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::DISTILLATOR.id(), &Optional::of(&Some(false))) {
                            Functions::npcsay(player, n, &arr!([s("You have - that's great!"), s("Now can you pass me those refraction agents please?")])).await;
                            Functions::mes(&arr!([s("You hand Elena the distillator and an assortment of vials")]));
                            Functions::delay_1(3).await;
                            player.get_carried_items().remove(&Item::new(ItemId::DISTILLATOR.id()));
                            Functions::say_3(player, n, &arr!([s("These look pretty fancy")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well, yes and no. The liquid honey isn't worth so much"), s("But the others are- especially this colourless ethenea"), s("And be careful with the sulphuric broline- it's highly poisonous")])).await;
                            Functions::say_3(player, n, &arr!([s("You're not kidding- I can smell it from here")])).await;
                            Functions::mes(&arr!([s("Elena puts the agents through the distillator")]));
                            Functions::delay_1(3).await;
                            Functions::npcsay(player, n, &arr!([s("I don't understand...the touch paper hasn't changed colour at all"), s("You'll need to go and see my old mentor Guidor. He lives in Varrock"), s("Take these vials and this sample to him")])).await;
                            Functions::mes(&arr!([s("elena gives you three vials and a sample in a tin container")]));
                            Functions::delay_1(3).await;
                            Functions::give(player, ItemId::LIQUID_HONEY.id(), 1);
                            Functions::give(player, ItemId::ETHENEA.id(), 1);
                            Functions::give(player, ItemId::SULPHURIC_BROLINE.id(), 1);
                            Functions::give(player, ItemId::PLAGUE_SAMPLE.id(), 1);
                            Functions::npcsay(player, n, &arr!([s("But first you'll need some more touch-paper. Go and see the chemist in Rimmington"), s("Just don't get into any fights, and be careful who you speak to"), s("Those vials are fragile, and plague carriers don't tend to be too popular")])).await;
                            player.update_quest_stage_questinterface_int(&self.up(), 6);
                        } else {
                            Functions::say_3(player, n, &arr!([s("i'm afraid not")])).await;
                            Functions::npcsay(player, n, &arr!([s("Oh, you haven't"), s("People may be dying even as we speak")])).await;
                        }
                    }
                    6 | 7 => {
                        Functions::npcsay(player, n, &arr!([s("what are you doing back here")])).await;
                        let menu6: i32 = Functions::multi_4(player, n, false, &arr!([s("I just find it hard to say goodbye sometimes"), s("I'm afraid I've lost some of the stuff that you gave me..."), s("i've forgotten what i need to do")])).await;
                        if menu6 == 0 {
                            Functions::say_3(player, n, &arr!([s("I just find it hard to say goodbye sometimes")])).await;
                            Functions::npcsay(player, n, &arr!([s("Yes...I have feelings for you too..."), s("Now get to work!")])).await;
                        } else if menu6 == 1 {
                            Functions::say_3(player, n, &arr!([s("I'm afraid I've you lost some of the stuff that you gave me")])).await;
                            Functions::npcsay(player, n, &arr!([s("That's alright, I've got plenty")])).await;
                            Functions::mes(&arr!([s("Elena replaces your items")]));
                            Functions::delay_1(3).await;
                            player.get_carried_items().remove(&Item::new(ItemId::LIQUID_HONEY.id()));
                            player.get_carried_items().get_inventory().add(&Item::new(ItemId::LIQUID_HONEY.id()));
                            player.get_carried_items().remove(&Item::new(ItemId::ETHENEA.id()));
                            player.get_carried_items().get_inventory().add(&Item::new(ItemId::ETHENEA.id()));
                            player.get_carried_items().remove(&Item::new(ItemId::SULPHURIC_BROLINE.id()));
                            player.get_carried_items().get_inventory().add(&Item::new(ItemId::SULPHURIC_BROLINE.id()));
                            player.get_carried_items().remove(&Item::new(ItemId::PLAGUE_SAMPLE.id()));
                            player.get_carried_items().get_inventory().add(&Item::new(ItemId::PLAGUE_SAMPLE.id()));
                            Functions::npcsay(player, n, &arr!([s("OK so that's the colourless ethenea..."), s("Some highly toxic sulphuric broline..."), s("And some bog-standard liquid honey...")])).await;
                            Functions::say_3(player, n, &arr!([s("Great. I'll be on my way")])).await;
                        } else if menu6 == 2 {
                            Functions::say_3(player, n, &arr!([s("i've forgotten what i need to do")])).await;
                            Functions::npcsay(player, n, &arr!([s("go to rimmington and get some touch paper from the chemist"), s("use his errand boys to smuggle the vials into varrock"), s("then go to varrock and take the sample to guidor, my old mentor")])).await;
                            Functions::say_3(player, n, &arr!([s("ok, i'll get to it")])).await;
                        }
                    }
                    8 => {
                        Functions::npcsay(player, n, &arr!([s("You're back! So what did Guidor say?")])).await;
                        Functions::say_3(player, n, &arr!([s("Nothing")])).await;
                        Functions::npcsay(player, n, &arr!([s("What?")])).await;
                        Functions::say_3(player, n, &arr!([s("He said that there is no plague")])).await;
                        Functions::npcsay(player, n, &arr!([s("So what, this thing has all been a big hoax?")])).await;
                        Functions::say_3(player, n, &arr!([s("Or maybe we're about to uncover something huge")])).await;
                        Functions::npcsay(player, n, &arr!([s("Then I think this thing may be bigger than both of us")])).await;
                        Functions::say_3(player, n, &arr!([s("What do you mean?")])).await;
                        Functions::npcsay(player, n, &arr!([s("I mean that you need to go right to the top"), s("You need to see the King of east Ardougne")])).await;
                        player.update_quest_stage_questinterface_int(&self.up(), 9);
                    }
                    9 => {
                        Functions::say_3(player, n, &arr!([s("hello elena")])).await;
                        Functions::npcsay(player, n, &arr!([s("you must go to king lathas immediately")])).await;
                    }
                    -1 => {
                        Functions::say_3(player, n, &arr!([s("hello elena")])).await;
                        Functions::npcsay(player, n, &arr!([s("hey, how are you?")])).await;
                        Functions::say_3(player, n, &arr!([s("good thanks, yourself?")])).await;
                        Functions::npcsay(player, n, &arr!([s("not bad, let me know when you hear from king lathas again")])).await;
                        Functions::say_3(player, n, &arr!([s("will do")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::OMART.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 1 => {
                        Functions::say_3(player, n, &arr!([s("hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello")])).await;
                        Functions::say_3(player, n, &arr!([s("how are you?")])).await;
                        Functions::npcsay(player, n, &arr!([s("fine thanks")])).await;
                    }
                    2 => {
                        Functions::say_3(player, n, &arr!([s("omart, jerico said you might be able to help me")])).await;
                        Functions::npcsay(player, n, &arr!([s("he informed me of your problem traveller"), s("i would be glad to help, i have a rope ladder"), s("and my associate, kilron, is waiting on the other side")])).await;
                        Functions::say_3(player, n, &arr!([s("good stuff")])).await;
                        Functions::npcsay(player, n, &arr!([s("unfortunately we can't risk it with the watch tower so close"), s("so first we need to distract the guards in the tower")])).await;
                        Functions::say_3(player, n, &arr!([s("how?")])).await;
                        Functions::npcsay(player, n, &arr!([s("try asking jerico, if he's not too busy with his pigeons"), s("I'll be waiting here for you")])).await;
                    }
                    3 => {
                        Functions::npcsay(player, n, &arr!([s("well done, the guards are having real trouble with those birds"), s("you must go now traveller, it's your only chance")])).await;
                        Functions::mes(&arr!([s("Omart calls to his associate")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, n, &arr!([s("Kilron!")])).await;
                        Functions::mes(&arr!([s("he throws one end of the rope ladder over the wall")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, n, &arr!([s("go now traveller")])).await;
                        let menu: i32 = Functions::multi_3(player, n, &arr!([s("ok lets do it"), s("I'll be back soon")])).await;
                        if menu == 0 {
                            self.rope_ladder_in_function(player).await;
                            player.update_quest_stage_questinterface_int(&self.up(), 4);
                        } else if menu == 1 {
                            Functions::npcsay(player, n, &arr!([s("don't take long"), s("the mourners will soon be rid of those birds")])).await;
                        }
                    }
                    4 | 5 => {
                        Functions::say_3(player, n, &arr!([s("hello omart")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello traveller"), s("the guards are still distracted if you wish to cross the wall")])).await;
                        let over_again: i32 = Functions::multi_4(player, n, false, &arr!([s("ok lets do it"), s("i'll be back soon")])).await;
                        if over_again == 0 {
                            Functions::say_3(player, n, &arr!([s("ok lets do it")])).await;
                            self.rope_ladder_in_function(player).await;
                        } else if over_again == 1 {
                            Functions::say_3(player, n, &arr!([s("I'll be back soon")])).await;
                            Functions::npcsay(player, n, &arr!([s("don't take long"), s("the mourners will soon be rid of those birds")])).await;
                        }
                    }
                    6 | 7 | 8 | 9 | -1 => {
                        Functions::say_3(player, n, &arr!([s("hello omart")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello adventurer"), s("i'm afraid it's too risky to use the ladder again"), s("but I believe that edmond's working on another tunnel")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::JERICO.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("can i help you?")])).await;
                        Functions::say_3(player, n, &arr!([s("just passing by")])).await;
                    }
                    1 => {
                        Functions::say_3(player, n, &arr!([s("hello jerico")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello, i've been expecting you"), s("elena tells me you need to cross the wall")])).await;
                        Functions::say_3(player, n, &arr!([s("that's right")])).await;
                        Functions::npcsay(player, n, &arr!([s("my messenger pigeons help me communicate with friends over the wall"), s("i have arranged for two friends to aid you with a rope ladder"), s("omart is waiting for you at the southend of the wall"), s("be careful, if the mourners catch you the punishment will be severe")])).await;
                        Functions::say_3(player, n, &arr!([s("thanks jerico")])).await;
                        player.update_quest_stage_questinterface_int(&self.up(), 2);
                    }
                    2 => {
                        Functions::say_3(player, n, &arr!([s("hello jerico")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello again"), s("you'll need someway to distract the watch tower"), s("otherwise you'll be caught for sure")])).await;
                        Functions::say_3(player, n, &arr!([s("any ideas?")])).await;
                        Functions::npcsay(player, n, &arr!([s("sorry, try asking omart"), s("i really must get back to feeding the messenger birds")])).await;
                    }
                    3 => {
                        Functions::say_3(player, n, &arr!([s("hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("the guards are distracted by the birds"), s("you must go now"), s("quickly traveller")])).await;
                    }
                    4 => {
                        Functions::say_3(player, n, &arr!([s("hello again jerico")])).await;
                        Functions::npcsay(player, n, &arr!([s("so you've returned traveller"), s("did you get what you wanted")])).await;
                        Functions::say_3(player, n, &arr!([s("not yet")])).await;
                        Functions::npcsay(player, n, &arr!([s("omart will be waiting by the wall"), s("In case you need to cross again")])).await;
                    }
                    5 | 6 | 7 | 8 | 9 | -1 => {
                        player.message(&s("jerico is busy looking for his bird feed"));
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::KILRON.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 1 | 2 | 3 => {
                        Functions::say_3(player, n, &arr!([s("hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello")])).await;
                        Functions::say_3(player, n, &arr!([s("how are you?")])).await;
                        Functions::npcsay(player, n, &arr!([s("busy")])).await;
                    }
                    4 | 5 | 6 | 7 | 8 | 9 | -1 => {
                        Functions::say_3(player, n, &arr!([s("hello kilron")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello traveller"), s("do you need to go back over?")])).await;
                        let menu: i32 = Functions::multi_3(player, n, &arr!([s("not yet kilron"), s("yes i do")])).await;
                        if menu == 0 {
                            Functions::npcsay(player, n, &arr!([s("okay, just give me the word")])).await;
                        } else if menu == 1 {
                            Functions::npcsay(player, n, &arr!([s("okay, quickly now")])).await;
                            self.rope_ladder_back_function(player).await;
                        }
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::NURSE_SARAH.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    4 | 5 => {
                        if player.get_cache().has_key(&s("rotten_apples")) {
                            Functions::say_3(player, n, &arr!([s("hello nurse")])).await;
                            Functions::npcsay(player, n, &arr!([s("oh hello there")])).await;
                            Functions::npcsay(player, n, &arr!([s("im afraid i can't stop and talk"), s("a group of mourners have became ill with food poisoning"), s("i need to go over and see what i can do")])).await;
                            Functions::say_3(player, n, &arr!([s("hmmm, strange that!")])).await;
                        } else {
                            Functions::say_3(player, n, &arr!([s("hello nurse")])).await;
                            Functions::npcsay(player, n, &arr!([s("i don't know how much longer i can cope here")])).await;
                            Functions::say_3(player, n, &arr!([s("what? is the plague getting to you?")])).await;
                            Functions::npcsay(player, n, &arr!([s("no, strangely enough the people here don't seem to be affected"), s("it's just the awful living conditions that are making people ill")])).await;
                            Functions::say_3(player, n, &arr!([s("i was under the impression that every one here was affected")])).await;
                            Functions::npcsay(player, n, &arr!([s("me too, but it doesn't seem to be the case")])).await;
                        }
                    }
                    _ => {
                        player.message(&s("nurse sarah doesn't feel like talking"));
                    }
                }
            } else if n.get_id() == NpcId::HOPS_BAR.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 7 {
                    if player.get_cache().has_key(&s("wrong_vial_hops")) {
                        Functions::say_3(player, n, &arr!([s("Hello. How was your journey?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Pretty thirst-inducing actually...")])).await;
                        Functions::say_3(player, n, &arr!([s("Please tell me that you haven't drunk the contents")])).await;
                        Functions::npcsay(player, n, &arr!([s("Of course I can tell you that I haven't drunk the contents"), s("But I'd be lying"), s("Sorry about that me old mucker- can I get you a drink?")])).await;
                        Functions::say_3(player, n, &arr!([s("No, I think you've done enough for now")])).await;
                        player.get_cache().remove(&s("wrong_vial_hops"));
                    } else if player.get_cache().has_key(&s("vial_hops")) {
                        Functions::say_3(player, n, &arr!([s("Hello. How was your journey?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Pretty thirst-inducing actually...")])).await;
                        Functions::say_3(player, n, &arr!([s("Please tell me that you haven't drunk the contents")])).await;
                        Functions::npcsay(player, n, &arr!([s("Oh the gods no! What do you take me for?"), s("Besides, the smell kind of put me off "), s("Here's your vial anyway")])).await;
                        player.message(&s("He gives you the vial of sulphuric broline"));
                        Functions::give(player, ItemId::SULPHURIC_BROLINE.id(), 1);
                        Functions::say_3(player, n, &arr!([s("Thanks. I'll leave you to your drink now")])).await;
                        player.get_cache().remove(&s("vial_hops"));
                    }
                } else {
                    player.message(&s("Hops doesn't feel like talking"));
                }
            } else if n.get_id() == NpcId::DEVINCI_BAR.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 7 {
                    if player.get_cache().has_key(&s("wrong_vial_vinci")) {
                        Functions::npcsay(player, n, &arr!([s("Hello again"), s("I hope your journey was as pleasant as mine")])).await;
                        Functions::say_3(player, n, &arr!([s("Yep. Anyway, I'll take the package off you now")])).await;
                        Functions::npcsay(player, n, &arr!([s("Package? That's a funny way to describe a liquid of such exquisite beauty")])).await;
                        let menu: i32 = Functions::multi_3(player, n, &arr!([s("I'm getting a bad feeling about this"), s("Just give me the stuff now please")])).await;
                        if menu == 0 {
                            Functions::say_3(player, n, &arr!([s("You do still have it don't you?")])).await;
                            Functions::npcsay(player, n, &arr!([s("Absolutely"), s("Its' just not stored in a vial anymore")])).await;
                            Functions::say_3(player, n, &arr!([s("What?")])).await;
                            Functions::npcsay(player, n, &arr!([s("Instead it has been liberated"), s("And it now gleams from the canvas of my latest epic:"), s("The Majesty of Varrock")])).await;
                            Functions::say_3(player, n, &arr!([s("That's great"), s("Thanks to you I'll have to walk back to East Ardougne to get another vial")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well you can't put a price on art")])).await;
                            player.get_cache().remove(&s("wrong_vial_vinci"));
                        } else if menu == 1 {
                            Functions::say_3(player, n, &arr!([s("You do still have it don't you?")])).await;
                            Functions::npcsay(player, n, &arr!([s("Absolutely"), s("Its' just not stored in a vial anymore")])).await;
                            Functions::say_3(player, n, &arr!([s("What?")])).await;
                            Functions::npcsay(player, n, &arr!([s("Instead it has been liberated"), s("And it now gleams from the canvas of my latest epic:"), s("The Majesty of Varrock")])).await;
                            Functions::say_3(player, n, &arr!([s("That's great"), s("Now I'll have to walk all the way back to East Ardougne to get another vial")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well you can't put a price on art")])).await;
                            player.get_cache().remove(&s("wrong_vial_vinci"));
                        }
                    } else if player.get_cache().has_key(&s("vial_vinci")) {
                        Functions::npcsay(player, n, &arr!([s("Hello again"), s("I hope your journey was as pleasant as mine")])).await;
                        Functions::say_3(player, n, &arr!([s("Well, it's always sunny in Runescape, as they say")])).await;
                        Functions::npcsay(player, n, &arr!([s("OK. Here it is")])).await;
                        Functions::mes(&arr!([s("He gives you the vial of ethenea")]));
                        Functions::delay_1(3).await;
                        Functions::give(player, ItemId::ETHENEA.id(), 1);
                        Functions::say_3(player, n, &arr!([s("Thanks. You've been a big help")])).await;
                        player.get_cache().remove(&s("vial_vinci"));
                    }
                } else {
                    player.message(&s("devinci doesn't feel like talking"));
                }
            } else if n.get_id() == NpcId::CHANCY_BAR.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 7 {
                    if player.get_cache().has_key(&s("wrong_vial_chancy")) {
                        Functions::say_3(player, n, &arr!([s("Hi.Thanks for doing that")])).await;
                        Functions::npcsay(player, n, &arr!([s("No problem. I've got some money for you actually")])).await;
                        Functions::say_3(player, n, &arr!([s("What do you mean?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Well it turns out that that potion you gave me was quite valuable...")])).await;
                        Functions::say_3(player, n, &arr!([s("What?")])).await;
                        Functions::npcsay(player, n, &arr!([s("And I know that I probably shouldn't have sold it..."), s("But some friends and I were having a little wager- the odds were just too good")])).await;
                        Functions::say_3(player, n, &arr!([s("You sold my vial and gambled with the money?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Actually, yes... but praise be to Saradomin, because I won!"), s("So all's well that ends well right?")])).await;
                        let menu: i32 = Functions::multi_3(player, n, &arr!([s("No. Nothing could be further from the truth"), s("You have no idea of what you have just done")])).await;
                        if menu == 0 {
                            Functions::npcsay(player, n, &arr!([s("Well there's no pleasing some people")])).await;
                            player.get_cache().remove(&s("wrong_vial_chancy"));
                        } else if menu == 1 {
                            Functions::npcsay(player, n, &arr!([s("Ignorance is bliss I'm afraid")])).await;
                            player.get_cache().remove(&s("wrong_vial_chancy"));
                        }
                    } else if player.get_cache().has_key(&s("vial_chancy")) {
                        Functions::say_3(player, n, &arr!([s("Hi.Thanks for doing that")])).await;
                        Functions::npcsay(player, n, &arr!([s("No problem")])).await;
                        player.message(&s("He gives you the vial of liquid honey"));
                        Functions::give(player, ItemId::LIQUID_HONEY.id(), 1);
                        Functions::npcsay(player, n, &arr!([s("Next time give me something more valuable"), s("I couldn't get anything for this on the blackmarket")])).await;
                        Functions::say_3(player, n, &arr!([s("That was the idea")])).await;
                        player.get_cache().remove(&s("vial_chancy"));
                    }
                } else {
                    player.message(&s("chancy doesn't feel like talking"));
                }
            } else if n.get_id() == NpcId::HOPS.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 7 {
                    if player.get_cache().has_key(&s("vial_hops")) || player.get_cache().has_key(&s("wrong_vial_hops")) {
                        Functions::npcsay(player, n, &arr!([s("I suppose I'd better get going"), s("I'll meet you at the The dancing donkey inn")])).await;
                        return;
                    }
                    Functions::say_3(player, n, &arr!([s("Hi,I've got something for you to take to Varrock")])).await;
                    Functions::npcsay(player, n, &arr!([s("Sounds like pretty thirsty work")])).await;
                    Functions::say_3(player, n, &arr!([s("Well, there's a pub in Varrock if you're desperate")])).await;
                    Functions::npcsay(player, n, &arr!([s("Don't worry, I'm a pretty resourceful fellow you know")])).await;
                    let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("You give him the vial of ethenea"), s("You give him the vial of liquid honey"), s("You give him the vial of sulphuric broline")])).await;
                    if menu == 0 {
                        if player.get_carried_items().has_catalog_id_2(ItemId::ETHENEA.id(), &Optional::of(&Some(false))) {
                            if !player.get_cache().has_key(&s("wrong_vial_hops")) {
                                player.get_cache().store(&s("wrong_vial_hops"), Some(true));
                                player.get_carried_items().remove(&Item::new(ItemId::ETHENEA.id()));
                                player.message(&s("You give him the vial of ethenea"));
                                Functions::say_3(player, n, &arr!([s("OK. I'll see you in Varrock")])).await;
                                Functions::npcsay(player, n, &arr!([s("Sure. I'm a regular at the The dancing donkey inn as it happens")])).await;
                            }
                        } else {
                            player.message(&s("You have no ethenea to give"));
                        }
                    } else if menu == 1 {
                        if player.get_carried_items().has_catalog_id_2(ItemId::LIQUID_HONEY.id(), &Optional::of(&Some(false))) {
                            if !player.get_cache().has_key(&s("wrong_vial_hops")) {
                                player.get_cache().store(&s("wrong_vial_hops"), Some(true));
                                player.get_carried_items().remove(&Item::new(ItemId::LIQUID_HONEY.id()));
                                player.message(&s("You give him the vial of liquid honey"));
                                Functions::say_3(player, n, &arr!([s("OK. I'll see you in Varrock")])).await;
                                Functions::npcsay(player, n, &arr!([s("Sure. I'm a regular at the The dancing donkey inn as it happens")])).await;
                            }
                        } else {
                            player.message(&s("You have no liquid honey to give"));
                        }
                    } else if menu == 2 {
                        if player.get_carried_items().has_catalog_id_2(ItemId::SULPHURIC_BROLINE.id(), &Optional::of(&Some(false))) {
                            if !player.get_cache().has_key(&s("vial_hops")) {
                                player.get_cache().store(&s("vial_hops"), Some(true));
                                player.get_carried_items().remove(&Item::new(ItemId::SULPHURIC_BROLINE.id()));
                                player.message(&s("You give him the vial of sulphuric broline"));
                                Functions::say_3(player, n, &arr!([s("OK. I'll see you in Varrock")])).await;
                                Functions::npcsay(player, n, &arr!([s("Sure. I'm a regular at the The dancing donkey inn as it happens")])).await;
                            }
                        } else {
                            player.message(&s("You have no sulphuric broline to give"));
                        }
                    }
                } else {
                    player.message(&s("He is not in a fit state to talk"));
                }
            } else if n.get_id() == NpcId::CHANCY.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 7 {
                    if player.get_cache().has_key(&s("vial_chancy")) || player.get_cache().has_key(&s("wrong_vial_chancy")) {
                        Functions::npcsay(player, n, &arr!([s("look, I've got your vial, but I'm not taking two"), s("I always like to play the percentages")])).await;
                        return;
                    }
                    Functions::say_3(player, n, &arr!([s("Hello, I've got a vial for you to take to Varrock")])).await;
                    Functions::npcsay(player, n, &arr!([s("Tssch... that chemist asks a lot for the wages he pays")])).await;
                    Functions::say_3(player, n, &arr!([s("Maybe you should ask him for more money")])).await;
                    Functions::npcsay(player, n, &arr!([s("Nah...I just use my initiative here and there")])).await;
                    let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("You give him the vial of ethenea"), s("You give him the vial of liquid honey"), s("You give him the vial of sulphuric broline")])).await;
                    if menu == 0 {
                        if player.get_carried_items().has_catalog_id_2(ItemId::ETHENEA.id(), &Optional::of(&Some(false))) {
                            if !player.get_cache().has_key(&s("wrong_vial_chancy")) {
                                player.get_cache().store(&s("wrong_vial_chancy"), Some(true));
                                player.get_carried_items().remove(&Item::new(ItemId::ETHENEA.id()));
                                Functions::mes(&arr!([s("You give him the vial of ethenea")]));
                                Functions::delay_1(3).await;
                                Functions::say_3(player, n, &arr!([s("Right. I'll see you later in the dancing donkey inn")])).await;
                                Functions::npcsay(player, n, &arr!([s("Be lucky")])).await;
                            }
                        } else {
                            player.message(&s("You can't give him what you don't have"));
                        }
                    } else if menu == 1 {
                        if player.get_carried_items().has_catalog_id_2(ItemId::LIQUID_HONEY.id(), &Optional::of(&Some(false))) {
                            if !player.get_cache().has_key(&s("vial_chancy")) {
                                player.get_cache().store(&s("vial_chancy"), Some(true));
                                player.get_carried_items().remove(&Item::new(ItemId::LIQUID_HONEY.id()));
                                Functions::mes(&arr!([s("You give him the vial of liquid honey")]));
                                Functions::delay_1(3).await;
                                Functions::say_3(player, n, &arr!([s("Right. I'll see you later in the dancing donkey inn")])).await;
                                Functions::npcsay(player, n, &arr!([s("Be lucky")])).await;
                            }
                        } else {
                            player.message(&s("You can't give him what you don't have"));
                        }
                    } else if menu == 2 {
                        if player.get_carried_items().has_catalog_id_2(ItemId::SULPHURIC_BROLINE.id(), &Optional::of(&Some(false))) {
                            if !player.get_cache().has_key(&s("wrong_vial_chancy")) {
                                player.get_cache().store(&s("wrong_vial_chancy"), Some(true));
                                player.get_carried_items().remove(&Item::new(ItemId::SULPHURIC_BROLINE.id()));
                                Functions::mes(&arr!([s("You give him the vial of sulphuric broline")]));
                                Functions::delay_1(3).await;
                                Functions::say_3(player, n, &arr!([s("Right.I'll see you later in the dancing donkey inn")])).await;
                                Functions::npcsay(player, n, &arr!([s("Be lucky")])).await;
                            }
                        } else {
                            player.message(&s("You can't give him what you don't have"));
                        }
                    }
                } else {
                    player.message(&s("Chancy doesn't feel like talking"));
                }
            } else if n.get_id() == NpcId::CHEMIST.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 7 {
                    Functions::say_3(player, n, &arr!([s("hello again")])).await;
                    Functions::npcsay(player, n, &arr!([s("oh hello, do you need more touch paper?")])).await;
                    if !player.get_carried_items().has_catalog_id_2(ItemId::TOUCH_PAPER.id(), &Optional::<Option<bool>>::empty()) {
                        Functions::say_3(player, n, &arr!([s("yes please")])).await;
                        Functions::npcsay(player, n, &arr!([s("ok there you go")])).await;
                        player.message(&s("the chemist gives you some touch paper"));
                        Functions::give(player, ItemId::TOUCH_PAPER.id(), 1);
                    } else {
                        Functions::say_3(player, n, &arr!([s("no i just wanted to say hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("oh, ok then ... hello")])).await;
                        Functions::say_3(player, n, &arr!([s("hi")])).await;
                    }
                    return;
                } else if player.get_carried_items().has_catalog_id_2(ItemId::PLAGUE_SAMPLE.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::LIQUID_HONEY.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::SULPHURIC_BROLINE.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::ETHENEA.id(), &Optional::of(&Some(false))) && player.get_quest_stage_questinterface(&self.up()) == 6 {
                    Functions::npcsay(player, n, &arr!([s("Sorry, I'm afraid we're just closing now, you'll have to come back another time")])).await;
                    let menu: i32 = Functions::multi_3(player, n, &arr!([s("This can't wait,I'm carrying a plague sample that desperately needs analysis"), s("It's OK I'm Elena's friend")])).await;
                    if menu == 0 {
                        Functions::npcsay(player, n, &arr!([s("You idiot! A plague sample should be confined to a lab"), s("I'm taking it off you- I'm afraid it's the only responsible thing to do")])).await;
                        player.message(&s("He takes the plague sample from you"));
                        player.get_carried_items().remove(&Item::new(ItemId::PLAGUE_SAMPLE.id()));
                    } else if menu == 1 {
                        Functions::npcsay(player, n, &arr!([s("Oh, well that's different then. Must be pretty important to come all this way"), s("How's everyone doing there anyway? Wasn't there was some plague scare")])).await;
                        let last_menu: i32 = Functions::multi_3(player, n, &arr!([s("that's why I'm here: I need some more touch paper for this plague sample"), s("Who knows... I just need some touch paper for a guy called Guidor")])).await;
                        if last_menu == 0 {
                            Functions::npcsay(player, n, &arr!([s("You idiot! A plague sample should be confined to a lab"), s("I'm taking it off you- I'm afraid it's the only responsible thing to do")])).await;
                            player.message(&s("He takes the plague sample from you"));
                            player.get_carried_items().remove(&Item::new(ItemId::PLAGUE_SAMPLE.id()));
                        } else if last_menu == 1 {
                            Functions::npcsay(player, n, &arr!([s("Guidor? This one's on me then- the poor guy. Sorry about the interrogation"), s("It's just that there's been rumours of a man travelling with a plague on him"), s("They're even doing spot checks in Varrock: it's a pharmeceutical disaster")])).await;
                            Functions::say_3(player, n, &arr!([s("Oh right...so am I going to be OK carrying these three vials with me?")])).await;
                            Functions::npcsay(player, n, &arr!([s("With touch paper as well? You're asking for trouble"), s("You'd be better using my errand boys outside- give them a vial each"), s("They're not the most reliable people in the world"), s("One's a painter, one's a gambler, and one's a drunk"), s("Still, if you pay peanuts you'll get monkeys, right?"), s("And it's better than entering Varrock with half a laborotory in your napsack")])).await;
                            Functions::say_3(player, n, &arr!([s("OK- thanks for your help, I know that Elena appreciates it")])).await;
                            Functions::npcsay(player, n, &arr!([s("Yes well don't stand around here gassing"), s("You'd better hurry if you want to see Guidor"), s("He won't be around for much longer")])).await;
                            player.message(&s("He gives you the touch paper"));
                            Functions::give(player, ItemId::TOUCH_PAPER.id(), 1);
                            player.update_quest_stage_questinterface_int(&self.up(), 7);
                        }
                    }
                } else {
                    player.message(&s("The chemist is busy at the moment"));
                }
            } else if n.get_id() == NpcId::DEVINCI.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 7 {
                    if player.get_cache().has_key(&s("vial_vinci")) || player.get_cache().has_key(&s("wrong_vial_vinci")) {
                        Functions::npcsay(player, n, &arr!([s("Oh, it's you again"), s("Please don't distract me now, I'm contemplating the sublime")])).await;
                        return;
                    }
                    Functions::say_3(player, n, &arr!([s("Hello.i hear you're an errand boy for the chemist")])).await;
                    Functions::npcsay(player, n, &arr!([s("Well that's my day job yes"), s("But I don't necessarily define my identity in such black and white terms")])).await;
                    Functions::say_3(player, n, &arr!([s("Good for you"), s("Now can you take a vial to Varrock for me?")])).await;
                    Functions::npcsay(player, n, &arr!([s("Go on then")])).await;
                    let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("You give him the vial of ethenea"), s("You give him the vial of liquid honey"), s("You give him the vial of sulphuric broline")])).await;
                    if menu == 0 {
                        if player.get_carried_items().has_catalog_id_2(ItemId::ETHENEA.id(), &Optional::of(&Some(false))) {
                            if !player.get_cache().has_key(&s("vial_vinci")) {
                                player.get_cache().store(&s("vial_vinci"), Some(true));
                                player.get_carried_items().remove(&Item::new(ItemId::ETHENEA.id()));
                                Functions::mes(&arr!([s("You give him the vial of ethenea")]));
                                Functions::delay_1(3).await;
                                Functions::npcsay(player, n, &arr!([s("OK. We're meeting at the dancing donkey in Varrock right?")])).await;
                                Functions::say_3(player, n, &arr!([s("That's right.")])).await;
                            }
                        } else {
                            player.message(&s("You can't give him what you don't have"));
                        }
                    } else if menu == 1 {
                        if player.get_carried_items().has_catalog_id_2(ItemId::LIQUID_HONEY.id(), &Optional::of(&Some(false))) {
                            if !player.get_cache().has_key(&s("wrong_vial_vinci")) {
                                player.get_cache().store(&s("wrong_vial_vinci"), Some(true));
                                player.get_carried_items().remove(&Item::new(ItemId::LIQUID_HONEY.id()));
                                Functions::mes(&arr!([s("You give him the vial of liquid honey")]));
                                Functions::delay_1(3).await;
                                Functions::npcsay(player, n, &arr!([s("OK. We're meeting at the dancing donkey in Varrock right?")])).await;
                                Functions::say_3(player, n, &arr!([s("That's right.")])).await;
                            }
                        } else {
                            player.message(&s("You can't give him what you don't have"));
                        }
                    } else if menu == 2 {
                        if player.get_carried_items().has_catalog_id_2(ItemId::SULPHURIC_BROLINE.id(), &Optional::of(&Some(false))) {
                            if !player.get_cache().has_key(&s("wrong_vial_vinci")) {
                                player.get_cache().store(&s("wrong_vial_vinci"), Some(true));
                                player.get_carried_items().remove(&Item::new(ItemId::SULPHURIC_BROLINE.id()));
                                Functions::mes(&arr!([s("You give him the vial of sulphuric broline")]));
                                Functions::delay_1(3).await;
                                Functions::npcsay(player, n, &arr!([s("OK. We're meeting at the dancing donkey in Varrock right?")])).await;
                                Functions::say_3(player, n, &arr!([s("That's right.")])).await;
                            }
                        } else {
                            player.message(&s("You can't give him what you don't have"));
                        }
                    }
                } else {
                    player.message(&s("Devinci does not feel sufficiently moved to talk"));
                }
            } else if n.get_id() == NpcId::KING_LATHAS.id() {
                if player.get_quest_stage_questinterface(&self.up()) == -1 {
                    match player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) {
                        0 | 1 | 2 => {
                            Functions::say_3(player, n, &arr!([s("hello king lathas")])).await;
                            Functions::npcsay(player, n, &arr!([s("adventurer, thank saradomin for your arrival")])).await;
                            Functions::say_3(player, n, &arr!([s("have your scouts found a way though the mountains")])).await;
                            Functions::npcsay(player, n, &arr!([s("Not quite, we found a path to where we expected.."), s("..to find the 'well of voyage' an ancient portal to west runescape"), s("however over the past era's a cluster of cultists"), s("have settled there, run by a madman named iban")])).await;
                            Functions::say_3(player, n, &arr!([s("iban?")])).await;
                            Functions::npcsay(player, n, &arr!([s("a crazy loon who claims to be the son of zamorok"), s("go meet my main tracker koftik, he will help you"), s("he waits for you at the west side of west ardounge"), s("we must find a way through these caverns.."), s("if we are to stop my brother tyras")])).await;
                            Functions::say_3(player, n, &arr!([s("i'll do my best lathas")])).await;
                            Functions::npcsay(player, n, &arr!([s("a warning traveller the ungerground pass.."), s("is lethal, we lost many men exploring those caverns"), s("go preparred with food and armour or you won't last long")])).await;
                            if player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) == 0 {
                                player.update_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS, 1);
                            }
                        }
                        3 | 4 | 5 | 6 | 7 => {
                            Functions::say_3(player, n, &arr!([s("hello king lanthas")])).await;
                            Functions::npcsay(player, n, &arr!([s("traveller, how are you managing down there?")])).await;
                            Functions::say_3(player, n, &arr!([s("it's a pretty nasty place but i'm ok")])).await;
                            Functions::npcsay(player, n, &arr!([s("well keep up the good work")])).await;
                        }
                        8 => {
                            Functions::npcsay(player, n, &arr!([s("the traveller returns..any news?")])).await;
                            Functions::say_3(player, n, &arr!([s("indeed, the quest is complete lathas"), s("i have defeated iban and his undead minions")])).await;
                            Functions::npcsay(player, n, &arr!([s("incrediable, you are a truly awesome warrior"), s("now we can begin to restore the well of voyage"), s("once our mages have re-summoned the well"), s("i will send a band of troops led by yourself"), s("to head into west runescape and stop tryas")])).await;
                            Functions::say_3(player, n, &arr!([s("i will be ready and waiting")])).await;
                            Functions::npcsay(player, n, &arr!([s("your loyalty is appreiciated traveller")])).await;
                            player.send_quest_complete(ServerConstantsQuests::UNDERGROUND_PASS).await;
                        }
                        -1 => {
                            Functions::say_3(player, n, &arr!([s("hello king lathas")])).await;
                            Functions::npcsay(player, n, &arr!([s("well hello there traveller"), s("the mages are still ressurecting the well of voyage"), s("but i'll have word sent to you as soon as its ready")])).await;
                            Functions::say_3(player, n, &arr!([s("ok then, take care")])).await;
                            Functions::npcsay(player, n, &arr!([s("you too")])).await;
                        }
                        _ => {}
                    }
                    return;
                } else if player.get_quest_stage_questinterface(&self.up()) == 9 {
                    Functions::say_3(player, n, &arr!([s("I assume that you are the King of east Ardougne?")])).await;
                    Functions::npcsay(player, n, &arr!([s("You assume correctly- but where do you get such impertinence?")])).await;
                    Functions::say_3(player, n, &arr!([s("I get it from finding out that the plague is a hoax")])).await;
                    Functions::npcsay(player, n, &arr!([s("A hoax, I've never heard such a ridiculous thing...")])).await;
                    Functions::say_3(player, n, &arr!([s("I have evidence- from Guidor in Varrock")])).await;
                    Functions::npcsay(player, n, &arr!([s("Ah... I see. Well then you are right about the plague"), s("But I did it for the good of my people")])).await;
                    Functions::say_3(player, n, &arr!([s("When is it ever good to lie to people like that?")])).await;
                    Functions::npcsay(player, n, &arr!([s("When it protects them from a far greater danger- a fear too big to fathom")])).await;
                    let menu: i32 = Functions::multi_3(player, n, &arr!([s("I don't understand..."), s("Well I've wasted enough of my time here")])).await;
                    if menu == 0 {
                        Functions::npcsay(player, n, &arr!([s("Their King, tyras, journeyed out to the West, on a voyage of discovery"), s("But he was captured by the Dark Lord"), s("The Dark Lord agreed to spare his life, but only on one condition..."), s("That he would drink from the chalice of eternity")])).await;
                        Functions::say_3(player, n, &arr!([s("So what happened?")])).await;
                        Functions::npcsay(player, n, &arr!([s("The chalice corrupted him. He joined forces with the Dark Lord..."), s("...The embodiment of pure evil, banished all those years ago..."), s("And so I erected this wall, not just to protect my people"), s("But to protect all the people of Runescape"), s("Because now, with the King of West Ardougne..."), s("...The dark lord has an ally on the inside"), s("So I'm sorry that I lied about the plague"), s("I just hope that you can understand my reasons")])).await;
                        Functions::say_3(player, n, &arr!([s("Well at least I know now. But what can we do about it?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Nothing at the moment"), s("I'm waiting for my scouts to come back"), s("They will tell us how we can get through the mountains"), s("When this happens, can I count on your support?")])).await;
                        Functions::say_3(player, n, &arr!([s("Absolutely")])).await;
                        Functions::npcsay(player, n, &arr!([s("Thank the gods. Let me give you this amulet"), s("Think of it as a thank you, for all that you have done"), s("...but know that one day it may turn red"), s("...Be ready for this moment"), s("And to help, I give you permission to use my training area"), s("It's located just to the north west of ardounge"), s("There you can prepare for the challenge ahead")])).await;
                        Functions::say_3(player, n, &arr!([s("OK. There's just one thing I don't understand")])).await;
                        Functions::say_3(player, n, &arr!([s("How do you know so much about King Tyras")])).await;
                        Functions::npcsay(player, n, &arr!([s("How could I not do?"), s("He was my brother")])).await;
                        player.message(&s("king lathas gives you a magic amulet"));
                        Functions::give(player, ItemId::KING_LATHAS_AMULET.id(), 1);
                        player.send_quest_complete(ServerConstantsQuests::BIOHAZARD).await;
                    } else if menu == 1 {
                        Functions::npcsay(player, n, &arr!([s("No time is ever wasted- thanks for all you've done")])).await;
                    }
                    return;
                }
                player.message(&s("the king is too busy to talk"));
            } else if n.get_id() == NpcId::GUIDORS_WIFE.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 9 || player.get_quest_stage_questinterface(&self.up()) == -1 {
                    Functions::say_3(player, n, &arr!([s("hello")])).await;
                    Functions::npcsay(player, n, &arr!([s("oh hello, i can't chat now"), s("i have to keep an eye on my husband"), s("he's very ill")])).await;
                    Functions::say_3(player, n, &arr!([s("i'm sorry to hear that")])).await;
                    return;
                }
                if player.get_quest_stage_questinterface(&self.up()) == 8 {
                    Functions::say_3(player, n, &arr!([s("hello again")])).await;
                    Functions::npcsay(player, n, &arr!([s("hello there"), s("i fear guidor may not be long for this world")])).await;
                    return;
                }
                if player.get_quest_stage_questinterface(&self.up()) == 7 {
                    if player.get_carried_items().get_equipment().has_equipped(ItemId::PRIEST_ROBE.id()) && player.get_carried_items().get_equipment().has_equipped(ItemId::PRIEST_GOWN.id()) {
                        Functions::npcsay(player, n, &arr!([s("Father, thank heavens you're here. My husband is very ill"), s("Perhaps you could go and perform his final ceremony")])).await;
                        Functions::say_3(player, n, &arr!([s("I'll see what I can do")])).await;
                    } else {
                        Functions::say_3(player, n, &arr!([s("Hello, I'm a friend of Elena, here to see Guidor")])).await;
                        Functions::npcsay(player, n, &arr!([s("I'm afraid...(she sobs)... that Guidor is not long for this world"), s("So I'm not letting people see him now")])).await;
                        Functions::say_3(player, n, &arr!([s("I'm really sorry to hear about Guidor..."), s("but I do have some very important business to attend to")])).await;
                        Functions::npcsay(player, n, &arr!([s("You heartless rogue. What could be more important than Guidor's life?"), s("...A life spent well, if not always wisely..."), s("I just hope that Saradomin shows mercy on his soul")])).await;
                        Functions::say_3(player, n, &arr!([s("Guidor is a religious man?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Oh god no. But I am"), s("if only i could get him to see a priest")])).await;
                    }
                }
            } else if n.get_id() == NpcId::GUIDOR.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 8 || player.get_quest_stage_questinterface(&self.up()) == 9 || player.get_quest_stage_questinterface(&self.up()) == -1 {
                    Functions::say_3(player, n, &arr!([s("hello again guidor")])).await;
                    Functions::npcsay(player, n, &arr!([s("well hello traveller"), s("i still can't understand why they would lie about the plague")])).await;
                    Functions::say_3(player, n, &arr!([s("it's strange, anyway how are you doing?")])).await;
                    Functions::npcsay(player, n, &arr!([s("i'm hanging in there")])).await;
                    Functions::say_3(player, n, &arr!([s("good for you")])).await;
                    return;
                }
                Functions::say_3(player, n, &arr!([s("Hello,you must be Guidor. I understand that you are unwell")])).await;
                Functions::npcsay(player, n, &arr!([s("Is my wife asking priests to visit me now?"), s("I'm a man of science, for god's sake!"), s("Ever since she heard rumours of a plague carrier travelling from Ardougne"), s("she's kept me under house arrest"), s("Of course she means well, and I am quite frail now..."), s("So what brings you here?")])).await;
                let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("I've come to ask your assistance in stopping a plague that could kill thousands"), s("Oh,nothing,I was just going to bless your room and I've done that now  Goodbye")])).await;
                if menu == 0 {
                    Functions::say_3(player, n, &arr!([s("Well it's funny you should ask actually..."), s("I've come to ask your assistance in stopping a plague that could kill thousands")])).await;
                    Functions::npcsay(player, n, &arr!([s("So you're the plague carrier!")])).await;
                    let menu2: i32 = Functions::multi_3(player, n, &arr!([s("No! Well, yes... but not exactly. It's contained in a sealed unit from elena"), s("I've been sent by your old pupil Elena, she's trying to halt the virus")])).await;
                    if menu2 == 0 || menu2 == 1 {
                        Functions::npcsay(player, n, &arr!([s("Elena eh?")])).await;
                        Functions::say_3(player, n, &arr!([s("Yes. She wants you to analyse it"), s("You might be the only one that can help")])).await;
                        Functions::npcsay(player, n, &arr!([s("Right then. Sounds like we'd better get to work!")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::PLAGUE_SAMPLE.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("I have the plague sample")])).await;
                            Functions::npcsay(player, n, &arr!([s("Now I'll be needing some liquid honey,some sulphuric broline,and then...")])).await;
                            Functions::say_3(player, n, &arr!([s("...some ethenea?")])).await;
                            Functions::npcsay(player, n, &arr!([s("Indeed!")])).await;
                            if player.get_carried_items().has_catalog_id_2(ItemId::ETHENEA.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::SULPHURIC_BROLINE.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::LIQUID_HONEY.id(), &Optional::of(&Some(false))) {
                                if player.get_carried_items().has_catalog_id_2(ItemId::TOUCH_PAPER.id(), &Optional::of(&Some(false))) {
                                    player.message(&s("You give him the vials and the touch paper"));
                                    player.get_carried_items().remove(&Item::new(ItemId::TOUCH_PAPER.id()));
                                    player.get_carried_items().remove(&Item::new(ItemId::PLAGUE_SAMPLE.id()));
                                    player.get_carried_items().remove(&Item::new(ItemId::ETHENEA.id()));
                                    player.get_carried_items().remove(&Item::new(ItemId::LIQUID_HONEY.id()));
                                    player.get_carried_items().remove(&Item::new(ItemId::SULPHURIC_BROLINE.id()));
                                    Functions::npcsay(player, n, &arr!([s("Now I'll just apply these to the sample and..."), s("I don't get it...the touch paper has remained the same")])).await;
                                    player.update_quest_stage_questinterface_int(&self.up(), 8);
                                    let menu3: i32 = Functions::multi_3(player, n, &arr!([s("That's why Elena wanted you to do it- because she wasn't sure what was happening"), s("So what does that mean exactly?")])).await;
                                    if menu3 == 0 {
                                        Functions::npcsay(player, n, &arr!([s("Well that's just it.Nothing has happened"), s("I don't know what this sample is, but it certainly isn't toxic")])).await;
                                        Functions::say_3(player, n, &arr!([s("So what about the plague?")])).await;
                                        Functions::npcsay(player, n, &arr!([s("Don't you understand, there is no plague!"), s("I'm very sorry, I can see that you've worked hard for this..."), s("...but it seems that someone has been lying to you"), s("The only question is..."), s("...why?")])).await;
                                    } else if menu3 == 1 {
                                        Functions::say_3(player, n, &arr!([s("That's why Elena wanted you to do it- because she wasn't sure what was happening")])).await;
                                        Functions::npcsay(player, n, &arr!([s("Well that's just it. Nothing has happened"), s("I don't know what this sample is, but it certainly isn't toxic")])).await;
                                        Functions::say_3(player, n, &arr!([s("So what about the plague?")])).await;
                                        Functions::npcsay(player, n, &arr!([s("Don't you understand, there is no plague!"), s("I'm very sorry, I can see that you've worked hard for this..."), s("...but it seems that someone has been lying to you"), s("The only question is..."), s("...why?")])).await;
                                    }
                                } else {
                                    Functions::npcsay(player, n, &arr!([s("Oh. You don't have any touch-paper"), s("And so I won't be able to help you after all")])).await;
                                }
                            } else {
                                Functions::npcsay(player, n, &arr!([s("Look,I need all three reagents to test the plague sample"), s("Come back when you've got them")])).await;
                            }
                        } else {
                            Functions::npcsay(player, n, &arr!([s("Seems like you don't actually HAVE the plague sample"), s("It's a long way to come empty-handed..."), s("And quite a long way back too")])).await;
                            return;
                        }
                    }
                } else if menu == 1 {
                    Functions::say_3(player, n, &arr!([s("Oh, nothing, I was just going to bless your room, and I've done that now. Goodbye")])).await;
                }
            }
        })
    }
    pub fn free_player_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::CHEMIST.id() {
                Functions::npcsay(player, n, &arr!([s("It's very nice that you've come"), s("all the way down here"), s("but I really don't have time to talk at the moment"), s("Maybe if you come back later I'll be able to help")])).await;
            } else if n.get_id() == NpcId::DEVINCI.id() || n.get_id() == NpcId::DEVINCI_BAR.id() {
                Functions::npcsay(player, n, &arr!([s("Bah!"), s("A great artist such as myself should not have to"), s("suffer the HUMILIATION of spending time where the"), s("likes of you wander everywhere!")])).await;
            } else if n.get_id() == NpcId::HOPS.id() || n.get_id() == NpcId::HOPS_BAR.id() {
                Functions::npcsay(player, n, &arr!([s("Hops don't wanna talk now")])).await;
            } else if n.get_id() == NpcId::CHANCY.id() || n.get_id() == NpcId::CHANCY_BAR.id() {
                Functions::say_3(player, n, &arr!([s("Hello!"), s("Playing solitaire?")])).await;
                Functions::npcsay(player, n, &arr!([s("Hush"), s("I'm trying to perfect the art of"), s("dealing off the bottom of the deck"), s("Whatever you want"), s("come back later and I'll speak to you then")])).await;
            } else if n.get_id() == NpcId::GUIDORS_WIFE.id() {
                Functions::npcsay(player, n, &arr!([s("Oh dear! Oh dear!"), s("I don't have time to chat!")])).await;
            }
        })
    }
    pub fn rope_ladder_back_function<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let rope_ladder: GameObject = GameObject::new_5(&player.get_world(), &Point::location(622, 611), BioHazard::VISUAL_ROPELADDER, 0, 0);
            player.get_world().register_game_object(&rope_ladder);
            Functions::mes(&arr!([s("you climb up the rope ladder")]));
            Functions::delay_1(3).await;
            player.teleport(622, 611);
            Functions::mes(&arr!([s("and drop down on the other side")]));
            Functions::delay_1(3).await;
            player.get_world().unregister_game_object(&rope_ladder);
        })
    }
    pub fn rope_ladder_in_function<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let rope_ladder: GameObject = GameObject::new_5(&player.get_world(), &Point::location(622, 611), BioHazard::VISUAL_ROPELADDER, 0, 0);
            player.get_world().register_game_object(&rope_ladder);
            Functions::mes(&arr!([s("you climb up the rope ladder")]));
            Functions::delay_1(3).await;
            player.teleport(624, 606);
            Functions::mes(&arr!([s("and drop down on the other side")]));
            Functions::delay_1(3).await;
            player.get_world().unregister_game_object(&rope_ladder);
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return obj.get_id() == BioHazard::ELENAS_DOOR;
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == BioHazard::ELENAS_DOOR {
                if player.get_quest_stage(ServerConstantsQuests::PLAGUE_CITY) == -1 {
                    Functions::do_door(obj, player);
                    player.message(&s("You go through the door"));
                } else {
                    player.message(&s("the door is locked"));
                }
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return DataConversions::in_array(&arr!([BioHazard::JERICOS_CUPBOARD_ONE_OPEN, BioHazard::JERICOS_CUPBOARD_ONE_CLOSED, BioHazard::JERICOS_CUPBOARD_TWO_OPEN, BioHazard::JERICOS_CUPBOARD_TWO_CLOSED, BioHazard::WATCH_TOWER, BioHazard::NURSE_SARAHS_CUPBOARD_OPEN, BioHazard::NURSE_SARAHS_CUPBOARD_CLOSED, BioHazard::GET_INTO_CRATES_GATE, BioHazard::DISTILLATOR_CRATE, BioHazard::OTHER_CRATE]), obj.get_id());
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == BioHazard::JERICOS_CUPBOARD_ONE_OPEN || obj.get_id() == BioHazard::JERICOS_CUPBOARD_ONE_CLOSED {
                if command.equals_ignore_case(&s("open")) {
                    Functions::open_cupboard(obj, player, BioHazard::JERICOS_CUPBOARD_ONE_OPEN);
                } else if command.equals_ignore_case(&s("close")) {
                    Functions::close_cupboard(obj, player, BioHazard::JERICOS_CUPBOARD_ONE_CLOSED);
                } else {
                    player.message(&s("You search the cupboard, but find nothing"));
                }
            } else if obj.get_id() == BioHazard::JERICOS_CUPBOARD_TWO_OPEN || obj.get_id() == BioHazard::JERICOS_CUPBOARD_TWO_CLOSED {
                if command.equals_ignore_case(&s("open")) {
                    Functions::open_cupboard(obj, player, BioHazard::JERICOS_CUPBOARD_TWO_OPEN);
                } else if command.equals_ignore_case(&s("close")) {
                    Functions::close_cupboard(obj, player, BioHazard::JERICOS_CUPBOARD_TWO_CLOSED);
                } else {
                    player.message(&s("you search the cupboard"));
                    if !player.get_carried_items().has_catalog_id_2(ItemId::BIRD_FEED.id(), &Optional::<Option<bool>>::empty()) {
                        player.message(&s("and find some pigeon feed"));
                        Functions::give(player, ItemId::BIRD_FEED.id(), 1);
                    } else {
                        player.message(&s("but find nothing of interest"));
                    }
                }
            } else if obj.get_id() == BioHazard::NURSE_SARAHS_CUPBOARD_OPEN || obj.get_id() == BioHazard::NURSE_SARAHS_CUPBOARD_CLOSED {
                if command.equals_ignore_case(&s("open")) {
                    Functions::open_cupboard(obj, player, BioHazard::NURSE_SARAHS_CUPBOARD_OPEN);
                } else if command.equals_ignore_case(&s("close")) {
                    Functions::close_cupboard(obj, player, BioHazard::NURSE_SARAHS_CUPBOARD_CLOSED);
                } else {
                    player.message(&s("you search the cupboard"));
                    if !player.get_carried_items().has_catalog_id_2(ItemId::DOCTORS_GOWN.id(), &Optional::<Option<bool>>::empty()) && (player.get_quest_stage_questinterface(&self.up()) == 4 || player.get_quest_stage_questinterface(&self.up()) == 5) {
                        player.message(&s("inside you find a doctor's gown"));
                        Functions::give(player, ItemId::DOCTORS_GOWN.id(), 1);
                    } else {
                        player.message(&s("but find nothing of interest"));
                    }
                }
            } else if obj.get_id() == BioHazard::WATCH_TOWER {
                if command.equals_ignore_case(&s("approach")) {
                    let mourner_guard: Npc = Functions::ifnearvisnpc(player, NpcId::MOURNER_BYENTRANCE2.id(), 15);
                    if !mourner_guard.is_null() {
                        Functions::npcsay(player, &mourner_guard, &arr!([s("keep away civilian")])).await;
                        Functions::say_3(player, &mourner_guard, &arr!([s("what's it to you?")])).await;
                        Functions::npcsay(player, &mourner_guard, &arr!([s("the tower's here for your protection")])).await;
                    }
                }
            } else if obj.get_id() == BioHazard::GET_INTO_CRATES_GATE {
                if player.get_x() <= 630 {
                    Functions::do_gate(player, obj).await;
                    player.message(&s("you open the gate and pass through"));
                } else {
                    Functions::mes(&arr!([s("the gate is locked")]));
                    Functions::delay_1(3).await;
                    player.message(&s("you need a key"));
                }
            } else if obj.get_id() == BioHazard::DISTILLATOR_CRATE || obj.get_id() == BioHazard::OTHER_CRATE {
                if obj.get_id() == BioHazard::DISTILLATOR_CRATE {
                    Functions::mes(&arr!([s("you search the crate")]));
                    Functions::delay_1(3).await;
                    if !player.get_carried_items().has_catalog_id_2(ItemId::DISTILLATOR.id(), &Optional::<Option<bool>>::empty()) {
                        Functions::mes(&arr!([s("and find elena's distillator")]));
                        Functions::delay_1(3).await;
                        Functions::give(player, ItemId::DISTILLATOR.id(), 1);
                        if player.get_cache().has_key(&s("rotten_apples")) {
                            player.get_cache().remove(&s("rotten_apples"));
                            player.update_quest_stage_questinterface_int(&self.up(), 5);
                        }
                    } else {
                        Functions::mes(&arr!([s("it's empty")]));
                        Functions::delay_1(3).await;
                    }
                } else {
                    player.message(&s("The crate is empty"));
                }
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return item.get_catalog_id() == ItemId::BIRD_FEED.id() && obj.get_id() == BioHazard::WATCH_TOWER || item.get_catalog_id() == ItemId::ROTTEN_APPLES.id() && obj.get_id() == BioHazard::COOKING_POT || item.get_catalog_id() == ItemId::BIOHAZARD_BRONZE_KEY.id() && obj.get_id() == BioHazard::GET_INTO_CRATES_GATE;
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::BIRD_FEED.id() && obj.get_id() == BioHazard::WATCH_TOWER {
                if player.get_quest_stage_questinterface(&self.up()) == 2 {
                    Functions::mes(&arr!([s("you throw a hand full of seeds onto the watch tower")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("the mourners do not seem to notice")]));
                    Functions::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(ItemId::BIRD_FEED.id()));
                    if !player.get_cache().has_key(&s("bird_feed")) {
                        player.get_cache().store(&s("bird_feed"), Some(true));
                    }
                } else {
                    player.message(&s("nothing interesting happens"));
                }
            } else if item.get_catalog_id() == ItemId::ROTTEN_APPLES.id() && obj.get_id() == BioHazard::COOKING_POT {
                if player.get_quest_stage_questinterface(&self.up()) == 4 || player.get_quest_stage_questinterface(&self.up()) == 5 {
                    Functions::mes(&arr!([s("you place the rotten apples in the pot")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("they quickly dissolve into the stew")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("that wasn't very nice")]));
                    Functions::delay_1(3).await;
                    if !player.get_cache().has_key(&s("rotten_apples")) {
                        player.get_cache().store(&s("rotten_apples"), Some(true));
                    }
                    player.get_carried_items().remove(&Item::new(ItemId::ROTTEN_APPLES.id()));
                    return;
                }
                Functions::mes(&arr!([s("you place the rotten apples in the pot")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("that wasn't very nice")]));
                Functions::delay_1(3).await;
                player.get_carried_items().remove(&Item::new(ItemId::ROTTEN_APPLES.id()));
            } else if item.get_catalog_id() == ItemId::BIOHAZARD_BRONZE_KEY.id() && obj.get_id() == BioHazard::GET_INTO_CRATES_GATE {
                Functions::mes(&arr!([s("the key fits the gate")]));
                Functions::delay_1(3).await;
                player.message(&s("you open it and pass through"));
                Functions::do_gate(player, obj).await;
            }
        })
    }
    pub fn block_kill_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::MOURNER_ILL.id();
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::MOURNER_ILL.id() {
                if !player.get_carried_items().has_catalog_id_2(ItemId::BIOHAZARD_BRONZE_KEY.id(), &Optional::<Option<bool>>::empty()) {
                    Functions::mes(&arr!([s("you search the mourner")]));
                    Functions::delay_1(3).await;
                    Functions::give(player, ItemId::BIOHAZARD_BRONZE_KEY.id(), 1);
                    if !n.is_null() {
                        n.get_behavior().retreat();
                        Functions::mes(&arr!([s("and find a key")]));
                        Functions::delay().await;
                        n.remove();
                    }
                }
            }
        })
    }
}
