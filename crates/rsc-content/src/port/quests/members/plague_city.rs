// Translated from com.openrsc.server.plugins.authentic.quests.members.PlagueCity by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlagueCity(PlagueCityFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.PlagueCity" [QuestInterface, TalkNpcTrigger, UseLocTrigger, OpLocTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| PlagueCity::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| PlagueCity::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| PlagueCity::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| PlagueCity::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| PlagueCity::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| PlagueCity::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| PlagueCity::of(this).on_talk_npc(player, n);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| PlagueCity::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| PlagueCity::of(this).on_use_loc(player, obj, item);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| PlagueCity::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| PlagueCity::of(this).on_op_loc(player, obj, command);
    }
}

impl PlagueCity {
    pub const ALRENAS_CUPBOARD_OPEN: i32 = 452;
    pub const ALRENAS_CUPBOARD_CLOSED: i32 = 451;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::PLAGUE_CITY;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Plague City (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::PLAGUE_CITY().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("Well done you have completed the plague city quest"));
            let reward: QuestReward = Quest::PLAGUE_CITY().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return DataConversions::in_array(&arr!([NpcId::EDMOND.id(), NpcId::ALRENA.id(), NpcId::JETHICK.id(), NpcId::TED_REHNISON.id(), NpcId::MARTHA_REHNISON.id(), NpcId::MILLI_REHNISON.id(), NpcId::BILLY_REHNISON.id(), NpcId::CLERK.id(), NpcId::BRAVEK.id(), NpcId::ELENA.id()]), n.get_id());
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::ELENA.id() {
                if player.get_quest_stage_questinterface(&self.up()) >= 11 || player.get_quest_stage_questinterface(&self.up()) == -1 {
                    player.message(&s("You have already rescued Elena"));
                    return;
                }
                Functions::say_3(player, n, &arr!([s("Hi, you're free to go"), s("Your kidnappers don't seem to be about right now")])).await;
                Functions::npcsay(player, n, &arr!([s("Thank you, Being kidnapped was so inconvenient"), s("I was on my way back to East Ardougne with some samples"), s("I want to see if I can diagnose a cure for this plague")])).await;
                Functions::say_3(player, n, &arr!([s("Well you can leave via the manhole cover near the gate")])).await;
                Functions::npcsay(player, n, &arr!([s("If you go and see my father"), s("I'll make sure he adequately rewards you")])).await;
                player.update_quest_stage(self.get_quest_id(), 11);
            } else if n.get_id() == NpcId::BRAVEK.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    8 => {
                        Functions::npcsay(player, n, &arr!([s("My head hurts"), s("I'll speak to you another day")])).await;
                        let menu: i32 = Functions::multi_3(player, n, &arr!([s("This is really important though"), s("Ok goodbye")])).await;
                        if menu == 0 {
                            Functions::npcsay(player, n, &arr!([s("I can't possibly speak to you with my head spinning like this"), s("I went a bit heavy on the drink again last night"), s("curse my herbalist"), s("she made the best hang over cures"), s("Darn inconvenient of her catching the plague")])).await;
                            let menu2: i32 = Functions::multi_3(player, n, &arr!([s("Ok goodbye"), s("You shouldn't drink so much then"), s("Do you know what is in the cure?")])).await;
                            if menu2 == 0 {
                            } else if menu2 == 1 {
                                Functions::npcsay(player, n, &arr!([s("Well positions of responsibility are hard"), s("I need something to take my mind off things"), s("especially with the problems this place has")])).await;
                                let menu3: i32 = Functions::multi_4(player, n, false, &arr!([s("Ok goodbye"), s("Do you know what is in the cure?\""), s("I don't think drink is the best solution")])).await;
                                if menu3 == 0 {
                                    Functions::say_3(player, n, &arr!([s("Ok goodbye")])).await;
                                } else if menu3 == 1 {
                                    Functions::say_3(player, n, &arr!([s("Do you know what is in the cure?")])).await;
                                    Functions::npcsay(player, n, &arr!([s("Hmm let me think"), s("ouch - thinking not clever"), s("Ah here, she did scribble it down for me")])).await;
                                    player.message(&s("Bravek hands you a tatty piece of paper"));
                                    Functions::give(player, ItemId::SCRUFFY_NOTE.id(), 1);
                                    player.update_quest_stage(self.get_quest_id(), 9);
                                } else if menu3 == 2 {
                                    Functions::npcsay(player, n, &arr!([s("uurgh"), s("My head still hurts too much to think straight"), s("Oh for one of Trudi's hangover cures")])).await;
                                }
                            } else if menu2 == 2 {
                                Functions::npcsay(player, n, &arr!([s("Hmm let me think"), s("ouch - thinking not clever"), s("Ah here, she did scribble it down for me")])).await;
                                player.message(&s("Bravek hands you a tatty piece of paper"));
                                Functions::give(player, ItemId::SCRUFFY_NOTE.id(), 1);
                                player.update_quest_stage(self.get_quest_id(), 9);
                            }
                        } else if menu == 1 {
                        }
                    }
                    9 => {
                        Functions::npcsay(player, n, &arr!([s("uurgh"), s("My head still hurts too much to think straight"), s("Oh for one of Trudi's hangover cures")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::HANGOVER_CURE.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("Try this")])).await;
                            Functions::mes(&arr!([s("You give Bravek the hangover cure")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("Bravek gulps down the foul looking liquid")]));
                            Functions::delay_1(3).await;
                            player.get_carried_items().remove(&Item::new(ItemId::HANGOVER_CURE.id()));
                            Functions::npcsay(player, n, &arr!([s("grruurgh"), s("Ooh that's much better"), s("thanks that's the clearest my head has felt in a month"), s("Ah now what was it you wanted me to do for you?")])).await;
                            player.update_quest_stage(self.get_quest_id(), 10);
                            Functions::say_3(player, n, &arr!([s("I need to rescue a kidnap victim called Elena"), s("She's being held in a plague house I need permission to enter")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well the mourners deal with that sort of thing")])).await;
                            self.post_bravek_dialogue(player, n).await;
                        }
                    }
                    10 | 11 | -1 => {
                        Functions::npcsay(player, n, &arr!([s("thanks again for the hangover cure")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::WARRANT.id(), &Optional::of(&Some(false))) || player.get_quest_stage(self.get_quest_id()) == 11 || player.get_quest_stage(self.get_quest_id()) == -1 {
                            Functions::say_3(player, n, &arr!([s("Not a problem, happy to help out")])).await;
                            Functions::npcsay(player, n, &arr!([s("I'm just having a little bit of whisky"), s("then I'll feel really good")])).await;
                        } else {
                            Functions::npcsay(player, n, &arr!([s("Ah now what was it you wanted me to do for you?")])).await;
                            Functions::say_3(player, n, &arr!([s("I need to rescue Elena"), s("She's now a kidnap victim"), s("She's being held in a plague house I need permission to enter")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well the mourners deal with that sort of thing")])).await;
                            self.post_bravek_dialogue(player, n).await;
                        }
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::CLERK.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 10 | 11 | -1 => {
                        Functions::npcsay(player, n, &arr!([s("Hello welcome to the civic office of west Ardougne"), s("How can I help you?")])).await;
                        let menu_man: i32 = Functions::multi_4(player, n, false, &arr!([s("who is through that door?"), s("I'm just looking thanks")])).await;
                        if menu_man == 0 {
                            Functions::say_3(player, n, &arr!([s("Who is through that door?")])).await;
                            Functions::npcsay(player, n, &arr!([s("The city warder Bravek is in there")])).await;
                            Functions::say_3(player, n, &arr!([s("Can i go in?")])).await;
                            Functions::npcsay(player, n, &arr!([s("He has asked not to be disturbed")])).await;
                        } else if menu_man == 1 {
                            Functions::say_3(player, n, &arr!([s("I'm just looking thanks")])).await;
                        }
                    }
                    8 | 9 => {
                        Functions::npcsay(player, n, &arr!([s("Hello welcome to the civic office of west Ardougne"), s("How can I help you?")])).await;
                        let first: i32 = Functions::multi_4(player, n, false, &arr!([s("I need permission to enter a plague house"), s("who is through that door?"), s("I'm just looking thanks")])).await;
                        if first == 0 {
                            Functions::say_3(player, n, &arr!([s("I need permission to enter a plague house")])).await;
                            Functions::npcsay(player, n, &arr!([s("Rather you than me"), s("Well the mourners normally deal with that stuff"), s("You should speak to them"), s("Their headquarters are right near the city gate")])).await;
                            let menu_menu: i32 = Functions::multi_3(player, n, &arr!([s("I'll try asking them then"), s("Surely you don't let them run everything for you?"), s("This is urgent though")])).await;
                            if menu_menu == 0 {
                            } else if menu_menu == 1 {
                                Functions::npcsay(player, n, &arr!([s("Well they do know what they're doing there"), s("If they did start doing something badly"), s("Bravek the city warder"), s("would have the power to override"), s("I can't see that happening though")])).await;
                                let second: i32 = Functions::multi_4(player, n, false, &arr!([s("I'll try asking them then"), s("Can i speak to Bravek anyway?")])).await;
                                if second == 0 {
                                    Functions::say_3(player, n, &arr!([s("I'll try asking them then")])).await;
                                } else if second == 1 {
                                    Functions::say_3(player, n, &arr!([s("Can I speak to Bravek anyway?")])).await;
                                    Functions::npcsay(player, n, &arr!([s("He has asked not to be disturbed\"")])).await;
                                    let third: i32 = Functions::multi_3(player, n, &arr!([s("This is urgent though"), s("Ok I will leave him alone")])).await;
                                    if third == 0 {
                                        Functions::say_3(player, n, &arr!([s("Someone's been kidnapped"), s("and is being held in a plague house")])).await;
                                        Functions::npcsay(player, n, &arr!([s("I'll see what I can do I suppose"), player.get_text(&s("PlagueCityMrBravekTheresSomeoneHere"))])).await;
                                        let bravek: Npc = Functions::ifnearvisnpc(player, NpcId::BRAVEK.id(), 15);
                                        if !bravek.is_null() {
                                            Functions::npcsay(player, &bravek, &arr!([s("I suppose they can come in then"), s("If they keep it short")])).await;
                                            player.message(&s("You go into the office"));
                                            player.teleport_3(647, 585, false);
                                        }
                                    } else if third == 1 {
                                    }
                                }
                            } else if menu_menu == 2 {
                                Functions::say_3(player, n, &arr!([s("Someone's been kidnapped"), s("and is being held in a plague house")])).await;
                                Functions::npcsay(player, n, &arr!([s("I'll see what I can do I suppose"), player.get_text(&s("PlagueCityMrBravekTheresSomeoneHere"))])).await;
                                let bravek: Npc = Functions::ifnearvisnpc(player, NpcId::BRAVEK.id(), 15);
                                if !bravek.is_null() {
                                    Functions::npcsay(player, &bravek, &arr!([s("I suppose they can come in then"), s("If they keep it short")])).await;
                                    player.message(&s("You go into the office"));
                                    player.teleport_3(647, 585, false);
                                }
                            }
                        } else if first == 1 {
                            Functions::say_3(player, n, &arr!([s("Who is through that door?")])).await;
                            Functions::npcsay(player, n, &arr!([s("The city warder Bravek is in there")])).await;
                            Functions::say_3(player, n, &arr!([s("Can i go in?")])).await;
                            Functions::npcsay(player, n, &arr!([s("He has asked not to be disturbed")])).await;
                            let second: i32 = Functions::multi_3(player, n, &arr!([s("This is urgent though"), s("Ok I will leave him alone")])).await;
                            if second == 0 {
                                Functions::say_3(player, n, &arr!([s("Someone's been kidnapped"), s("and is being held in a plague house")])).await;
                                Functions::npcsay(player, n, &arr!([s("I'll see what I can do I suppose"), player.get_text(&s("PlagueCityMrBravekTheresSomeoneHere"))])).await;
                                let bravek: Npc = Functions::ifnearvisnpc(player, NpcId::BRAVEK.id(), 15);
                                if !bravek.is_null() {
                                    Functions::npcsay(player, &bravek, &arr!([s("I suppose they can come in then"), s("If they keep it short")])).await;
                                    player.message(&s("You go into the office"));
                                    player.teleport_3(647, 585, false);
                                }
                            } else if second == 1 {
                            }
                        } else if first == 2 {
                            Functions::say_3(player, n, &arr!([s("I'm just looking thanks")])).await;
                        }
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::BILLY_REHNISON.id() {
                player.message(&s("Billy is not interested in talking"));
            } else if n.get_id() == NpcId::MILLI_REHNISON.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    6 => {
                        Functions::say_3(player, n, &arr!([s("Hello"), s("Your parents say you saw what happened to Elena")])).await;
                        Functions::npcsay(player, n, &arr!([s("sniff"), s("Yes I was near the south east corner"), s("When I saw Elena walking by"), s("I was about to run to greet her"), s("when some men jumped out"), s("Shoved a sack over her head"), s("and dragged her into a building")])).await;
                        Functions::say_3(player, n, &arr!([s("Which building?")])).await;
                        Functions::npcsay(player, n, &arr!([s("It was the mossy windowless building"), s("In that south east corner of west Ardougne")])).await;
                        player.update_quest_stage(self.get_quest_id(), 7);
                    }
                    7 | 8 | 9 | 10 => {
                        Functions::npcsay(player, n, &arr!([s("Have you found Elena yet?")])).await;
                        Functions::say_3(player, n, &arr!([s("No I am still looking")])).await;
                        Functions::npcsay(player, n, &arr!([s("I hope you find her"), s("She was nice")])).await;
                    }
                    -1 => {
                        Functions::npcsay(player, n, &arr!([s("Have you found Elena yet?")])).await;
                        Functions::say_3(player, n, &arr!([s("Yes she's safe at home")])).await;
                        Functions::npcsay(player, n, &arr!([s("I hope she comes and visits sometime")])).await;
                        Functions::say_3(player, n, &arr!([s("Maybe")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::TED_REHNISON.id() || n.get_id() == NpcId::MARTHA_REHNISON.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    6 => {
                        Functions::say_3(player, n, &arr!([s("Hi I hear a woman called Elena is staying here")])).await;
                        Functions::npcsay(player, n, &arr!([s("Yes she was staying here"), s("but slightly over a week ago she was getting ready to go back"), s("However she never managed to leave"), s("My daughter Milli was playing near the west wall"), s("When she saw some shadowy figures jump out and grab her"), s("Milli is upstairs if you wish to speak to her")])).await;
                    }
                    7 => {
                        Functions::npcsay(player, n, &arr!([s("Any luck with finding Elena yet?")])).await;
                        Functions::say_3(player, n, &arr!([s("Not yet")])).await;
                        Functions::npcsay(player, n, &arr!([s("I wish you luck she did a lot for us")])).await;
                    }
                    11 | -1 => {
                        Functions::npcsay(player, n, &arr!([s("Any luck with finding Elena yet?")])).await;
                        Functions::say_3(player, n, &arr!([s("Yes she is safe at home now")])).await;
                        Functions::npcsay(player, n, &arr!([s("That's good to hear she helped us a lot")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::JETHICK.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    5 => {
                        Functions::npcsay(player, n, &arr!([s("Hello I don't recognise you"), s("We don't get many newcomers around here")])).await;
                        let first: i32 = Functions::multi_3(player, n, &arr!([s("Hi I'm looking for a woman from east Ardougne"), s("So who's in charge here?")])).await;
                        if first == 0 {
                            Functions::npcsay(player, n, &arr!([s("East Ardougnian women are easier to find in east Ardougne"), s("Not many would come to west ardougne to find one"), s("Any particular woman you have in mind?")])).await;
                            Functions::say_3(player, n, &arr!([s("Yes a lady called Elena")])).await;
                            Functions::npcsay(player, n, &arr!([s("What does she look like?")])).await;
                            if player.get_carried_items().has_catalog_id_2(ItemId::PICTURE.id(), &Optional::of(&Some(false))) {
                                player.message(&s("You show the picture to Jethick"));
                                Functions::npcsay(player, n, &arr!([s("Ah yes I recognise her"), s("She was over here to help aid plague victims"), s("I think she is staying over with the Rehnison family"), s("They live in the small timbered building at the far north side of town"), s("I've not seen her around here in a while mind you")])).await;
                                if !player.get_carried_items().has_catalog_id_2(ItemId::PLAGUE_CITY_BOOK.id(), &Optional::of(&Some(false))) {
                                    Functions::npcsay(player, n, &arr!([s("I don't suppose you could run me a little errand?"), s("While you are over there"), s("I borrowed this book from them"), s("can you return it?")])).await;
                                    player.message(&s("Jethick gives you a book"));
                                    Functions::give(player, ItemId::PLAGUE_CITY_BOOK.id(), 1);
                                }
                            } else {
                                Functions::say_3(player, n, &arr!([s("Um brown hair, in her twenties")])).await;
                                Functions::npcsay(player, n, &arr!([s("Hmm that doesn't narrow it down a huge amount"), s("I'll need to know more than that")])).await;
                            }
                        } else if first == 1 {
                            Functions::npcsay(player, n, &arr!([s("Well King tyras has wandered off in to the west kingdom"), s("He doesn't care about the mess he's left here"), s("The city warder Bravek is in charge at the moment"), s("He's not much better")])).await;
                        }
                    }
                    6 | 7 | 8 | 9 | 10 | -1 => {
                        Functions::npcsay(player, n, &arr!([s("Hello I don't recognise you"), s("We don't get many newcomers around here")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::ALRENA.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("hello madam")])).await;
                        Functions::npcsay(player, n, &arr!([s("oh hello there")])).await;
                        Functions::say_3(player, n, &arr!([s("are you ok?")])).await;
                        Functions::npcsay(player, n, &arr!([s("not too bad"), s("I've just got some troubles on my mind")])).await;
                    }
                    1 => {
                        Functions::say_3(player, n, &arr!([s("hello, Edmond has asked me to help find your daughter")])).await;
                        Functions::npcsay(player, n, &arr!([s("yes he told me"), s("I've begun making your special gas mask"), s("but i need some dwellberries to finish it")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::DWELLBERRIES.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("yes I've got some here")])).await;
                            Functions::mes(&arr!([s("you give the dwellberries to alrena")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("alrena crushes the berries into a smooth paste")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("she then smears the paste over a strange mask")]));
                            Functions::delay_1(3).await;
                            player.get_carried_items().remove(&Item::new(ItemId::DWELLBERRIES.id()));
                            Functions::give(player, ItemId::GASMASK.id(), 1);
                            Functions::npcsay(player, n, &arr!([s("there we go all done"), s("while in west ardougne you must wear this at all times"), s("or you'll never make it back")])).await;
                            player.message(&s("alrena gives you the mask"));
                            Functions::npcsay(player, n, &arr!([s("while you two are digging I'll make a spare mask"), s("I'll hide it in the cupboard incase the mourners come in")])).await;
                            player.update_quest_stage(self.get_quest_id(), 2);
                        } else {
                            Functions::say_3(player, n, &arr!([s("I'll try to get some")])).await;
                            Functions::npcsay(player, n, &arr!([s("the best place to look is in mcgrubor's wood to the north")])).await;
                        }
                    }
                    2 => {
                        if player.get_cache().has_key(&s("soil_soften")) {
                            Functions::say_3(player, n, &arr!([s("hello again alrena")])).await;
                            Functions::npcsay(player, n, &arr!([s("how's the tunnel going?")])).await;
                            Functions::say_3(player, n, &arr!([s("I'm getting there")])).await;
                            Functions::npcsay(player, n, &arr!([s("one of the mourners has been sniffing around"), s("asking questions about you and Edmond"), s("you should keep an eye out for him")])).await;
                            Functions::say_3(player, n, &arr!([s("ok, thanks alrena")])).await;
                            return;
                        }
                        Functions::say_3(player, n, &arr!([s("hello alrena")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello darling"), s("how's that tunnel coming along?")])).await;
                        Functions::say_3(player, n, &arr!([s("we're getting there")])).await;
                        Functions::npcsay(player, n, &arr!([s("well I'm sure you're quicker than Edmond")])).await;
                        Functions::say_3(player, n, &arr!([s("i just need to soften the soil and then we'll start digging")])).await;
                        Functions::npcsay(player, n, &arr!([s("if you lose your protective clothing I've made a spare set"), s("they're hidden in the cupboard incase the mourners come in")])).await;
                    }
                    3 => {
                        Functions::say_3(player, n, &arr!([s("hello alrena")])).await;
                        Functions::npcsay(player, n, &arr!([s("Hi, have you managed to get through to west ardougne?")])).await;
                        Functions::say_3(player, n, &arr!([s("not yet, but i should be going through soon")])).await;
                        Functions::npcsay(player, n, &arr!([s("make sure you wear your mask while you are over there"), s("i can't think of a worse way to die")])).await;
                    }
                    4 | 5 | 6 | 7 | 8 | 9 | 10 => {
                        Functions::say_3(player, n, &arr!([s("hello alrena")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello, any word on elena?")])).await;
                        Functions::say_3(player, n, &arr!([s("not yet I'm afraid")])).await;
                    }
                    11 | -1 => {
                        Functions::npcsay(player, n, &arr!([s("Thank you for rescuing my daughter"), s("Elena has told me of your bravery"), s("In entering a house that could have been plague infected"), s("I can't thank you enough")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::EDMOND.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("hello old man")])).await;
                        player.message(&s("the man looks upset"));
                        Functions::say_3(player, n, &arr!([s("what's wrong?")])).await;
                        Functions::npcsay(player, n, &arr!([s("I've got to find my daughter"), s("i pray that she's still alive")])).await;
                        let first_menu: i32 = Functions::multi_4(player, n, false, &arr!([s("What's happened to her?"), s("Well, good luck with finding her")])).await;
                        if first_menu == 0 {
                            Functions::say_3(player, n, &arr!([s("what's happened to her?")])).await;
                            Functions::npcsay(player, n, &arr!([s("elena's a missionary and a healer"), s("three weeks ago she managed to cross the ardougne wall"), s("no one's allowed to cross the wall in case they spread the plague"), s("but after hearing the screams of suffering she felt she had to help"), s("she said she'd be gone for a few days but we've heard nothing since")])).await;
                            let second_menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Tell me more about the plague"), s("Can i help find her?"), s("I'm sorry i have to go")])).await;
                            if second_menu == 0 {
                                Functions::say_3(player, n, &arr!([s("Tell me more about the plague")])).await;
                                Functions::npcsay(player, n, &arr!([s("The mourners can tell you more than me"), s("they're the only ones allowed to cross the border"), s("I do know the plague is a horrible way to go"), s("that's why elena felt she had to go help")])).await;
                                let third_menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Can I help find her?"), s("I'm sorry i have to go")])).await;
                                if third_menu == 0 {
                                    Functions::say_3(player, n, &arr!([s("can i help find her?")])).await;
                                    Functions::npcsay(player, n, &arr!([s("really, would you?"), s("I've been working on a plan to get over the wall"), s("but I'm too old and tired to carry it through"), s("if you're going over the first thing you'll need is protection from the plague"), s("My wife made a special gasmask  for elena"), s("with dwellberries rubbed into it"), s("Dwellberries help repel the virus"), s("We need some more though")])).await;
                                    Functions::say_3(player, n, &arr!([s("Where can I find these Dwellberries?")])).await;
                                    Functions::npcsay(player, n, &arr!([s("the only place i know is mcgrubor's wood to the north")])).await;
                                    Functions::say_3(player, n, &arr!([s("ok I'll go get some")])).await;
                                    player.update_quest_stage(self.get_quest_id(), 1);
                                } else if third_menu == 1 {
                                    Functions::say_3(player, n, &arr!([s("I'm sorry i have to go")])).await;
                                    Functions::npcsay(player, n, &arr!([s("ok then goodbye")])).await;
                                }
                            } else if second_menu == 1 {
                                Functions::say_3(player, n, &arr!([s("can i help find her?")])).await;
                                Functions::npcsay(player, n, &arr!([s("really, would you?"), s("I've been working on a plan to get over the wall"), s("but I'm too old and tired to carry it through"), s("if you're going over the first thing you'll need is protection from the plague"), s("My wife made a special gasmask  for elena"), s("with dwellberries rubbed into it"), s("Dwellberries help repel the virus"), s("We need some more though")])).await;
                                Functions::say_3(player, n, &arr!([s("Where can I find these Dwellberries?")])).await;
                                Functions::npcsay(player, n, &arr!([s("the only place i know is mcgrubor's wood to the north")])).await;
                                Functions::say_3(player, n, &arr!([s("ok I'll go get some")])).await;
                                player.update_quest_stage(self.get_quest_id(), 1);
                            } else if second_menu == 2 {
                                Functions::say_3(player, n, &arr!([s("I'm sorry i have to go")])).await;
                                Functions::npcsay(player, n, &arr!([s("ok then goodbye")])).await;
                            }
                        } else if first_menu == 1 {
                            Functions::say_3(player, n, &arr!([s("Well, good luck with finding her")])).await;
                        }
                    }
                    1 => {
                        Functions::say_3(player, n, &arr!([s("hello Edmond")])).await;
                        Functions::npcsay(player, n, &arr!([s("have you got the dwellberries?")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::DWELLBERRIES.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("yes i have some here")])).await;
                            Functions::npcsay(player, n, &arr!([s("take them to my wife alrena")])).await;
                        } else {
                            Functions::say_3(player, n, &arr!([s("sorry I'm afraid not")])).await;
                            Functions::npcsay(player, n, &arr!([s("you'll probably find them in mcgrubor's wood to the north")])).await;
                        }
                    }
                    2 => {
                        if player.get_cache().has_key(&s("soil_soften")) {
                            Functions::say_3(player, n, &arr!([s("I've soaked the soil with water")])).await;
                            Functions::npcsay(player, n, &arr!([s("that's great it should be soft enough to dig through now")])).await;
                            return;
                        }
                        Functions::say_3(player, n, &arr!([s("hi Edmond, I've got the gasmask now")])).await;
                        Functions::npcsay(player, n, &arr!([s("good stuff now for the digging"), s("beneath are the ardougne sewers"), s("there you'll find access to west ardougne"), s("the problem is the soil is rock hard"), s("you'll need to pour on some  buckets of water to soften it up"), s("I'll keep an eye out for the mourners")])).await;
                    }
                    3 => {
                        Functions::say_3(player, n, &arr!([s("Edmond, I can't get through to west ardougne"), s("there's an iron grill blocking my way"), s("i can't pull it off alone")])).await;
                        Functions::npcsay(player, n, &arr!([s("if you get some rope you could tie it to the grill"), s("then we could both pull it from here")])).await;
                    }
                    4 => {
                        Functions::say_3(player, n, &arr!([s("I've tied the other end of this rope to the grill")])).await;
                        Functions::mes(&arr!([s("Edmond gets a good grip on the rope")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("together you tug the rope")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("you hear a clunk as you both fly backwards")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, n, &arr!([s("that's done the job"), s("Remember always wear the gasmask"), s("otherwise you'll die over there for certain"), s("and please bring my elena back safe and sound")])).await;
                        player.update_quest_stage(self.get_quest_id(), 5);
                    }
                    5 | 6 | 7 | 8 | 9 | 10 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("Have you found Elena yet?")])).await;
                        Functions::say_3(player, n, &arr!([s("Not yet, it's big city over there")])).await;
                        Functions::npcsay(player, n, &arr!([s("I hope it's not to late")])).await;
                    }
                    11 => {
                        Functions::npcsay(player, n, &arr!([s("Thank you thank you"), s("Elena beat you back by minutes"), s("now I said I'd give you a reward")])).await;
                        player.send_quest_complete(ServerConstantsQuests::PLAGUE_CITY).await;
                        Functions::npcsay(player, n, &arr!([s("What can I give you as a reward I wonder?"), s("Here take this magic scroll"), s("I have little use for it, but it may help you")])).await;
                        Functions::give(player, ItemId::MAGIC_SCROLL.id(), 1);
                        player.message(&s("This story is to be continued"));
                    }
                    -1 => {
                        if player.get_bank().has_item_id(ItemId::MAGIC_SCROLL.id()) || player.get_carried_items().has_catalog_id(ItemId::MAGIC_SCROLL.id()) || player.get_cache().has_key(&s("ardougne_scroll")) {
                            Functions::npcsay(player, n, &arr!([s("Ah hello again"), s("And thank you again")])).await;
                            Functions::say_3(player, n, &arr!([s("No problem")])).await;
                        } else if !player.get_bank().has_item_id(ItemId::MAGIC_SCROLL.id()) && !player.get_carried_items().has_catalog_id(ItemId::MAGIC_SCROLL.id()) && !player.get_cache().has_key(&s("ardougne_scroll")) {
                            let no_scroll: i32 = Functions::multi_4(player, n, false, &arr!([s("Do you have any more of those scrolls?"), s("no problem")])).await;
                            if no_scroll == 0 {
                                Functions::say_3(player, n, &arr!([s("Do you have any more of those scrolls?")])).await;
                                Functions::npcsay(player, n, &arr!([s("yes here you go")])).await;
                                Functions::give(player, ItemId::MAGIC_SCROLL.id(), 1);
                            } else {
                                Functions::say_3(player, n, &arr!([s("No problem")])).await;
                            }
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn post_bravek_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let finale: i32 = Functions::multi_4(player, n, false, &arr!([s("Ok I'll go speak to them"), s("Is that all anyone says around here?"), s("They won't listen to me")])).await;
            if finale == 0 {
                Functions::say_3(player, n, &arr!([s("Ok I'll go speak to them")])).await;
            } else if finale == 1 {
                Functions::say_3(player, n, &arr!([s("Is that all anyone says around here")])).await;
                Functions::npcsay(player, n, &arr!([s("Well they know best about plague issues")])).await;
                let last2: i32 = Functions::multi_3(player, n, &arr!([s("Don't you want to take an interest in it at all?"), s("They won't listen to me")])).await;
                if last2 == 0 {
                    Functions::npcsay(player, n, &arr!([s("Nope I don't wish to take a deep interest in plagues"), s("That stuff is too scary for me")])).await;
                    let last3: i32 = Functions::multi_4(player, n, false, &arr!([s("I see why people say you're a weak leader"), s("Ok I'll talk to the mourners"), s("they won't listen to me")])).await;
                    if last3 == 0 {
                        Functions::say_3(player, n, &arr!([s("I see why people say you're a weak leader")])).await;
                        Functions::npcsay(player, n, &arr!([s("bah people always criticise their leaders"), s("But delegating is the only way to lead"), s("I delegate all plague issues to the mourners")])).await;
                        Functions::say_3(player, n, &arr!([s("this whole city is a plague issue")])).await;
                    } else if last3 == 1 {
                        Functions::say_3(player, n, &arr!([s("Ok I'll talk to the mourners")])).await;
                    } else if last3 == 2 {
                        Functions::say_3(player, n, &arr!([s("They won't listen to me"), s("They say I'm not properly equipped to go in the house"), s("Though I do have a very effective gas mask")])).await;
                        Functions::npcsay(player, n, &arr!([s("hmm well I guess they're not taking the issue of a kidnap seriously enough"), s("They do go a bit far sometimes"), s("I've heard of Elena, she has helped us a lot"), s("Ok I'll give you this warrant to enter the house")])).await;
                        Functions::give(player, ItemId::WARRANT.id(), 1);
                    }
                } else if last2 == 1 {
                    Functions::say_3(player, n, &arr!([s("They say I'm not properly equipped to go in the house"), s("Though I do have a very effective gas mask")])).await;
                    Functions::npcsay(player, n, &arr!([s("hmm well I guess they're not taking the issue of a kidnap seriously enough"), s("They do go a bit far sometimes"), s("I've heard of Elena, she has helped us a lot"), s("Ok I'll give you this warrant to enter the house")])).await;
                    Functions::give(player, ItemId::WARRANT.id(), 1);
                }
            } else if finale == 2 {
                Functions::say_3(player, n, &arr!([s("They won't listen to me"), s("They say I'm not properly equipped to go in the house"), s("Though I do have a very effective gas mask")])).await;
                Functions::npcsay(player, n, &arr!([s("hmm well I guess they're not taking the issue of a kidnap seriously enough"), s("They do go a bit far sometimes"), s("I've heard of Elena, she has helped us a lot"), s("Ok I'll give you this warrant to enter the house")])).await;
                Functions::give(player, ItemId::WARRANT.id(), 1);
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == 447 || obj.get_id() == 449 || obj.get_id() == 457 && item.get_catalog_id() == ItemId::LITTLE_KEY.id();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 447 {
                if item.get_catalog_id() == ItemId::BUCKET_OF_WATER.id() {
                    if player.get_quest_stage(self.get_quest_id()) == 2 {
                        let mut buckets: i32 = 0;
                        if player.get_cache().has_key(&s("soil_buckets")) {
                            buckets = player.get_cache().get_int(&s("soil_buckets"));
                        }
                        if buckets >= 3 {
                            Functions::mes(&arr!([s("you poor the water onto the soil")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("the soil softens slightly")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("the soil is soft enough to dig into")]));
                            Functions::delay_1(3).await;
                            if !player.get_cache().has_key(&s("soil_soften")) {
                                player.get_cache().store(&s("soil_soften"), Some(true));
                            }
                        } else {
                            Functions::mes(&arr!([s("you poor the water onto the soil")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("the soil softens slightly")]));
                            Functions::delay_1(3).await;
                        }
                        player.get_carried_items().remove(&Item::new(ItemId::BUCKET_OF_WATER.id()));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::BUCKET.id()));
                        buckets += 1;
                        player.get_cache().set(&s("soil_buckets"), buckets);
                    } else {
                        player.message(&s("You see no reason to do that at the moment"));
                    }
                }
                if item.get_catalog_id() == ItemId::SPADE.id() {
                    if player.get_cache().has_key(&s("soil_soften")) || player.get_quest_stage(self.get_quest_id()) >= 3 || player.get_quest_stage(self.get_quest_id()) == -1 {
                        Functions::mes(&arr!([s("you dig deep into the soft soil")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("Suddenly it crumbles away")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("you fall through")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("and land in the sewer")]));
                        Functions::delay_1(3).await;
                        player.teleport_3(621, 3414, false);
                        player.message(&s("Edmond follows you down the hole"));
                        if player.get_cache().has_key(&s("soil_soften")) {
                            player.get_cache().remove(&s("soil_soften"));
                        }
                        if player.get_quest_stage(self.get_quest_id()) == 2 {
                            player.update_quest_stage(self.get_quest_id(), 3);
                        }
                    } else {
                        Functions::mes(&arr!([s("you dig the soil")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("The ground is rather hard")]));
                        Functions::delay_1(3).await;
                    }
                }
            } else if obj.get_id() == 449 {
                if item.get_catalog_id() == ItemId::ROPE.id() {
                    if player.get_quest_stage_questinterface(&self.up()) >= 4 || player.get_quest_stage(self.get_quest_id()) == -1 {
                        player.message(&s("nothing interesting happens"));
                        return;
                    }
                    player.message(&s("you tie one end of the rope to the sewer pipe's grill"));
                    player.message(&s("and hold the other end in your hand"));
                    if player.get_quest_stage_questinterface(&self.up()) == 3 {
                        player.update_quest_stage(self.get_quest_id(), 4);
                    }
                }
            } else if obj.get_id() == 457 && item.get_catalog_id() == ItemId::LITTLE_KEY.id() {
                player.message(&s("you go through the gate"));
                Functions::do_gate_3(player, obj, 181).await;
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return DataConversions::in_array(&arr!([448, 449, 456, 457, PlagueCity::ALRENAS_CUPBOARD_OPEN, PlagueCity::ALRENAS_CUPBOARD_CLOSED]), obj.get_id());
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == PlagueCity::ALRENAS_CUPBOARD_OPEN || obj.get_id() == PlagueCity::ALRENAS_CUPBOARD_CLOSED {
                if command.equals_ignore_case(&s("open")) {
                    Functions::open_cupboard(obj, player, PlagueCity::ALRENAS_CUPBOARD_OPEN);
                } else if command.equals_ignore_case(&s("close")) {
                    Functions::close_cupboard(obj, player, PlagueCity::ALRENAS_CUPBOARD_CLOSED);
                } else {
                    if player.get_quest_stage_questinterface(&self.up()) >= 2 || player.get_quest_stage_questinterface(&self.up()) == -1 {
                        if !player.get_carried_items().has_catalog_id_2(ItemId::GASMASK.id(), &Optional::of(&Some(false))) {
                            player.message(&s("you find a protective mask"));
                            Functions::give(player, ItemId::GASMASK.id(), 1);
                        } else {
                            player.message(&s("it's an old dusty cupboard"));
                        }
                    }
                }
            } else if obj.get_id() == 448 {
                player.message(&s("you climb up the mud pile"));
                player.teleport_3(620, 578, false);
            } else if obj.get_id() == 449 {
                if player.get_quest_stage_questinterface(&self.up()) == -1 && player.get_quest_stage(ServerConstantsQuests::BIOHAZARD) == -1 {
                    player.message(&s("you climb through the sewer pipe"));
                    player.teleport_3(632, 589, false);
                    return;
                }
                if player.get_quest_stage(self.get_quest_id()) >= 5 || player.get_quest_stage(self.get_quest_id()) == -1 {
                    if player.get_carried_items().get_equipment().has_equipped(ItemId::GASMASK.id()) {
                        player.message(&s("you climb through the sewer pipe"));
                        player.teleport_3(632, 589, false);
                    } else {
                        player.message(&s("You should wear your gasmask"));
                        player.message(&s("Before entering west Ardougne"));
                    }
                    return;
                }
                player.message(&s("the grill is too secure"));
                player.message(&s("you can't pull it off alone"));
            } else if obj.get_id() == 456 {
                if player.get_quest_stage_questinterface(&self.up()) >= 11 || player.get_quest_stage_questinterface(&self.up()) == -1 {
                    player.message(&s("the barrel is empty"));
                    return;
                }
                if !player.get_carried_items().has_catalog_id_2(ItemId::LITTLE_KEY.id(), &Optional::of(&Some(false))) {
                    player.message(&s("You find a small key in the barrel"));
                    Functions::give(player, ItemId::LITTLE_KEY.id(), 1);
                } else {
                    player.message(&s("the barrel is empty"));
                }
            } else if obj.get_id() == 457 {
                if player.get_quest_stage_questinterface(&self.up()) >= 11 || player.get_quest_stage_questinterface(&self.up()) == -1 {
                    player.message(&s("you go through the gate"));
                    Functions::do_gate_3(player, obj, 181).await;
                    return;
                }
                if player.get_y() >= 3448 {
                    player.get_world().replace_game_object(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), 181, obj.get_direction(), obj.get_type()));
                    player.get_world().delayed_spawn_object(&obj.get_loc(), 2000);
                    player.message(&s("you go through the gate"));
                    player.teleport_3(637, 3447, false);
                } else {
                    if player.get_carried_items().has_catalog_id_2(ItemId::LITTLE_KEY.id(), &Optional::of(&Some(false))) {
                        player.message(&s("The gate is locked"));
                        player.message(&s("Why don't you use your key on the gate?"));
                    } else {
                        let elena: Npc = Functions::ifnearvisnpc(player, NpcId::ELENA.id(), 10);
                        if !elena.is_null() {
                            Functions::npcsay(player, &elena, &arr!([s("Hey get me out of here please")])).await;
                            Functions::say_3(player, &elena, &arr!([s("I would do but I don't have a key")])).await;
                            Functions::npcsay(player, &elena, &arr!([s("I think there may be one around here somewhere"), s("I'm sure I saw them stashing it somewhere")])).await;
                            let menu: i32 = Functions::multi_3(player, &elena, &arr!([s("Have you caught the plague?"), s("Ok I will look for it")])).await;
                            if menu == 0 {
                                Functions::npcsay(player, &elena, &arr!([s("No, I have none of the symptoms")])).await;
                                Functions::say_3(player, &elena, &arr!([s("Strange I was told this house was plague infected")])).await;
                                Functions::npcsay(player, &elena, &arr!([s("I suppose that was a cover up by the kidnappers")])).await;
                            } else if menu == 1 {
                            }
                        } else {
                            player.message(&s("Elena is currently busy"));
                        }
                    }
                }
            }
        })
    }
}
