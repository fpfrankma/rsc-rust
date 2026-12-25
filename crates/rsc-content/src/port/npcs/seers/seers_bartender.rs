// Translated from com.openrsc.server.plugins.authentic.npcs.seers.SeersBartender by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SeersBartender(SeersBartenderFields): Obj, "com.openrsc.server.plugins.authentic.npcs.seers.SeersBartender" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| SeersBartender::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| SeersBartender::of(this).on_talk_npc(player, n);
    }
}

impl SeersBartender {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::BARTENDER_SEERS.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Good morning, what would you like?")])).await;
            let options: List<Str> = List::<Str>::new();
            options.add(&s("What do you have?"));
            options.add(&s("Beer please"));
            if player.get_cache().has_key(&s("barcrawl")) && !player.get_cache().has_key(&s("barfive")) && player.get_carried_items().has_catalog_id_2(ItemId::BARCRAWL_CARD.id(), &Optional::of(&Some(false))) {
                options.add(&s("I'm doing Alfred Grimhand's barcrawl"));
            }
            options.add(&s("I don't really want anything thanks"));
            let final_options: Array<Str> = Array::<Str>::new(options.size());
            let option: i32 = Functions::multi_3(player, n, &options.to_array_in(&final_options)).await;
            if option == 2 {
                if player.get_cache().has_key(&s("barcrawl")) && !player.get_cache().has_key(&s("barfive")) && player.get_carried_items().has_catalog_id_2(ItemId::BARCRAWL_CARD.id(), &Optional::of(&Some(false))) {
                    Functions::npcsay(player, n, &arr!([s("Oh you're a barbarian then"), s("Now which of these was the barrels contained the liverbane ale?"), s("That'll be 18 coins please")])).await;
                    if Functions::ifheld_3(player, ItemId::COINS.id(), 18) {
                        player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 18));
                        Functions::mes(&arr!([s("The bartender gives you a glass of liverbane ale")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You gulp it down")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("The room seems to be swaying")]));
                        Functions::delay_1(3).await;
                        self.drink_ale(player);
                        Functions::mes(&arr!([s("The bartender scrawls his signiture on your card")]));
                        Functions::delay_1(3).await;
                        player.get_cache().store(&s("barfive"), Some(true));
                    } else {
                        Functions::say_3(player, n, &arr!([s("Sorry I don't have 18 coins")])).await;
                    }
                }
            } else if option == 1 {
                self.beer_order_dialog(player, n).await;
            } else if option == 0 {
                self.bar_menu_dialog(player, n).await;
            }
        })
    }
    pub fn bar_menu_dialog<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Well we have beer"), s("Or if you want some food, we have our home made stew and meat pies")])).await;
            let option: i32 = Functions::multi_3(player, n, &arr!([s("Beer please"), s("I'll try the meat pie"), s("Could I have some stew please"), s("I don't really want anything thanks")])).await;
            if option == 0 {
                self.beer_order_dialog(player, n).await;
            } else if option == 1 {
                Functions::npcsay(player, n, &arr!([s("Ok, that'll be 16 gold")])).await;
                if Functions::ifheld_3(player, ItemId::COINS.id(), 16) {
                    player.message(&s("You buy a nice hot meat pie"));
                    Functions::give(player, ItemId::MEAT_PIE.id(), 1);
                    player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 16));
                } else {
                    Functions::say_3(player, n, &arr!([s("Oh dear. I don't seem to have enough money")])).await;
                }
            } else if option == 2 {
                Functions::npcsay(player, n, &arr!([s("A bowl of stew, that'll be 20 gold please")])).await;
                if Functions::ifheld_3(player, ItemId::COINS.id(), 20) {
                    player.message(&s("You buy a bowl of home made stew"));
                    Functions::give(player, ItemId::STEW.id(), 1);
                    player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 20));
                } else {
                    Functions::say_3(player, n, &arr!([s("Oh dear. I don't seem to have enough money")])).await;
                }
            }
        })
    }
    pub fn beer_order_dialog<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("one beer coming up"), s("Ok, that'll be two coins")])).await;
            if Functions::ifheld_3(player, ItemId::COINS.id(), 2) {
                player.message(&s("You buy a pint of beer"));
                Functions::give(player, ItemId::BEER.id(), 1);
                player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 2));
            } else {
                Functions::say_3(player, n, &arr!([s("Oh dear. I don't seem to have enough money")])).await;
            }
        })
    }
    pub fn drink_ale(&self, player: &Player) {
        let skill_i_ds: Array<i32> = arr!([Skill::ATTACK().get().id().unwrap(), Skill::DEFENSE().get().id().unwrap(), Skill::WOODCUTTING().get().id().unwrap(), Skill::FLETCHING().get().id().unwrap(), Skill::FIREMAKING().get().id().unwrap()]);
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
