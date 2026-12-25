// Translated from com.openrsc.server.plugins.authentic.npcs.draynor.Aggie by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Aggie(AggieFields): Obj, "com.openrsc.server.plugins.authentic.npcs.draynor.Aggie" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| Aggie::of(this).on_talk_npc(player, npc);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| Aggie::of(this).block_talk_npc(player, npc);
    }
}

impl Aggie {
    pub const SKIN_PASTE: i32 = 0;
    pub const FROGS: i32 = 1;
    pub const MADWITCH: i32 = 2;
    pub const RED_DYE: i32 = 4;
    pub const DONT_HAVE: i32 = 5;
    pub const WITHOUT_DYE: i32 = 6;
    pub const YELLOW_DYE: i32 = 7;
    pub const BLUE_DYE: i32 = 8;
    pub const DYES: i32 = 9;
    pub const MAKEME: i32 = 10;
    pub const HAPPY: i32 = 11;
    pub const OGRE_EARS: i32 = 12;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Aggie::aggie_dialogue(player, npc, -1).await;
        })
    }
    pub fn aggie_dialogue<'a>(player: &'a Player, npc: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if c_id == -1 {
                RuneScript::npcsay(&arr!([s("What can I help you with?")])).await;
                if player.get_quest_stage(ServerConstantsQuests::PRINCE_ALI_RESCUE) == 2 {
                    let choice: i32 = RuneScript::multi(&arr!([s("Could you think of a way to make pink skin paste"), s("What could you make for me"), s("Cool, do you turn people into frogs?"), s("You mad old witch, you can't help me"), s("Can you make dyes for me please")])).await;
                    if choice == 0 {
                        Aggie::aggie_dialogue(player, npc, Aggie::SKIN_PASTE).await;
                    } else if choice == 1 {
                        Aggie::aggie_dialogue(player, npc, Aggie::MAKEME).await;
                    } else if choice == 2 {
                        Aggie::aggie_dialogue(player, npc, Aggie::FROGS).await;
                    } else if choice == 3 {
                        Aggie::aggie_dialogue(player, npc, Aggie::MADWITCH).await;
                    } else if choice == 4 {
                        Aggie::aggie_dialogue(player, npc, Aggie::DYES).await;
                    }
                } else {
                    let choice_other: i32 = RuneScript::multi(&arr!([s("What could you make for me"), s("Cool, do you turn people into frogs?"), s("You mad old witch, you can't help me"), s("Can you make dyes for me please")])).await;
                    if choice_other == 0 {
                        Aggie::aggie_dialogue(player, npc, Aggie::MAKEME).await;
                    } else if choice_other == 1 {
                        Aggie::aggie_dialogue(player, npc, Aggie::FROGS).await;
                    } else if choice_other == 2 {
                        Aggie::aggie_dialogue(player, npc, Aggie::MADWITCH).await;
                    } else if choice_other == 3 {
                        Aggie::aggie_dialogue(player, npc, Aggie::DYES).await;
                    }
                }
                return;
            }
            match c_id {
                Aggie::DYES => {
                    RuneScript::npcsay(&arr!([s("What sort of dye would you like? Red, yellow or Blue?")])).await;
                    let menu13: i32 = RuneScript::multi(&arr!([s("What do you need to make some red dye please"), s("What do you need to make some yellow dye please"), s("What do you need to make some blue dye please"), s("No thanks, I am happy the colour I am")])).await;
                    if menu13 == 0 {
                        Aggie::aggie_dialogue(player, npc, Aggie::RED_DYE).await;
                    } else if menu13 == 1 {
                        Aggie::aggie_dialogue(player, npc, Aggie::YELLOW_DYE).await;
                    } else if menu13 == 2 {
                        Aggie::aggie_dialogue(player, npc, Aggie::BLUE_DYE).await;
                    } else if menu13 == 3 {
                        Aggie::aggie_dialogue(player, npc, Aggie::HAPPY).await;
                    }
                }
                Aggie::SKIN_PASTE => {
                    if player.get_carried_items().has_catalog_id_2(ItemId::ASHES.id(), &Optional::of(&Some(false))) && (player.get_carried_items().has_catalog_id_2(ItemId::POT_OF_FLOUR.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::FLOUR.id(), &Optional::of(&Some(false)))) && (player.get_carried_items().has_catalog_id_2(ItemId::BUCKET_OF_WATER.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::JUG_OF_WATER.id(), &Optional::of(&Some(false)))) && player.get_carried_items().has_catalog_id_2(ItemId::REDBERRIES.id(), &Optional::of(&Some(false))) {
                        RuneScript::npcsay(&arr!([s("Yes I can, you have the ingredients for it already")])).await;
                        RuneScript::npcsay(&arr!([s("Would you like me to mix you some?")])).await;
                        let menu: i32 = RuneScript::multi_2(false, &arr!([s("Yes please, mix me some skin paste"), s("No thankyou, I don't need paste")])).await;
                        if menu == 0 {
                            RuneScript::say(&arr!([s("Yes please, mix me some skin paste")])).await;
                            RuneScript::npcsay(&arr!([s("That should be simple, hand the things to Aggie then")])).await;
                            RuneScript::mes(&arr!([s("You hand ash, flour, water and redberries to Aggie")]));
                            RuneScript::delay_1(3).await;
                            RuneScript::mes(&arr!([s("She tips it into a cauldron and mutters some words")]));
                            RuneScript::delay_1(3).await;
                            player.get_carried_items().remove(&Item::new(ItemId::ASHES.id()));
                            if player.get_carried_items().remove(&Item::new(ItemId::POT_OF_FLOUR.id())) == -1 {
                                player.get_carried_items().remove(&Item::new(ItemId::FLOUR.id()));
                            }
                            if player.get_carried_items().remove(&Item::new(ItemId::BUCKET_OF_WATER.id())) == -1 {
                                player.get_carried_items().remove(&Item::new(ItemId::JUG_OF_WATER.id()));
                            }
                            player.get_carried_items().remove(&Item::new(ItemId::REDBERRIES.id()));
                            RuneScript::npcsay(&arr!([s("Tourniquet, Fenderbaum, Tottenham, MonsterMunch, MarbleArch")])).await;
                            RuneScript::mes(&arr!([s("Aggie hands you the skin paste")]));
                            RuneScript::delay_1(3).await;
                            RuneScript::give(ItemId::PASTE.id(), 1);
                            RuneScript::npcsay(&arr!([s("There you go dearie, your skin potion"), s("That will make you look good at the Varrock dances")])).await;
                        } else if menu == 1 {
                            RuneScript::say(&arr!([s("No thank you, I don't need skin paste")])).await;
                            RuneScript::npcsay(&arr!([s("Okay dearie, thats always your choice")])).await;
                        }
                    } else {
                        RuneScript::npcsay(&arr!([s("Why, its one of my most popular potions"), s("The women here, they like to have smooth looking skin"), s("(and I must admit, some of the men buy it too)"), s("I can make it for you, just get me whats needed")])).await;
                        RuneScript::say(&arr!([s("What do you need to make it?")])).await;
                        RuneScript::npcsay(&arr!([s("Well deary, you need a base for the paste"), s("That's a mix of ash, flour and water"), s("Then you need red berries to colour it as you want"), s("bring me those four items and I will make you some")])).await;
                    }
                }
                Aggie::FROGS => {
                    RuneScript::npcsay(&arr!([s("Oh, not for years, but if you meet a talking chicken,"), s("You have probably met the professor in the Manor north of here"), s("A few years ago it was flying fish, that machine is a menace")])).await;
                }
                Aggie::MADWITCH => {
                    RuneScript::npcsay(&arr!([s("Oh, you like to call a witch names, do you?")])).await;
                    if RuneScript::ifheld(ItemId::COINS.id(), 20) {
                        RuneScript::mes(&arr!([s("Aggie waves her hands about, and you seem to be 20 coins poorer")]));
                        RuneScript::delay_1(3).await;
                        player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 20));
                        RuneScript::npcsay(&arr!([s("Thats a fine for insulting a witch, you should learn some respect")])).await;
                    } else if player.get_carried_items().has_catalog_id_2(ItemId::POT_OF_FLOUR.id(), &Optional::of(&Some(false))) {
                        RuneScript::mes(&arr!([s("Aggie waves her hands near you, and you seem to have lost some flour")]));
                        RuneScript::delay_1(3).await;
                        player.get_carried_items().remove(&Item::new(ItemId::POT_OF_FLOUR.id()));
                        RuneScript::npcsay(&arr!([s("Thankyou for your kind present of flour"), s("I am sure you never meant to insult me")])).await;
                    } else {
                        RuneScript::npcsay(&arr!([s("You should be careful about insulting a Witch"), s("You never know what shape you could wake up in")])).await;
                    }
                }
                Aggie::MAKEME => {
                    RuneScript::npcsay(&arr!([s("I mostly just make what I find pretty"), s("I sometimes make dye for the womens clothes, brighten the place up"), s("I can make red,yellow and blue dyes would u like some")])).await;
                    let mut menu2: i32 = 0;
                    if player.get_quest_stage(ServerConstantsQuests::PEELING_THE_ONION) == -1 {
                        menu2 = RuneScript::multi(&arr!([s("What do you need to make some red dye please"), s("What do you need to make some yellow dye please"), s("What do you need to make some blue dye please"), s("No thanks, I am happy the colour I am"), s("Could you make me some more yellowgreen clay actually?")])).await;
                    } else {
                        menu2 = RuneScript::multi(&arr!([s("What do you need to make some red dye please"), s("What do you need to make some yellow dye please"), s("What do you need to make some blue dye please"), s("No thanks, I am happy the colour I am")])).await;
                    }
                    if menu2 == 0 {
                        Aggie::aggie_dialogue(player, npc, Aggie::RED_DYE).await;
                    } else if menu2 == 1 {
                        Aggie::aggie_dialogue(player, npc, Aggie::YELLOW_DYE).await;
                    } else if menu2 == 2 {
                        Aggie::aggie_dialogue(player, npc, Aggie::BLUE_DYE).await;
                    } else if menu2 == 3 {
                        Aggie::aggie_dialogue(player, npc, Aggie::HAPPY).await;
                    } else if menu2 == 4 && player.get_quest_stage(ServerConstantsQuests::PEELING_THE_ONION) == -1 {
                        Aggie::aggie_dialogue(player, npc, Aggie::OGRE_EARS).await;
                    }
                }
                Aggie::YELLOW_DYE => {
                    RuneScript::npcsay(&arr!([s("Yellow is a strange colour to get, comes from onion skins"), s("I need 2 onions, and 5 coins to make yellow")])).await;
                    let menu4: i32 = RuneScript::multi_2(false, &arr!([s("Okay, make me some yellow dye please"), s("I don't think I have all the ingredients yet"), s("I can do without dye at that price")])).await;
                    if menu4 == 0 {
                        if !RuneScript::ifheld(ItemId::ONION.id(), 2) {
                            RuneScript::mes(&arr!([s("You don't have enough onions to make the yellow dye!")]));
                            RuneScript::delay_1(3).await;
                        } else if !RuneScript::ifheld(ItemId::COINS.id(), 5) {
                            RuneScript::mes(&arr!([s("You don't have enough coins to pay for the dye!")]));
                            RuneScript::delay_1(3).await;
                        } else {
                            RuneScript::say(&arr!([s("Okay, make me some yellow dye please")])).await;
                            RuneScript::mes(&arr!([s("You hand the onions and payment to Aggie")]));
                            RuneScript::delay_1(3).await;
                            for i in 0..2 {
                                player.get_carried_items().remove(&Item::new(ItemId::ONION.id()));
                            }
                            player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 5));
                            RuneScript::mes(&arr!([s("she takes a yellow bottle from nowhere and hands it to you")]));
                            RuneScript::delay_1(3).await;
                            RuneScript::give(ItemId::YELLOWDYE.id(), 1);
                        }
                    } else if menu4 == 1 {
                        RuneScript::say(&arr!([s("I don't think I have all the ingredients yet")])).await;
                        Aggie::aggie_dialogue(player, npc, Aggie::DONT_HAVE).await;
                    } else if menu4 == 2 {
                        RuneScript::say(&arr!([s("I can do without dye at that price")])).await;
                        Aggie::aggie_dialogue(player, npc, Aggie::WITHOUT_DYE).await;
                    }
                }
                Aggie::RED_DYE => {
                    RuneScript::npcsay(&arr!([s("3 lots of Red berries, and 5 coins, to you")])).await;
                    let menu3: i32 = RuneScript::multi_2(false, &arr!([s("Okay, make me some red dye please"), s("I don't think I have all the ingredients yet"), s("I can do without dye at that price")])).await;
                    if menu3 == 0 {
                        if !RuneScript::ifheld(ItemId::REDBERRIES.id(), 3) {
                            RuneScript::mes(&arr!([s("You don't have enough berries to make the red dye!")]));
                            RuneScript::delay_1(3).await;
                        } else if !RuneScript::ifheld(ItemId::COINS.id(), 5) {
                            RuneScript::mes(&arr!([s("You don't have enough coins to pay for the dye!")]));
                            RuneScript::delay_1(3).await;
                        } else {
                            RuneScript::say(&arr!([s("Okay, make me some red dye please")])).await;
                            RuneScript::mes(&arr!([s("You hand the berries and payment to Aggie")]));
                            RuneScript::delay_1(3).await;
                            for i in 0..3 {
                                player.get_carried_items().remove(&Item::new(ItemId::REDBERRIES.id()));
                            }
                            player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 5));
                            RuneScript::mes(&arr!([s("she takes a red bottle from nowhere and hands it to you")]));
                            RuneScript::delay_1(3).await;
                            RuneScript::give(ItemId::REDDYE.id(), 1);
                        }
                    } else if menu3 == 1 {
                        RuneScript::say(&arr!([s("I don't think I have all the ingredients yet")])).await;
                        Aggie::aggie_dialogue(player, npc, Aggie::DONT_HAVE).await;
                    } else if menu3 == 2 {
                        RuneScript::say(&arr!([s("I can do without dye at that price")])).await;
                        Aggie::aggie_dialogue(player, npc, Aggie::WITHOUT_DYE).await;
                    }
                }
                Aggie::BLUE_DYE => {
                    RuneScript::npcsay(&arr!([s("2 woad leaves, and 5 coins, to you")])).await;
                    let menu6: i32 = RuneScript::multi_2(false, &arr!([s("Okay, make me some blue dye please"), s("I don't think I have all the ingredients yet"), s("I can do without dye at that price")])).await;
                    if menu6 == 0 {
                        if !RuneScript::ifheld(ItemId::WOAD_LEAF.id(), 2) {
                            RuneScript::mes(&arr!([s("You don't have enough woad leaves to make the blue dye!")]));
                            RuneScript::delay_1(3).await;
                        } else if !RuneScript::ifheld(ItemId::COINS.id(), 5) {
                            RuneScript::mes(&arr!([s("You don't have enough coins to pay for the dye!")]));
                            RuneScript::delay_1(3).await;
                        } else {
                            RuneScript::say(&arr!([s("Okay, make me some blue dye please")])).await;
                            RuneScript::mes(&arr!([s("You hand the woad leaves and payment to Aggie")]));
                            RuneScript::delay_1(3).await;
                            for i in 0..2 {
                                player.get_carried_items().remove(&Item::new(ItemId::WOAD_LEAF.id()));
                            }
                            player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 5));
                            RuneScript::mes(&arr!([s("she takes a blue bottle from nowhere and hands it to you")]));
                            RuneScript::delay_1(3).await;
                            RuneScript::give(ItemId::BLUEDYE.id(), 1);
                        }
                    } else if menu6 == 1 {
                        RuneScript::say(&arr!([s("I don't think I have all the ingredients yet")])).await;
                        RuneScript::say(&arr!([s("Where on earth am I meant to find woad leaves?")])).await;
                        RuneScript::npcsay(&arr!([s("I'm not entirely sure"), s("I used to go and nab the stuff from the public gardens in Falador"), s("It hasn't been growing there recently though")])).await;
                    } else if menu6 == 2 {
                        RuneScript::say(&arr!([s("I can do without dye at that price")])).await;
                        Aggie::aggie_dialogue(player, npc, Aggie::WITHOUT_DYE).await;
                    }
                }
                Aggie::DONT_HAVE => {
                    RuneScript::npcsay(&arr!([s("You know what you need to get now, come back when you have them"), s("goodbye for now")])).await;
                }
                Aggie::WITHOUT_DYE => {
                    RuneScript::npcsay(&arr!([s("Thats your choice, but I would think you have killed for less"), s("I can see it in your eyes")])).await;
                }
                Aggie::HAPPY => {
                    RuneScript::npcsay(&arr!([s("You are easily pleased with yourself then"), s("when you need dyes, come to me")])).await;
                }
                Aggie::OGRE_EARS => {
                }
                _ => {}
            }
        })
    }
    pub fn mice_to_meet_you<'a>(&'a self, player: &'a Player, npc: &'a Npc, queststate: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if !RuneScript::ifheld(ItemId::EAK_THE_MOUSE.id(), 1) {
                RuneScript::mes(&arr!([s("Oh no! You seem to have lost Eak!")]));
                RuneScript::delay_1(3).await;
                RuneScript::mes(&arr!([s("Maybe you should go back to Hetty")]));
                RuneScript::delay_1(3).await;
                RuneScript::mes(&arr!([s("And see if she knows where to find them")]));
                return;
            }
            match queststate {
                MiceQuestStates::EAK_IS_IMMORTAL => {
                    if player.get_cache().has_key(&s("aggie_met_eak_earlier")) {
                        RuneScript::npcsay(&arr!([s("I don't know Death very well"), s("So you had ought to go see if there's anything you can find"), s("at their place to figure out why he's bumming around Varrock.")])).await;
                        RuneScript::mes(&arr!([s("@yel@Eak the Mouse: Okej then, thanks")]));
                    } else {
                        RuneScript::npcsay(&arr!([s("What can I help you with?")])).await;
                        RuneScript::mes(&arr!([s("Before you can open your mouth, Eak starts talking")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::mes(&arr!([s("@yel@Eak the Mouse: Hello!")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::mes(&arr!([s("@yel@Eak the Mouse: Betty told us to come to you for ideas on how to get Death")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::mes(&arr!([s("@yel@Eak the Mouse: to stop killing all the rats")]));
                        RuneScript::delay_1(3).await;
                        player.get_cache().store(&s("aggie_met_eak_earlier"), Some(true));
                        RuneScript::npcsay(&arr!([s("Oh, yes, I can see that you have indeed met Betty.")])).await;
                        RuneScript::npcsay(&arr!([s("And Hetty too it smells like.")])).await;
                        RuneScript::npcsay(&arr!([s("Well. I would love if you were able to help us get")])).await;
                        RuneScript::npcsay(&arr!([s("a good supply of Rat tails again.")])).await;
                        RuneScript::npcsay(&arr!([s("But I don't know Death very well."), s("So you had ought to go see if there's anything you can find"), s("at their place to figure out why he's bumming around Varrock.")])).await;
                        RuneScript::mes(&arr!([s("@yel@Eak the Mouse: Okej then, thanks")]));
                    }
                    return;
                }
                MiceQuestStates::EAK_HAS_COMPLETED_RECON => {
                    RuneScript::mes(&arr!([s("Surely, you're at least a little curious about what Eak has to say?")]));
                    return;
                }
                MiceQuestStates::EAK_HAS_TOLD_PLAYER_RECON_INFO => {
                    RuneScript::npcsay(&arr!([s("Hello, my precious"), s("How can I help you")])).await;
                    RuneScript::mes(&arr!([s("Before you can open your mouth, Eak starts talking")]));
                    RuneScript::delay_1(3).await;
                    RuneScript::mes(&arr!([s("@yel@Eak the Mouse: Betty said that we should come to you")]));
                    RuneScript::delay_1(3).await;
                    RuneScript::mes(&arr!([s("@yel@Eak the Mouse: once we gathered some information on Death")]));
                    RuneScript::delay_1(3).await;
                    if player.get_cache().has_key(&s("aggie_met_eak_earlier")) {
                        RuneScript::npcsay(&arr!([s("Yes indeed, my cute little friend"), s("Tell me what you found")])).await;
                    } else {
                        RuneScript::npcsay(&arr!([s("Oh, yes, I can see that you have indeed met Betty.")])).await;
                        RuneScript::npcsay(&arr!([s("And Hetty too it smells like")])).await;
                        RuneScript::npcsay(&arr!([s("Well. I would love if you were able to help us get")])).await;
                        RuneScript::npcsay(&arr!([s("a good supply of Rat tails again.")])).await;
                        RuneScript::npcsay(&arr!([s("So then, my cute little friend,"), s("Tell me what you found")])).await;
                    }
                    RuneScript::mes(&arr!([s("Eak tells Aggie about the pumpkins and the bills")]));
                    RuneScript::delay_1(3).await;
                    RuneScript::npcsay(&arr!([s("I see"), s("Well, it sounds to me like Death has hit a rough spot in life."), s("He used to live in a great mansion with his parents"), s("But it seems like he's had to downsize"), s("So he moved to the Varrock slums"), s("And for whatever reason, started killing all the rodents")])).await;
                    RuneScript::mes(&arr!([s("Aggie thinks hard for a few moments")]));
                    RuneScript::delay_1(3).await;
                    RuneScript::npcsay(&arr!([s("There were a lot of pumpkins you say, Eak?")])).await;
                    RuneScript::mes(&arr!([s("@yel@Eak the Mouse: Yes, those seemed to be some of his only possessions")]));
                    RuneScript::delay_1(3).await;
                    RuneScript::npcsay(&arr!([s("I've got it! What if you convinced Death to start selling pumpkin pies"), s("That way he can make enough money to move out of the slums"), s("We should whip one up so that we can pitch the idea to him")])).await;
                    let option: i32 = RuneScript::multi(&arr!([s("Here it comes"), s("Alright, I'll go get the ingredients")])).await;
                    if option == -1 {
                        return;
                    } else if option == 0 {
                        RuneScript::npcsay(&arr!([s("Here what comes?")])).await;
                        RuneScript::say(&arr!([s("You're going to ask me to go and get the ingredients to make the pie")])).await;
                    }
                    RuneScript::npcsay(&arr!([s("Oh I don't need you to do that"), s("As luck would have it, I just got done making one")])).await;
                    RuneScript::mes(&arr!([s("Aggie hands you a pumpkin pie")]));
                    RuneScript::give(ItemId::PUMPKIN_PIE.id(), 1);
                    RuneScript::delay_1(3).await;
                    RuneScript::npcsay(&arr!([s("Take that on over to Death"), s("See if you can convince him to leave"), s("And don't eat it!")])).await;
                    RuneScript::setvar(&s("mice_to_meet_you"), MiceQuestStates::AGGIE_HAS_GIVEN_PIE);
                    RuneScript::setvar(&s("pumpkin_pies_given"), 1);
                    return;
                }
                MiceQuestStates::AGGIE_HAS_GIVEN_PIE => {
                    if RuneScript::ifheld(ItemId::PUMPKIN_PIE.id(), 1) {
                        RuneScript::npcsay(&arr!([s("Take that on over to Death now, my dear"), s("Don't doddle")])).await;
                    } else {
                        let pies_given: i32 = player.get_cache().get_int(&s("pumpkin_pies_given"));
                        if pies_given < 3 {
                            RuneScript::say(&arr!([s("I accidentally lost the pie")])).await;
                            RuneScript::npcsay(&arr!([s("Lost it?!"), s("You mean ate it, I'm sure!"), s("Here, take another one"), s("But don't lose it!"), s("Pumpkins don't grow on trees, you know")])).await;
                            RuneScript::give(ItemId::PUMPKIN_PIE.id(), 1);
                            RuneScript::setvar(&s("pumpkin_pies_given"), pies_given + 1);
                        } else if pies_given == 3 {
                            RuneScript::say(&arr!([s("I accidentally lost the pie")])).await;
                            RuneScript::npcsay(&arr!([s("Lost it?!"), s("Look, I'm not stupid."), s("I know what game you're playing."), s("The pies are great, but if you've lost this many of them"), s("I really feel like you're just taking advantage of me")])).await;
                            RuneScript::say(&arr!([s("No... I lost it...")])).await;
                            RuneScript::npcsay(&arr!([s("Look, this is your last one.")])).await;
                            RuneScript::npcsay(&arr!([s("DO NOT LOSE IT.")])).await;
                            RuneScript::give(ItemId::PUMPKIN_PIE.id(), 1);
                            RuneScript::setvar(&s("pumpkin_pies_given"), pies_given + 1);
                        } else {
                            RuneScript::say(&arr!([s("I accidentally lost the pie")])).await;
                            RuneScript::npcsay(&arr!([s("No more freebies.")])).await;
                            if player.get_carried_items().has_catalog_id(ItemId::EGG.id()) && player.get_carried_items().has_catalog_id(ItemId::MILK.id()) && player.get_carried_items().has_catalog_id(ItemId::PUMPKIN.id()) && player.get_carried_items().has_catalog_id(ItemId::PIE_SHELL.id()) {
                                RuneScript::say(&arr!([s("But I have the ingredients to make another...")])).await;
                                if player.get_carried_items().remove(&Item::new(ItemId::EGG.id())) > -1 && player.get_carried_items().remove(&Item::new(ItemId::MILK.id())) > -1 && player.get_carried_items().remove(&Item::new(ItemId::PUMPKIN.id())) > -1 && player.get_carried_items().remove(&Item::new(ItemId::PIE_SHELL.id())) > -1 {
                                    RuneScript::mes(&arr!([s("Aggie waves her hands about, and all the ingredients merge together")]));
                                    RuneScript::delay_1(3).await;
                                    RuneScript::give(ItemId::PUMPKIN_PIE.id(), 1);
                                    RuneScript::npcsay(&arr!([s("Get out of my sight.")])).await;
                                    RuneScript::npcsay(&arr!([s("You're lucky you're not a frog right now.")])).await;
                                    RuneScript::setvar(&s("pumpkin_pies_given"), pies_given + 1);
                                }
                            } else if player.get_carried_items().has_catalog_id_2(ItemId::POT_OF_FLOUR.id(), &Optional::of(&Some(false))) {
                                RuneScript::mes(&arr!([s("Aggie waves her hands near you, and you seem to have lost some flour")]));
                                RuneScript::delay_1(3).await;
                                player.get_carried_items().remove(&Item::new(ItemId::POT_OF_FLOUR.id()));
                                RuneScript::npcsay(&arr!([s("Thankyou for your kind present of flour"), s("I am sure you never meant to insult me")])).await;
                            } else {
                                RuneScript::npcsay(&arr!([s("I told you not to lose another one")])).await;
                                RuneScript::npcsay(&arr!([s("And you did.")])).await;
                                RuneScript::mes(&arr!([s("Aggie seems to think a moment")]));
                                RuneScript::delay_1(3).await;
                                RuneScript::npcsay(&arr!([s("If you bring me a Pumpkin, a pieshell, an egg, and a bucket of Milk"), s("I can maybe work something out.")])).await;
                            }
                        }
                    }
                }
                _ => {}
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, npc: &Npc) -> bool {
        return npc.get_id() == NpcId::AGGIE.id();
    }
}
