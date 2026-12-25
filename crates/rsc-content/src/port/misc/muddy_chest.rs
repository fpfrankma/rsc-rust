// Translated from com.openrsc.server.plugins.authentic.misc.MuddyChest by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub MuddyChest(MuddyChestFields): Obj, "com.openrsc.server.plugins.authentic.misc.MuddyChest" [OpLocTrigger, UseLocTrigger] {
        muddy_chest: i32,
        muddy_chest_open: i32,
    }
    methods {
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| MuddyChest::of(this).on_op_loc(player, obj, command);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| MuddyChest::of(this).on_use_loc(player, obj, item);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| MuddyChest::of(this).block_op_loc(player, obj, command);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| MuddyChest::of(this).block_use_loc(player, obj, item);
    }
}

impl MuddyChest {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().muddy_chest.set(222);
        self.f().muddy_chest_open.set(221);
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 222 {
                player.message(&s("the chest is locked"));
            }
        })
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 222 && item.get_catalog_id() == ItemId::MUDDY_KEY.id() {
                if player.get_carried_items().remove(&Item::new(ItemId::MUDDY_KEY.id())) == -1 {
                    return;
                }
                let respawn_time: i32 = 3000;
                player.message(&s("you unlock the chest with your key"));
                Functions::changeloc_3(obj, respawn_time, 221);
                player.message(&s("You find some treasure in the chest"));
                Functions::give(player, ItemId::UNCUT_RUBY.id(), 1);
                Functions::give(player, ItemId::MITHRIL_BAR.id(), 1);
                Functions::give(player, ItemId::LAW_RUNE.id(), 2);
                Functions::give(player, ItemId::ANCHOVIE_PIZZA.id(), 1);
                Functions::give(player, ItemId::MITHRIL_DAGGER.id(), 1);
                Functions::give(player, ItemId::COINS.id(), 50);
                Functions::give(player, ItemId::DEATH_RUNE.id(), 2);
                Functions::give(player, ItemId::CHAOS_RUNE.id(), 10);
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 222;
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == 222 && item.get_catalog_id() == ItemId::MUDDY_KEY.id();
    }
}
