// Translated from com.openrsc.server.plugins.authentic.misc.Sheep by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Sheep(SheepFields): Obj, "com.openrsc.server.plugins.authentic.misc.Sheep" [UseNpcTrigger] {
    }
    methods {
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| Sheep::of(this).block_use_npc(player, npc, item);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, npc, item| Sheep::of(this).on_use_npc(player, npc, item);
    }
}

impl Sheep {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return npc.get_id() == NpcId::SHEEP.id() && item.get_catalog_id() == ItemId::SHEARS.id();
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            npc.reset_path();
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_shear(player, item).await;
        })
    }
    pub fn batch_shear<'a>(&'a self, player: &'a Player, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::thinkbubble(item);
            player.message(&s("You attempt to shear the sheep"));
            if Functions::random(0, 4) != 0 {
                player.message(&s("You get some wool"));
                Functions::give(player, ItemId::WOOL.id(), 1);
            } else {
                player.message(&s("The sheep manages to get away from you!"));
                return;
            }
            Functions::delay_1(2).await;
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                self.batch_shear(player, item).await;
            }
        })
    }
}
