// Translated from com.openrsc.server.plugins.authentic.misc.SinisterChest by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SinisterChest(SinisterChestFields): Obj, "com.openrsc.server.plugins.authentic.misc.SinisterChest" [OpLocTrigger, UseLocTrigger] {
        sinister_chest: i32,
        sinister_chest_open: i32,
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| SinisterChest::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| SinisterChest::of(this).on_op_loc(player, obj, command);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| SinisterChest::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| SinisterChest::of(this).on_use_loc(player, obj, item);
    }
}

impl SinisterChest {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().sinister_chest.set(645);
        self.f().sinister_chest_open.set(644);
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 645;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 645 {
                player.message(&s("the chest is locked"));
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return item.get_catalog_id() == ItemId::SINISTER_KEY.id() && obj.get_id() == 645;
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::SINISTER_KEY.id() && obj.get_id() == 645 {
                if player.get_carried_items().remove(&Item::new(ItemId::SINISTER_KEY.id())) == -1 {
                    return;
                }
                let respawn_time: i32 = 3000;
                player.message(&s("you unlock the chest with your key"));
                Functions::changeloc_3(obj, respawn_time, 644);
                player.message(&s("A foul gas seeps from the chest"));
                player.message(&s("You find a lot of herbs in the chest"));
                Functions::give(player, ItemId::UNIDENTIFIED_HARRALANDER.id(), 2);
                Functions::give(player, ItemId::UNIDENTIFIED_RANARR_WEED.id(), 3);
                Functions::give(player, ItemId::UNIDENTIFIED_IRIT_LEAF.id(), 1);
                Functions::give(player, ItemId::UNIDENTIFIED_AVANTOE.id(), 1);
                Functions::give(player, ItemId::UNIDENTIFIED_KWUARM.id(), 1);
                Functions::give(player, ItemId::UNIDENTIFIED_TORSTOL.id(), 1);
                player.start_poison_event();
                let poison_event: PoisonEvent = player.get_attribute_2(&s("poisonEvent"), &null::<PoisonEvent>());
                poison_event.set_poison_power(68);
            }
        })
    }
}
