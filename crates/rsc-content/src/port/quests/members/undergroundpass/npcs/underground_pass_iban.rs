// Translated from com.openrsc.server.plugins.authentic.quests.members.undergroundpass.npcs.UndergroundPassIban by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub UndergroundPassIban(UndergroundPassIbanFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.undergroundpass.npcs.UndergroundPassIban" [UseLocTrigger] {
    }
    methods {
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| UndergroundPassIban::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| UndergroundPassIban::of(this).on_use_loc(player, obj, item);
    }
}

impl UndergroundPassIban {
    #[allow(non_snake_case)]
    pub fn PIT_OF_THE_DAMNED() -> &'static Field<i32> {
        static_field!(i32 = 913)
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == UndergroundPassIban::PIT_OF_THE_DAMNED().get() && item.get_catalog_id() == ItemId::A_DOLL_OF_IBAN.id();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == UndergroundPassIban::PIT_OF_THE_DAMNED().get() {
                if Functions::at_quest_stages(player, ServerConstantsQuests::UNDERGROUND_PASS, &arr!([8, -1])) {
                    player.message(&s("iban is already dead"));
                    return;
                }
                let mut defeated: bool = false;
                if player.get_cache().has_key(&s("poison_on_doll")) && player.get_cache().has_key(&s("cons_on_doll")) && player.get_cache().has_key(&s("ash_on_doll")) && player.get_cache().has_key(&s("shadow_on_doll")) {
                    let iban: Npc = Functions::ifnearvisnpc(player, NpcId::IBAN.id(), 10);
                    if iban.is_null() {
                        player.message(&s("iban is still not here"));
                        return;
                    } else {
                        Functions::mes(&arr!([s("you throw the doll of iban into the pit")]));
                        Functions::delay_1(3).await;
                        player.get_carried_items().remove(&Item::new(ItemId::A_DOLL_OF_IBAN.id()));
                        defeated = true;
                        player.set_attribute(&s("iban_bubble_show"), &Object::from(true));
                        Functions::npcsay(player, &iban, &arr!([s("what's happening?, it's dark here...so dark"), s("im falling into the dark, what have you done?")])).await;
                        Functions::mes(&arr!([s("iban falls to his knees clutching his throat")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, &iban, &arr!([s("noooooooo!")])).await;
                        player.message(&s("iban slumps motionless to the floor"));
                        iban.remove();
                    }
                    if defeated {
                        Functions::mes(&arr!([s("a roar comes from the pit of the damned")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("the infamous iban has finally gone to rest")]));
                        Functions::delay_1(3).await;
                        player.message(&s("amongst ibans remains you find his staff.."));
                        Functions::mes(&arr!([s("...and some runes")]));
                        Functions::delay_1(3).await;
                        player.message(&s("suddenly around you rocks crash to the floor.."));
                        Functions::mes(&arr!([s("...as the ground begins to shake")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("the temple walls begin to collapse in")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("and you're thrown from the temple platform")]));
                        Functions::delay_1(3).await;
                        Functions::give(player, ItemId::STAFF_OF_IBAN.id(), 1);
                        Functions::give(player, ItemId::DEATH_RUNE.id(), 15);
                        Functions::give(player, ItemId::FIRE_RUNE.id(), 30);
                        player.teleport(687, 3485);
                        player.update_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS, 8);
                        player.get_cache().remove(&s("orb_of_light1"));
                        player.get_cache().remove(&s("orb_of_light2"));
                        player.get_cache().remove(&s("orb_of_light3"));
                        player.get_cache().remove(&s("orb_of_light4"));
                        if player.get_cache().has_key(&s("stalagmite")) {
                            player.get_cache().remove(&s("stalagmite"));
                        }
                        if player.get_cache().has_key(&s("crate_food")) {
                            player.get_cache().remove(&s("crate_food"));
                        }
                        if player.get_cache().has_key(&s("paladin_food")) {
                            player.get_cache().remove(&s("paladin_food"));
                        }
                        if player.get_cache().has_key(&s("brew_on_tomb")) {
                            player.get_cache().remove(&s("brew_on_tomb"));
                        }
                        player.get_cache().remove(&s("rope_wall_grill"));
                        player.get_cache().remove(&s("flames_of_zamorak1"));
                        player.get_cache().remove(&s("flames_of_zamorak2"));
                        player.get_cache().remove(&s("flames_of_zamorak3"));
                        player.get_cache().remove(&s("doll_of_iban"));
                        player.get_cache().remove(&s("kardia_cat"));
                        player.get_cache().remove(&s("poison_on_doll"));
                        player.get_cache().remove(&s("cons_on_doll"));
                        player.get_cache().remove(&s("ash_on_doll"));
                        player.get_cache().remove(&s("shadow_on_doll"));
                        player.get_cache().store(&s("advised_koftik"), Some(false));
                    }
                } else {
                    player.message(&s("the doll is still incomplete"));
                }
            }
        })
    }
}
