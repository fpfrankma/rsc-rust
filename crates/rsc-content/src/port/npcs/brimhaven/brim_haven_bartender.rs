// Translated from com.openrsc.server.plugins.authentic.npcs.brimhaven.BrimHavenBartender by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BrimHavenBartender(BrimHavenBartenderFields): Obj, "com.openrsc.server.plugins.authentic.npcs.brimhaven.BrimHavenBartender" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| BrimHavenBartender::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| BrimHavenBartender::of(this).on_talk_npc(player, n);
    }
}

impl BrimHavenBartender {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::BARTENDER_BRIMHAVEN.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Yohoho me hearty what would you like to drink?")])).await;
            let mut options: Array<Str> = null();
            if player.get_cache().has_key(&s("barcrawl")) && !player.get_cache().has_key(&s("barfour")) && player.get_carried_items().has_catalog_id_2(ItemId::BARCRAWL_CARD.id(), &Optional::of(&Some(false))) {
                options = arr!([s("Nothing thankyou"), s("A pint of Grog please"), s("A bottle of rum please"), s("I'm doing Alfred Grimhand's barcrawl")]);
            } else {
                options = arr!([s("Nothing thankyou"), s("A pint of Grog please"), s("A bottle of rum please")]);
            }
            let first_menu: i32 = Functions::multi_3(player, n, &options).await;
            if first_menu == 0 {
            } else if first_menu == 1 {
                Functions::npcsay(player, n, &arr!([s("One grog coming right up"), s("That'll be 3 gold")])).await;
                if Functions::ifheld_3(player, ItemId::COINS.id(), 3) {
                    player.message(&s("You buy a pint of Grog"));
                    player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 3));
                    Functions::give(player, ItemId::GROG.id(), 1);
                } else {
                    Functions::say_3(player, n, &arr!([s("Oh dear. I don't seem to have enough money")])).await;
                }
            } else if first_menu == 2 {
                Functions::npcsay(player, n, &arr!([s("That'll be 27 gold")])).await;
                if Functions::ifheld_3(player, ItemId::COINS.id(), 27) {
                    player.message(&s("You buy a bottle of rum"));
                    player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 27));
                    Functions::give(player, ItemId::KARAMJA_RUM.id(), 1);
                } else {
                    Functions::say_3(player, n, &arr!([s("Oh dear. I don't seem to have enough money")])).await;
                }
            } else if first_menu == 3 {
                Functions::npcsay(player, n, &arr!([s("Haha time to be breaking out the old supergrog"), s("That'll be 15 coins please")])).await;
                if Functions::ifheld_3(player, ItemId::COINS.id(), 15) {
                    player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 15));
                    Functions::mes(&arr!([s("The bartender serves you a glass of strange thick dark liquid")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("You wince and drink it")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("You stagger backwards")]));
                    Functions::delay_1(3).await;
                    self.drink_ale(player);
                    Functions::mes(&arr!([s("You think you see 2 bartenders signing 2 barcrawl cards")]));
                    Functions::delay_1(3).await;
                    player.get_cache().store(&s("barfour"), Some(true));
                } else {
                    Functions::say_3(player, n, &arr!([s("Sorry I don't have 15 coins")])).await;
                }
            }
        })
    }
    pub fn drink_ale(&self, player: &Player) {
        let skill_i_ds: Array<i32> = arr!([Skill::ATTACK().get().id().unwrap(), Skill::DEFENSE().get().id().unwrap(), Skill::PRAYER().get().id().unwrap(), Skill::COOKING().get().id().unwrap(), Skill::HERBLAW().get().id().unwrap()]);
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
        reduction = if max_stat < 20 { 5 } else { if max_stat < 40 { 6 } else { if max_stat < 70 { 7 } else { 8 } } };
        current_stat = player.get_skills().get_level(skill_id);
        if current_stat <= 8 {
            player.get_skills().set_level(skill_id, i32::max(current_stat - reduction, 0));
        } else {
            player.get_skills().set_level(skill_id, current_stat - reduction);
        }
    }
}
