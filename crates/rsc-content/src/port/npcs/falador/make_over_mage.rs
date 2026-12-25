// Translated from com.openrsc.server.plugins.authentic.npcs.falador.MakeOverMage by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub MakeOverMage(MakeOverMageFields): Obj, "com.openrsc.server.plugins.authentic.npcs.falador.MakeOverMage" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| MakeOverMage::of(this).on_talk_npc(player, npc);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| MakeOverMage::of(this).block_talk_npc(player, n);
    }
}

impl MakeOverMage {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_cache().has_key(&s("ogre_makeover_voucher")) {
                return;
            }
            MakeOverMage::make_over_mage_authentic_dialogue(player, npc).await;
        })
    }
    pub fn make_over_mage_authentic_dialogue<'a>(player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, npc, &arr!([s("Are you happy with your looks?"), s("If not I can change them for the cheap cheap price"), s("Of 3000 coins")])).await;
            let opt: i32 = Functions::multi_3(player, npc, &arr!([s("I'm happy with how I look thank you"), s("Yes change my looks please")])).await;
            if opt == 1 {
                if !Functions::ifheld_3(player, ItemId::COINS.id(), 3000) {
                    Functions::say_3(player, npc, &arr!([s("I'll just go and get the cash")])).await;
                } else {
                    if player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 3000)) == -1 {
                        return;
                    }
                    ActionSender::send_appearance_screen(player);
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::MAKE_OVER_MAGE.id();
    }
}
