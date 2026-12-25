// Translated from com.openrsc.server.plugins.authentic.itemactions.InvUseOnItem by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub InvUseOnItem(InvUseOnItemFields): Obj, "com.openrsc.server.plugins.authentic.itemactions.InvUseOnItem" [UseInvTrigger] {
        cape_dye: Array<InvUseOnItemCapeDye>,
    }
    methods {
        USE_INV_TRIGGER_ON_USE_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()> = |this, player, inv_index, item1, item2| InvUseOnItem::of(this).on_use_inv(player, inv_index, item1, item2);
        USE_INV_TRIGGER_BLOCK_USE_INV: fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool = |this, player, inv_index, item1, item2| InvUseOnItem::of(this).block_use_inv(player, inv_index, item1, item2);
    }
}

impl InvUseOnItem {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().cape_dye.set(arr!([InvUseOnItemCapeDye::new(self, ItemId::BLACK_CAPE.id(), ItemId::REDDYE.id(), ItemId::RED_CAPE.id(), &s("You dye the black cape red")), InvUseOnItemCapeDye::new(self, ItemId::BLACK_CAPE.id(), ItemId::YELLOWDYE.id(), ItemId::YELLOW_CAPE.id(), &s("You dye the black cape yellow")), InvUseOnItemCapeDye::new(self, ItemId::BLACK_CAPE.id(), ItemId::BLUEDYE.id(), ItemId::BLUE_CAPE.id(), &s("You dye the black cape blue")), InvUseOnItemCapeDye::new(self, ItemId::BLACK_CAPE.id(), ItemId::ORANGEDYE.id(), ItemId::ORANGE_CAPE.id(), &s("You dye the black cape orange")), InvUseOnItemCapeDye::new(self, ItemId::BLACK_CAPE.id(), ItemId::GREENDYE.id(), ItemId::GREEN_CAPE.id(), &s("You dye the black cape green")), InvUseOnItemCapeDye::new(self, ItemId::BLACK_CAPE.id(), ItemId::PURPLEDYE.id(), ItemId::PURPLE_CAPE.id(), &s("You dye the black cape purple")), InvUseOnItemCapeDye::new(self, ItemId::RED_CAPE.id(), ItemId::YELLOWDYE.id(), ItemId::YELLOW_CAPE.id(), &s("You dye the red cape yellow")), InvUseOnItemCapeDye::new(self, ItemId::RED_CAPE.id(), ItemId::BLUEDYE.id(), ItemId::BLUE_CAPE.id(), &s("You dye the red cape blue")), InvUseOnItemCapeDye::new(self, ItemId::RED_CAPE.id(), ItemId::ORANGEDYE.id(), ItemId::ORANGE_CAPE.id(), &s("You dye the red cape orange")), InvUseOnItemCapeDye::new(self, ItemId::RED_CAPE.id(), ItemId::GREENDYE.id(), ItemId::GREEN_CAPE.id(), &s("You dye the red cape green")), InvUseOnItemCapeDye::new(self, ItemId::RED_CAPE.id(), ItemId::PURPLEDYE.id(), ItemId::PURPLE_CAPE.id(), &s("You dye the red cape purple")), InvUseOnItemCapeDye::new(self, ItemId::BLUE_CAPE.id(), ItemId::YELLOWDYE.id(), ItemId::YELLOW_CAPE.id(), &s("You dye the blue cape yellow")), InvUseOnItemCapeDye::new(self, ItemId::BLUE_CAPE.id(), ItemId::REDDYE.id(), ItemId::RED_CAPE.id(), &s("You dye the blue cape red")), InvUseOnItemCapeDye::new(self, ItemId::BLUE_CAPE.id(), ItemId::ORANGEDYE.id(), ItemId::ORANGE_CAPE.id(), &s("You dye the blue cape orange")), InvUseOnItemCapeDye::new(self, ItemId::BLUE_CAPE.id(), ItemId::GREENDYE.id(), ItemId::GREEN_CAPE.id(), &s("You dye the blue cape green")), InvUseOnItemCapeDye::new(self, ItemId::BLUE_CAPE.id(), ItemId::PURPLEDYE.id(), ItemId::PURPLE_CAPE.id(), &s("You dye the blue cape purple")), InvUseOnItemCapeDye::new(self, ItemId::YELLOW_CAPE.id(), ItemId::REDDYE.id(), ItemId::RED_CAPE.id(), &s("You dye the yellow cape red")), InvUseOnItemCapeDye::new(self, ItemId::YELLOW_CAPE.id(), ItemId::BLUEDYE.id(), ItemId::BLUE_CAPE.id(), &s("You dye the yellow cape blue")), InvUseOnItemCapeDye::new(self, ItemId::YELLOW_CAPE.id(), ItemId::ORANGEDYE.id(), ItemId::ORANGE_CAPE.id(), &s("You dye the yellow cape orange")), InvUseOnItemCapeDye::new(self, ItemId::YELLOW_CAPE.id(), ItemId::GREENDYE.id(), ItemId::GREEN_CAPE.id(), &s("You dye the yellow cape green")), InvUseOnItemCapeDye::new(self, ItemId::YELLOW_CAPE.id(), ItemId::PURPLEDYE.id(), ItemId::PURPLE_CAPE.id(), &s("You dye the yellow cape purple")), InvUseOnItemCapeDye::new(self, ItemId::GREEN_CAPE.id(), ItemId::REDDYE.id(), ItemId::RED_CAPE.id(), &s("You dye the green cape red")), InvUseOnItemCapeDye::new(self, ItemId::GREEN_CAPE.id(), ItemId::YELLOWDYE.id(), ItemId::YELLOW_CAPE.id(), &s("You dye the green cape yellow")), InvUseOnItemCapeDye::new(self, ItemId::GREEN_CAPE.id(), ItemId::BLUEDYE.id(), ItemId::BLUE_CAPE.id(), &s("You dye the green cape blue")), InvUseOnItemCapeDye::new(self, ItemId::GREEN_CAPE.id(), ItemId::ORANGEDYE.id(), ItemId::ORANGE_CAPE.id(), &s("You dye the green cape orange")), InvUseOnItemCapeDye::new(self, ItemId::GREEN_CAPE.id(), ItemId::PURPLEDYE.id(), ItemId::PURPLE_CAPE.id(), &s("You dye the green cape purple")), InvUseOnItemCapeDye::new(self, ItemId::ORANGE_CAPE.id(), ItemId::REDDYE.id(), ItemId::RED_CAPE.id(), &s("You dye the orange cape red")), InvUseOnItemCapeDye::new(self, ItemId::ORANGE_CAPE.id(), ItemId::YELLOWDYE.id(), ItemId::YELLOW_CAPE.id(), &s("You dye the orange cape yellow")), InvUseOnItemCapeDye::new(self, ItemId::ORANGE_CAPE.id(), ItemId::BLUEDYE.id(), ItemId::BLUE_CAPE.id(), &s("You dye the orange cape blue")), InvUseOnItemCapeDye::new(self, ItemId::ORANGE_CAPE.id(), ItemId::GREENDYE.id(), ItemId::GREEN_CAPE.id(), &s("You dye the orange cape green")), InvUseOnItemCapeDye::new(self, ItemId::ORANGE_CAPE.id(), ItemId::PURPLEDYE.id(), ItemId::PURPLE_CAPE.id(), &s("You dye the orange cape purple")), InvUseOnItemCapeDye::new(self, ItemId::PURPLE_CAPE.id(), ItemId::REDDYE.id(), ItemId::RED_CAPE.id(), &s("You dye the purple cape red")), InvUseOnItemCapeDye::new(self, ItemId::PURPLE_CAPE.id(), ItemId::YELLOWDYE.id(), ItemId::YELLOW_CAPE.id(), &s("You dye the purple cape yellow")), InvUseOnItemCapeDye::new(self, ItemId::PURPLE_CAPE.id(), ItemId::BLUEDYE.id(), ItemId::BLUE_CAPE.id(), &s("You dye the purple cape blue")), InvUseOnItemCapeDye::new(self, ItemId::PURPLE_CAPE.id(), ItemId::ORANGEDYE.id(), ItemId::ORANGE_CAPE.id(), &s("You dye the purple cape orange")), InvUseOnItemCapeDye::new(self, ItemId::PURPLE_CAPE.id(), ItemId::GREENDYE.id(), ItemId::GREEN_CAPE.id(), &s("You dye the purple cape green"))]));
    }
    pub fn on_use_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item1: &'a Item, item2: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item1.get_item_status().get_noted() || item2.get_item_status().get_noted() {
                return;
            }
            if Functions::compare_items_ids(item1, item2, ItemId::WOOL_WIG.id(), ItemId::YELLOWDYE.id()) {
                if player.get_carried_items().remove(&Item::new(ItemId::YELLOWDYE.id())) > -1 && player.get_carried_items().remove(&Item::new(ItemId::WOOL_WIG.id())) > -1 {
                    player.message(&s("You dye the wig blond"));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::BLONDE_WIG.id()));
                    return;
                }
            } else if Functions::compare_items_ids(item1, item2, ItemId::POT_OF_FLOUR.id(), ItemId::SWAMP_TAR.id()) {
                if player.get_carried_items().has_catalog_id_2(ItemId::POT_OF_FLOUR.id(), &Optional::of(&Some(false))) && player.get_carried_items().remove(&Item::new(ItemId::SWAMP_TAR.id())) > -1 {
                    player.get_carried_items().remove(&Item::new(ItemId::POT_OF_FLOUR.id()));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::POT.id()));
                    player.message(&s("you mix the flour with the swamp tar"));
                    player.message(&s("it mixes into a paste"));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::UNCOOKED_SWAMP_PASTE.id()));
                    return;
                }
            } else if Functions::compare_items_ids(item1, item2, ItemId::TINDERBOX.id(), ItemId::UNLIT_BLACK_CANDLE.id()) {
                if player.get_carried_items().remove(&Item::new(ItemId::UNLIT_BLACK_CANDLE.id())) > -1 {
                    player.message(&s("You light the candle"));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::LIT_BLACK_CANDLE.id()));
                    return;
                }
            } else if Functions::compare_items_ids(item1, item2, ItemId::TINDERBOX.id(), ItemId::UNLIT_CANDLE.id()) {
                if player.get_carried_items().remove(&Item::new(ItemId::UNLIT_CANDLE.id())) > -1 {
                    player.message(&s("You light the candle"));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::LIT_CANDLE.id()));
                    return;
                }
            } else if Functions::compare_items_ids(item1, item2, ItemId::BLAMISH_OIL.id(), ItemId::FISHING_ROD.id()) {
                if player.get_carried_items().remove(&Item::new(ItemId::BLAMISH_OIL.id())) > -1 && player.get_carried_items().remove(&Item::new(ItemId::FISHING_ROD.id())) > -1 {
                    player.message(&s("You rub the oil onto the fishing rod"));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::OILY_FISHING_ROD.id()));
                }
                return;
            } else if Functions::compare_items_ids(item1, item2, ItemId::BROKEN_GLASS.id(), ItemId::DAMP_STICKS.id()) {
                if player.get_carried_items().remove(&Item::new(ItemId::DAMP_STICKS.id())) > -1 {
                    player.message(&s("you hold the glass to the sun"));
                    player.message(&s("above the damp sticks"));
                    Functions::delay_1(2).await;
                    player.message(&s("the glass acts like a lens"));
                    player.message(&s("and drys the sticks out"));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::DRY_STICKS.id()));
                    return;
                }
            } else if Functions::compare_items_ids(item1, item2, ItemId::MILK.id(), ItemId::CHOCOLATE_DUST.id()) {
                if player.get_carried_items().remove(&Item::new(ItemId::MILK.id())) > -1 && player.get_carried_items().remove(&Item::new(ItemId::CHOCOLATE_DUST.id())) > -1 {
                    player.message(&s("You mix the chocolate into the bucket"));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::CHOCOLATY_MILK.id()));
                }
                return;
            } else if Functions::compare_items_ids(item1, item2, ItemId::CHOCOLATY_MILK.id(), ItemId::SNAPE_GRASS.id()) {
                if player.get_carried_items().remove(&Item::new(ItemId::CHOCOLATY_MILK.id())) > -1 && player.get_carried_items().remove(&Item::new(ItemId::SNAPE_GRASS.id())) > -1 {
                    player.message(&s("You mix the snape grass into the bucket"));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::HANGOVER_CURE.id()));
                }
                return;
            } else if Functions::compare_items_ids(item1, item2, ItemId::RAW_BEEF.id(), ItemId::BOWL_OF_WATER.id()) || Functions::compare_items_ids(item1, item2, ItemId::RAW_CHICKEN.id(), ItemId::BOWL_OF_WATER.id()) || Functions::compare_items_ids(item1, item2, ItemId::RAW_RAT_MEAT.id(), ItemId::BOWL_OF_WATER.id()) || Functions::compare_items_ids(item1, item2, ItemId::RAW_BEAR_MEAT.id(), ItemId::BOWL_OF_WATER.id()) {
                player.player_server_message(MessageType::QUEST, &s("you need to precook the meat"));
                return;
            } else if Functions::compare_items_ids(item1, item2, ItemId::REDDYE.id(), ItemId::YELLOWDYE.id()) {
                if player.get_carried_items().remove(&Item::new(ItemId::YELLOWDYE.id())) > -1 && player.get_carried_items().remove(&Item::new(ItemId::REDDYE.id())) > -1 {
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::ORANGEDYE.id()));
                    player.message(&s("You mix the two dyes and make an orange dye"));
                    return;
                }
            } else if Functions::compare_items_ids(item1, item2, ItemId::REDDYE.id(), ItemId::BLUEDYE.id()) {
                if player.get_carried_items().remove(&Item::new(ItemId::BLUEDYE.id())) > -1 && player.get_carried_items().remove(&Item::new(ItemId::REDDYE.id())) > -1 {
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::PURPLEDYE.id()));
                    player.message(&s("You mix the two dyes and make a purple dye"));
                    return;
                }
            } else if Functions::compare_items_ids(item1, item2, ItemId::YELLOWDYE.id(), ItemId::BLUEDYE.id()) {
                if player.get_carried_items().remove(&Item::new(ItemId::BLUEDYE.id())) > -1 && player.get_carried_items().remove(&Item::new(ItemId::YELLOWDYE.id())) > -1 {
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::GREENDYE.id()));
                    player.message(&s("You mix the two dyes and make a green dye"));
                    return;
                }
            } else if Functions::compare_items_ids(item1, item2, ItemId::GOBLIN_ARMOUR.id(), ItemId::ORANGEDYE.id()) {
                if player.get_carried_items().remove(&Item::new(ItemId::ORANGEDYE.id())) > -1 && player.get_carried_items().remove(&Item::new(ItemId::GOBLIN_ARMOUR.id())) > -1 {
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::ORANGE_GOBLIN_ARMOUR.id()));
                    player.message(&s("You dye the goblin armour Orange"));
                }
            } else if Functions::compare_items_ids(item1, item2, ItemId::GOBLIN_ARMOUR.id(), ItemId::BLUEDYE.id()) {
                if player.get_carried_items().remove(&Item::new(ItemId::BLUEDYE.id())) > -1 && player.get_carried_items().remove(&Item::new(ItemId::GOBLIN_ARMOUR.id())) > -1 {
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::BLUE_GOBLIN_ARMOUR.id()));
                    player.message(&s("You dye the goblin armour blue"));
                }
            } else if Functions::compare_items_ids(item1, item2, ItemId::RIGHT_HALF_DRAGON_SQUARE_SHIELD.id(), ItemId::LEFT_HALF_DRAGON_SQUARE_SHIELD.id()) {
                player.message(&s("You need an anvil and a hammer to repair the shield"));
            } else if Functions::compare_items_ids(item1, item2, ItemId::TOOTH_KEY_HALF.id(), ItemId::LOOP_KEY_HALF.id()) {
                if player.get_carried_items().remove(item1) > -1 && player.get_carried_items().remove(item2) > -1 {
                    player.message(&s("You join the two halves of the key together"));
                    player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::CRYSTAL_KEY.id(), 1));
                }
            } else if self.is_map_piece(item1) && self.is_map_piece(item2) {
                let pieces: Array<i32> = arr!([ItemId::MAP_PIECE_1.id(), ItemId::MAP_PIECE_2.id(), ItemId::MAP_PIECE_3.id()]);
                if player.get_carried_items().get_inventory().count_id(pieces.at(0)) < 1 || player.get_carried_items().get_inventory().count_id(pieces.at(1)) < 1 || player.get_carried_items().get_inventory().count_id(pieces.at(2)) < 1 {
                    player.message(&s("You still need one more piece of map"));
                } else if player.get_carried_items().remove_items(&arr!([Item::new(pieces.at(0)), Item::new(pieces.at(1)), Item::new(pieces.at(2))])) {
                    player.message(&s("You put all the pieces of map together"));
                    player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::MAP.id(), 1));
                }
            } else if self.is_crest_fragment(item1) && self.is_crest_fragment(item2) {
                let fragments: Array<i32> = arr!([ItemId::CREST_FRAGMENT_ONE.id(), ItemId::CREST_FRAGMENT_TWO.id(), ItemId::CREST_FRAGMENT_THREE.id()]);
                if player.get_carried_items().get_inventory().count_id(fragments.at(0)) < 1 || player.get_carried_items().get_inventory().count_id(fragments.at(1)) < 1 || player.get_carried_items().get_inventory().count_id(fragments.at(2)) < 1 {
                    player.message(&s("You still need one more piece of the crest"));
                } else if player.get_carried_items().remove_items(&arr!([Item::new(fragments.at(0)), Item::new(fragments.at(1)), Item::new(fragments.at(2))])) {
                    player.message(&s("You put all the pieces of the crest together"));
                    player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::FAMILY_CREST.id(), 1));
                }
            }
            for cd in self.f().cape_dye.get().each() {
                if Functions::compare_items_ids(item1, item2, cd.f().cape_id.get(), cd.f().dye_id.get()) {
                    player.get_carried_items().remove(&Item::new(cd.f().cape_id.get()));
                    player.get_carried_items().remove(&Item::new(cd.f().dye_id.get()));
                    player.message(&cd.f().message.get());
                    player.get_carried_items().get_inventory().add(&Item::new(cd.f().new_id.get()));
                    player.inc_exp(Skill::CRAFTING().get().id().unwrap(), 10, true);
                    return;
                }
            }
        })
    }
    pub fn is_map_piece(&self, item: &Item) -> bool {
        return item.get_catalog_id() == ItemId::MAP_PIECE_1.id() || item.get_catalog_id() == ItemId::MAP_PIECE_2.id() || item.get_catalog_id() == ItemId::MAP_PIECE_3.id();
    }
    pub fn is_crest_fragment(&self, item: &Item) -> bool {
        return item.get_catalog_id() == ItemId::CREST_FRAGMENT_ONE.id() || item.get_catalog_id() == ItemId::CREST_FRAGMENT_TWO.id() || item.get_catalog_id() == ItemId::CREST_FRAGMENT_THREE.id();
    }
    pub fn block_use_inv(&self, player: &Player, inv_index: Option<i32>, item1: &Item, item2: &Item) -> bool {
        if Functions::compare_items_ids(item1, item2, ItemId::REDDYE.id(), ItemId::YELLOWDYE.id()) {
            return player.get_world().can_yield(&Item::new(ItemId::ORANGEDYE.id()));
        } else if Functions::compare_items_ids(item1, item2, ItemId::REDDYE.id(), ItemId::BLUEDYE.id()) {
            return player.get_world().can_yield(&Item::new(ItemId::PURPLEDYE.id()));
        } else if Functions::compare_items_ids(item1, item2, ItemId::YELLOWDYE.id(), ItemId::BLUEDYE.id()) {
            return player.get_world().can_yield(&Item::new(ItemId::GREENDYE.id()));
        } else if Functions::compare_items_ids(item1, item2, ItemId::GOBLIN_ARMOUR.id(), ItemId::ORANGEDYE.id()) {
            return true;
        } else if Functions::compare_items_ids(item1, item2, ItemId::GOBLIN_ARMOUR.id(), ItemId::BLUEDYE.id()) {
            return true;
        } else if Functions::compare_items_ids(item1, item2, ItemId::POT_OF_FLOUR.id(), ItemId::SWAMP_TAR.id()) {
            return true;
        } else if Functions::compare_items_ids(item1, item2, ItemId::TINDERBOX.id(), ItemId::UNLIT_BLACK_CANDLE.id()) {
            return true;
        } else if Functions::compare_items_ids(item1, item2, ItemId::TINDERBOX.id(), ItemId::UNLIT_CANDLE.id()) {
            return true;
        } else if Functions::compare_items_ids(item1, item2, ItemId::BLAMISH_OIL.id(), ItemId::FISHING_ROD.id()) {
            return true;
        } else if Functions::compare_items_ids(item1, item2, ItemId::BROKEN_GLASS.id(), ItemId::DAMP_STICKS.id()) {
            return true;
        } else if Functions::compare_items_ids(item1, item2, ItemId::MILK.id(), ItemId::CHOCOLATE_DUST.id()) {
            return true;
        } else if Functions::compare_items_ids(item1, item2, ItemId::CHOCOLATY_MILK.id(), ItemId::SNAPE_GRASS.id()) {
            return true;
        } else if Functions::compare_items_ids(item1, item2, ItemId::RAW_BEEF.id(), ItemId::BOWL_OF_WATER.id()) || Functions::compare_items_ids(item1, item2, ItemId::RAW_CHICKEN.id(), ItemId::BOWL_OF_WATER.id()) || Functions::compare_items_ids(item1, item2, ItemId::RAW_RAT_MEAT.id(), ItemId::BOWL_OF_WATER.id()) || Functions::compare_items_ids(item1, item2, ItemId::RAW_BEAR_MEAT.id(), ItemId::BOWL_OF_WATER.id()) {
            return true;
        } else if Functions::compare_items_ids(item1, item2, ItemId::WOOL_WIG.id(), ItemId::YELLOWDYE.id()) {
            return true;
        } else if Functions::compare_items_ids(item1, item2, ItemId::TOOTH_KEY_HALF.id(), ItemId::LOOP_KEY_HALF.id()) {
            return true;
        } else if Functions::compare_items_ids(item1, item2, ItemId::MAP_PIECE_1.id(), ItemId::MAP_PIECE_2.id()) || Functions::compare_items_ids(item1, item2, ItemId::MAP_PIECE_1.id(), ItemId::MAP_PIECE_3.id()) || Functions::compare_items_ids(item1, item2, ItemId::MAP_PIECE_2.id(), ItemId::MAP_PIECE_3.id()) {
            return true;
        } else if Functions::compare_items_ids(item1, item2, ItemId::CREST_FRAGMENT_ONE.id(), ItemId::CREST_FRAGMENT_TWO.id()) || Functions::compare_items_ids(item1, item2, ItemId::CREST_FRAGMENT_ONE.id(), ItemId::CREST_FRAGMENT_THREE.id()) || Functions::compare_items_ids(item1, item2, ItemId::CREST_FRAGMENT_TWO.id(), ItemId::CREST_FRAGMENT_THREE.id()) {
            return true;
        } else if Functions::compare_items_ids(item1, item2, ItemId::RIGHT_HALF_DRAGON_SQUARE_SHIELD.id(), ItemId::LEFT_HALF_DRAGON_SQUARE_SHIELD.id()) {
            return true;
        }
        for cd in self.f().cape_dye.get().each() {
            if Functions::compare_items_ids(item1, item2, cd.f().cape_id.get(), cd.f().dye_id.get()) {
                return player.get_world().can_yield(&Item::new(cd.f().new_id.get()));
            }
        }
        return false;
    }
}

class! {
    pub InvUseOnItemCapeDye(InvUseOnItemCapeDyeFields): Obj, "com.openrsc.server.plugins.authentic.itemactions.InvUseOnItem$CapeDye" [] {
        cape_id: i32,
        dye_id: i32,
        new_id: i32,
        message: Str,
        outer: InvUseOnItem,
    }
    methods {
    }
}

impl InvUseOnItemCapeDye {
    pub fn new(outer: &InvUseOnItem, cape_id: i32, dye_id: i32, new_id: i32, message: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init(cape_id, dye_id, new_id, message);
        this
    }
    pub fn init(&self, cape_id: i32, dye_id: i32, new_id: i32, message: &Str) {
        self.f().cape_id.set(cape_id);
        self.f().dye_id.set(dye_id);
        self.f().new_id.set(new_id);
        self.f().message.set(message.clone());
    }
}
