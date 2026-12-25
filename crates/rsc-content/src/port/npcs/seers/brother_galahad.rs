// Translated from com.openrsc.server.plugins.authentic.npcs.seers.BrotherGalahad by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BrotherGalahad(BrotherGalahadFields): Obj, "com.openrsc.server.plugins.authentic.npcs.seers.BrotherGalahad" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| BrotherGalahad::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| BrotherGalahad::of(this).block_talk_npc(player, n);
    }
}

impl BrotherGalahad {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_quest_stage(ServerConstantsQuests::THE_HOLY_GRAIL) == -1 {
                Functions::npcsay(player, n, &arr!([s("would you like a cup of tea?"), s("I'll just put the kettle on")])).await;
                player.message(&s("Brother galahad hangs a kettle over the fire"));
                Functions::say_3(player, n, &arr!([s("I returned the holy grail to camelot")])).await;
                Functions::npcsay(player, n, &arr!([s("I'm impressed"), s("That's something I was never able to do"), s("Half a moment your cup of tea is ready")])).await;
                player.message(&s("Sir Galahad gives you a cup of tea"));
                Functions::give(player, ItemId::CUP_OF_TEA.id(), 1);
                return;
            }
            Functions::npcsay(player, n, &arr!([s("Welcome to my home"), s("Its rare for me to have guests"), s("would you like a cup of tea?"), s("I'll just put the kettle on")])).await;
            player.message(&s("Brother galahad hangs a kettle over the fire"));
            let mut menu_ops: Array<Str> = arr!([s("Are you any relation to Sir Galahad?"), s("do you get lonely here on your own?")]);
            if player.get_quest_stage(ServerConstantsQuests::THE_HOLY_GRAIL) >= 3 && !player.get_carried_items().has_catalog_id_2(ItemId::HOLY_TABLE_NAPKIN.id(), &Optional::<Option<bool>>::empty()) {
                menu_ops = arr!([s("Are you any relation to Sir Galahad?"), s("I'm on a quest to find the holy grail"), s("do you get lonely here on your own?"), s("I seek an item from the realm of the fisher king")]);
            } else if player.get_quest_stage(ServerConstantsQuests::THE_HOLY_GRAIL) >= 2 {
                menu_ops = arr!([s("Are you any relation to Sir Galahad?"), s("I'm on a quest to find the holy grail"), s("do you get lonely here on your own?")]);
            }
            let menu: i32 = Functions::multi_4(player, n, false, &menu_ops).await;
            if menu == 0 {
                Functions::say_3(player, n, &arr!([s("Are you any relation to Sir Galahad")])).await;
                Functions::npcsay(player, n, &arr!([s("I am Sir Galahad"), s("Though I've given up being a knight for now"), s("I am now live as a solitary monk"), s("I prefer to be known as brother rather than sir now"), s("Half a moment your cup of tea is ready")])).await;
                player.message(&s("Sir Galahad give you a cup of tea"));
                Functions::give(player, ItemId::CUP_OF_TEA.id(), 1);
            } else if menu == 1 && menu_ops.len() > 2 {
                Functions::say_3(player, n, &arr!([s("I'm on a quest to find the holy grail")])).await;
                Functions::npcsay(player, n, &arr!([s("Ah the grail yes"), s("that did fill be with wonder"), s("Oh, that I could have stayed forever"), s("The spear, the food, the people")])).await;
                let sub_menu: i32 = Functions::multi_4(player, n, false, &arr!([s("So how can I find it?"), s("What are you talking about?"), s("Why did you leave"), s("why didn't you bring the grail with you?")])).await;
                if sub_menu == 0 {
                    Functions::say_3(player, n, &arr!([s("So how can I find it?")])).await;
                    self.find_it(player, n).await;
                } else if sub_menu == 1 {
                    Functions::say_3(player, n, &arr!([s("What are you talking about?")])).await;
                    self.talking_about(player, n).await;
                } else if sub_menu == 2 {
                    Functions::say_3(player, n, &arr!([s("Why did you leave?")])).await;
                    self.leave(player, n).await;
                } else if sub_menu == 3 {
                    Functions::say_3(player, n, &arr!([s("Why didn't you bring the grail with you?")])).await;
                    self.didnt_bring(player, n).await;
                }
            } else if menu == 2 || menu == 1 && menu_ops.len() == 2 {
                Functions::say_3(player, n, &arr!([s("Do you get lonely out here on your own?")])).await;
                Functions::npcsay(player, n, &arr!([s("Sometimes I do yes"), s("Still not many people to share my solidarity with"), s("Most the religious men around here are worshippers od Saradomin"), s("Half a moment your cup of tea is ready")])).await;
                player.message(&s("Sir Galahad give you a cup of tea"));
                Functions::give(player, ItemId::CUP_OF_TEA.id(), 1);
            } else if menu == 3 {
                Functions::say_3(player, n, &arr!([s("I seek an item from the realm of the fisher king")])).await;
                Functions::npcsay(player, n, &arr!([s("when i left there"), s("I took this small cloth from the table as a keepsake")])).await;
                Functions::say_3(player, n, &arr!([s("I don't suppose I could borrow that?"), s("it could come in useful on my quest")])).await;
                player.message(&s("Galahad reluctantly passes you a small cloth"));
                Functions::give(player, ItemId::HOLY_TABLE_NAPKIN.id(), 1);
            }
        })
    }
    pub fn find_it<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("I did not find it through looking"), s("though admidtedly I looked long and hard"), s("Eventually it found me")])).await;
            let m: i32 = Functions::multi_4(player, n, false, &arr!([s("What are you talking about?"), s("Why did you leave"), s("why didn't you bring the grail with you?"), s("Well I'd better be going then")])).await;
            if m == 0 {
                Functions::say_3(player, n, &arr!([s("What are you talking about?")])).await;
                self.talking_about(player, n).await;
            } else if m == 1 {
                Functions::say_3(player, n, &arr!([s("Why did you leave?")])).await;
                self.leave(player, n).await;
            } else if m == 2 {
                Functions::say_3(player, n, &arr!([s("Why didn't you bring the grail with you?")])).await;
                self.didnt_bring(player, n).await;
            } else if m == 3 {
                Functions::say_3(player, n, &arr!([s("well I'd better be going then")])).await;
                self.better_be_going(player, n).await;
            }
        })
    }
    pub fn leave<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("apparently the time is getting close"), s("When the world will need Arthur and his knights of the round table again"), s("And that includes me"), s("leaving was tough for me"), s("I took this small cloth from the table as a keepsake")])).await;
            if !player.get_carried_items().has_catalog_id_2(ItemId::HOLY_TABLE_NAPKIN.id(), &Optional::<Option<bool>>::empty()) && player.get_quest_stage(ServerConstantsQuests::THE_HOLY_GRAIL) >= 3 {
                Functions::say_3(player, n, &arr!([s("I don't suppose I could borrow that?"), s("it could come in useful on my quest")])).await;
                player.message(&s("Galahad reluctantly passes you a small cloth"));
                Functions::give(player, ItemId::HOLY_TABLE_NAPKIN.id(), 1);
            }
        })
    }
    pub fn didnt_bring<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("I'm not sure"), s("Because it seemed to be needed in the grail castle"), s("Half a moment your cup of tea is ready")])).await;
            player.message(&s("Sir Galahad give you a cup of tea"));
            Functions::give(player, ItemId::CUP_OF_TEA.id(), 1);
        })
    }
    pub fn talking_about<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("The grail castle"), s("It's hard to describe with words"), s("It mostly felt like a dream")])).await;
            let m: i32 = Functions::multi_4(player, n, false, &arr!([s("So how can I find it?"), s("Why did you leave?"), s("why didn't you bring the grail with you?"), s("Well I'd better be going then")])).await;
            if m == 0 {
                Functions::say_3(player, n, &arr!([s("So how can I find it?")])).await;
                self.find_it(player, n).await;
            } else if m == 1 {
                Functions::say_3(player, n, &arr!([s("Why did you leave?")])).await;
                self.leave(player, n).await;
            } else if m == 2 {
                Functions::say_3(player, n, &arr!([s("Why didn't you bring the grail with you?")])).await;
                self.didnt_bring(player, n).await;
            } else if m == 3 {
                Functions::say_3(player, n, &arr!([s("well I'd better be going then")])).await;
                self.better_be_going(player, n).await;
            }
        })
    }
    pub fn better_be_going<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Half a moment your cup of tea is ready")])).await;
            player.message(&s("Sir Galahad gives you a cup of tea"));
            Functions::give(player, ItemId::CUP_OF_TEA.id(), 1);
            Functions::npcsay(player, n, &arr!([s("If you do come across any particularily difficult obstacles on your quest"), s("Do not hesitate to ask my advice"), s("I know more about the realm of the grail than many"), s("I have a feeling you may need to come back and speak to me anyway")])).await;
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::BROTHER_GALAHAD.id();
    }
}
