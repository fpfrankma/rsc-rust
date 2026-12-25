// Translated from com.openrsc.server.plugins.authentic.minigames.gnomerestaurant.GnomeMixing by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GnomeMixing(GnomeMixingFields): Obj, "com.openrsc.server.plugins.authentic.minigames.gnomerestaurant.GnomeMixing" [UseInvTrigger] {
        gc: GnomeCooking,
    }
    methods {
        USE_INV_TRIGGER_BLOCK_USE_INV: fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool = |this, player, inv_index, item1, item2| GnomeMixing::of(this).block_use_inv(player, inv_index, item1, item2);
        USE_INV_TRIGGER_ON_USE_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()> = |this, player, inv_index, item1, item2| GnomeMixing::of(this).on_use_inv(player, inv_index, item1, item2);
    }
}

impl GnomeMixing {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().gc.set(GnomeCooking::new());
    }
    pub fn can_mix(&self, item_one: &Item, item_two: &Item) -> bool {
        for gm in GnomeMixingGnomeMix::values().each() {
            if gm.is_valid(item_one.get_catalog_id(), item_two.get_catalog_id()) {
                return true;
            }
        }
        return false;
    }
    pub fn block_use_inv(&self, player: &Player, inv_index: Option<i32>, item1: &Item, item2: &Item) -> bool {
        return self.can_mix(item1, item2);
    }
    pub fn on_use_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item1: &'a Item, item2: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let mut gm: GnomeMixingGnomeMix = null();
            for mix in GnomeMixingGnomeMix::values().each() {
                if mix.is_valid(item1.get_catalog_id(), item2.get_catalog_id()) {
                    gm = mix;
                }
            }
            if player.get_carried_items().has_catalog_id_2(gm.f().item_id_other.get(), &Optional::of(&Some(false))) {
                if gm.f().item_id_other.get() != ItemId::GNOME_SPICE.id() {
                    player.get_carried_items().remove(&Item::new(gm.f().item_id_other.get()));
                }
                self.f().gc.get().add_gnome_recipe_cache(player, gm.f().item_id.get(), gm.f().item_id_other.get());
                let mut recipe: Str = s("");
                if player.get_cache().has_key(&s("gnome_recipe")) {
                    recipe = player.get_cache().get_string(&s("gnome_recipe"));
                }
                if recipe.ends_with(&s("!")) {
                    player.get_carried_items().remove(&Item::new(gm.f().item_id.get()));
                    if self.f().gc.get().f().recipe_strings.get().at(self.f().gc.get().f().choc_crunchie.get()).equals(&recipe) {
                        Functions::give(player, ItemId::CHOC_CRUNCHIES.id(), 1);
                    } else if self.f().gc.get().f().recipe_strings.get().at(self.f().gc.get().f().worm_crunchie.get()).equals(&recipe) {
                        Functions::give(player, ItemId::WORM_CRUNCHIES.id(), 1);
                    } else if self.f().gc.get().f().recipe_strings.get().at(self.f().gc.get().f().toad_crunchie.get()).equals(&recipe) {
                        Functions::give(player, ItemId::TOAD_CRUNCHIES.id(), 1);
                    } else if self.f().gc.get().f().recipe_strings.get().at(self.f().gc.get().f().spicy_crunchie.get()).equals(&recipe) {
                        Functions::give(player, ItemId::SPICE_CRUNCHIES.id(), 1);
                    } else if self.f().gc.get().f().recipe_strings.get().at(self.f().gc.get().f().cheese_and_tomato_batta.get()).equals(&recipe) {
                        Functions::give(player, ItemId::CHEESE_AND_TOMATO_BATTA.id(), 1);
                    } else if self.f().gc.get().f().recipe_strings.get().at(self.f().gc.get().f().worm_batta.get()).equals(&recipe) {
                        Functions::give(player, ItemId::WORM_BATTA.id(), 1);
                    } else if self.f().gc.get().f().recipe_strings.get().at(self.f().gc.get().f().fruit_batta.get()).equals(&recipe) {
                        Functions::give(player, ItemId::FRUIT_BATTA.id(), 1);
                    } else if self.f().gc.get().f().recipe_strings.get().at(self.f().gc.get().f().veg_batta.get()).equals(&recipe) {
                        Functions::give(player, ItemId::VEG_BATTA.id(), 1);
                    } else if self.f().gc.get().f().recipe_strings.get().at(self.f().gc.get().f().choc_bomb.get()).equals(&recipe) {
                        Functions::give(player, ItemId::CHOCOLATE_BOMB.id(), 1);
                    } else if self.f().gc.get().f().recipe_strings.get().at(self.f().gc.get().f().vegball.get()).equals(&recipe) {
                        Functions::give(player, ItemId::VEGBALL.id(), 1);
                    } else if self.f().gc.get().f().recipe_strings.get().at(self.f().gc.get().f().worm_hole.get()).equals(&recipe) {
                        Functions::give(player, ItemId::WORM_HOLE.id(), 1);
                    }
                    Functions::reset_gnome_cooking(player);
                }
                player.message(&gm.f().messages.get().at(0));
            }
        })
    }
}

java_enum! {
    pub GnomeMixingGnomeMix(GnomeMixingGnomeMixFields) "com.openrsc.server.plugins.authentic.minigames.gnomerestaurant.GnomeMixing$GnomeMix" [] {
        item_id: i32,
        item_id_other: i32,
        messages: Array<Str>,
    }
    constants {
        CHEESE_ON_BATTA = 0 => |it| it.init(ItemId::GNOMEBATTA.id(), ItemId::CHEESE.id(), &arr!([s("you crumble the cheese over the gnome batta")]));
        TOMATO_ON_BATTA = 1 => |it| it.init(ItemId::GNOMEBATTA.id(), ItemId::TOMATO.id(), &arr!([s("you add the tomato to the gnome batta")]));
        SPRINKLE_LEAVE_ON_BATTA = 2 => |it| it.init(ItemId::GNOMEBATTA.id(), ItemId::EQUA_LEAVES.id(), &arr!([s("you sprinkle the equa leaves over the gnome batta")]));
        CHOCOLATE_ON_BOWL = 3 => |it| it.init(ItemId::GNOMEBOWL.id(), ItemId::CHOCOLATE_BAR.id(), &arr!([s("you add the chocolate to the dough bowl")]));
        LEAVES_ON_BOWL = 4 => |it| it.init(ItemId::GNOMEBOWL.id(), ItemId::EQUA_LEAVES.id(), &arr!([s("you add the equa leaves to the dough bowl")]));
        CREAM_ON_BOWL = 5 => |it| it.init(ItemId::GNOMEBOWL.id(), ItemId::CREAM.id(), &arr!([s("you pour thick cream over the gnome bowl")]));
        SPRINKLE_CHOCO_DUST_ON_BOWL = 6 => |it| it.init(ItemId::GNOMEBOWL.id(), ItemId::CHOCOLATE_DUST.id(), &arr!([s("you sprinkle the chocolate dust over the gnome bowl")]));
        AQUA_LEAVES_ON_TOADLEGS = 7 => |it| it.init(ItemId::TOAD_LEGS.id(), ItemId::EQUA_LEAVES.id(), &arr!([s("you mix the equa leaves with your toads legs")]));
        SPRINKLE_SPICE_ON_TOADLEGS = 8 => |it| it.init(ItemId::TOAD_LEGS.id(), ItemId::GNOME_SPICE.id(), &arr!([s("you sprinkle the spice over the toads legs")]));
        SEASONED_TOADLEGS_ON_BATTA = 9 => |it| it.init(ItemId::GNOMEBATTA.id(), ItemId::TOAD_LEGS.id(), &arr!([s("you add the toads legs to the gnome batta")]));
        KINGWORMS_ON_BOWL = 10 => |it| it.init(ItemId::GNOMEBOWL.id(), ItemId::KING_WORM.id(), &arr!([s("you add the worm to the dough bowl")]));
        ONIONS_ON_BOWL = 11 => |it| it.init(ItemId::GNOMEBOWL.id(), ItemId::ONION.id(), &arr!([s("you add the onion to the dough bowl")]));
        GNOMESPICE_ON_BOWL = 12 => |it| it.init(ItemId::GNOMEBOWL.id(), ItemId::GNOME_SPICE.id(), &arr!([s("you sprinkle some gnome spice over the dough bowl")]));
        SPRINKLE_SPICE_ON_DOUGH = 13 => |it| it.init(ItemId::GIANNE_DOUGH.id(), ItemId::GNOME_SPICE.id(), &arr!([s("you sprinkle the spice into the dough")]));
        TOADLEGS_ON_DOUGH = 14 => |it| it.init(ItemId::GIANNE_DOUGH.id(), ItemId::TOAD_LEGS.id(), &arr!([s("you mix the toad's legs into the dough")]));
        SPRINKLE_LEAVE_ON_CRUNCHIES = 15 => |it| it.init(ItemId::GNOMECRUNCHIE.id(), ItemId::EQUA_LEAVES.id(), &arr!([s("you sprinkle some leaves over the crunchies")]));
        GNOMESPICE_ON_WORM = 16 => |it| it.init(ItemId::KING_WORM.id(), ItemId::GNOME_SPICE.id(), &arr!([s("you sprinkle some gnome spice over your worm")]));
        KINGWORM_ON_BATTA = 17 => |it| it.init(ItemId::GNOMEBATTA.id(), ItemId::KING_WORM.id(), &arr!([s("you add the king worms to the gnome batta")]));
        ONION_ON_BATTA = 18 => |it| it.init(ItemId::GNOMEBATTA.id(), ItemId::ONION.id(), &arr!([s("you add the onion to the gnome batta")]));
        CABBAGE_ON_BATTA = 19 => |it| it.init(ItemId::GNOMEBATTA.id(), ItemId::CABBAGE.id(), &arr!([s("you add the Cabbage to the gnome batta")]));
        DWELLBERRIES_ON_BATTA = 20 => |it| it.init(ItemId::GNOMEBATTA.id(), ItemId::DWELLBERRIES.id(), &arr!([s("you add the dwell berries to the gnome batta")]));
        COCOLATE_ON_DOUGH = 21 => |it| it.init(ItemId::GIANNE_DOUGH.id(), ItemId::CHOCOLATE_BAR.id(), &arr!([s("you crumble the chocolate into the dough")]));
        CHOCO_DUST_ON_CRUNCHIES = 22 => |it| it.init(ItemId::GNOMECRUNCHIE.id(), ItemId::CHOCOLATE_DUST.id(), &arr!([s("you sprinkle the chocolate dust over the crunchie")]));
        POTATOES_ON_BOWL = 23 => |it| it.init(ItemId::GNOMEBOWL.id(), ItemId::POTATO.id(), &arr!([s("you add the potato to the dough bowl")]));
        TOADLEGS_ON_BOWL = 24 => |it| it.init(ItemId::GNOMEBOWL.id(), ItemId::TOAD_LEGS.id(), &arr!([s("you add the taods legs to the gnome bowl")]));
        ADD_CHEESE_TO_BOWL = 25 => |it| it.init(ItemId::GNOMEBOWL.id(), ItemId::CHEESE.id(), &arr!([s("you add the cheese to the dough bowl")]));
        DWELLBERRIES_ON_BOWL = 26 => |it| it.init(ItemId::GNOMEBOWL.id(), ItemId::DWELLBERRIES.id(), &arr!([s("you add the dwell berries to the dough bowl")]));
        LEAVES_ON_DOUGH = 27 => |it| it.init(ItemId::GIANNE_DOUGH.id(), ItemId::EQUA_LEAVES.id(), &arr!([s("you mix the equaleaves into the dough")]));
        KINGWORMS_ON_DOUGH = 28 => |it| it.init(ItemId::GIANNE_DOUGH.id(), ItemId::KING_WORM.id(), &arr!([s("you mix the worm into the dough")]));
        SPRINKLE_SPICE_OVER_CRUNCHIES = 29 => |it| it.init(ItemId::GNOMECRUNCHIE.id(), ItemId::GNOME_SPICE.id(), &arr!([s("you sprinkle some spice over the crunchies")]));
        DICED_ORANGE_ON_BATTA = 30 => |it| it.init(ItemId::GNOMEBATTA.id(), ItemId::DICED_ORANGE.id(), &arr!([s("you sprinkle the orange chunks over the gnome batta")]));
        LIME_ON_BATTA = 31 => |it| it.init(ItemId::GNOMEBATTA.id(), ItemId::LIME_CHUNKS.id(), &arr!([s("you sprinkle the lime chunks over the gnome batta")]));
        PINE_APPLE_ON_BATTA = 32 => |it| it.init(ItemId::GNOMEBATTA.id(), ItemId::PINEAPPLE_CHUNKS.id(), &arr!([s("you sprinkle the pineapple chunks over the gnome batta")]));
        SPRINKLE_SPICE_OVER_BATTA = 33 => |it| it.init(ItemId::GNOMEBATTA.id(), ItemId::GNOME_SPICE.id(), &arr!([s("you sprinkle the gnome spice over the gnome batta")]));
    }
}

impl GnomeMixingGnomeMix {
    pub fn init(&self, item_one: i32, item_two: i32, messages: &Array<Str>) {
        self.f().item_id.set(item_one);
        self.f().item_id_other.set(item_two);
        self.f().messages.set(messages.clone());
    }
    pub fn is_valid(&self, i: i32, is: i32) -> bool {
        return Functions::compare_items_ids(&Item::new(self.f().item_id.get()), &Item::new(self.f().item_id_other.get()), i, is);
    }
}
