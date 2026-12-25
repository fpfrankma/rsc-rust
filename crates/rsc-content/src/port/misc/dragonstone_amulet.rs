// Translated from com.openrsc.server.plugins.authentic.misc.DragonstoneAmulet by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DragonstoneAmulet(DragonstoneAmuletFields): Obj, "com.openrsc.server.plugins.authentic.misc.DragonstoneAmulet" [OpInvTrigger, UseLocTrigger] {
    }
    methods {
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| DragonstoneAmulet::of(this).block_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| DragonstoneAmulet::of(this).on_op_inv(player, inv_index, item, command);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| DragonstoneAmulet::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| DragonstoneAmulet::of(this).on_use_loc(player, obj, item);
    }
}

impl DragonstoneAmulet {
    pub const FOUNTAIN_OF_HEROES: i32 = 282;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return item.get_catalog_id() == ItemId::CHARGED_DRAGONSTONE_AMULET.id();
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() != ItemId::CHARGED_DRAGONSTONE_AMULET.id() {
                return;
            }
            let mut charges_remaining: i32 = -1;
            player.message(&s("You rub the amulet"));
            Functions::delay().await;
            player.message(&s("Where would you like to teleport to?"));
            let menu_options: Array<Str> = arr!([s("Edgeville"), s("Karamja"), s("Draynor village"), s("Al Kharid"), s("Nowhere")]);
            let menu_option: i32 = Functions::multi(player, &menu_options).await;
            if menu_option < 0 || menu_option >= menu_options.len() {
                return;
            }
            if player.get_location().wilderness_level() >= Constants::GLORY_TELEPORT_LIMIT || player.get_location().is_in_fisher_king_realm() || player.get_location().is_inside_grand_tree_ground() || player.get_location().in_mod_room() && !player.is_admin() {
                player.message(&s("A mysterious force blocks your teleport!"));
                player.message(&s("You can't use this teleport after level 30 wilderness"));
                return;
            }
            if player.get_carried_items().get_inventory().count_id(ItemId::ANA_IN_A_BARREL.id()) > 0 {
                Functions::mes(&arr!([s("You can't teleport while holding Ana,")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("It's just too difficult to concentrate.")]));
                Functions::delay_1(3).await;
                return;
            }
            if menu_option == 4 {
                player.message(&s("Nothing interesting happens"));
                return;
            }
            let carried_items: CarriedItems = player.get_carried_items();
            if player.get_location().in_karamja() && carried_items.has_catalog_id(ItemId::KARAMJA_RUM.id()) {
                let karamja_rum: Item = Item::new(ItemId::KARAMJA_RUM.id());
                loop {
                    if carried_items.remove(&karamja_rum) == -1 {
                        break;
                    }
                    if !(carried_items.has_catalog_id(ItemId::KARAMJA_RUM.id())) { break; }
                }
            }
            if carried_items.has_catalog_id(ItemId::PLAGUE_SAMPLE.id()) {
                player.message(&s("the plague sample is too delicate..."));
                player.message(&s("it disintegrates in the crossing"));
                let plague_sample: Item = Item::new(ItemId::PLAGUE_SAMPLE.id());
                loop {
                    if carried_items.remove(&plague_sample) == -1 {
                        break;
                    }
                    if !(carried_items.has_catalog_id(ItemId::PLAGUE_SAMPLE.id())) { break; }
                }
            }
            match menu_option {
                0 => {
                    player.teleport_3(226, 447, true);
                }
                1 => {
                    player.teleport_3(360, 696, true);
                }
                2 => {
                    player.teleport_3(214, 632, true);
                }
                3 => {
                    player.teleport_3(72, 696, true);
                }
                _ => {
                }
            }
            if !player.get_cache().has_key(&s("charged_ds_amulet")) {
                player.get_cache().set(&s("charged_ds_amulet"), 1);
                return;
            }
            let rub_count: i32 = player.get_cache().get_int(&s("charged_ds_amulet")) + 1;
            if rub_count < 4 {
                player.get_cache().put(&s("charged_ds_amulet"), &rub_count.obj());
                return;
            }
            player.get_cache().remove(&s("charged_ds_amulet"));
            let item_def: ItemDefinition = item.get_def(&player.get_world());
            if item.is_wielded() {
                item.set_wielded(false);
                player.update_worn_items(item_def.get_wield_position(), player.get_settings().get_appearance().get_sprite(item_def.get_wield_position()));
            }
            if carried_items.remove(&Item::new(ItemId::CHARGED_DRAGONSTONE_AMULET.id())) != -1 {
                carried_items.get_inventory().add(&Item::new(ItemId::DRAGONSTONE_AMULET.id()));
            }
            ActionSender::send_equipment_stats_2(player, item_def.get_wield_position());
            player.get_update_flags().set_appearance_changed(true);
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == DragonstoneAmulet::FOUNTAIN_OF_HEROES && item.get_catalog_id() == ItemId::DRAGONSTONE_AMULET.id();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == DragonstoneAmulet::FOUNTAIN_OF_HEROES && item.get_catalog_id() == ItemId::DRAGONSTONE_AMULET.id() {
                let mut repeat: i32 = 1;
                Functions::startbatch(repeat);
                self.batch_amulet_charge(player, item).await;
            }
        })
    }
    pub fn batch_amulet_charge<'a>(&'a self, player: &'a Player, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let mut item = item.clone();
            let inventory: Inventory = player.get_carried_items().get_inventory();
            item = inventory.get(inventory.get_last_index_by_id_2(item.get_catalog_id(), &Optional::of(&Some(false))));
            player.message(&s("You dip the amulet in the fountain"));
            Functions::delay_1(2).await;
            if player.get_carried_items().remove(&item) != -1 {
                inventory.add(&Item::new(ItemId::CHARGED_DRAGONSTONE_AMULET.id()));
            }
            Functions::mes(&arr!([s("You feel more power emanating from it than before")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("you can now rub this amulet to teleport")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("Though using it to much means you will need to recharge it")]));
            Functions::delay_1(3).await;
            player.message(&s("It now also means you can find more gems when mining"));
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                self.batch_amulet_charge(player, &item).await;
            }
        })
    }
}
