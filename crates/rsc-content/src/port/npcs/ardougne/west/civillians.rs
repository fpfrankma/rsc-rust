// Translated from com.openrsc.server.plugins.authentic.npcs.ardougne.west.Civillians by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Civillians(CivilliansFields): Obj, "com.openrsc.server.plugins.authentic.npcs.ardougne.west.Civillians" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Civillians::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Civillians::of(this).block_talk_npc(player, n);
    }
}

impl Civillians {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let has_cat: bool = player.get_carried_items().has_catalog_id(ItemId::CAT.id());
            let has_kitten: bool = player.get_carried_items().has_catalog_id(ItemId::KITTEN.id());
            let has_kardias_cat: bool = player.get_carried_items().has_catalog_id(ItemId::KARDIA_CAT.id());
            let has_gertrudes_cat: bool = player.get_carried_items().has_catalog_id(ItemId::GERTRUDES_CAT.id());
            let has_fluffs_kittens: bool = player.get_carried_items().has_catalog_id(ItemId::KITTENS.id());
            let has_any_cat: bool = has_cat || has_kitten || has_kardias_cat || has_gertrudes_cat;
            match NpcId::get_by_id(Some(n.get_id())).checked() {
                NpcId::CIVILLIAN_APRON => {
                    Functions::say_3(player, n, &arr!([s("hi")])).await;
                    Functions::npcsay(player, n, &arr!([s("good day to you traveller")])).await;
                    Functions::say_3(player, n, &arr!([s("what are you up to?")])).await;
                    Functions::npcsay(player, n, &arr!([s("chasing mice as usual..."), s("...it's all i seem to do")])).await;
                    Functions::say_3(player, n, &arr!([s("you must waste alot of time")])).await;
                    Functions::npcsay(player, n, &arr!([s("yep, but what can you do?"), s("it's not like there's many cats around here")])).await;
                    if !has_any_cat {
                        Functions::say_3(player, n, &arr!([s("no you're right, you don't see many around")])).await;
                    } else {
                        if has_cat {
                            self.civilian_want_cat_dialogue(player, n).await;
                        } else if has_kitten {
                            self.civilian_show_kitten_dialogue(player, n).await;
                        } else if has_kardias_cat {
                            self.civilian_show_kardias_cat_dialogue(player, n, 1).await;
                        } else if has_gertrudes_cat {
                            self.civilian_show_gertrudes_cat_dialogue(player, n, 1).await;
                        } else {
                        }
                    }
                }
                NpcId::CIVILLIAN_ATTACKABLE => {
                    Functions::say_3(player, n, &arr!([s("hello there")])).await;
                    Functions::npcsay(player, n, &arr!([s("oh hello, i'm sorry, i'm a bit worn out")])).await;
                    Functions::say_3(player, n, &arr!([s("busy day?")])).await;
                    Functions::npcsay(player, n, &arr!([s("oh, it's those bleeding mice, they're everywhere"), s("what i really need is a cat, but they're hard to come by nowadays")])).await;
                    if !has_any_cat {
                        Functions::say_3(player, n, &arr!([s("no, you're right, you don't see many around")])).await;
                    } else {
                        if has_cat {
                            self.civilian_want_cat_dialogue(player, n).await;
                        } else if has_kitten {
                            self.civilian_show_kitten_dialogue(player, n).await;
                        } else if has_kardias_cat {
                            self.civilian_show_kardias_cat_dialogue(player, n, 0).await;
                        } else if has_gertrudes_cat {
                            self.civilian_show_gertrudes_cat_dialogue(player, n, 0).await;
                        } else {
                        }
                    }
                }
                NpcId::CIVILLIAN_PICKPOCKET => {
                    Functions::say_3(player, n, &arr!([s("hello")])).await;
                    Functions::npcsay(player, n, &arr!([s("i'm a bit busy to talk, sorry")])).await;
                    Functions::say_3(player, n, &arr!([s("what are you doing?")])).await;
                    Functions::npcsay(player, n, &arr!([s("i need to kill these blasted mice"), s("they're all over the place, i need a cat")])).await;
                    if !has_any_cat {
                        Functions::say_3(player, n, &arr!([s("no you're right, you don't see many around")])).await;
                    } else {
                        if has_cat {
                            self.civilian_want_cat_dialogue(player, n).await;
                        } else if has_kitten {
                            self.civilian_show_kitten_dialogue(player, n).await;
                        } else if has_kardias_cat {
                            self.civilian_show_kardias_cat_dialogue(player, n, 0).await;
                        } else if has_gertrudes_cat {
                            self.civilian_show_gertrudes_cat_dialogue(player, n, 0).await;
                        } else {
                        }
                    }
                }
                _ => {
                }
            }
        })
    }
    pub fn civilian_want_cat_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let menu: i32 = Functions::multi_3(player, n, &arr!([s("i have a cat that i could sell"), s("nope, they're not easy to get hold of")])).await;
            if menu == 0 {
                Functions::npcsay(player, n, &arr!([s("you don't say, can i see it")])).await;
                player.message(&s("you reveal the cat in your satchel"));
                Functions::npcsay(player, n, &arr!([s("hmmm, not bad, not bad at all"), s("looks like it's a lively one")])).await;
                Functions::say_3(player, n, &arr!([s("erm ...kind of!")])).await;
                Functions::npcsay(player, n, &arr!([s("i don't have much in the way of money..."), s("but i do have these...")])).await;
                player.message(&s("the peasent shows you a sack of death runes"));
                Functions::npcsay(player, n, &arr!([s("the dwarfs bring them from the mine for us"), s("tell you what, i'll give you 25 death runes for the cat")])).await;
                let sub_menu: i32 = Functions::multi_3(player, n, &arr!([s("nope, i'm not parting for that"), s("ok then, you've got a deal")])).await;
                if sub_menu == 0 {
                    Functions::npcsay(player, n, &arr!([s("well, i'm not giving you anymore")])).await;
                } else if sub_menu == 1 {
                    player.message(&s("you hand over the cat"));
                    if player.get_carried_items().remove(&Item::new(ItemId::CAT.id())) != -1 {
                        player.message(&s("you are given 25 death runes"));
                        Functions::give(player, ItemId::DEATH_RUNE.id(), 25);
                        Functions::npcsay(player, n, &arr!([s("great, thanks for that")])).await;
                        Functions::say_3(player, n, &arr!([s("that's ok, take care")])).await;
                    }
                }
            } else if menu == 1 {
            }
        })
    }
    pub fn civilian_show_kitten_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let menu: i32 = Functions::multi_3(player, n, &arr!([s("i have a kitten that i could sell"), s("nope, they're not easy to get hold of")])).await;
            if menu == 0 {
                Functions::npcsay(player, n, &arr!([s("really, lets have a look")])).await;
                player.message(&s("you reveal the kitten in your satchel"));
                Functions::npcsay(player, n, &arr!([s("hah, that little thing won't catch any mice"), s("i need a fully grown cat")])).await;
            } else if menu == 1 {
            }
        })
    }
    pub fn civilian_show_kardias_cat_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, path: i32) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([cat!("i have a cat..look", if path == 1 { s("!") } else { s("") })])).await;
            Functions::npcsay(player, n, &arr!([s("hmmm..doesn't look like it's seen daylight in years"), s("that's not going to catch any mice")])).await;
        })
    }
    pub fn civilian_show_gertrudes_cat_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, path: i32) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([cat!("i have a cat..look", if path == 1 { s("!") } else { s("") })])).await;
            Functions::npcsay(player, n, &arr!([s("hmmm..doesn't look like it belongs to you"), s("i cannot buy it")])).await;
        })
    }
    pub fn civilian_show_fluffs_kittens_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, path: i32) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([cat!("i have some kittens..look", if path == 1 { s("!") } else { s("") })])).await;
            Functions::npcsay(player, n, &arr!([s("hmmm..doesn't look like they are happy"), s("better return them where they were")])).await;
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return Functions::in_array_object_objects(&n.get_id().obj(), &arr!([NpcId::CIVILLIAN_APRON.id().obj(), NpcId::CIVILLIAN_ATTACKABLE.id().obj(), NpcId::CIVILLIAN_PICKPOCKET.id().obj()]));
    }
}
