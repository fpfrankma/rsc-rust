// Translated from com.openrsc.server.plugins.authentic.npcs.varrock.Reldo by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Reldo(ReldoFields): Obj, "com.openrsc.server.plugins.authentic.npcs.varrock.Reldo" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| Reldo::of(this).block_talk_npc(player, npc);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| Reldo::of(this).on_talk_npc(player, npc);
    }
}

impl Reldo {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, npc: &Npc) -> bool {
        return npc.get_id() == NpcId::RELDO.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_cache().has_key(&s("superchiselquest")) {
                let chiselqueststate: i32 = player.get_cache().get_int(&s("superchiselquest"));
                if chiselqueststate >= 2 {
                    Reldo::superchisel_quest_dialogue(player, npc, chiselqueststate).await;
                    return;
                }
            }
            let has_obtained_shield_of_arrav_book_but_not_yet_told_reldo_about_it: bool = player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) != 1 && player.get_cache().has_key(&s("read_arrav"));
            if player.get_cache().has_key(&s("read_arrav")) && player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) == 1 || player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) == 2 {
                if player.get_quest_stage(ServerConstantsQuests::THE_KNIGHTS_SWORD) != 1 {
                    self.shield_arrav_dialogue(player, npc).await;
                } else {
                    let menu_options: List<Str> = List::<Str>::new();
                    menu_options.add(&s("Do you know where I can find the Phoenix Gang?"));
                    menu_options.add(&s("What do you know about the Imcando dwarves?"));
                    let choice_options: Array<Str> = Array::<Str>::new(menu_options.size());
                    let option: i32 = Functions::multi_4(player, npc, false, &menu_options.to_array_in(&choice_options)).await;
                    if option == 0 {
                        self.shield_arrav_dialogue(player, npc).await;
                    } else if option == 1 {
                        Functions::say_3(player, npc, &arr!([s("What do you know about the Imcando Dwarves?")])).await;
                        self.knights_sword_dialogue(player, npc).await;
                    }
                }
                return;
            }
            Functions::say_3(player, npc, &arr!([s("Hello")])).await;
            Functions::npcsay(player, npc, &arr!([s("Hello stranger")])).await;
            let options: List<Str> = List::<Str>::new();
            if player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) == 0 {
                options.add(&s("I'm in search of a quest"));
            }
            options.add(&s("Do you have anything to trade?"));
            options.add(&s("What do you do?"));
            if player.get_quest_stage(ServerConstantsQuests::THE_KNIGHTS_SWORD) == 1 {
                options.add(&s("What do you know about the Imcando dwarves?"));
            }
            let final_options: Array<Str> = Array::<Str>::new(options.size());
            let option: i32 = Functions::multi_4(player, npc, false, &options.to_array_in(&final_options)).await;
            if option == 3 {
                if player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) == 0 && player.get_quest_stage(ServerConstantsQuests::THE_KNIGHTS_SWORD) == 1 {
                    Functions::say_3(player, npc, &arr!([s("What do you know about the Imcando Dwarves?")])).await;
                    self.knights_sword_dialogue(player, npc).await;
                }
            } else if option == 2 {
                if player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) == 0 {
                    Functions::say_3(player, npc, &arr!([s("What do you do?")])).await;
                    Functions::npcsay(player, npc, &arr!([s("I'm the palace librarian")])).await;
                    Functions::say_3(player, npc, &arr!([s("Ah that's why you're in the library then")])).await;
                    Functions::npcsay(player, npc, &arr!([s("Yes"), s("Though I might be in here even if I didn't work here"), s("I like reading")])).await;
                } else if player.get_quest_stage(ServerConstantsQuests::THE_KNIGHTS_SWORD) == 1 {
                    Functions::say_3(player, npc, &arr!([s("What do you know about the Imcando Dwarves?")])).await;
                    self.knights_sword_dialogue(player, npc).await;
                }
            } else if option == 1 {
                if player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) == 0 {
                    Functions::say_3(player, npc, &arr!([s("Do you have anything to trade?")])).await;
                    Functions::npcsay(player, npc, &arr!([s("No, sorry. I'm not the trading type")])).await;
                    Functions::say_3(player, npc, &arr!([s("ah well")])).await;
                } else {
                    Functions::say_3(player, npc, &arr!([s("What do you do?")])).await;
                    Functions::npcsay(player, npc, &arr!([s("I'm the palace librarian")])).await;
                    Functions::say_3(player, npc, &arr!([s("Ah that's why you're in the library then")])).await;
                    Functions::npcsay(player, npc, &arr!([s("Yes"), s("Though I might be in here even if I didn't work here"), s("I like reading")])).await;
                }
            } else if option == 0 {
                if player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) == 0 {
                    Functions::say_3(player, npc, &arr!([s("I'm in search of a quest")])).await;
                    self.shield_of_arrav_start_dialogue(player, npc).await;
                } else {
                    Functions::say_3(player, npc, &arr!([s("Do you have anything to trade?")])).await;
                    Functions::npcsay(player, npc, &arr!([s("No, sorry. I'm not the trading type")])).await;
                    Functions::say_3(player, npc, &arr!([s("ah well")])).await;
                }
            }
        })
    }
    pub fn superchisel_quest_dialogue<'a>(player: &'a Player, npc: &'a Npc, state: i32) -> Later<'a, ()> {
        Box::pin(async move {
            match state {
                2 => {
                    Functions::say_3(player, npc, &arr!([cat!("Hey Reldo, it's me, ", player.get_username(), ","), s("the one talking to you through the superchisel earlier.")])).await;
                    Functions::npcsay(player, npc, &arr!([s("Right, the superchisel!"), s("I'm definitely excited to examine that artifact"), s("Could I please see it?")])).await;
                    let choice: i32 = Functions::multi_3(player, npc, &arr!([s("I think I'd rather hold onto it for now"), s("Sure, that's why I'm here")])).await;
                    if choice == 0 {
                        Functions::say_3(player, npc, &arr!([s("I really just, feel the need to keep twiddling it...")])).await;
                        Functions::npcsay(player, npc, &arr!([s("Bizarre. It seems to have an entrancing effect"), s("on those who come in contact with it...")])).await;
                        Functions::delay_1(1).await;
                        Functions::npcsay(player, npc, &arr!([s("I hope you'll reconsider. I need it for my research.")])).await;
                    } else if choice == 1 {
                        Functions::npcsay(player, npc, &arr!([s("Excellent!")])).await;
                        if !(player.get_carried_items().remove(&Item::new(ItemId::SUPERCHISEL.id())) > -1) {
                            Functions::npcsay(player, npc, &arr!([s("Erm. Actually do you not have it?")])).await;
                            Functions::say_3(player, npc, &arr!([s("Uhhm... I'll try to find it again... one minute"), s("I'm sure it can't have gone far")])).await;
                            Functions::npcsay(player, npc, &arr!([s("That would be really irresponsible to have lost it.")])).await;
                            Functions::say_3(player, npc, &arr!([s("No, I'm sure it's somewhere...")])).await;
                            return;
                        }
                        Functions::npcsay(player, npc, &arr!([s("Hmmm...")])).await;
                        Functions::delay_1(2).await;
                        Functions::npcsay(player, npc, &arr!([s("This is a real mystery."), s("and... I really feel the need to..."), s("twiddle it"), s("for some reason...")])).await;
                        Functions::delay_1(2).await;
                        Functions::npcsay(player, npc, &arr!([s("Please give me some time to research this.")])).await;
                        player.get_cache().set(&s("superchiselquest"), 3);
                    }
                }
                3 => {
                    Functions::say_3(player, npc, &arr!([s("Did you find anything out yet?")])).await;
                    Functions::mes(&arr!([s("Reldo is busy twiddling the superchisel")]));
                    player.get_cache().set(&s("superchiselquest"), 4);
                }
                4 => {
                    Functions::say_3(player, npc, &arr!([s("Reldo?")])).await;
                    Functions::npcsay(player, npc, &arr!([cat!("Ah, ", player.get_username(), ","), s("I've made some discoveries regarding the superchisel.")])).await;
                    Functions::say_3(player, npc, &arr!([s("Great!")])).await;
                    Functions::npcsay(player, npc, &arr!([s("It seems to date back to the First Age"), s("Around the time that mankind was first learning"), s("how to make jewelry out of gold.")])).await;
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, npc, &arr!([s("It's enchanted with some kind of Reality bending magicks"), s("Which when combined with the Body Essence of Man")])).await;
                    Functions::delay().await;
                    Functions::npcsay(player, npc, &arr!([s("through a \"twiddling\" action,"), s("lets the user access powers that until now"), s("I did not know were possible.")])).await;
                    let mut powerchoice: i32 = -2;
                    while powerchoice != -1 && powerchoice != 2 {
                        powerchoice = Functions::multi_3(player, npc, &arr!([s("What kind of powers?"), s("Reality bending magicks?"), s("Errr, wow!!! So can I have it back then?")])).await;
                        match powerchoice {
                            0 => {
                                Functions::npcsay(player, npc, &arr!([s("Well, truthfully,"), s("I'm not entirely sure.")])).await;
                                Functions::mes(&arr!([s("Reldo looks sheepish")]));
                                Functions::delay_1(4).await;
                                Functions::npcsay(player, npc, &arr!([s("It seems that many of the powers I tried"), s("whispered back a kind of,"), s("ominous message in my ear"), cat!("\"", Functions::config().f().bad_syntax_prefix.get()), s("@whi@Only administrators can use this command@yel@\"")])).await;
                                Functions::delay_1(2).await;
                                Functions::npcsay(player, npc, &arr!([s("Which, I'm not exactly sure what that means"), s("Or how to become an \"administrator\""), s("But from some of the thoughts"), s("panging in my head as I twiddled"), s("I felt that in the right hands,"), s("That of an \"administrator\",")])).await;
                                Functions::delay_1(2).await;
                                Functions::npcsay(player, npc, &arr!([s("This could be a truly terrifying object of power.")])).await;
                            }
                            1 => {
                                Functions::npcsay(player, npc, &arr!([s("Yes, Reality bending."), s("In one of my many chats with Traiborn the wizard"), s("We were discussing old mythology from the First Age"), s("And the topic of \"Reality-runes\" arose."), s("I believe this object bears the signature of that type of power.")])).await;
                                Functions::delay_1(3).await;
                                Functions::npcsay(player, npc, &arr!([s("Until now, I had not been aware of any surviving evidence"), s("that Reality bending magicks ever really existed."), s("It has only been observed in historical accounts, myths.")])).await;
                            }
                            2 => {
                                Functions::mes(&arr!([s("Reldo hesitates a moment")]));
                                Functions::delay_1(4).await;
                                Functions::npcsay(player, npc, &arr!([s("Yes, I suppose it is yours."), s("Please take good care of this artifact.")])).await;
                                if player.has_elevated_priveledges() {
                                    Functions::give(player, ItemId::SUPERCHISEL.id(), 1);
                                }
                                Functions::say_3(player, npc, &arr!([s("And about that census information...?")])).await;
                                Functions::npcsay(player, npc, &arr!([s("Yes, about that."), s("This is to be kept strictly between you and me")])).await;
                                Functions::say_3(player, npc, &arr!([s("Naturally.")])).await;
                                Functions::npcsay(player, npc, &arr!([s("For the past several decades now,"), s("the King has ordered a census to be conducted"), s("of all citizens living in Varrock."), s("This is public knowledge."), s("However recently, he has also asked that I conduct a census"), s("in kingdoms outside of Varrock"), s("To keep tabs on our neighbours.")])).await;
                                Functions::delay().await;
                                Functions::say_3(player, npc, &arr!([s("That sounds like an awful lot of work")])).await;
                                Functions::npcsay(player, npc, &arr!([s("Yes. It has been monumental task for me"), s("Requiring a lot of time and effort"), s("But actually, thanks to you,"), s("and with some help from Traiborn,"), s("We've been able to reverse-engineer"), s("some of the Reality bending magicks"), s("behind the Super chisel.")])).await;
                                let youdidwhat: i32 = Functions::multi_3(player, npc, &arr!([s("You did what?!"), s("How does that help collect census information?")])).await;
                                if youdidwhat == 0 {
                                    Functions::npcsay(player, npc, &arr!([s("You'll have to forgive me for taking it to him without asking...!"), s("Traiborn is an odd one,"), s("but a very knowledgable and close friend of mine"), s("Who we at the Royal Palace trust completely.")])).await;
                                    Functions::delay_1(2).await;
                                    Functions::npcsay(player, npc, &arr!([s("Afterall, if he weren't trustworthy,"), s("would we really entrust him in the care of one of the keys"), s("to the chest containing the Legendary Silverlight?")])).await;
                                    Functions::say_3(player, npc, &arr!([s("Right, okay,"), s("I suppose that's fine then."), s("But how does reverse-engineering the superchisel"), s("help to collect census information?")])).await;
                                }
                                Functions::npcsay(player, npc, &arr!([s("As it turns out,"), s("though many of its powers seemed to be"), s("gated behind some mysterious"), s("\"administrator\" identity,"), s("There were many powers"), s("that were still accessible to us"), s("Including an @gre@::onlinelist@yel@ option"), s("Which lists the names of all players currently online."), s("This invisible method of census collection"), s("and immediate real-time results"), s("are an amazing power"), s("that should not fall into the wrong hands.")])).await;
                                Functions::delay_1(2).await;
                                Functions::npcsay(player, npc, &arr!([s("I was only going to be able provide"), s("what I've been able to collect slowly over years"), s("But now, if you do decide to contact me"), s("I'll pass along those real-time results"), s("at no inconvenience to you")])).await;
                                Functions::delay_1(2).await;
                                player.get_cache().set(&s("superchiselquest"), -1);
                                Functions::mes(&arr!([s("Well done.You have completed the superchisel quest")]));
                                player.message(&s("@gre@You haved gained 0 quest point!"));
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        })
    }
    pub fn knights_sword_dialogue<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, npc, &arr!([s("The Imcando Dwarves, you say?"), s("They were the world's most skilled smiths about a hundred years ago"), s("They used secret knowledge"), s("Which they passed down from generation to generation"), s("Unfortunatly about a century ago the once thriving race"), s("Was wiped out during the barbarian invasions of that time")])).await;
            Functions::say_3(player, npc, &arr!([s("So are there any Imcando left at all?")])).await;
            Functions::npcsay(player, npc, &arr!([s("A few of them survived"), s("But with the bulk of their population destroyed"), s("Their numbers have dwindled even further"), s("Last I knew there were a couple living in Asgarnia"), s("Near the cliffs on the Asgarnian southern peninsula"), s("They tend to keep to themselves"), s("They don't tend to tell people that they're the descendants of the Imcando"), s("Which is why people think that the tribe has died out totally"), s("you may have more luck talking to them if you bring them some red berry pie"), s("They really like red berry pie")])).await;
            player.update_quest_stage(ServerConstantsQuests::THE_KNIGHTS_SWORD, 2);
        })
    }
    pub fn shield_arrav_dialogue<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, npc, &arr!([s("OK I've read the book"), s("Do you know where I can find the Phoenix Gang")])).await;
            Functions::npcsay(player, npc, &arr!([s("No I don't"), s("I think I know someone who will though"), s("Talk to Baraek, the fur trader in the market place"), s("I've heard he has connections with the Phoenix Gang")])).await;
            Functions::say_3(player, npc, &arr!([s("Thanks, I'll try that")])).await;
            if player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) == 1 {
                player.update_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV, 2);
            }
        })
    }
    pub fn shield_of_arrav_start_dialogue<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, npc, &arr!([s("I don't think there's any here")])).await;
            Functions::delay().await;
            Functions::npcsay(player, npc, &arr!([s("Let me think actually"), s("If you look in a book"), s("called the shield of Arrav"), s("You'll find a quest in there"), s("I'm not sure where the book is mind you"), s("I'm sure it's somewhere in here")])).await;
            Functions::say_3(player, npc, &arr!([s("Thankyou")])).await;
            player.update_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV, 1);
        })
    }
}
