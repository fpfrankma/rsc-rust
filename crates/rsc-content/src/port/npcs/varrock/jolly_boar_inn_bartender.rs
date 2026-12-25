// Translated from com.openrsc.server.plugins.authentic.npcs.varrock.JollyBoarInnBartender by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub JollyBoarInnBartender(JollyBoarInnBartenderFields): Obj, "com.openrsc.server.plugins.authentic.npcs.varrock.JollyBoarInnBartender" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| JollyBoarInnBartender::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| JollyBoarInnBartender::of(this).on_talk_npc(player, n);
    }
}

impl JollyBoarInnBartender {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::BARTENDER_OUTSIDE_VARROCK.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Yes please?")])).await;
            let mut options: Array<Str> = Array::<Str>::new(0);
            if player.get_cache().has_key(&s("barcrawl")) && !player.get_cache().has_key(&s("barone")) && player.get_carried_items().has_catalog_id_2(ItemId::BARCRAWL_CARD.id(), &Optional::of(&Some(false))) {
                options = arr!([s("I'll have a beer please"), s("Any hints where I can go adventuring?"), s("Heard any good gossip?"), s("I'm doing Alfred Grimhand's barcrawl")]);
            } else {
                options = arr!([s("I'll have a beer please"), s("Any hints where I can go adventuring?"), s("Heard any good gossip?")]);
            }
            let reply: i32 = Functions::multi_4(player, n, false, &options).await;
            if reply == 0 {
                Functions::say_3(player, n, &arr!([s("I'll have a pint of beer please")])).await;
                Functions::npcsay(player, n, &arr!([s("Ok, that'll be two coins")])).await;
                if Functions::ifheld_3(player, ItemId::COINS.id(), 2) {
                    player.message(&s("You buy a pint of beer"));
                    player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 2));
                    Functions::give(player, ItemId::BEER.id(), 1);
                } else {
                    Functions::say_3(player, n, &arr!([s("Oh dear. I don't seem to have enough money")])).await;
                }
            } else if reply == 1 {
                Functions::say_3(player, n, &arr!([s("Any hints on where I can go adventuring?")])).await;
                Functions::npcsay(player, n, &arr!([s("It's funny you should say that"), s("An adventurer passed through here, the other day,"), s("claiming to have found a dungeon full of treasure,"), s("guarded by vicious skeletal warriors"), s("He said he found the entrance in a ruined town"), s("deep in the woods to the west of here, behind the palace"), s("Now how much faith you put in that story is up to you,"), s("but it probably wouldn't do any harm to have a look")])).await;
                Functions::say_3(player, n, &arr!([s("Thanks"), s("I may try that at some point")])).await;
            } else if reply == 2 {
                Functions::say_3(player, n, &arr!([s("Heard any good gossip?")])).await;
                Functions::npcsay(player, n, &arr!([s("I'm not that well up on the gossip out here"), s("I've heard that the bartender in the Blue Moon Inn has gone a little crazy"), s("He keeps claiming he is part of something called a computer game"), s("What that means, I don't know"), s("That's probably old news by now though")])).await;
            } else if reply == 3 {
                Functions::say_3(player, n, &arr!([s("I'm doing Alfred Grimhand's barcrawl")])).await;
                Functions::npcsay(player, n, &arr!([s("Ah, there seems to be a fair few doing that one these days"), s("My supply of Olde Suspiciouse is starting to run low"), s("It'll cost you 10 coins")])).await;
                if Functions::ifheld_3(player, ItemId::COINS.id(), 10) {
                    player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 10));
                    Functions::mes(&arr!([s("You buy a pint of Olde Suspiciouse")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("You gulp it down")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Your head is spinning")]));
                    Functions::delay_1(3).await;
                    self.drink_ale(player);
                    Functions::mes(&arr!([s("The bartender signs your card")]));
                    Functions::delay_1(3).await;
                    player.get_cache().store(&s("barone"), Some(true));
                    Functions::say_3(player, n, &arr!([s("Thanksh very mush")])).await;
                } else {
                    Functions::say_3(player, n, &arr!([s("I don't have 10 coins right now")])).await;
                }
            }
        })
    }
    pub fn drink_ale(&self, player: &Player) {
        let skill_i_ds: Array<i32> = arr!([Skill::ATTACK().get().id().unwrap(), Skill::DEFENSE().get().id().unwrap(), Skill::MAGIC().get().id().unwrap(), Skill::CRAFTING().get().id().unwrap(), Skill::MINING().get().id().unwrap()]);
        {
            let mut i: i32 = 0;
            while i < skill_i_ds.len() {
                self.set_ale_effect(player, skill_i_ds.at(i));
                i += 1;
            }
        }
    }
    pub fn set_ale_effect(&self, player: &Player, skill_id: i32) {
        let mut reduction: i32 = 0;
        let mut current_stat: i32 = 0;
        let mut max_stat: i32 = 0;
        max_stat = player.get_skills().get_max_stat(skill_id);
        reduction = if max_stat < 15 { 5 } else { if max_stat < 40 { 6 } else { if max_stat < 75 { 7 } else { 8 } } };
        current_stat = player.get_skills().get_level(skill_id);
        if current_stat <= 8 {
            player.get_skills().set_level(skill_id, i32::max(current_stat - reduction, 0));
        } else {
            player.get_skills().set_level(skill_id, current_stat - reduction);
        }
    }
}
