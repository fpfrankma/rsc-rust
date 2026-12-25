// Translated from com.openrsc.server.plugins.authentic.quests.members.undergroundpass.npcs.UndergroundPassDwarfs by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub UndergroundPassDwarfs(UndergroundPassDwarfsFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.undergroundpass.npcs.UndergroundPassDwarfs" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| UndergroundPassDwarfs::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| UndergroundPassDwarfs::of(this).on_talk_npc(player, n);
    }
}

impl UndergroundPassDwarfs {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::KAMEN.id() || n.get_id() == NpcId::NILOOF.id() || n.get_id() == NpcId::KLANK.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::KAMEN.id() {
                match player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) {
                    5 | 6 | 7 | 8 | -1 => {
                        Functions::mes(&arr!([s("the dwarf is leaning on a barrel of home made brew")]));
                        Functions::delay_1(3).await;
                        player.message(&s("he looks a little drunk"));
                        Functions::say_3(player, n, &arr!([s("hi there, you ok?")])).await;
                        Functions::npcsay(player, n, &arr!([s("ooooh, my head ...im gone")])).await;
                        Functions::say_3(player, n, &arr!([s("what's wrong?")])).await;
                        Functions::npcsay(player, n, &arr!([s("to much of this home brew my friend"), s("we make from plant roots"), s("but it blows your head off"), s("you don't wanna put it near any naked flames"), s("want some?")])).await;
                        let menu: i32 = Functions::multi_3(player, n, &arr!([s("ok then"), s("no thanks")])).await;
                        if menu == 0 {
                            Functions::npcsay(player, n, &arr!([s("here you go")])).await;
                            player.message(&s("you take a sip of brew from kamens glass"));
                            player.damage(5);
                            Functions::say_3(player, n, &arr!([s("aaarrgghh")])).await;
                            player.message(&s("it tastse horrific and burns your throat"));
                            Functions::npcsay(player, n, &arr!([s("ha ha"), s("i warned you that it's strong stuff")])).await;
                        } else if menu == 1 {
                            Functions::npcsay(player, n, &arr!([s("your losh")])).await;
                        }
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::NILOOF.id() {
                match player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) {
                    5 => {
                        Functions::npcsay(player, n, &arr!([s("back away..back away..wait.."), s("..you're human!")])).await;
                        Functions::say_3(player, n, &arr!([s("that's right, i'm on a quest for king lathas"), s("we need to find a way through these caverns")])).await;
                        Functions::npcsay(player, n, &arr!([s("ha ha, listen up, we came here as miners decades ago"), s("completely unaware of the evil that lurked in the caverns"), s("there's no way through, not while iban still rules"), s("he controls the gateway,the only way to the other side")])).await;
                        Functions::say_3(player, n, &arr!([s("what gateway?")])).await;
                        Functions::npcsay(player, n, &arr!([s("it once stood as the the 'well of voyage'"), s("a gateway to west runescape"), s("now ibans moulded it into a pit of the damned"), s("a portal to zamoraks darkest realms"), s("he sends his followers there, never to return"), s("only once iban is destroyed can the well be restored")])).await;
                        Functions::say_3(player, n, &arr!([s("but how?")])).await;
                        Functions::npcsay(player, n, &arr!([s("if i knew, i would have slain him already"), s("seek out the witch, his guide , his only confidante"), s("only she knows how to rid us of iban"), s("she lives on the platforms above, we dare not go there"), s("here, take some food to aid your journey")])).await;
                        player.message(&s("Niloof give you some food"));
                        Functions::give(player, ItemId::MEAT_PIE.id(), 2);
                        Functions::give(player, ItemId::CHOCOLATE_BOMB.id(), 1);
                        Functions::give(player, ItemId::MEAT_PIZZA.id(), 1);
                        Functions::say_3(player, n, &arr!([s("thanks niloof, take care")])).await;
                        Functions::npcsay(player, n, &arr!([s("you too")])).await;
                        player.update_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS, 6);
                    }
                    6 => {
                        if player.get_cache().has_key(&s("doll_of_iban")) {
                            Functions::say_3(player, n, &arr!([s("niloof, i found the witch's house")])).await;
                            Functions::npcsay(player, n, &arr!([s("and...?")])).await;
                            if player.get_carried_items().has_catalog_id_2(ItemId::A_DOLL_OF_IBAN.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::OLD_JOURNAL.id(), &Optional::of(&Some(false))) {
                                Functions::npcsay(player, n, &arr!([s("i found this old book"), s("i'm not sure if it's of any use to you traveller")])).await;
                                Functions::give(player, ItemId::OLD_JOURNAL.id(), 1);
                                return;
                            } else if !player.get_carried_items().has_catalog_id_2(ItemId::A_DOLL_OF_IBAN.id(), &Optional::of(&Some(false))) {
                                Functions::say_3(player, n, &arr!([s("i found a strange doll and a book"), s("but i've lost the doll")])).await;
                                Functions::npcsay(player, n, &arr!([s("well it's a good job i found it")])).await;
                                Functions::give(player, ItemId::A_DOLL_OF_IBAN.id(), 1);
                                Functions::npcsay(player, n, &arr!([s("the witches rag doll, this here be black magic traveller"), s("mixed with the right ingredients the doll can inflict serious harm"), s("these four elements of being are guarded somewhere in this cave"), s("his shadow, his flesh, his conscience and his blood"), s("if you can retrieve these,combined with the doll..."), s("you will be able destroy iban..."), s("and ressurect the 'well of voyage'")])).await;
                                if !player.get_carried_items().has_catalog_id_2(ItemId::OLD_JOURNAL.id(), &Optional::of(&Some(false))) {
                                    Functions::npcsay(player, n, &arr!([s("i found this old book"), s("i'm not sure if it's of any use to you traveller")])).await;
                                    Functions::give(player, ItemId::OLD_JOURNAL.id(), 1);
                                }
                                return;
                            }
                            Functions::say_3(player, n, &arr!([s("i found a strange book and this..")])).await;
                            player.message(&s("you show niloof the strange doll"));
                            Functions::npcsay(player, n, &arr!([s("the witches rag doll, this here be black magic traveller")])).await;
                            Functions::npcsay(player, n, &arr!([s("iban was magically conjured in that very item")])).await;
                            Functions::npcsay(player, n, &arr!([s("his four elements of bieng are guarded somewhere in this cave")])).await;
                            Functions::npcsay(player, n, &arr!([s("his shadow, his flesh, his conscience and his blood")])).await;
                            Functions::npcsay(player, n, &arr!([s("if you can retrieve these, with the flask...")])).await;
                            Functions::npcsay(player, n, &arr!([s("you will be able destroy iban...")])).await;
                            Functions::npcsay(player, n, &arr!([s("and ressurect the 'well of voyage'")])).await;
                        } else {
                            Functions::say_3(player, n, &arr!([s("hello niloof")])).await;
                            Functions::npcsay(player, n, &arr!([s("so you still live, not many survive down here")])).await;
                            Functions::say_3(player, n, &arr!([s("as i can see")])).await;
                            Functions::npcsay(player, n, &arr!([s("don't stay too long traveller"), s("ibans calls will soon penetrate your delicate human mind"), s("and you'll also become one of his minions"), s("you must go above and find the witch kardia"), s("she holds the secret to ibans destruction")])).await;
                        }
                    }
                    7 => {
                        Functions::say_3(player, n, &arr!([s("hi niloof")])).await;
                        Functions::npcsay(player, n, &arr!([s("traveller, thank the stars you're still around"), s("i thought your time had come")])).await;
                        Functions::say_3(player, n, &arr!([s("i've still a few years in me yet")])).await;
                        if !player.get_carried_items().has_catalog_id_2(ItemId::A_DOLL_OF_IBAN.id(), &Optional::of(&Some(false))) {
                            Functions::npcsay(player, n, &arr!([s("i found something i think you need traveller")])).await;
                            Functions::say_3(player, n, &arr!([s("the doll?")])).await;
                            Functions::npcsay(player, n, &arr!([s("i found it while slaying some of the souless, here")])).await;
                            player.message(&s("niloof gives you the doll of iban"));
                            Functions::give(player, ItemId::A_DOLL_OF_IBAN.id(), 1);
                        }
                        Functions::say_3(player, n, &arr!([s("it's about time i delt with iban")])).await;
                        Functions::npcsay(player, n, &arr!([s("good luck to you, you'll need it"), s("may the strength of the elders be with you")])).await;
                        Functions::say_3(player, n, &arr!([s("take care niloof")])).await;
                    }
                    8 | -1 => {
                        player.message(&s("the dwarf seems to be busy"));
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::KLANK.id() {
                match player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) {
                    5 | 6 => {
                        if player.get_cache().has_key(&s("doll_of_iban")) {
                            Functions::say_3(player, n, &arr!([s("hi klank")])).await;
                            Functions::npcsay(player, n, &arr!([s("traveller,I hear you plan to destroy iban")])).await;
                            Functions::say_3(player, n, &arr!([s("that's right")])).await;
                            Functions::npcsay(player, n, &arr!([s("i have a gift for you, they may help"), s("i crafted these long ago to protect myself..."), s("from the teeth of the souless, their bite is vicous"), s("i haven't seen a another pair which can with stand their jaws")])).await;
                            player.message(&s("klank gives you a pair of gaunlets"));
                            Functions::give(player, ItemId::KLANKS_GAUNTLETS.id(), 1);
                            player.message(&s("and a tinderbox"));
                            Functions::give(player, ItemId::TINDERBOX.id(), 1);
                            Functions::say_3(player, n, &arr!([s("thanks klank")])).await;
                            Functions::npcsay(player, n, &arr!([s("good luck traveller, give iban a slap for me")])).await;
                        } else {
                            Functions::say_3(player, n, &arr!([s("hello my good man")])).await;
                            Functions::npcsay(player, n, &arr!([s("Good day to you outsider"), s("i'm klank, i'm the only blacksmith still alive down here"), s("infact we're the only ones that haven't yet turned"), s("if you're not carefull you'll become one of them too")])).await;
                            Functions::say_3(player, n, &arr!([s("who?.. ibans followers")])).await;
                            Functions::npcsay(player, n, &arr!([s("they're not followers, they're slaves, they're the souless")])).await;
                            let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("what happened to them?"), s("no wonder their breath was soo bad")])).await;
                            if menu == 0 {
                                Functions::say_3(player, n, &arr!([s("what happened to them?")])).await;
                                Functions::npcsay(player, n, &arr!([s("they were normal once, adventurers, treasure hunters"), s("but men are weak, they couldn't ignore the vocies"), s("now they all seem to think with one conscience.."), s("as if they're being controlled by one being")])).await;
                                Functions::say_3(player, n, &arr!([s("iban?")])).await;
                                Functions::npcsay(player, n, &arr!([s("maybe?... maybe zamorak himself"), s("those who try and fight it..."), s("iban locks in cages, until their minds are too weak to resist"), s("eventually they all fall to his control"), s("here take this, i don't need it")])).await;
                                player.message(&s("klank gives you a tinderbox"));
                                Functions::give(player, ItemId::TINDERBOX.id(), 1);
                            } else if menu == 1 {
                                Functions::say_3(player, n, &arr!([s("no wonder they're breath was soo bad")])).await;
                                Functions::npcsay(player, n, &arr!([s("you think this is funny.. eh")])).await;
                                Functions::say_3(player, n, &arr!([s("not really, just trying to lighten up the conversation")])).await;
                                Functions::npcsay(player, n, &arr!([s("here take this, i don't need it")])).await;
                                player.message(&s("klank gives you a tinderbox"));
                                Functions::give(player, ItemId::TINDERBOX.id(), 1);
                            }
                        }
                    }
                    7 | 8 | -1 => {
                        Functions::say_3(player, n, &arr!([s("hello klank")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello again adventurer, so you're still around")])).await;
                        Functions::say_3(player, n, &arr!([s("still here!")])).await;
                        let menu: i32 = Functions::multi_3(player, n, &arr!([s("have you anymore gauntlets?"), s("take care klank")])).await;
                        if menu == 0 {
                            Functions::npcsay(player, n, &arr!([s("well..yes, but they're not cheap to make"), s("i'll have to sell you a pair")])).await;
                            Functions::say_3(player, n, &arr!([s("how much?")])).await;
                            Functions::npcsay(player, n, &arr!([s("5000 coins")])).await;
                            let menu2: i32 = Functions::multi_3(player, n, &arr!([s("5000, you must be joking"), s("ok then, i'll take a pair")])).await;
                            if menu2 == 0 {
                                Functions::npcsay(player, n, &arr!([s("we don't joke down here, friend")])).await;
                            } else if menu2 == 1 {
                                if Functions::ifheld_3(player, ItemId::COINS.id(), 5000) {
                                    player.message(&s("you give klank 5000 coins..."));
                                    player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 5000));
                                    player.message(&s("...and klank gives you a pair of guanletts"));
                                    Functions::give(player, ItemId::KLANKS_GAUNTLETS.id(), 1);
                                    Functions::npcsay(player, n, &arr!([s("there you go..i hope they help")])).await;
                                    Functions::say_3(player, n, &arr!([s("i'll see you around klank")])).await;
                                } else {
                                    Functions::say_3(player, n, &arr!([s("oh dear, i haven't enough money")])).await;
                                    Functions::npcsay(player, n, &arr!([s("sorry, i can't sell them any cheaper than that")])).await;
                                }
                            }
                        } else if menu == 1 {
                            Functions::npcsay(player, n, &arr!([s("you too adventurer")])).await;
                        }
                    }
                    _ => {}
                }
            }
        })
    }
}
