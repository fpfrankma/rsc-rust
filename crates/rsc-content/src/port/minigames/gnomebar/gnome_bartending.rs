// Translated from com.openrsc.server.plugins.authentic.minigames.gnomebar.GnomeBartending by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GnomeBartending(GnomeBartendingFields): Obj, "com.openrsc.server.plugins.authentic.minigames.gnomebar.GnomeBartending" [OpInvTrigger, UseLocTrigger] {
        fruit_blast: i32,
        pineapple_punch: i32,
        drunk_dragon: i32,
        short_green_guy: i32,
        choc_saturday: i32,
        blurberry_special: i32,
        wizard_blizzard: i32,
        recipe_strings: Array<Str>,
    }
    methods {
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| GnomeBartending::of(this).on_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| GnomeBartending::of(this).block_op_inv(player, inv_index, item, command);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| GnomeBartending::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| GnomeBartending::of(this).on_use_loc(player, obj, item);
    }
}

impl GnomeBartending {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().fruit_blast.set(0);
        self.f().pineapple_punch.set(1);
        self.f().drunk_dragon.set(2);
        self.f().short_green_guy.set(3);
        self.f().choc_saturday.set(4);
        self.f().blurberry_special.set(5);
        self.f().wizard_blizzard.set(6);
        self.f().recipe_strings.set(arr!([Str::format(&s("%d%d-%d%d-%d%d-%d-%d%d!"), &arr!([ItemId::LEMON.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::ORANGE.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::FRESH_PINEAPPLE.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::LEMON_SLICES.id().obj(), ItemId::FULL_COCKTAIL_GLASS.id().obj()])), Str::format(&s("%d%d-%d%d-%d%d-%d%d-%d-%d%d-%d%d-%d%d!"), &arr!([ItemId::FRESH_PINEAPPLE.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::FRESH_PINEAPPLE.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::LEMON.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::ORANGE.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::PINEAPPLE_CHUNKS.id().obj(), ItemId::FULL_COCKTAIL_GLASS.id().obj(), ItemId::LIME_CHUNKS.id().obj(), ItemId::FULL_COCKTAIL_GLASS.id().obj(), ItemId::LIME_SLICES.id().obj(), ItemId::FULL_COCKTAIL_GLASS.id().obj()])), Str::format(&s("%d%d-%d%d-%d%d-%d-%d%d-%d%d-%d!"), &arr!([ItemId::VODKA.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::GIN.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::DWELLBERRIES.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::PINEAPPLE_CHUNKS.id().obj(), ItemId::FULL_COCKTAIL_GLASS.id().obj(), ItemId::CREAM.id().obj(), ItemId::FULL_COCKTAIL_GLASS.id().obj(), ItemId::FULL_COCKTAIL_GLASS.id().obj()])), Str::format(&s("%d%d-%d%d-%d%d-%d%d-%d-%d%d-%d%d!"), &arr!([ItemId::VODKA.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::LIME.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::LIME.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::LIME.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::EQUA_LEAVES.id().obj(), ItemId::FULL_COCKTAIL_GLASS.id().obj(), ItemId::LIME_SLICES.id().obj(), ItemId::FULL_COCKTAIL_GLASS.id().obj()])), Str::format(&s("%d%d-%d%d-%d%d-%d-%d%d-%d-%d%d-%d%d!"), &arr!([ItemId::WHISKY.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::MILK.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::EQUA_LEAVES.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::CHOCOLATE_BAR.id().obj(), ItemId::FULL_COCKTAIL_GLASS.id().obj(), ItemId::FULL_COCKTAIL_GLASS.id().obj(), ItemId::CREAM.id().obj(), ItemId::FULL_COCKTAIL_GLASS.id().obj(), ItemId::CHOCOLATE_DUST.id().obj(), ItemId::FULL_COCKTAIL_GLASS.id().obj()])), Str::format(&s("%d%d-%d%d-%d%d-%d%d-%d%d-%d%d-%d-%d%d-%d%d-%d%d-%d%d!"), &arr!([ItemId::VODKA.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::GIN.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::BRANDY.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::LEMON.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::LEMON.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::ORANGE.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::DICED_ORANGE.id().obj(), ItemId::FULL_COCKTAIL_GLASS.id().obj(), ItemId::DICED_LEMON.id().obj(), ItemId::FULL_COCKTAIL_GLASS.id().obj(), ItemId::LIME_SLICES.id().obj(), ItemId::FULL_COCKTAIL_GLASS.id().obj(), ItemId::EQUA_LEAVES.id().obj(), ItemId::FULL_COCKTAIL_GLASS.id().obj()])), Str::format(&s("%d%d-%d%d-%d%d-%d%d-%d%d-%d%d-%d%d-%d-%d%d-%d%d!"), &arr!([ItemId::FRESH_PINEAPPLE.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::ORANGE.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::LEMON.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::LIME.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::VODKA.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::VODKA.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::GIN.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::COCKTAIL_SHAKER.id().obj(), ItemId::PINEAPPLE_CHUNKS.id().obj(), ItemId::FULL_COCKTAIL_GLASS.id().obj(), ItemId::LIME_SLICES.id().obj(), ItemId::FULL_COCKTAIL_GLASS.id().obj()]))]));
    }
    pub fn can_heat(&self, item: &Item, object: &GameObject) -> bool {
        if (item.get_catalog_id() == ItemId::FULL_COCKTAIL_GLASS.id() || item.get_catalog_id() == ItemId::HALF_COCKTAIL_GLASS.id() || item.get_catalog_id() == ItemId::ODD_LOOKING_COCKTAIL.id()) && Functions::in_array_object_objects(&object.get_id().obj(), &arr!([Object::from(119_i32)])) {
            return true;
        }
        return false;
    }
    pub fn handle_cocktail_heating<'a>(&'a self, item: &'a Item, player: &'a Player, object: &'a GameObject) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("you briefly place the drink in the oven")]));
            Functions::delay_1(3).await;
            player.message(&s("you remove the warm drink"));
            if item.get_catalog_id() == ItemId::FULL_COCKTAIL_GLASS.id() {
                let recipe_success: bool = self.add_cocktail_recipe_cache(player, -1, item.get_catalog_id());
                if recipe_success {
                    if player.get_cache().get_string(&s("cocktail_recipe")).equals(&self.f().recipe_strings.get().at(self.f().drunk_dragon.get())) {
                        player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                        Functions::give(player, ItemId::DRUNK_DRAGON.id(), 1);
                        Functions::reset_gnome_bartending(player);
                    }
                } else {
                    player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::ODD_LOOKING_COCKTAIL.id()));
                    Functions::reset_gnome_bartending(player);
                }
            }
        })
    }
    pub fn pour_glass<'a>(&'a self, item: &'a Item, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_carried_items().has_catalog_id_2(ItemId::COCKTAIL_GLASS.id(), &Optional::of(&Some(false))) {
                let mut recipe: Str = s("");
                if player.get_cache().has_key(&s("cocktail_recipe")) {
                    recipe = player.get_cache().get_string(&s("cocktail_recipe"));
                }
                if !recipe.is_empty() && !recipe.contains(&cat!("-", ItemId::COCKTAIL_SHAKER.id())) {
                    let mut full: bool = false;
                    for chk_recipe in self.f().recipe_strings.get().each() {
                        if chk_recipe.starts_with(&cat!(recipe, "-", ItemId::COCKTAIL_SHAKER.id())) {
                            full = true;
                            break;
                        }
                    }
                    player.get_carried_items().remove(&Item::new(ItemId::COCKTAIL_GLASS.id()));
                    if full {
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::FULL_COCKTAIL_GLASS.id()));
                    } else {
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::HALF_COCKTAIL_GLASS.id()));
                    }
                    self.add_cocktail_recipe_cache(player, -1, item.get_catalog_id());
                    Functions::mes(&arr!([s("you pour the contents into a glass")]));
                } else {
                    Functions::mes(&arr!([s("you need to put some contents into the shaker")]));
                }
                Functions::delay().await;
            } else {
                player.message(&s("first you'll need a glass to pour the drink into"));
            }
        })
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::COCKTAIL_SHAKER.id() {
                self.pour_glass(item, player).await;
            }
        })
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return item.get_catalog_id() == ItemId::COCKTAIL_SHAKER.id();
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return self.can_heat(item, obj);
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            self.handle_cocktail_heating(item, player, obj).await;
        })
    }
    pub fn add_cocktail_recipe_cache(&self, player: &Player, base_id: i32, action_id: i32) -> bool {
        let mut recipe_string: Str = s("");
        if player.get_cache().has_key(&s("cocktail_recipe")) {
            recipe_string = cat!(player.get_cache().get_string(&s("cocktail_recipe")), "-");
        }
        let mut base_id_string: Str = s("");
        if base_id == -1 {
            base_id_string = cat!(action_id, "");
        } else {
            base_id_string = cat!(action_id, "", base_id);
        }
        recipe_string = cat!(recipe_string, base_id_string);
        let mut alternate_recipestring: Str = s("");
        for recipe in self.f().recipe_strings.get().each() {
            if recipe.equals(&cat!(recipe_string, "!")) {
                player.get_cache().store_string_string(&s("cocktail_recipe"), &cat!(recipe_string, "!"));
                return true;
            }
            if recipe.starts_with(&recipe_string) {
                player.get_cache().store_string_string(&s("cocktail_recipe"), &recipe_string);
                return true;
            }
            if alternate_recipestring.equals(&s("")) && recipe.starts_with(&base_id_string) {
                alternate_recipestring = base_id_string.clone();
            }
        }
        player.get_cache().store_string_string(&s("cocktail_recipe"), &base_id_string);
        return false;
    }
}
