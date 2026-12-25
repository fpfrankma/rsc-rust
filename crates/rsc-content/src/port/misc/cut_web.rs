// Translated from com.openrsc.server.plugins.authentic.misc.CutWeb by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub CutWeb(CutWebFields): Obj, "com.openrsc.server.plugins.authentic.misc.CutWeb" [UseBoundTrigger, OpBoundTrigger] {
    }
    methods {
        USE_BOUND_TRIGGER_BLOCK_USE_BOUND: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| CutWeb::of(this).block_use_bound(player, obj, item);
        USE_BOUND_TRIGGER_ON_USE_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| CutWeb::of(this).on_use_bound(player, obj, item);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| CutWeb::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| CutWeb::of(this).on_op_bound(player, obj, click);
    }
}

impl CutWeb {
    #[allow(non_snake_case)]
    pub fn WEB() -> &'static Field<i32> {
        static_field!(i32 = 24)
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_use_bound(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == CutWeb::WEB().get();
    }
    pub fn on_use_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == CutWeb::WEB().get() {
                let def: ItemDefinition = item.get_def(&player.get_world());
                let name: Str = def.get_name().to_lower_case();
                if name.contains(&s("staff")) || name.contains(&s("bow")) || name.contains(&s("cythe")) || def.get_wield_position() != 4 && item.get_catalog_id() != ItemId::KNIFE.id() {
                    player.message(&s("Nothing interesting happens"));
                    return;
                }
                Functions::mes(&arr!([s("You try to destroy the web...")]));
                Functions::delay_1(3).await;
                if Formulae::cut_web() {
                    player.message(&s("You slice through the web"));
                    ActionSender::send_sound(player, &s("combat1"));
                    Functions::changeloc_3(obj, 30000, 16);
                } else {
                    player.message(&s("You fail to cut through it"));
                    Functions::delay().await;
                }
            }
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return false;
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            let mut can_cut: bool = false;
            if !can_cut {
                let mut inventory_item: Item = null();
                {
                    let mut i: i32 = 0;
                    while i < player.get_carried_items().get_inventory().size() {
                        inventory_item = player.get_carried_items().get_inventory().get(i);
                        if !inventory_item.is_null() && inventory_item.get_def(&player.get_world()).get_wield_position() == 4 {
                            can_cut = true;
                        }
                        i += 1;
                    }
                }
                if !can_cut {
                    if player.get_carried_items().has_catalog_id(ItemId::KNIFE.id()) {
                        can_cut = true;
                    }
                }
            }
            if can_cut {
                Functions::mes(&arr!([s("You try to destroy the web...")]));
                Functions::delay_1(3).await;
                if Formulae::cut_web() {
                    player.message(&s("You slice through the web"));
                    Functions::delay().await;
                    Functions::delloc(obj);
                    Functions::addloc_3(&obj.get_world(), &obj.get_loc(), 30000);
                } else {
                    player.message(&s("You fail to cut through it"));
                    Functions::delay().await;
                }
            } else {
                player.message(&s("Nothing interesting happens"));
                Functions::delay().await;
            }
        })
    }
}
