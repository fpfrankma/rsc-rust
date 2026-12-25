// Translated from com.openrsc.server.plugins.authentic.minigames.fishingtrawler.InspectNet by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub InspectNet(InspectNetFields): Obj, "com.openrsc.server.plugins.authentic.minigames.fishingtrawler.InspectNet" [OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| InspectNet::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| InspectNet::of(this).on_op_loc(player, obj, command);
    }
}

impl InspectNet {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 1102 || obj.get_id() == 1101;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("you inspect the net")]));
            Functions::delay_1(3).await;
            let trawler: FishingTrawler = player.get_world().get_fishing_trawler(player);
            if !trawler.is_null() && trawler.is_net_broken() {
                player.message(&s("it's begining to rip"));
                if !player.get_carried_items().has_catalog_id_2(ItemId::ROPE.id(), &Optional::of(&Some(false))) {
                    player.message(&s("you'll need some rope to fix it"));
                    return;
                }
                Functions::mes(&arr!([s("you attempt to fix it with your rope")]));
                Functions::delay_1(3).await;
                if DataConversions::random(0, 1) == 0 {
                    player.message(&s("you manage to fix the net"));
                    player.get_carried_items().remove(&Item::new(ItemId::ROPE.id()));
                    trawler.set_net_broken(false);
                } else {
                    player.message(&s("but you fail in the harsh conditions"));
                }
            } else {
                player.message(&s("it is not damaged"));
            }
        })
    }
}
