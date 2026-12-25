// Translated from com.openrsc.server.plugins.authentic.npcs.varrock.ManPhoenix by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ManPhoenix(ManPhoenixFields): Obj, "com.openrsc.server.plugins.authentic.npcs.varrock.ManPhoenix" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| ManPhoenix::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| ManPhoenix::of(this).block_talk_npc(player, n);
    }
}

impl ManPhoenix {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            ManPhoenix::straven_dialogue(player, n, true).await;
        })
    }
    pub fn indirect_talk_to_straven<'a>(player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let man: Npc = Functions::ifnearvisnpc(player, NpcId::STRAVEN.id(), 20);
            if ShieldOfArrav::is_black_arm_gang(player) {
                if !man.is_null() {
                    Functions::npcsay(player, &man, &arr!([s("hey get away from there"), s("Black arm dog")])).await;
                    man.set_chasing(player);
                }
            } else if player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) >= 0 && player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) < 5 {
                ManPhoenix::straven_dialogue(player, n, false).await;
            }
        })
    }
    pub fn straven_dialogue<'a>(player: &'a Player, n: &'a Npc, direct_talk: bool) -> Later<'a, ()> {
        Box::pin(async move {
            let man: Npc = Functions::ifnearvisnpc(player, NpcId::STRAVEN.id(), 20);
            if ShieldOfArrav::is_black_arm_gang(player) {
                if !man.is_null() {
                    Functions::npcsay(player, &man, &arr!([s("hey get away from there"), s("Black arm dog")])).await;
                    man.set_chasing(player);
                }
            } else if player.get_quest_stage(ServerConstantsQuests::HEROS_QUEST) >= 1 && ShieldOfArrav::is_phoenix_gang(player) {
                if !player.get_carried_items().has_catalog_id_2(ItemId::MASTER_THIEF_ARMBAND.id(), &Optional::<Option<bool>>::empty()) && player.get_cache().has_key(&s("armband")) {
                    Functions::say_3(player, n, &arr!([s("I have lost my master thief armband")])).await;
                    Functions::npcsay(player, n, &arr!([s("You need to be more careful"), s("Ah well"), s("Have this spare")])).await;
                    Functions::give(player, ItemId::MASTER_THIEF_ARMBAND.id(), 1);
                    return;
                } else if player.get_carried_items().has_catalog_id_2(ItemId::CANDLESTICK.id(), &Optional::of(&Some(false))) && player.get_cache().has_key(&s("killed_grip")) && !player.get_cache().has_key(&s("armband")) {
                    Functions::say_3(player, n, &arr!([s("I have retrieved a candlestick")])).await;
                    Functions::npcsay(player, n, &arr!([s("Hmm not a bad job"), s("Let's see it, make sure it's genuine")])).await;
                    player.message(&s("You hand Straven the candlestick"));
                    player.get_carried_items().remove(&Item::new(ItemId::CANDLESTICK.id()));
                    Functions::say_3(player, n, &arr!([s("So is this enough to get me a master thieves armband?")])).await;
                    Functions::npcsay(player, n, &arr!([s("Hmm I dunno"), s("I suppose I'm in a generous mood today")])).await;
                    player.message(&s("Straven hands you a master thief armband"));
                    Functions::give(player, ItemId::MASTER_THIEF_ARMBAND.id(), 1);
                    player.get_cache().store(&s("armband"), Some(true));
                    return;
                }
                Functions::say_3(player, n, &arr!([s("How would I go about getting a master thieves armband?")])).await;
                Functions::npcsay(player, n, &arr!([s("Ooh tricky stuff, took me years to get that rank"), s("Well what some of aspiring thieves in our gang are working on right now"), s("Is to steal some very valuable rare candlesticks"), s("From scarface Pete - the pirate leader on Karamja"), s("His security is good enough and the target valuable enough"), s("That might be enough to get you the rank"), s("Go talk to our man Alfonse the waiter in the shrimp and parrot"), s("Use the secret word gherkin to show you're one of us")])).await;
                if !player.get_cache().has_key(&s("pheonix_mission")) {
                    player.get_cache().store(&s("pheonix_mission"), Some(true));
                }
                if !player.get_cache().has_key(&s("pheonix_alf")) {
                    player.get_cache().store(&s("pheonix_alf"), Some(true));
                }
            } else if !player.get_bank().has_item_id(ItemId::PHOENIX_GANG_WEAPON_KEY.id()) && !player.get_carried_items().has_catalog_id_2(ItemId::PHOENIX_GANG_WEAPON_KEY.id(), &Optional::of(&Some(false))) && (player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) >= 5 || player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) < 0) && ShieldOfArrav::is_phoenix_gang(player) {
                Functions::npcsay(player, n, &arr!([s("Greetings fellow gang member")])).await;
                Functions::say_3(player, n, &arr!([s("I have lost the key you gave me")])).await;
                Functions::npcsay(player, n, &arr!([s("You need to be more careful"), s("We don't want that key falling into the wrong hands"), s("Ah well"), s("Have this spare")])).await;
                Functions::give(player, ItemId::PHOENIX_GANG_WEAPON_KEY.id(), 1);
                Functions::mes(&arr!([s("Straven hands you a key")]));
                Functions::delay_1(3).await;
            } else {
                if player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) == 4 && ShieldOfArrav::is_phoenix_gang(player) || player.get_cache().has_key(&s("arrav_mission")) && player.get_cache().get_int(&s("arrav_mission")) & 2 == ShieldOfArrav::PHOENIX_MISSION {
                    Functions::npcsay(player, n, &arr!([s("Hows your little mission going?")])).await;
                    if player.get_carried_items().has_catalog_id(ItemId::SCROLL.id()) {
                        Functions::say_3(player, n, &arr!([s("I have the intelligence report")])).await;
                        Functions::npcsay(player, n, &arr!([s("Lets see it then")])).await;
                        Functions::mes(&arr!([s("You hand over the report")]));
                        Functions::delay_1(3).await;
                        player.get_carried_items().remove(&Item::new(ItemId::SCROLL.id()));
                        Functions::mes(&arr!([s("The man reads the report")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, n, &arr!([s("Yes this is very good"), s("Ok you can join the phoenix gang"), s("I am Straven, one of the gang leaders")])).await;
                        Functions::say_3(player, n, &arr!([s("Nice to meet you")])).await;
                        Functions::npcsay(player, n, &arr!([s("Here is a key")])).await;
                        Functions::mes(&arr!([s("Straven hands you a key")]));
                        Functions::delay_1(3).await;
                        Functions::give(player, ItemId::PHOENIX_GANG_WEAPON_KEY.id(), 1);
                        Functions::npcsay(player, n, &arr!([s("It will let you enter our weapon supply area"), s("Round the front of this building")])).await;
                        player.update_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV, 5);
                        if !player.get_cache().has_key(&s("arrav_gang")) {
                            player.get_cache().set(&s("arrav_gang"), ShieldOfArrav::PHOENIX_GANG);
                        }
                        if player.get_cache().has_key(&s("arrav_mission")) {
                            player.get_cache().remove(&s("arrav_mission"));
                        }
                        if player.get_cache().has_key(&s("spoken_tramp")) {
                            player.get_cache().remove(&s("spoken_tramp"));
                        }
                    } else {
                        Functions::say_3(player, n, &arr!([s("I haven't managed to find the report yet")])).await;
                        Functions::npcsay(player, n, &arr!([s("You need to kill Jonny the beard"), s("Who should be in the blue moon inn")])).await;
                    }
                } else if player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) == 5 || player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) < 0 || player.get_quest_stage(ServerConstantsQuests::HEROS_QUEST) == -1 {
                    ManPhoenix::member_of_phoenix_conversation(player, n).await;
                } else if player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) <= 3 {
                    ManPhoenix::default_conversation(player, n, direct_talk).await;
                }
            }
        })
    }
    pub fn member_of_phoenix_conversation<'a>(player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if ShieldOfArrav::is_phoenix_gang(player) {
                Functions::npcsay(player, n, &arr!([s("Greetings fellow gang member")])).await;
                let options: List<Str> = List::<Str>::new();
                options.add(&s("I've heard you've got some cool treasures in this place"));
                options.add(&s("Any suggestions for where I can go thieving?"));
                options.add(&s("Where's the Blackarm gang hideout?"));
                let final_options: Array<Str> = Array::<Str>::new(options.size());
                let option: i32 = Functions::multi_3(player, n, &options.to_array_in(&final_options)).await;
                if option == 0 {
                    Functions::npcsay(player, n, &arr!([s("Oh yeah, we've all stolen some stuff in our time"), s("The candlesticks down here"), s("Were quite a challenge to get out the palace")])).await;
                    Functions::say_3(player, n, &arr!([s("And the shield of Arrav"), s("I heard you got that")])).await;
                    Functions::npcsay(player, n, &arr!([s("hmm"), s("That was a while ago"), s("We don't even have all the shield anymore"), s("About 5 years ago"), s("We had a massive fight in our gang"), s("The shield got broken in half during the fight"), s("Shortly after the fight"), s("Some gang members decided"), s("They didn't want to be part of our gang anymore"), s("So they split off to form their own gang"), s("The black arm gang"), s("On their way out"), s("They looted what treasures they could from us"), s("Which included one of the halves of the shield"), s("We've been rivals with the black arms ever since")])).await;
                } else if option == 1 {
                    Functions::npcsay(player, n, &arr!([s("You can always try the market"), s("Lots of opportunity there")])).await;
                } else if option == 2 {
                    Functions::say_3(player, n, &arr!([s("I wanna go sabotage em")])).await;
                    Functions::npcsay(player, n, &arr!([s("That would be a little tricky"), s("Their security is pretty good"), s("Not as good as ours obviously"), s("But still good"), s("If you really want to go there"), s("It is in the alleyway"), s("To the west as you come in the south gate"), s("One of our operatives is often near the alley"), s("A red haired tramp"), s("He may be able to give you some ideas")])).await;
                    Functions::say_3(player, n, &arr!([s("Thanks for the help")])).await;
                }
            }
        })
    }
    pub fn default_conversation<'a>(player: &'a Player, n: &'a Npc, direct_talk: bool) -> Later<'a, ()> {
        Box::pin(async move {
            if direct_talk {
                Functions::say_3(player, n, &arr!([s("What's through that door?")])).await;
            }
            Functions::npcsay(player, n, &arr!([s("Heh you can't go in there"), s("Only authorised personnel of the VTAM corporation are allowed beyond this point")])).await;
            let options: List<Str> = List::<Str>::new();
            if player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) == 3 {
                options.add(&s("I know who you are"));
            }
            options.add(&s("How do I get a job with the VTAM corporation?"));
            options.add(&s("Why not?"));
            let final_options: Array<Str> = Array::<Str>::new(options.size());
            let mut option: i32 = Functions::multi_3(player, n, &options.to_array_in(&final_options)).await;
            if option == 2 {
                Functions::npcsay(player, n, &arr!([s("Sorry that is classified information")])).await;
            } else if option == 1 {
                if player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) == 3 {
                    Functions::npcsay(player, n, &arr!([s("Get a copy of the Varrock Herald"), s("If we have any positions right now"), s("They'll be advertised in there")])).await;
                } else {
                    Functions::npcsay(player, n, &arr!([s("Sorry that is classified information")])).await;
                }
            } else if option == 0 {
                if player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) == 3 {
                    Functions::npcsay(player, n, &arr!([s("I see"), s("Carry on")])).await;
                    Functions::say_3(player, n, &arr!([s("This is the headquarters of the Phoenix Gang"), s("The most powerful crime gang this city has seen")])).await;
                    Functions::npcsay(player, n, &arr!([s("And supposing we were this crime gang"), s("What would you want with us?")])).await;
                    option = Functions::multi_3(player, n, &arr!([s("I'd like to offer you my services"), s("I want nothing. I was just making sure you were them")])).await;
                    if option == 0 {
                        Functions::npcsay(player, n, &arr!([s("You mean you'd like to join the phoenix gang?"), s("Well the phoenix gang doesn't let people join just like that"), s("You can't be too careful, you understand"), s("Generally someone has to prove their loyalty before they can join")])).await;
                        Functions::say_3(player, n, &arr!([s("How would I go about this?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Let me think"), s("I have an idea"), s("A rival gang of ours"), s("Called the black arm gang"), s("Is meant to be meeting their contact from Port Sarim today"), s("In the blue moon inn"), s("By the south entrance to this city"), s("The name of the contact is Jonny the beard"), s("Kill him and bring back his intelligence report")])).await;
                        if player.get_cache().has_key(&s("arrav_mission")) && player.get_cache().get_int(&s("arrav_mission")) & 2 != ShieldOfArrav::PHOENIX_MISSION {
                            player.get_cache().set(&s("arrav_mission"), ShieldOfArrav::ANY_MISSION);
                        } else if !player.get_cache().has_key(&s("arrav_mission")) {
                            player.get_cache().set(&s("arrav_mission"), ShieldOfArrav::PHOENIX_MISSION);
                        }
                        Functions::say_3(player, n, &arr!([s("Ok, I'll get on it")])).await;
                    } else if option == 1 {
                        Functions::npcsay(player, n, &arr!([s("Well stop wasting my time")])).await;
                    }
                } else {
                    Functions::npcsay(player, n, &arr!([s("Get a copy of the Varrock Herald"), s("If we have any positions right now"), s("They'll be advertised in there")])).await;
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::STRAVEN.id();
    }
}
