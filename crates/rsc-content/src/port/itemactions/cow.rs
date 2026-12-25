// Translated from com.openrsc.server.plugins.authentic.itemactions.Cow by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Cow(CowFields): Obj, "com.openrsc.server.plugins.authentic.itemactions.Cow" [UseNpcTrigger] {
    }
    methods {
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| Cow::of(this).block_use_npc(player, npc, item);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, npc, item| Cow::of(this).on_use_npc(player, npc, item);
    }
}

impl Cow {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return npc.get_id() == NpcId::COW_DAIRY.id() && item.get_catalog_id() == ItemId::BUCKET.id() || npc.get_id() == NpcId::COW_ATTACKABLE.id() && item.get_catalog_id() == ItemId::BUCKET.id();
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            npc.reset_path();
            Functions::thinkbubble(item);
            if player.get_carried_items().get_inventory().has_in_inventory(item.get_catalog_id()) {
                player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::MILK.id()));
            }
            Functions::mes(&arr!([s("You milk the cow")]));
            Functions::delay_1(5).await;
        })
    }
}
