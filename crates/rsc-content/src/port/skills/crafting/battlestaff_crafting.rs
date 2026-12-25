// Translated from com.openrsc.server.plugins.authentic.skills.crafting.BattlestaffCrafting by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BattlestaffCrafting(BattlestaffCraftingFields): Obj, "com.openrsc.server.plugins.authentic.skills.crafting.BattlestaffCrafting" [UseInvTrigger] {
    }
    methods {
        USE_INV_TRIGGER_ON_USE_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()> = |this, player, inv_index, item1, item2| BattlestaffCrafting::of(this).on_use_inv(player, inv_index, item1, item2);
        USE_INV_TRIGGER_BLOCK_USE_INV: fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool = |this, player, inv_index, item1, item2| BattlestaffCrafting::of(this).block_use_inv(player, inv_index, item1, item2);
    }
}

impl BattlestaffCrafting {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn can_craft(&self, item_one: &Item, item_two: &Item) -> bool {
        for c in BattlestaffCraftingBattlestaff::values().each() {
            if c.is_valid(item_one.get_catalog_id(), item_two.get_catalog_id()) {
                return true;
            }
        }
        return false;
    }
    pub fn on_use_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item1: &'a Item, item2: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let mut item1 = item1.clone();
            let mut item2 = item2.clone();
            let mut combine: BattlestaffCraftingBattlestaff = null();
            for c in BattlestaffCraftingBattlestaff::values().each() {
                if c.is_valid(item1.get_catalog_id(), item2.get_catalog_id()) {
                    combine = c;
                }
            }
            if player.get_skills().get_level(Skill::CRAFTING().get().id().unwrap()) < combine.f().required_level.get() {
                player.player_server_message(MessageType::QUEST, &cat!("You need a crafting level of ", combine.f().required_level.get(), " to make ", self.result_item_string(combine)));
                return;
            }
            item1 = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(combine.f().item_id.get(), &Optional::of(&Some(false))));
            item2 = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(combine.f().item_id_other.get(), &Optional::of(&Some(false))));
            if item1.is_null() || item2.is_null() {
                return;
            }
            player.get_carried_items().remove(&item1);
            player.get_carried_items().remove(&item2);
            Functions::delay().await;
            if combine.f().messages.get().len() > 1 {
                Functions::mes(&arr!([combine.f().messages.get().at(0)]));
                Functions::delay_1(3).await;
            } else {
                player.message(&combine.f().messages.get().at(0));
            }
            Functions::give(player, combine.f().result_item.get(), 1);
            player.inc_exp(Skill::CRAFTING().get().id().unwrap(), combine.f().experience.get(), true);
            if combine.f().messages.get().len() > 1 {
                player.message(&combine.f().messages.get().at(1));
            }
        })
    }
    pub fn block_use_inv(&self, player: &Player, inv_index: Option<i32>, item1: &Item, item2: &Item) -> bool {
        return self.can_craft(item1, item2);
    }
    pub fn result_item_string(&self, combined_item: BattlestaffCraftingBattlestaff) -> Str {
        let mut name: Str = null();
        match combined_item.checked() {
            BattlestaffCraftingBattlestaff::WATER_BATTLESTAFF => {
                name = s("a water battlestaff");
            }
            BattlestaffCraftingBattlestaff::EARTH_BATTLESTAFF => {
                name = s("a earth battlestaff");
            }
            BattlestaffCraftingBattlestaff::FIRE_BATTLESTAFF => {
                name = s("a fire battlestaff");
            }
            BattlestaffCraftingBattlestaff::AIR_BATTLESTAFF => {
                name = s("an air battlestaff");
            }
            _ => {
                name = s("this");
            }
        }
        return name.clone();
    }
}

java_enum! {
    pub BattlestaffCraftingBattlestaff(BattlestaffCraftingBattlestaffFields) "com.openrsc.server.plugins.authentic.skills.crafting.BattlestaffCrafting$Battlestaff" [] {
        item_id: i32,
        item_id_other: i32,
        result_item: i32,
        experience: i32,
        required_level: i32,
        messages: Array<Str>,
    }
    constants {
        WATER_BATTLESTAFF = 0 => |it| it.init(ItemId::BATTLESTAFF.id(), ItemId::WATER_ORB.id(), ItemId::BATTLESTAFF_OF_WATER.id(), 400, 54, &arr!([s("")]));
        EARTH_BATTLESTAFF = 1 => |it| it.init(ItemId::BATTLESTAFF.id(), ItemId::EARTH_ORB.id(), ItemId::BATTLESTAFF_OF_EARTH.id(), 450, 58, &arr!([s("")]));
        FIRE_BATTLESTAFF = 2 => |it| it.init(ItemId::BATTLESTAFF.id(), ItemId::FIRE_ORB.id(), ItemId::BATTLESTAFF_OF_FIRE.id(), 500, 62, &arr!([s("")]));
        AIR_BATTLESTAFF = 3 => |it| it.init(ItemId::BATTLESTAFF.id(), ItemId::AIR_ORB.id(), ItemId::BATTLESTAFF_OF_AIR.id(), 550, 66, &arr!([s("")]));
    }
}

impl BattlestaffCraftingBattlestaff {
    pub fn init(&self, item_one: i32, item_two: i32, result_item: i32, experience: i32, level: i32, messages: &Array<Str>) {
        self.f().item_id.set(item_one);
        self.f().item_id_other.set(item_two);
        self.f().result_item.set(result_item);
        self.f().experience.set(experience);
        self.f().required_level.set(level);
        self.f().messages.set(messages.clone());
    }
    pub fn is_valid(&self, i: i32, is: i32) -> bool {
        return self.f().item_id.get() == i && self.f().item_id_other.get() == is || self.f().item_id_other.get() == i && self.f().item_id.get() == is;
    }
}
