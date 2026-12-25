// Translated from com.openrsc.server.plugins.authentic.npcs.tutorial.WildernessGuide by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WildernessGuide(WildernessGuideFields): Obj, "com.openrsc.server.plugins.authentic.npcs.tutorial.WildernessGuide" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| WildernessGuide::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| WildernessGuide::of(this).block_talk_npc(player, n);
    }
}

impl WildernessGuide {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Hi are you someone who likes to fight other players?"), s("Granted it has big risks"), s("but it can be very rewarding too")])).await;
            let menu: i32 = Functions::multi_3(player, n, &arr!([s("Yes I'm up for a bit of a fight"), s("I'd prefer to avoid that")])).await;
            if menu == 0 {
                Functions::npcsay(player, n, &arr!([s("Then the wilderness is the place for you"), s("That is the area of the game where you can attack other players"), s("Be careful though"), s("Other players can be a lot more dangerous than monsters"), s("they will be much more persistant in chasing after you"), s("Especially when they hunt in groups")])).await;
                self.options_dialogue(player, n).await;
            } else if menu == 1 {
                Functions::npcsay(player, n, &arr!([s("Then don't stray into the wilderness"), s("That is the area of the game where you can attack other players")])).await;
                self.options_dialogue(player, n).await;
            }
        })
    }
    pub fn options_dialogue_where<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([s("Where is this wilderness?")])).await;
            Functions::npcsay(player, n, &arr!([s("Once you get into the main playing area head north"), s("then you will eventually reach the wilderness"), s("The deeper you venture into the wilderness"), s("The greater the level range of players who can attack you"), s("So if you go in really deep"), s("Players much stronger than you can attack you")])).await;
        })
    }
    pub fn options_dialogue_die<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([s("What happens when I die?")])).await;
            Functions::npcsay(player, n, &arr!([s("normally when you die"), s("you will lose all of the items in your inventory"), s("Except the three most valuable"), s("You never keep stackable items like coins and runes"), s("which is why it is a good idea to leave things in the bank"), s("However if you attack another player"), s("You get a skull above your head for twenty minutes"), s("If you die with a skull above your head you lose your entire inventory")])).await;
        })
    }
    pub fn options_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Where is this wilderness?"), s("What happens when I die?")])).await;
            if menu == 0 {
                self.options_dialogue_where(player, n).await;
                self.options_dialogue_die(player, n).await;
            } else if menu == 1 {
                self.options_dialogue_die(player, n).await;
                self.options_dialogue_where(player, n).await;
            }
            if menu != -1 {
                Functions::npcsay(player, n, &arr!([s("Now proceed through the next door")])).await;
                if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) < 70 {
                    player.get_cache().set(&s("tutorial"), 70);
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::WILDERNESS_GUIDE.id();
    }
}
