// Translated from com.openrsc.server.plugins.authentic.npcs.catherby.Chef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Chef(ChefFields): Obj, "com.openrsc.server.plugins.authentic.npcs.catherby.Chef" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Chef::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Chef::of(this).block_talk_npc(player, n);
    }
}

impl Chef {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            match player.get_quest_stage(ServerConstantsQuests::FAMILY_CREST) {
                -1 => {
                    if player.get_cache().has_key(&s("famcrest_gauntlets")) && player.get_cache().get_int(&s("famcrest_gauntlets")) != Gauntlets::STEEL.id() {
                        Functions::npcsay(player, n, &arr!([s("I hear you have bought the completed crest to my father"), s("Impressive work I must say")])).await;
                        return;
                    }
                    Functions::npcsay(player, n, &arr!([s("I hear you have brought the completed crest to my father"), s("Impressive work I must say")])).await;
                    if player.get_carried_items().has_catalog_id_2(ItemId::STEEL_GAUNTLETS.id(), &Optional::of(&Some(false))) && FamilyCrest::get_gauntlet_enchantment(player) == Gauntlets::STEEL.id() {
                        Functions::say_3(player, n, &arr!([s("My Father says you can improve these gauntlets for me")])).await;
                        Functions::npcsay(player, n, &arr!([s("Yes that is true"), s("I can change them to gauntlets of cooking"), s("Wearing them means you will burn your lobsters, swordish and shark less")])).await;
                        let menu: i32 = Functions::multi_3(player, n, &arr!([s("Yes please do that for me"), s("I'll see what your brothers have to offer first")])).await;
                        if menu == 0 {
                            Functions::mes(&arr!([s("Caleb holds the gauntlets and closes his eyes")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("Caleb concentrates")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("Caleb hands the gauntlets to you")]));
                            Functions::delay_1(3).await;
                            let mut item_to_remove: Item = player.get_carried_items().get_equipment().get(player.get_carried_items().get_equipment().search_equipment_for_item(ItemId::STEEL_GAUNTLETS.id()));
                            if item_to_remove.is_null() {
                                item_to_remove = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(ItemId::STEEL_GAUNTLETS.id(), &Optional::of(&Some(false))));
                            }
                            if item_to_remove.is_null() {
                                return;
                            }
                            player.get_carried_items().remove(&item_to_remove);
                            player.get_carried_items().get_inventory().add(&Item::new(ItemId::GAUNTLETS_OF_COOKING.id()));
                            player.get_cache().set(&s("famcrest_gauntlets"), Gauntlets::COOKING.id());
                        } else if menu == 1 {
                            Functions::npcsay(player, n, &arr!([s("Ok suit yourself")])).await;
                        }
                    }
                    return;
                }
                0 | 1 => {
                    Functions::npcsay(player, n, &arr!([s("Who are you? What are you after?")])).await;
                    let mut menu_ops: Array<Str> = arr!([s("Are you Caleb Fitzharmon?"), s("Nothing, I will be on my way"), s("I see you are a chef, will you cook me anything?")]);
                    if player.get_quest_stage(ServerConstantsQuests::FAMILY_CREST) == 0 {
                        menu_ops = arr!([s("Nothing, I will be on my way"), s("I see you are a chef, will you cook me anything?")]);
                        let choice: i32 = Functions::multi_4(player, n, false, &menu_ops).await;
                        if choice >= 0 {
                            self.initial_dialogue(player, n, choice + 1).await;
                        }
                    } else {
                        let choice: i32 = Functions::multi_4(player, n, false, &menu_ops).await;
                        self.initial_dialogue(player, n, choice).await;
                    }
                }
                2 => {
                    Functions::npcsay(player, n, &arr!([s("How is the fish collecting going?")])).await;
                    if !player.get_carried_items().has_catalog_id_2(ItemId::SWORDFISH.id(), &Optional::of(&Some(false))) || !player.get_carried_items().has_catalog_id_2(ItemId::BASS.id(), &Optional::of(&Some(false))) || !player.get_carried_items().has_catalog_id_2(ItemId::TUNA.id(), &Optional::of(&Some(false))) || !player.get_carried_items().has_catalog_id_2(ItemId::SALMON.id(), &Optional::of(&Some(false))) || !player.get_carried_items().has_catalog_id_2(ItemId::SHRIMP.id(), &Optional::of(&Some(false))) {
                        Functions::say_3(player, n, &arr!([s("I haven't got all the fish yet")])).await;
                        Functions::npcsay(player, n, &arr!([s("Remember I want cooked swordfish, bass, tuna, salmon and shrimp")])).await;
                    } else {
                        Functions::say_3(player, n, &arr!([s("Yes i have all of that now")])).await;
                        Functions::mes(&arr!([s("You give all of the fish to Caleb")]));
                        Functions::delay_1(3).await;
                        player.get_carried_items().remove(&Item::new(ItemId::SWORDFISH.id()));
                        player.get_carried_items().remove(&Item::new(ItemId::BASS.id()));
                        player.get_carried_items().remove(&Item::new(ItemId::TUNA.id()));
                        player.get_carried_items().remove(&Item::new(ItemId::SALMON.id()));
                        player.get_carried_items().remove(&Item::new(ItemId::SHRIMP.id()));
                        player.message(&s("Caleb gives you his piece of the crest"));
                        Functions::give(player, ItemId::CREST_FRAGMENT_ONE.id(), 1);
                        player.get_cache().store(&s("skipped_menu"), Some(true));
                        player.update_quest_stage(ServerConstantsQuests::FAMILY_CREST, 3);
                        let m: i32 = Functions::multi_3(player, n, &arr!([s("Err what happened to the rest of it?"), s("Thankyou very much")])).await;
                        if m == 0 {
                            Functions::npcsay(player, n, &arr!([s("Well we had a bit of a fight over it"), s("We all wanted to be the heir of our fathers lands"), s("we each ended up with a piece of the crest"), s("none of us wanted to give their piece of the crest up to any of the others"), s("And none of us wanted to face our father"), s("coming home without a complete crest")])).await;
                            Functions::say_3(player, n, &arr!([s("So do you know where I could find any of your brothers?")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well we haven't really kept in touch"), s("What with all falling out over the crest"), s("I did hear from my brother Avan about a year ago though"), s("He said he was a living in a town in the desert"), s("Ask around the desert and you may find him"), s("My brother has very expensive tastes"), s("He may not give up the crest easily")])).await;
                            player.get_cache().remove(&s("skipped_menu"));
                        }
                    }
                    return;
                }
                3 => {
                    if player.get_cache().has_key(&s("skipped_menu")) {
                        Functions::npcsay(player, n, &arr!([s("Hello again, I'm just putting the finishing touches to my salad")])).await;
                        let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Err what happened to the rest of the crest?"), s("Good luck with that then")])).await;
                        if menu == 0 {
                            Functions::say_3(player, n, &arr!([s("Err what happened to the rest of the crest?")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well we had a bit of a fight over it"), s("We all wanted to be the heir of our fathers lands"), s("we each ended up with a piece of the crest"), s("none of us wanted to give their piece of the crest up to any of the others"), s("And none of us wanted to face our father"), s("coming home without a complete crest")])).await;
                            Functions::say_3(player, n, &arr!([s("So do you know where I could find any of your brothers?")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well we haven't really kept in touch"), s("What with all falling out over the crest"), s("I did hear from my brother Avan about a year ago though"), s("He said he was a living in a town in the desert"), s("Ask around the desert and you may find him"), s("My brother has very expensive tastes"), s("He may not give up the crest easily")])).await;
                            player.get_cache().remove(&s("skipped_menu"));
                        } else if menu == 1 {
                            Functions::say_3(player, n, &arr!([s("Good look with that then")])).await;
                        }
                        return;
                    }
                    Functions::say_3(player, n, &arr!([s("Where did you say I could find Avan?")])).await;
                    Functions::npcsay(player, n, &arr!([s("He said he was a living in a town in the desert"), s("Ask around the desert and you may find him")])).await;
                    return;
                }
                4 | 5 | 6 | 7 | 8 => {
                    Functions::npcsay(player, n, &arr!([s("How are you doing getting the rest of the crest?")])).await;
                    if player.get_carried_items().has_catalog_id_2(ItemId::FAMILY_CREST.id(), &Optional::of(&Some(false))) {
                        Functions::say_3(player, n, &arr!([s("I have found it")])).await;
                        Functions::npcsay(player, n, &arr!([s("Well done, take it to my father")])).await;
                    } else if !player.get_carried_items().has_catalog_id_2(ItemId::CREST_FRAGMENT_ONE.id(), &Optional::of(&Some(false))) {
                        let menu: i32 = Functions::multi_3(player, n, &arr!([s("I am still working on it"), s("I have lost the piece you gave me")])).await;
                        if menu == 0 {
                            Functions::npcsay(player, n, &arr!([s("Well good luck in your quest")])).await;
                        } else if menu == 1 {
                            Functions::npcsay(player, n, &arr!([s("Ah well here is another one")])).await;
                            Functions::give(player, ItemId::CREST_FRAGMENT_ONE.id(), 1);
                        }
                    } else {
                        Functions::say_3(player, n, &arr!([s("I am still working on it")])).await;
                        Functions::npcsay(player, n, &arr!([s("Well good luck in your quest")])).await;
                    }
                    return;
                }
                _ => {}
            }
        })
    }
    pub fn initial_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, option: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let mut option = option;
            if option == 0 {
                Functions::say_3(player, n, &arr!([s("Are you Caleb Fitzharmon?")])).await;
                Functions::npcsay(player, n, &arr!([s("I am he, and who might you be?")])).await;
                Functions::say_3(player, n, &arr!([s("I have been sent by your father"), s("He wants me to retrieve the Fitzharmon family crest")])).await;
                Functions::npcsay(player, n, &arr!([s("Ah, yes hmm well I do have a bit of it yes")])).await;
                option = Functions::multi_3(player, n, &arr!([s("Err what happened to the rest of crest?"), s("So can I have your bit?")])).await;
                if option == 0 {
                    Functions::npcsay(player, n, &arr!([s("Well we had a bit of a fight over it"), s("We all wanted to be the heir of our fathers lands"), s("we each ended up with a piece of the crest"), s("none of us wanted to give their piece of the crest up to any of the others"), s("And none of us wanted to face our father"), s("coming home without a complete crest")])).await;
                    Functions::say_3(player, n, &arr!([s("So can I have your bit?")])).await;
                    self.have_your_bit(player, n).await;
                } else if option == 1 {
                    self.have_your_bit(player, n).await;
                }
            } else if option == 1 {
                Functions::say_3(player, n, &arr!([s("Nothing I will be on my way")])).await;
            } else if option == 2 {
                Functions::say_3(player, n, &arr!([s("I see you are a chef"), s("Will you cook me anything?")])).await;
                Functions::npcsay(player, n, &arr!([s("I would, but I am very busy"), s("Trying to prepare my special fish salad"), s("Which I hope will significantly increase my renown as a master chef")])).await;
            }
        })
    }
    pub fn have_your_bit<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Well I am the oldest son, by rights it is mine")])).await;
            Functions::say_3(player, n, &arr!([s("It's not a lot of use to you without the rest of it though")])).await;
            Functions::npcsay(player, n, &arr!([s("Well true"), s("So I'll tell you what I'll do"), s("I am struggling to complete my seafood salad"), s("I don't seem to be able to get hold of the ingredients I need"), s("Help me and I'll help you")])).await;
            Functions::say_3(player, n, &arr!([s("What are you missing exactly?")])).await;
            Functions::npcsay(player, n, &arr!([s("I need cooked swordfish,bass,tuna,salmon and shrimp")])).await;
            let menu: i32 = Functions::multi_3(player, n, &arr!([s("Ok I will get those"), s("Why don't you just give me the crest?")])).await;
            if menu == 0 {
                player.update_quest_stage(ServerConstantsQuests::FAMILY_CREST, 2);
            } else if menu == 1 {
                Functions::npcsay(player, n, &arr!([s("No I don't want to just give it away")])).await;
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::CHEF.id();
    }
}
