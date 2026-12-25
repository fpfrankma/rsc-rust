// Translated from com.openrsc.server.plugins.authentic.npcs.ardougne.east.DoctorOrbon by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DoctorOrbon(DoctorOrbonFields): Obj, "com.openrsc.server.plugins.authentic.npcs.ardougne.east.DoctorOrbon" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| DoctorOrbon::of(this).block_talk_npc(player, npc);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| DoctorOrbon::of(this).on_talk_npc(player, npc);
    }
}

impl DoctorOrbon {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, npc: &Npc) -> bool {
        return npc.get_id() == NpcId::DOCTOR_ORBON.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() != NpcId::DOCTOR_ORBON.id() {
                return;
            }
            if player.get_quest_stage(ServerConstantsQuests::SHEEP_HERDER) == -1 {
                RuneScript::npcsay(&arr!([s("well hello again"), s("i was so relieved when i heard you disposed of the plagued sheep"), s("Now the town is safe")])).await;
                return;
            }
            if player.get_quest_stage(ServerConstantsQuests::SHEEP_HERDER) == 2 {
                RuneScript::say(&arr!([s("hello again")])).await;
                RuneScript::npcsay(&arr!([s("have you managed to get rid of those sheep?")])).await;
                RuneScript::say(&arr!([s("not yet")])).await;
                RuneScript::npcsay(&arr!([s("you must hurry"), s("they could have the whole town infected in days")])).await;
                if !player.get_carried_items().has_catalog_id_2(ItemId::PROTECTIVE_TROUSERS.id(), &Optional::<Option<bool>>::empty()) || !player.get_carried_items().has_catalog_id_2(ItemId::PROTECTIVE_JACKET.id(), &Optional::<Option<bool>>::empty()) {
                    RuneScript::npcsay(&arr!([s("I see you don't have your protective clothing with you"), s("Would you like to buy some more?"), s("Same price as before")])).await;
                    let more_menu: i32 = RuneScript::multi_2(false, &arr!([s("No i don't need any more"), s("Ok i'll take it")])).await;
                    if more_menu == 0 {
                        RuneScript::say(&arr!([s("No I don't need any more")])).await;
                    } else if more_menu == 1 {
                        RuneScript::say(&arr!([s("ok i'll take it")])).await;
                        if player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 100)) != -1 {
                            RuneScript::mes(&arr!([s("you give doctor orbon 100 coins")]));
                            RuneScript::delay_1(3).await;
                            RuneScript::mes(&arr!([s("doctor orbon gives you a protective suit")]));
                            RuneScript::delay_1(3).await;
                            RuneScript::give(ItemId::PROTECTIVE_TROUSERS.id(), 1);
                            RuneScript::give(ItemId::PROTECTIVE_JACKET.id(), 1);
                            RuneScript::npcsay(&arr!([s("these will keep you safe from the plague")])).await;
                        } else {
                            RuneScript::say(&arr!([s("oops, I don't have enough money")])).await;
                            RuneScript::npcsay(&arr!([s("that's ok, but don't go near those sheep"), s("if you can find the money i'll be waiting here")])).await;
                        }
                    }
                }
                return;
            }
            if player.get_quest_stage(ServerConstantsQuests::SHEEP_HERDER) == 1 {
                RuneScript::say(&arr!([s("hi doctor"), s("I need to aquire some protective clothing"), s("so i can recapture some escaped sheep who have the plague")])).await;
                RuneScript::npcsay(&arr!([s("I'm afraid i only have one suit"), s("Which i made to keep myself safe from infected patients"), s("I could sell it to you"), s("then i could make myself another"), s("hmmm..i'll need at least 100 gold coins")])).await;
                let menu: i32 = RuneScript::multi_2(false, &arr!([s("Sorry doc, that's too much"), s("Ok i'll take it")])).await;
                if menu == 0 {
                    RuneScript::say(&arr!([s("sorry doc, that's too much")])).await;
                } else if menu == 1 {
                    RuneScript::say(&arr!([s("ok i'll take it")])).await;
                    if player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 100)) != -1 {
                        RuneScript::mes(&arr!([s("you give doctor orbon 100 coins")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::mes(&arr!([s("doctor orbon gives you a protective suit")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::give(ItemId::PROTECTIVE_TROUSERS.id(), 1);
                        RuneScript::give(ItemId::PROTECTIVE_JACKET.id(), 1);
                        RuneScript::npcsay(&arr!([s("these will keep you safe from the plague")])).await;
                        player.update_quest_stage(ServerConstantsQuests::SHEEP_HERDER, 2);
                    } else {
                        RuneScript::say(&arr!([s("oops, I don't have enough money")])).await;
                        RuneScript::npcsay(&arr!([s("that's ok, but don't go near those sheep"), s("if you can find the money i'll be waiting here")])).await;
                    }
                }
                return;
            }
            RuneScript::say(&arr!([s("hello")])).await;
            RuneScript::npcsay(&arr!([s("how do you feel?"), s("no heavy flu or the shivers?")])).await;
            RuneScript::say(&arr!([s("no, i'm fine")])).await;
            RuneScript::npcsay(&arr!([s("how about nightmares?"), s("have you had any problems with really scary nightmares?")])).await;
            RuneScript::say(&arr!([s("no, not since i was young")])).await;
            RuneScript::npcsay(&arr!([s("good good"), s("have to be carefull nowadays"), s("the plague spreads faster than a common cold")])).await;
            let options: List<Str> = List::<Str>::new();
            options.add(&s("The plague? tell me more"));
            options.add(&s("Ok i'll be careful"));
            let m: i32 = RuneScript::multi_2(false, &options.to_array()).await;
            if m == 0 {
                RuneScript::say(&arr!([s("the plague? tell me more")])).await;
                RuneScript::npcsay(&arr!([s("the virus came from the west and is deadly")])).await;
                RuneScript::say(&arr!([s("what are the symtoms?")])).await;
                RuneScript::npcsay(&arr!([s("watch out for abnormal nightmares and strong flu symtoms"), s("when you find a thick black liquid dripping from your nose and eyes"), s("then no one can save you")])).await;
            } else if m == 1 {
                RuneScript::say(&arr!([s("ok I'll be careful")])).await;
                RuneScript::npcsay(&arr!([s("you do that traveller")])).await;
            } else {
            }
        })
    }
    pub fn hits_cape<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            RuneScript::npcsay(&arr!([s("certainly"), s("this cape is worn by those who have reached 99 hits"), s("being a doctor, i have of course done so")])).await;
            if player.get_skills().get_max_stat(Skill::HITS().get().id().unwrap()) >= 99 {
                RuneScript::npcsay(&arr!([s("it looks like you have also achieved 99 hits"), s("are you a doctor too? which medical school did you go to?")])).await;
                RuneScript::say(&arr!([s("i didn't go to medical school"), s("i got 99 hits by killing things")])).await;
                RuneScript::npcsay(&arr!([s("oh..."), s("i see..."), s("well, however you met the requirements is of no concern to me"), s("would you like to buy a hits cape for 99,000 coins?")])).await;
                if RuneScript::multi(&arr!([s("yes please"), s("no thankyou")])).await == 0 {
                    if RuneScript::ifheld(ItemId::COINS.id(), 99000) {
                        RuneScript::remove(ItemId::COINS.id(), 99000);
                        RuneScript::mes(&arr!([s("You hand your coins to Doctor Orbon")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::mes(&arr!([s("He hands you a Hits cape")]));
                        RuneScript::give(ItemId::HITS_CAPE.id(), 1);
                        RuneScript::delay_1(3).await;
                        RuneScript::npcsay(&arr!([s("this cape will help you take more nourishment from the food you eat")])).await;
                        RuneScript::say(&arr!([s("great! this will help me kill things better!")])).await;
                        RuneScript::mes(&arr!([s("Doctor Orburn looks distressed")]));
                    } else {
                        RuneScript::say(&arr!([s("oh wait"), s("i don't have enough coins on me")])).await;
                        RuneScript::npcsay(&arr!([s("that's ok, i'll be here"), s("have fun killing things")])).await;
                    }
                } else {
                    RuneScript::npcsay(&arr!([s("alright well, if you change your mind i'll be here"), s("have fun killing things")])).await;
                }
            } else {
                RuneScript::npcsay(&arr!([s("maybe one day you will be able to wear such a cape")])).await;
            }
        })
    }
}
