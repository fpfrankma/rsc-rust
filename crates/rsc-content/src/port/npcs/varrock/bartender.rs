// Translated from com.openrsc.server.plugins.authentic.npcs.varrock.Bartender by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub VarrockBartender(VarrockBartenderFields): Obj, "com.openrsc.server.plugins.authentic.npcs.varrock.Bartender" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| VarrockBartender::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| VarrockBartender::of(this).on_talk_npc(player, n);
    }
}

impl VarrockBartender {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::BARTENDER_VARROCK.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("What can I do yer for?")])).await;
            let mut options: Array<Str> = Array::<Str>::new(0);
            if player.get_cache().has_key(&s("barcrawl")) && !player.get_cache().has_key(&s("bartwo")) && player.get_carried_items().has_catalog_id_2(ItemId::BARCRAWL_CARD.id(), &Optional::of(&Some(false))) {
                options = arr!([s("A glass of your finest ale please"), s("Can you recommend anywhere an adventurer might make his fortune?"), s("Do you know where I can get some good equipment?"), s("I'm doing Alfred Grimhand's barcrawl")]);
            } else {
                options = arr!([s("A glass of your finest ale please"), s("Can you recommend anywhere an adventurer might make his fortune?"), s("Do you know where I can get some good equipment?")]);
            }
            let mut reply: i32 = Functions::multi_3(player, n, &options).await;
            if reply == 0 {
                Functions::npcsay(player, n, &arr!([s("No problemo"), s("That'll be 2 coins")])).await;
                if Functions::ifheld_3(player, ItemId::COINS.id(), 2) {
                    player.message(&s("You buy a pint of beer"));
                    Functions::give(player, ItemId::BEER.id(), 1);
                    player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 2));
                } else {
                    Functions::say_3(player, n, &arr!([s("Oh dear. I don't seem to have enough money")])).await;
                }
            } else if reply == 1 {
                Functions::npcsay(player, n, &arr!([s("Ooh I don't know if I should be giving away information"), s("Makes the computer game too easy")])).await;
                reply = Functions::multi_4(player, n, false, &arr!([s("Oh ah well"), s("Computer game? What are you talking about?"), s("Just a small clue?")])).await;
                if reply == 0 {
                    Functions::say_3(player, n, &arr!([s("Oh ah well")])).await;
                } else if reply == 1 {
                    Functions::say_3(player, n, &arr!([s("Computer game?"), s("What are you talking about?")])).await;
                    Functions::npcsay(player, n, &arr!([s("This world around us.."), s("is all a computer game.."), s("called Runescape")])).await;
                    Functions::say_3(player, n, &arr!([s("Nope, still don't understand what you are talking about"), s("What's a computer?")])).await;
                    Functions::npcsay(player, n, &arr!([s("It's a sort of magic box thing,"), s("which can do all sorts of different things")])).await;
                    Functions::say_3(player, n, &arr!([s("I give up"), s("You're obviously completely mad!")])).await;
                } else if reply == 2 {
                    Functions::say_3(player, n, &arr!([s("Just a small clue?")])).await;
                    Functions::npcsay(player, n, &arr!([s("Go and talk to the bartender at the Jolly Boar Inn"), s("He doesn't seem to mind giving away clues")])).await;
                }
            } else if reply == 2 {
                Functions::npcsay(player, n, &arr!([s("Well, there's the sword shop across the road,"), s("or there's also all sorts of shops up around the market")])).await;
            } else if reply == 3 {
                Functions::npcsay(player, n, &arr!([s("Oh no not another of you guys"), s("These barbarian barcrawls cause too much damage to my bar"), s("You're going to have to pay 50 gold for the Uncle Humphrey's gutrot")])).await;
                if Functions::ifheld_3(player, ItemId::COINS.id(), 50) {
                    player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 50));
                    player.message(&s("You buy some gutrot"));
                    Functions::delay_1(2).await;
                    player.message(&s("You drink the gutrot"));
                    Functions::delay_1(2).await;
                    player.message(&s("your insides feel terrible"));
                    self.drink_ale(player);
                    player.damage(DataConversions::get_random().below(2) + 1);
                    Functions::delay_1(2).await;
                    player.message(&s("The bartender signs your card"));
                    player.get_cache().store(&s("bartwo"), Some(true));
                    Functions::say_3(player, n, &arr!([s("Blearrgh")])).await;
                } else {
                    Functions::say_3(player, n, &arr!([s("I don't have 50 coins")])).await;
                }
            }
        })
    }
    pub fn drink_ale(&self, player: &Player) {
        let skill_i_ds: Array<i32> = arr!([Skill::ATTACK().get().id().unwrap(), Skill::DEFENSE().get().id().unwrap(), Skill::STRENGTH().get().id().unwrap(), Skill::SMITHING().get().id().unwrap()]);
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
        reduction = if max_stat < 15 { 5 } else { if max_stat < 40 { 6 } else { if max_stat < 70 { 7 } else { if max_stat < 85 { 8 } else { 9 } } } };
        current_stat = player.get_skills().get_level(skill_id);
        if current_stat <= 9 {
            player.get_skills().set_level(skill_id, i32::max(current_stat - reduction, 0));
        } else {
            player.get_skills().set_level(skill_id, current_stat - reduction);
        }
    }
}
