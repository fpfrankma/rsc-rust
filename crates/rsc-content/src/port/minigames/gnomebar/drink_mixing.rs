// Translated from com.openrsc.server.plugins.authentic.minigames.gnomebar.DrinkMixing by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DrinkMixing(DrinkMixingFields): Obj, "com.openrsc.server.plugins.authentic.minigames.gnomebar.DrinkMixing" [UseInvTrigger] {
        gb: GnomeBartending,
    }
    methods {
        USE_INV_TRIGGER_BLOCK_USE_INV: fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool = |this, player, inv_index, item1, item2| DrinkMixing::of(this).block_use_inv(player, inv_index, item1, item2);
        USE_INV_TRIGGER_ON_USE_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()> = |this, player, inv_index, item1, item2| DrinkMixing::of(this).on_use_inv(player, inv_index, item1, item2);
    }
}

impl DrinkMixing {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().gb.set(GnomeBartending::new());
    }
    pub fn can_mix(&self, item_one: &Item, item_two: &Item) -> bool {
        for dm in DrinkMixingDrinkMix::values().each() {
            if dm.is_valid(item_one.get_catalog_id(), item_two.get_catalog_id()) {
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
            let mut dm: DrinkMixingDrinkMix = null();
            for mix in DrinkMixingDrinkMix::values().each() {
                if mix.is_valid(item1.get_catalog_id(), item2.get_catalog_id()) {
                    dm = mix;
                }
            }
            if (player.get_carried_items().has_catalog_id_2(ItemId::FULL_COCKTAIL_GLASS.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::HALF_COCKTAIL_GLASS.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::ODD_LOOKING_COCKTAIL.id(), &Optional::of(&Some(false)))) && dm.f().item_id.get() == ItemId::COCKTAIL_SHAKER.id() {
                player.message(&s("you need to finish, drink or drop your unfished cocktail"));
                player.message(&s("before you can start another - blurberry's rules"));
                return;
            }
            if player.get_carried_items().has_catalog_id_2(dm.f().item_id_other.get(), &Optional::of(&Some(false))) {
                Functions::mes(&arr!([dm.f().messages.get().at(0)]));
                Functions::delay_1(3).await;
                if dm.f().item_id_other.get() == ItemId::MILK.id() {
                    player.get_carried_items().remove(&Item::new(ItemId::MILK.id()));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::BUCKET.id()));
                } else {
                    player.get_carried_items().remove(&Item::new(dm.f().item_id_other.get()));
                }
                self.f().gb.get().add_cocktail_recipe_cache(player, dm.f().item_id.get(), dm.f().item_id_other.get());
                let mut recipe: Str = s("");
                if player.get_cache().has_key(&s("cocktail_recipe")) {
                    recipe = player.get_cache().get_string(&s("cocktail_recipe"));
                }
                if recipe.ends_with(&s("!")) {
                    player.get_carried_items().remove(&Item::new(dm.f().item_id.get()));
                    if self.f().gb.get().f().recipe_strings.get().at(self.f().gb.get().f().fruit_blast.get()).equals(&recipe) {
                        Functions::give(player, ItemId::FRUIT_BLAST.id(), 1);
                    } else if self.f().gb.get().f().recipe_strings.get().at(self.f().gb.get().f().pineapple_punch.get()).equals(&recipe) {
                        Functions::give(player, ItemId::PINEAPPLE_PUNCH.id(), 1);
                    } else if self.f().gb.get().f().recipe_strings.get().at(self.f().gb.get().f().short_green_guy.get()).equals(&recipe) {
                        Functions::give(player, ItemId::SGG.id(), 1);
                    } else if self.f().gb.get().f().recipe_strings.get().at(self.f().gb.get().f().choc_saturday.get()).equals(&recipe) {
                        Functions::give(player, ItemId::CHOCOLATE_SATURDAY.id(), 1);
                    } else if self.f().gb.get().f().recipe_strings.get().at(self.f().gb.get().f().blurberry_special.get()).equals(&recipe) {
                        Functions::give(player, ItemId::BLURBERRY_SPECIAL.id(), 1);
                    } else if self.f().gb.get().f().recipe_strings.get().at(self.f().gb.get().f().wizard_blizzard.get()).equals(&recipe) {
                        Functions::give(player, ItemId::WIZARD_BLIZZARD.id(), 1);
                    }
                    Functions::reset_gnome_bartending(player);
                } else {
                    let mut some_recipe: bool = false;
                    for chk_recipe in self.f().gb.get().f().recipe_strings.get().each() {
                        if chk_recipe.starts_with(&recipe) {
                            some_recipe = true;
                            break;
                        }
                    }
                    if dm.f().item_id.get() == ItemId::FULL_COCKTAIL_GLASS.id() && !some_recipe {
                        player.get_carried_items().remove(&Item::new(dm.f().item_id.get()));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::ODD_LOOKING_COCKTAIL.id()));
                        Functions::reset_gnome_bartending(player);
                    }
                }
                if dm.f().messages.get().len() > 1 {
                    player.message(&dm.f().messages.get().at(1));
                }
            }
        })
    }
}

java_enum! {
    pub DrinkMixingDrinkMix(DrinkMixingDrinkMixFields) "com.openrsc.server.plugins.authentic.minigames.gnomebar.DrinkMixing$DrinkMix" [] {
        item_id: i32,
        item_id_other: i32,
        messages: Array<Str>,
    }
    constants {
        LEMON_IN_SHAKER = 0 => |it| it.init(ItemId::COCKTAIL_SHAKER.id(), ItemId::LEMON.id(), &arr!([s("you squeeze the juice from the lemon..."), s("....into your cocktail shaker and shake well")]));
        ORANGE_IN_SHAKER = 1 => |it| it.init(ItemId::COCKTAIL_SHAKER.id(), ItemId::ORANGE.id(), &arr!([s("you squeeze the juice from the orange..."), s("....into your cocktail shaker and shake well")]));
        PINE_APPLE_IN_SHAKER = 2 => |it| it.init(ItemId::COCKTAIL_SHAKER.id(), ItemId::FRESH_PINEAPPLE.id(), &arr!([s("you squeeze the juice from the pineapple..."), s("....into your cocktail shaker and shake well")]));
        LEMON_SLICES_INTO_DRINK = 3 => |it| it.init(ItemId::FULL_COCKTAIL_GLASS.id(), ItemId::LEMON_SLICES.id(), &arr!([s("you place the lemon slices on the edge of the glass")]));
        VODKA_IN_SHAKER = 4 => |it| it.init(ItemId::COCKTAIL_SHAKER.id(), ItemId::VODKA.id(), &arr!([s("you pour the vodka into the cocktail shaker"), s("you shake the container")]));
        GIN_IN_SHAKER = 5 => |it| it.init(ItemId::COCKTAIL_SHAKER.id(), ItemId::GIN.id(), &arr!([s("you pour the gin into the cocktail shaker"), s("you shake the container")]));
        DWELLBERRIES_IN_SHAKER = 6 => |it| it.init(ItemId::COCKTAIL_SHAKER.id(), ItemId::DWELLBERRIES.id(), &arr!([s("you squeeze the juice from the dwellberries..."), s("....into your cocktail shaker and shake well")]));
        DICED_PINE_APPLE_INTO_DRINK = 7 => |it| it.init(ItemId::FULL_COCKTAIL_GLASS.id(), ItemId::PINEAPPLE_CHUNKS.id(), &arr!([s("you add the pineapple chunks to the drink")]));
        CREAM_INTO_DRINK = 8 => |it| it.init(ItemId::FULL_COCKTAIL_GLASS.id(), ItemId::CREAM.id(), &arr!([s("you pour the thick cream into the drink")]));
        LIME_IN_SHAKER = 9 => |it| it.init(ItemId::COCKTAIL_SHAKER.id(), ItemId::LIME.id(), &arr!([s("you squeeze the juice from the lime..."), s("....into your cocktail shaker and shake well")]));
        LEAVES_INTO_DRINK = 10 => |it| it.init(ItemId::FULL_COCKTAIL_GLASS.id(), ItemId::EQUA_LEAVES.id(), &arr!([s("you sprinkle the leaves over the drink")]));
        LIME_SLICES_INTO_DRINK = 11 => |it| it.init(ItemId::FULL_COCKTAIL_GLASS.id(), ItemId::LIME_SLICES.id(), &arr!([s("you place the lime slices on the edge of the glass")]));
        WHISKY_IN_SHAKER = 12 => |it| it.init(ItemId::COCKTAIL_SHAKER.id(), ItemId::WHISKY.id(), &arr!([s("you pour the whisky into the cocktail shaker"), s("you shake the container")]));
        MILK_IN_SHAKER = 13 => |it| it.init(ItemId::COCKTAIL_SHAKER.id(), ItemId::MILK.id(), &arr!([s("you pour the milk into the cocktail shaker"), s("and shake thoroughly")]));
        LEAVES_IN_SHAKER = 14 => |it| it.init(ItemId::COCKTAIL_SHAKER.id(), ItemId::EQUA_LEAVES.id(), &arr!([s("you sprinkle the equa leaves into the shaker"), s("and shake thoroughly")]));
        CHOCOLATE_BAR_INTO_DRINK = 15 => |it| it.init(ItemId::FULL_COCKTAIL_GLASS.id(), ItemId::CHOCOLATE_BAR.id(), &arr!([s("you crumble the chocolate into the drink")]));
        CHOCOLATE_DUST_INTO_DRINK = 16 => |it| it.init(ItemId::FULL_COCKTAIL_GLASS.id(), ItemId::CHOCOLATE_DUST.id(), &arr!([s("you sprinkle the chocolate dust over the drink")]));
        BRANDY_IN_SHAKER = 17 => |it| it.init(ItemId::COCKTAIL_SHAKER.id(), ItemId::BRANDY.id(), &arr!([s("you pour the brandy into the cocktail shaker"), s("you shake the container")]));
        DICED_ORANGE_INTO_DRINK = 18 => |it| it.init(ItemId::FULL_COCKTAIL_GLASS.id(), ItemId::DICED_ORANGE.id(), &arr!([s("you add the diced orange to the drink")]));
        DICED_LEMON_INTO_DRINK = 19 => |it| it.init(ItemId::FULL_COCKTAIL_GLASS.id(), ItemId::DICED_LEMON.id(), &arr!([s("you add the diced lemon to the drink")]));
        DICED_LIME_INTO_DRINK = 20 => |it| it.init(ItemId::FULL_COCKTAIL_GLASS.id(), ItemId::LIME_CHUNKS.id(), &arr!([s("you add the lime chunks to the drink")]));
    }
}

impl DrinkMixingDrinkMix {
    pub fn init(&self, item_one: i32, item_two: i32, messages: &Array<Str>) {
        self.f().item_id.set(item_one);
        self.f().item_id_other.set(item_two);
        self.f().messages.set(messages.clone());
    }
    pub fn is_valid(&self, i: i32, is: i32) -> bool {
        return Functions::compare_items_ids(&Item::new(self.f().item_id.get()), &Item::new(self.f().item_id_other.get()), i, is);
    }
}
