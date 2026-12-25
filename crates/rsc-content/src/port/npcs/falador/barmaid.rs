// Translated from com.openrsc.server.plugins.authentic.npcs.falador.Barmaid by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Barmaid(BarmaidFields): Obj, "com.openrsc.server.plugins.authentic.npcs.falador.Barmaid" [TalkNpcTrigger] {
        not_enough_money: Str,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Barmaid::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Barmaid::of(this).on_talk_npc(player, n);
    }
}

impl Barmaid {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().not_enough_money.set(s("Oh dear. I don't seem to have enough money"));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::BARMAID.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_cache().has_key(&s("barcrawl")) && !player.get_cache().has_key(&s("barthree")) && player.get_carried_items().has_catalog_id_2(ItemId::BARCRAWL_CARD.id(), &Optional::of(&Some(false))) {
                let bar_crawl_opt: i32 = Functions::multi_4(player, n, false, &arr!([s("Hi what ales are you serving"), s("I'm doing Alfred Grimhand's barcrawl")])).await;
                if bar_crawl_opt == 0 {
                    self.normal_ales(player, n).await;
                } else if bar_crawl_opt == 1 {
                    Functions::say_3(player, n, &arr!([s("I'm doing Alfred Grimhand's barcrawl")])).await;
                    Functions::npcsay(player, n, &arr!([s("Hehe this'll be fun"), s("You'll be after our off the menu hand of death cocktail then"), s("Lots of expensive parts to the cocktail though"), s("So it will cost you 70 coins")])).await;
                    if Functions::ifheld_3(player, ItemId::COINS.id(), 70) {
                        Functions::mes(&arr!([s("You buy a hand of death cocktail")]));
                        Functions::delay_1(3).await;
                        player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 70));
                        Functions::mes(&arr!([s("You drink the cocktail")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You stumble around the room")]));
                        Functions::delay_1(3).await;
                        self.drink_ale(player);
                        player.damage(DataConversions::get_random().below(2) + 1);
                        Functions::mes(&arr!([s("The barmaid giggles")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("The barmaid signs your card")]));
                        Functions::delay_1(3).await;
                        player.get_cache().store(&s("barthree"), Some(true));
                    } else {
                        Functions::say_3(player, n, &arr!([s("I don't have that much money on me")])).await;
                    }
                }
            } else {
                self.normal_ales(player, n).await;
            }
        })
    }
    pub fn normal_ales<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([s("Hi, what ales are you serving?")])).await;
            Functions::npcsay(player, n, &arr!([s("Well you can either have a nice Asgarnian Ale or a Wizards Mind Bomb"), s("Or a Dwarven Stout")])).await;
            let options: Array<Str> = arr!([s("One Asgarnian Ale please"), s("I'll try the mind bomb"), s("Can I have a Dwarven Stout?"), s("I don't feel like any of those")]);
            let option: i32 = Functions::multi_3(player, n, &options).await;
            match option {
                0 => {
                    Functions::npcsay(player, n, &arr!([s("That'll be two gold")])).await;
                    if Functions::ifheld_3(player, ItemId::COINS.id(), 2) {
                        player.message(&s("You buy an Asgarnian Ale"));
                        player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 2));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::ASGARNIAN_ALE.id()));
                    } else {
                        Functions::say_3(player, n, &arr!([self.f().not_enough_money.get()])).await;
                    }
                }
                1 => {
                    Functions::npcsay(player, n, &arr!([s("That'll be two gold")])).await;
                    if Functions::ifheld_3(player, ItemId::COINS.id(), 2) {
                        player.message(&s("You buy a pint of Wizard's Mind Bomb"));
                        player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 2));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::WIZARDS_MIND_BOMB.id()));
                    } else {
                        Functions::say_3(player, n, &arr!([self.f().not_enough_money.get()])).await;
                    }
                }
                2 => {
                    Functions::npcsay(player, n, &arr!([s("That'll be three gold")])).await;
                    if Functions::ifheld_3(player, ItemId::COINS.id(), 3) {
                        player.message(&s("You buy a pint of Dwarven Stout"));
                        player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 3));
                        player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::DWARVEN_STOUT.id(), 1));
                    } else {
                        Functions::say_3(player, n, &arr!([self.f().not_enough_money.get()])).await;
                    }
                }
                3 => {
                }
                _ => {}
            }
        })
    }
    pub fn drink_ale(&self, player: &Player) {
        let skill_i_ds: Array<i32> = arr!([Skill::ATTACK().get().id().unwrap(), Skill::DEFENSE().get().id().unwrap(), Skill::RANGED().get().id().unwrap(), Skill::FISHING().get().id().unwrap()]);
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
        reduction = if max_stat < 15 { 5 } else { if max_stat < 45 { 6 } else { if max_stat < 75 { 7 } else { 8 } } };
        current_stat = player.get_skills().get_level(skill_id);
        if current_stat <= 8 {
            player.get_skills().set_level(skill_id, i32::max(current_stat - reduction, 0));
        } else {
            player.get_skills().set_level(skill_id, current_stat - reduction);
        }
    }
}
