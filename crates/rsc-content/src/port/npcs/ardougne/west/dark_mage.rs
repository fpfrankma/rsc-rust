// Translated from com.openrsc.server.plugins.authentic.npcs.ardougne.west.DarkMage by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DarkMage(DarkMageFields): Obj, "com.openrsc.server.plugins.authentic.npcs.ardougne.west.DarkMage" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| DarkMage::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| DarkMage::of(this).block_talk_npc(player, n);
    }
}

impl DarkMage {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::DARK_MAGE.id() {
                Functions::say_3(player, n, &arr!([s("hello there")])).await;
                Functions::npcsay(player, n, &arr!([s("why do do you interupt me traveller?")])).await;
                if player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) != -1 {
                    Functions::say_3(player, n, &arr!([s("i'm just looking around")])).await;
                    Functions::npcsay(player, n, &arr!([s("there's nothing to see here"), s("just despair and death")])).await;
                    return;
                }
                Functions::say_3(player, n, &arr!([s("i just wondered what you're doing?")])).await;
                Functions::npcsay(player, n, &arr!([s("i experiment with dark magic"), s("it's a dangerous craft")])).await;
                if player.get_carried_items().has_catalog_id_2(ItemId::STAFF_OF_IBAN_BROKEN.id(), &Optional::of(&Some(false))) {
                    Functions::say_3(player, n, &arr!([s("could you fix this staff?")])).await;
                    player.message(&s("you show the mage your staff of iban"));
                    Functions::npcsay(player, n, &arr!([s("almighty zamorak! the staff of iban!")])).await;
                    Functions::say_3(player, n, &arr!([s("can you fix it?")])).await;
                    Functions::npcsay(player, n, &arr!([s("this truly is dangerous magic traveller"), s("i can fix it, but it will cost you"), s("the process could kill me")])).await;
                    Functions::say_3(player, n, &arr!([s("how much?")])).await;
                    Functions::npcsay(player, n, &arr!([s("200,000 gold pieces, not a penny less")])).await;
                    let menu: i32 = Functions::multi_3(player, n, &arr!([s("no chance, that's ridiculous"), s("ok then")])).await;
                    if menu == 0 {
                        Functions::npcsay(player, n, &arr!([s("fine by me")])).await;
                    } else if menu == 1 {
                        if !Functions::ifheld_3(player, ItemId::COINS.id(), 200000) {
                            player.message(&s("you don't have enough money"));
                            Functions::say_3(player, n, &arr!([s("oops, i'm a bit short")])).await;
                        } else {
                            Functions::mes(&arr!([s("you give the mage 200,000 coins")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("and the staff of iban")]));
                            Functions::delay_1(3).await;
                            if player.get_carried_items().remove_items(&arr!([Item::new_int_int(ItemId::COINS.id(), 200000), Item::new(ItemId::STAFF_OF_IBAN_BROKEN.id())])) {
                                player.message(&s("the mage fixes the staff and returns it to you"));
                                Functions::give(player, ItemId::STAFF_OF_IBAN.id(), 1);
                                Functions::say_3(player, n, &arr!([s("thanks mage")])).await;
                                Functions::npcsay(player, n, &arr!([s("you be carefull with that thing")])).await;
                            }
                        }
                    }
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::DARK_MAGE.id();
    }
}
