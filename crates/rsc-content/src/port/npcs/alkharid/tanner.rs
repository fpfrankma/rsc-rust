// Translated from com.openrsc.server.plugins.authentic.npcs.alkharid.Tanner by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Tanner(TannerFields): Obj, "com.openrsc.server.plugins.authentic.npcs.alkharid.Tanner" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Tanner::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Tanner::of(this).block_talk_npc(player, n);
    }
}

impl Tanner {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Greetings friend I'm a manufacturer of leather")])).await;
            let option: i32 = Functions::multi_4(player, n, false, &arr!([s("Can I buy some leather then?"), s("Here's some cow hides, can I buy some leather now?"), s("Leather is rather weak stuff")])).await;
            match option {
                0 => {
                    Functions::say_3(player, n, &arr!([s("Can I buy some leather then?")])).await;
                    Functions::npcsay(player, n, &arr!([s("I make leather from cow hides"), s("Bring me some of them and a gold coin per hide")])).await;
                }
                1 => {
                    Functions::say_3(player, n, &arr!([s("Here's some cow hides, Can I buy some leather")])).await;
                    Functions::npcsay(player, n, &arr!([s("Ok")])).await;
                    loop {
                        Functions::delay().await;
                        if player.get_carried_items().get_inventory().count_id(ItemId::COW_HIDE.id()) < 1 {
                            Functions::say_3(player, n, &arr!([s("I don't have any cow hides left now")])).await;
                            break;
                        } else if player.get_carried_items().get_inventory().count_id(ItemId::COINS.id()) < 1 {
                            Functions::say_3(player, n, &arr!([s("I don't have any coins left now")])).await;
                            break;
                        } else if player.get_carried_items().remove(&Item::new(ItemId::COW_HIDE.id())) > -1 && player.get_carried_items().remove(&Item::new(ItemId::COINS.id())) > -1 {
                            player.message(&s("You swap a cow hide for a piece of leather"));
                            Functions::give(player, ItemId::LEATHER.id(), 1);
                        } else {
                            break;
                        }
                    }
                }
                2 => {
                    Functions::say_3(player, n, &arr!([s("Leather is rather weak stuff")])).await;
                    Functions::npcsay(player, n, &arr!([s("Well yes if all you're concerned with how much it will protect you in a fight")])).await;
                }
                _ => {}
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::TANNER.id();
    }
}
