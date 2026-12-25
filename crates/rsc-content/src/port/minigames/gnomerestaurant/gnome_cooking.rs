// Translated from com.openrsc.server.plugins.authentic.minigames.gnomerestaurant.GnomeCooking by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GnomeCooking(GnomeCookingFields): Obj, "com.openrsc.server.plugins.authentic.minigames.gnomerestaurant.GnomeCooking" [OpInvTrigger, UseLocTrigger] {
        choc_crunchie: i32,
        worm_crunchie: i32,
        toad_crunchie: i32,
        spicy_crunchie: i32,
        cheese_and_tomato_batta: i32,
        toad_batta: i32,
        worm_batta: i32,
        fruit_batta: i32,
        veg_batta: i32,
        choc_bomb: i32,
        vegball: i32,
        worm_hole: i32,
        tangled_toads_legs: i32,
        recipe_strings: Array<Str>,
    }
    methods {
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| GnomeCooking::of(this).on_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| GnomeCooking::of(this).block_op_inv(player, inv_index, item, command);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| GnomeCooking::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| GnomeCooking::of(this).on_use_loc(player, obj, item);
    }
}

impl GnomeCooking {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().choc_crunchie.set(1);
        self.f().worm_crunchie.set(2);
        self.f().toad_crunchie.set(3);
        self.f().spicy_crunchie.set(4);
        self.f().cheese_and_tomato_batta.set(5);
        self.f().toad_batta.set(6);
        self.f().worm_batta.set(7);
        self.f().fruit_batta.set(8);
        self.f().veg_batta.set(9);
        self.f().choc_bomb.set(10);
        self.f().vegball.set(11);
        self.f().worm_hole.set(12);
        self.f().tangled_toads_legs.set(13);
        self.f().recipe_strings.set(arr!([Str::format(&s("%d!"), &arr!([ItemId::GNOMECRUNCHIE_DOUGH.id().obj()])), Str::format(&s("%d%d-%d%d-%d%d-%d-%d-%d%d!"), &arr!([ItemId::CHOCOLATE_BAR.id().obj(), ItemId::GIANNE_DOUGH.id().obj(), ItemId::CHOCOLATE_BAR.id().obj(), ItemId::GIANNE_DOUGH.id().obj(), ItemId::GNOME_SPICE.id().obj(), ItemId::GIANNE_DOUGH.id().obj(), ItemId::GIANNE_DOUGH.id().obj(), ItemId::GNOMECRUNCHIE_DOUGH.id().obj(), ItemId::CHOCOLATE_DUST.id().obj(), ItemId::GNOMECRUNCHIE.id().obj()])), Str::format(&s("%d%d-%d%d-%d%d-%d%d-%d-%d-%d%d!"), &arr!([ItemId::GNOME_SPICE.id().obj(), ItemId::GIANNE_DOUGH.id().obj(), ItemId::KING_WORM.id().obj(), ItemId::GIANNE_DOUGH.id().obj(), ItemId::KING_WORM.id().obj(), ItemId::GIANNE_DOUGH.id().obj(), ItemId::EQUA_LEAVES.id().obj(), ItemId::GIANNE_DOUGH.id().obj(), ItemId::GIANNE_DOUGH.id().obj(), ItemId::GNOMECRUNCHIE_DOUGH.id().obj(), ItemId::GNOME_SPICE.id().obj(), ItemId::GNOMECRUNCHIE.id().obj()])), Str::format(&s("%d%d-%d%d-%d%d-%d-%d-%d%d!"), &arr!([ItemId::GNOME_SPICE.id().obj(), ItemId::GIANNE_DOUGH.id().obj(), ItemId::TOAD_LEGS.id().obj(), ItemId::GIANNE_DOUGH.id().obj(), ItemId::TOAD_LEGS.id().obj(), ItemId::GIANNE_DOUGH.id().obj(), ItemId::GIANNE_DOUGH.id().obj(), ItemId::GNOMECRUNCHIE_DOUGH.id().obj(), ItemId::EQUA_LEAVES.id().obj(), ItemId::GNOMECRUNCHIE.id().obj()])), Str::format(&s("%d%d-%d%d-%d%d-%d%d-%d%d-%d-%d-%d%d!"), &arr!([ItemId::GNOME_SPICE.id().obj(), ItemId::GIANNE_DOUGH.id().obj(), ItemId::GNOME_SPICE.id().obj(), ItemId::GIANNE_DOUGH.id().obj(), ItemId::GNOME_SPICE.id().obj(), ItemId::GIANNE_DOUGH.id().obj(), ItemId::EQUA_LEAVES.id().obj(), ItemId::GIANNE_DOUGH.id().obj(), ItemId::EQUA_LEAVES.id().obj(), ItemId::GIANNE_DOUGH.id().obj(), ItemId::GIANNE_DOUGH.id().obj(), ItemId::GNOMECRUNCHIE_DOUGH.id().obj(), ItemId::GNOME_SPICE.id().obj(), ItemId::GNOMECRUNCHIE.id().obj()])), Str::format(&s("%d%d-%d%d-%d-%d%d!"), &arr!([ItemId::CHEESE.id().obj(), ItemId::GNOMEBATTA.id().obj(), ItemId::TOMATO.id().obj(), ItemId::GNOMEBATTA.id().obj(), ItemId::GNOMEBATTA.id().obj(), ItemId::EQUA_LEAVES.id().obj(), ItemId::GNOMEBATTA.id().obj()])), Str::format(&s("%d%d-%d%d-%d%d-%d%d-%d!"), &arr!([ItemId::EQUA_LEAVES.id().obj(), ItemId::TOAD_LEGS.id().obj(), ItemId::GNOME_SPICE.id().obj(), ItemId::TOAD_LEGS.id().obj(), ItemId::TOAD_LEGS.id().obj(), ItemId::GNOMEBATTA.id().obj(), ItemId::CHEESE.id().obj(), ItemId::GNOMEBATTA.id().obj(), ItemId::GNOMEBATTA.id().obj()])), Str::format(&s("%d%d-%d%d-%d%d-%d-%d%d!"), &arr!([ItemId::GNOME_SPICE.id().obj(), ItemId::KING_WORM.id().obj(), ItemId::KING_WORM.id().obj(), ItemId::GNOMEBATTA.id().obj(), ItemId::CHEESE.id().obj(), ItemId::GNOMEBATTA.id().obj(), ItemId::GNOMEBATTA.id().obj(), ItemId::EQUA_LEAVES.id().obj(), ItemId::GNOMEBATTA.id().obj()])), Str::format(&s("%d%d-%d%d-%d%d-%d%d-%d-%d%d-%d%d-%d%d-%d%d!"), &arr!([ItemId::EQUA_LEAVES.id().obj(), ItemId::GNOMEBATTA.id().obj(), ItemId::EQUA_LEAVES.id().obj(), ItemId::GNOMEBATTA.id().obj(), ItemId::EQUA_LEAVES.id().obj(), ItemId::GNOMEBATTA.id().obj(), ItemId::EQUA_LEAVES.id().obj(), ItemId::GNOMEBATTA.id().obj(), ItemId::GNOMEBATTA.id().obj(), ItemId::PINEAPPLE_CHUNKS.id().obj(), ItemId::GNOMEBATTA.id().obj(), ItemId::DICED_ORANGE.id().obj(), ItemId::GNOMEBATTA.id().obj(), ItemId::LIME_CHUNKS.id().obj(), ItemId::GNOMEBATTA.id().obj(), ItemId::GNOME_SPICE.id().obj(), ItemId::GNOMEBATTA.id().obj()])), Str::format(&s("%d%d-%d%d-%d%d-%d%d-%d%d-%d-%d%d-%d-%d%d!"), &arr!([ItemId::ONION.id().obj(), ItemId::GNOMEBATTA.id().obj(), ItemId::TOMATO.id().obj(), ItemId::GNOMEBATTA.id().obj(), ItemId::TOMATO.id().obj(), ItemId::GNOMEBATTA.id().obj(), ItemId::CABBAGE.id().obj(), ItemId::GNOMEBATTA.id().obj(), ItemId::DWELLBERRIES.id().obj(), ItemId::GNOMEBATTA.id().obj(), ItemId::GNOMEBATTA.id().obj(), ItemId::CHEESE.id().obj(), ItemId::GNOMEBATTA.id().obj(), ItemId::GNOMEBATTA.id().obj(), ItemId::EQUA_LEAVES.id().obj(), ItemId::GNOMEBATTA.id().obj()])), Str::format(&s("%d%d-%d%d-%d%d-%d%d-%d%d-%d-%d%d-%d%d-%d%d!"), &arr!([ItemId::CHOCOLATE_BAR.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::CHOCOLATE_BAR.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::CHOCOLATE_BAR.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::CHOCOLATE_BAR.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::EQUA_LEAVES.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::CREAM.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::CREAM.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::CHOCOLATE_DUST.id().obj(), ItemId::GNOMEBOWL.id().obj()])), Str::format(&s("%d%d-%d%d-%d%d-%d%d-%d%d-%d-%d%d!"), &arr!([ItemId::ONION.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::ONION.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::POTATO.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::POTATO.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::GNOME_SPICE.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::EQUA_LEAVES.id().obj(), ItemId::GNOMEBOWL.id().obj()])), Str::format(&s("%d%d-%d%d-%d%d-%d%d-%d%d-%d%d-%d%d-%d%d-%d-%d%d!"), &arr!([ItemId::KING_WORM.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::KING_WORM.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::KING_WORM.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::KING_WORM.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::KING_WORM.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::KING_WORM.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::ONION.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::ONION.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::GNOME_SPICE.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::EQUA_LEAVES.id().obj(), ItemId::GNOMEBOWL.id().obj()])), Str::format(&s("%d%d-%d%d-%d%d-%d%d-%d%d-%d%d-%d%d-%d%d-%d%d-%d%d-%d%d-%d%d-%d!"), &arr!([ItemId::CHEESE.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::CHEESE.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::TOAD_LEGS.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::TOAD_LEGS.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::TOAD_LEGS.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::TOAD_LEGS.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::TOAD_LEGS.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::EQUA_LEAVES.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::EQUA_LEAVES.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::DWELLBERRIES.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::GNOME_SPICE.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::GNOME_SPICE.id().obj(), ItemId::GNOMEBOWL.id().obj(), ItemId::GNOMEBOWL.id().obj()]))]));
    }
    pub fn can_cook(&self, item: &Item, object: &GameObject) -> bool {
        for c in GnomeCookingGnomeCook::values().each() {
            if item.get_catalog_id() == c.f().uncooked_id.get() && Functions::in_array_object_objects(&object.get_id().obj(), &arr!([Object::from(119_i32)])) {
                return true;
            }
        }
        return false;
    }
    pub fn handle_gnome_cooking<'a>(&'a self, item: &'a Item, player: &'a Player, object: &'a GameObject) -> Later<'a, ()> {
        Box::pin(async move {
            let mut gc: GnomeCookingGnomeCook = null();
            for c in GnomeCookingGnomeCook::values().each() {
                if item.get_catalog_id() == c.f().uncooked_id.get() && Functions::in_array_object_objects(&object.get_id().obj(), &arr!([Object::from(119_i32)])) {
                    gc = c;
                }
            }
            Functions::thinkbubble(item);
            player.play_sound(&s("cooking"));
            if player.get_carried_items().remove(item) > -1 {
                Functions::mes(&arr!([gc.f().messages.get().at(0)]));
                Functions::delay_1(5).await;
                if !self.burn_food(player, item.get_catalog_id(), player.get_skills().get_level(Skill::COOKING().get().id().unwrap())) {
                    player.message(&gc.f().messages.get().at(1));
                    if item.get_catalog_id() == ItemId::GNOMEBATTA_DOUGH.id() || item.get_catalog_id() == ItemId::GNOMEBOWL_DOUGH.id() {
                        Functions::give(player, gc.f().cooked_id.get(), 1);
                        return;
                    }
                    let recipe_success: bool = self.add_gnome_recipe_cache(player, -1, item.get_catalog_id());
                    if recipe_success {
                        player.inc_exp(Skill::COOKING().get().id().unwrap(), gc.f().experience.get(), true);
                        if player.get_cache().get_string(&s("gnome_recipe")).equals(&self.f().recipe_strings.get().at(self.f().toad_batta.get())) {
                            Functions::give(player, ItemId::TOAD_BATTA.id(), 1);
                            Functions::reset_gnome_cooking(player);
                        } else if player.get_cache().get_string(&s("gnome_recipe")).equals(&self.f().recipe_strings.get().at(self.f().tangled_toads_legs.get())) {
                            Functions::give(player, ItemId::TANGLED_TOADS_LEGS.id(), 1);
                            Functions::reset_gnome_cooking(player);
                        } else if gc.f().cooked_id.get() == ItemId::GNOMEBATTA.id() || gc.f().cooked_id.get() == ItemId::GNOMEBOWL.id() || gc.f().cooked_id.get() == ItemId::GNOMECRUNCHIE.id() {
                            Functions::give(player, gc.f().cooked_id.get(), 1);
                        }
                    }
                } else {
                    Functions::give(player, gc.f().burnt_id.get(), 1);
                    player.message(&gc.f().messages.get().at(2));
                    Functions::reset_gnome_cooking(player);
                }
            }
        })
    }
    pub fn mould_dough<'a>(&'a self, item: &'a Item, player: &'a Player) -> Later<'a, bool> {
        Box::pin(async move {
            if player.get_carried_items().has_catalog_id_2(ItemId::GNOMEBATTA_DOUGH.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::GNOMEBOWL_DOUGH.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::GNOMECRUNCHIE_DOUGH.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::GNOMEBATTA.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::GNOMEBOWL.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::GNOMECRUNCHIE.id(), &Optional::of(&Some(false))) {
                Functions::mes(&arr!([s("you need to finish, eat or drop the unfinished dish you hold")]));
                Functions::delay_1(3).await;
                player.message(&s("before you can make another - giannes rules"));
                return false;
            }
            player.message(&s("which shape would you like to mould"));
            let menu: i32 = Functions::multi(player, &arr!([s("gnomebatta"), s("gnomebowl"), s("gnomecrunchie")])).await;
            if menu != -1 {
                player.set_option(-1);
                if menu == 0 {
                    if player.get_skills().get_level(Skill::COOKING().get().id().unwrap()) < 25 {
                        player.message(&s("you need a cooking level of 25 to mould dough batta's"));
                        return false;
                    }
                    Functions::thinkbubble(item);
                    player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                    Functions::mes(&arr!([s("you attempt to mould the dough into a gnomebatta")]));
                    Functions::delay_1(5).await;
                    player.message(&s("You manage to make some gnome batta dough"));
                    Functions::give(player, ItemId::GNOMEBATTA_DOUGH.id(), 1);
                    self.add_gnome_recipe_cache(player, -1, ItemId::GIANNE_DOUGH.id());
                } else if menu == 1 {
                    if player.get_skills().get_level(Skill::COOKING().get().id().unwrap()) < 30 {
                        player.message(&s("you need a cooking level of 30 to mould dough bowls"));
                        return false;
                    }
                    Functions::thinkbubble(item);
                    player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                    Functions::mes(&arr!([s("you attempt to mould the dough into a gnome bowl")]));
                    Functions::delay_1(5).await;
                    player.message(&s("You manage to make some gnome bowl dough"));
                    Functions::give(player, ItemId::GNOMEBOWL_DOUGH.id(), 1);
                    self.add_gnome_recipe_cache(player, -1, ItemId::GIANNE_DOUGH.id());
                } else if menu == 2 {
                    if player.get_skills().get_level(Skill::COOKING().get().id().unwrap()) < 15 {
                        player.message(&s("you need a cooking level of 15 to mould crunchies"));
                        return false;
                    }
                    Functions::thinkbubble(item);
                    player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                    Functions::mes(&arr!([s("you attempt to mould the dough into gnome crunchies")]));
                    Functions::delay_1(5).await;
                    player.message(&s("You manage to make some gnome crunchies dough"));
                    Functions::give(player, ItemId::GNOMECRUNCHIE_DOUGH.id(), 1);
                    self.add_gnome_recipe_cache(player, -1, ItemId::GIANNE_DOUGH.id());
                }
                player.inc_exp(Skill::COOKING().get().id().unwrap(), 100, true);
            }
            return true;
        })
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::GIANNE_DOUGH.id() {
                self.mould_dough(item, player).await;
            }
        })
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return item.get_catalog_id() == ItemId::GIANNE_DOUGH.id();
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return self.can_cook(item, obj);
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            self.handle_gnome_cooking(item, player, obj).await;
        })
    }
    pub fn burn_food(&self, player: &Player, item_id: i32, my_cooking_lvl: i32) -> bool {
        return Formulae::burn_food(player, item_id, my_cooking_lvl);
    }
    pub fn add_gnome_recipe_cache(&self, player: &Player, base_id: i32, action_id: i32) -> bool {
        let mut recipe_string: Str = s("");
        if player.get_cache().has_key(&s("gnome_recipe")) {
            recipe_string = cat!(player.get_cache().get_string(&s("gnome_recipe")), "-");
        }
        let mut base_id_string: Str = s("");
        if base_id == -1 {
            base_id_string = cat!(action_id, "");
        } else {
            base_id_string = cat!(action_id, "", base_id);
        }
        recipe_string = cat!(recipe_string, base_id_string);
        if recipe_string.length() == 3 && !recipe_string.equals(&cat!(ItemId::GNOMECRUNCHIE_DOUGH.id(), "")) {
            return false;
        }
        let mut alternate_recipestring: Str = s("");
        for recipe in self.f().recipe_strings.get().each() {
            if recipe.equals(&cat!(recipe_string, "!")) {
                player.get_cache().store_string_string(&s("gnome_recipe"), &cat!(recipe_string, "!"));
                return true;
            }
            if recipe.starts_with(&recipe_string) {
                player.get_cache().store_string_string(&s("gnome_recipe"), &recipe_string);
                return true;
            }
            if alternate_recipestring.equals(&s("")) && recipe.starts_with(&base_id_string) {
                alternate_recipestring = base_id_string.clone();
            }
        }
        player.get_cache().store_string_string(&s("gnome_recipe"), &base_id_string);
        return false;
    }
}

java_enum! {
    pub GnomeCookingGnomeCook(GnomeCookingGnomeCookFields) "com.openrsc.server.plugins.authentic.minigames.gnomerestaurant.GnomeCooking$GnomeCook" [] {
        uncooked_id: i32,
        cooked_id: i32,
        burnt_id: i32,
        experience: i32,
        required_level: i32,
        messages: Array<Str>,
    }
    constants {
        GNOME_BATTA_DOUGH = 0 => |it| it.init(ItemId::GNOMEBATTA_DOUGH.id(), ItemId::GNOMEBATTA.id(), ItemId::BURNT_GNOMEBATTA.id(), 120, 1, &arr!([s("You cook the gnome batta in the oven..."), s("You remove the gnome batta from the oven"), s("You accidentally burn the gnome batta")]));
        GNOME_BOWL_DOUGH = 1 => |it| it.init(ItemId::GNOMEBOWL_DOUGH.id(), ItemId::GNOMEBOWL.id(), ItemId::BURNT_GNOMEBOWL.id(), 120, 1, &arr!([s("You cook the gnome bowl in the oven..."), s("You remove the gnome bowl from the oven"), s("You accidentally burn the gnome bbowl")]));
        GNOME_CRUNCHIE_DOUGH = 2 => |it| it.init(ItemId::GNOMECRUNCHIE_DOUGH.id(), ItemId::GNOMECRUNCHIE.id(), ItemId::BURNT_GNOMECRUNCHIE.id(), 120, 1, &arr!([s("You cook the gnome crunchie in the oven..."), s("You remove the gnome crunchie from the oven"), s("You accidentally burn the gnome crunchie")]));
        GNOME_BATTA_ALREADY_COOKED = 3 => |it| it.init(ItemId::GNOMEBATTA.id(), ItemId::GNOMEBATTA.id(), ItemId::BURNT_GNOMEBATTA.id(), 120, 1, &arr!([s("You cook the gnome batta in the oven..."), s("You remove the gnome batta from the oven"), s("You accidentally burn the gnome batta")]));
        GNOME_BOWL_ALREADY_COOKED = 4 => |it| it.init(ItemId::GNOMEBOWL.id(), ItemId::GNOMEBOWL.id(), ItemId::BURNT_GNOMEBOWL.id(), 120, 1, &arr!([s("You cook the gnome bowl in the oven..."), s("You remove the gnome bowl from the oven"), s("You accidentally burn the gnome bbowl")]));
    }
}

impl GnomeCookingGnomeCook {
    pub fn init(&self, uncooked_id: i32, cooked_id: i32, burnt_id: i32, experience: i32, reqlevel: i32, cooking_messages: &Array<Str>) {
        self.f().uncooked_id.set(uncooked_id);
        self.f().cooked_id.set(cooked_id);
        self.f().burnt_id.set(burnt_id);
        self.f().experience.set(experience);
        self.f().required_level.set(reqlevel);
        self.f().messages.set(cooking_messages.clone());
    }
}
