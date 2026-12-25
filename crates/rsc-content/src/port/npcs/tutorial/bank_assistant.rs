// Translated from com.openrsc.server.plugins.authentic.npcs.tutorial.BankAssistant by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BankAssistant(BankAssistantFields): Obj, "com.openrsc.server.plugins.authentic.npcs.tutorial.BankAssistant" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| BankAssistant::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| BankAssistant::of(this).block_talk_npc(player, n);
    }
}

impl BankAssistant {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Hello welcome to the bank of runescape"), s("You can deposit your items in banks"), s("This allows you to own much more equipment"), s("Than can be fitted in your inventory"), s("It will also keep your items safe"), s("So you won't lose them when you die"), s("You can withdraw deposited items from any bank in the world")])).await;
            if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) == 55 {
                Functions::say_3(player, n, &arr!([s("Can I access my bank account please?")])).await;
                Functions::npcsay(player, n, &arr!([player.get_text(&s("BankersRegularCertainly"))])).await;
                player.set_accessing_bank(true);
                ActionSender::show_bank(player);
                player.get_cache().set(&s("tutorial"), 60);
            } else {
                Functions::npcsay(player, n, &arr!([s("Now proceed through the next door")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("Can I access my bank account please?"), s("Okay thankyou for your help")])).await;
                if menu == 0 {
                    Functions::npcsay(player, n, &arr!([player.get_text(&s("BankersRegularCertainly"))])).await;
                    player.set_accessing_bank(true);
                    ActionSender::show_bank(player);
                } else if menu == 1 {
                    Functions::npcsay(player, n, &arr!([s("Not a problem")])).await;
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::BANK_ASSISTANT.id();
    }
}
