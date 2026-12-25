// Translated from com.openrsc.server.plugins.authentic.npcs.shilo.Yanni by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Yanni(YanniFields): Obj, "com.openrsc.server.plugins.authentic.npcs.shilo.Yanni" [TalkNpcTrigger, UseNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Yanni::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Yanni::of(this).on_talk_npc(player, n);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| Yanni::of(this).block_use_npc(player, npc, item);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, npc, item| Yanni::of(this).on_use_npc(player, npc, item);
    }
}

impl Yanni {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::YANNI.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let mut count_items_interest: i32 = 0;
            if n.get_id() == NpcId::YANNI.id() {
                Functions::say_3(player, n, &arr!([s("Hello there!")])).await;
                Functions::npcsay(player, n, &arr!([s("Greetings Bwana!"), s("My name is Yanni and I buy and sell antiques "), s("and other interesting items."), s("If you have any interesting items that you might"), s("want to sell me, please let me see them and I'll"), s("offer you a fair price."), s("Would you like me to have a look at your items"), s("and give you a quote?")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("Yes please!"), s("Maybe some other time?")])).await;
                if menu == 0 {
                    Functions::npcsay(player, n, &arr!([s("Great Bwana!")])).await;
                    if player.get_carried_items().has_catalog_id_2(ItemId::BONE_KEY.id(), &Optional::of(&Some(false))) {
                        Functions::npcsay(player, n, &arr!([s("I'll give you 100 Gold for the Bone Key.")])).await;
                        count_items_interest += 1;
                    }
                    if player.get_carried_items().has_catalog_id_2(ItemId::STONE_PLAQUE.id(), &Optional::of(&Some(false))) {
                        Functions::npcsay(player, n, &arr!([s("I'll give you 100 Gold for the Stone-Plaque.")])).await;
                        count_items_interest += 1;
                    }
                    if player.get_carried_items().has_catalog_id_2(ItemId::TATTERED_SCROLL.id(), &Optional::of(&Some(false))) {
                        Functions::npcsay(player, n, &arr!([s("I'll give you 100 Gold for your tattered scroll")])).await;
                        count_items_interest += 1;
                    }
                    if player.get_carried_items().has_catalog_id_2(ItemId::CRUMPLED_SCROLL.id(), &Optional::of(&Some(false))) {
                        Functions::npcsay(player, n, &arr!([s("I'll give you 100 Gold for your crumpled scroll")])).await;
                        count_items_interest += 1;
                    }
                    if player.get_carried_items().has_catalog_id_2(ItemId::BERVIRIUS_TOMB_NOTES.id(), &Optional::of(&Some(false))) {
                        Functions::npcsay(player, n, &arr!([s("I'll give you 100 Gold for your Bervirius Tomb Notes.")])).await;
                        count_items_interest += 1;
                    }
                    if player.get_carried_items().has_catalog_id_2(ItemId::LOCATING_CRYSTAL.id(), &Optional::of(&Some(false))) {
                        Functions::npcsay(player, n, &arr!([s("WOW! I'll give you 500 Gold for your Locating Crystal!")])).await;
                        count_items_interest += 1;
                    }
                    if player.get_carried_items().has_catalog_id_2(ItemId::BEADS_OF_THE_DEAD.id(), &Optional::of(&Some(false))) {
                        Functions::npcsay(player, n, &arr!([s("Great I'll give you 1000 Gold for your Beads of the Dead.")])).await;
                        count_items_interest += 1;
                    }
                    if count_items_interest > 0 {
                        if count_items_interest > 1 {
                            Functions::npcsay(player, n, &arr!([s("Those are the items I am interested in Bwana.")])).await;
                        } else {
                            Functions::npcsay(player, n, &arr!([s("And that's the only item I am interested in.")])).await;
                        }
                        Functions::npcsay(player, n, &arr!([s("If you want to sell me those items, simply show them to me.")])).await;
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Sorry Bwana, you have nothing I am interested in.")])).await;
                    }
                } else if menu == 1 {
                    Functions::npcsay(player, n, &arr!([s("Sure thing."), s("Have a nice day Bwana.")])).await;
                }
            }
        })
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return npc.get_id() == NpcId::YANNI.id();
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::YANNI.id() {
                match ItemId::get_by_id(Some(item.get_catalog_id())).checked() {
                    ItemId::BONE_KEY => {
                        Functions::npcsay(player, npc, &arr!([s("Great item, here's 100 Gold for it.")])).await;
                        player.get_carried_items().remove(&Item::new(ItemId::BONE_KEY.id()));
                        Functions::give(player, ItemId::COINS.id(), 100);
                        player.message(&s("You sell the Bone Key."));
                    }
                    ItemId::STONE_PLAQUE => {
                        Functions::npcsay(player, npc, &arr!([s("Great item, here's 100 Gold for it.")])).await;
                        player.get_carried_items().remove(&Item::new(ItemId::STONE_PLAQUE.id()));
                        Functions::give(player, ItemId::COINS.id(), 100);
                        player.message(&s("You sell the Stone Plaque."));
                    }
                    ItemId::TATTERED_SCROLL => {
                        Functions::npcsay(player, npc, &arr!([s("Great item, here's 100 Gold for it.")])).await;
                        player.get_carried_items().remove(&Item::new(ItemId::TATTERED_SCROLL.id()));
                        Functions::give(player, ItemId::COINS.id(), 100);
                        player.message(&s("You sell the Tattered Scroll."));
                    }
                    ItemId::CRUMPLED_SCROLL => {
                        Functions::npcsay(player, npc, &arr!([s("Great item, here's 100 Gold for it.")])).await;
                        player.get_carried_items().remove(&Item::new(ItemId::CRUMPLED_SCROLL.id()));
                        Functions::give(player, ItemId::COINS.id(), 100);
                        player.message(&s("You sell the crumpled Scroll."));
                    }
                    ItemId::BERVIRIUS_TOMB_NOTES => {
                        Functions::npcsay(player, npc, &arr!([s("Great item, here's 100 Gold for it.")])).await;
                        player.get_carried_items().remove(&Item::new(ItemId::BERVIRIUS_TOMB_NOTES.id()));
                        Functions::give(player, ItemId::COINS.id(), 100);
                        player.message(&s("You sell the Bervirius Tomb Notes."));
                    }
                    ItemId::LOCATING_CRYSTAL => {
                        Functions::npcsay(player, npc, &arr!([s("Great item, here's 500 Gold for it.")])).await;
                        player.get_carried_items().remove(&Item::new(ItemId::LOCATING_CRYSTAL.id()));
                        Functions::give(player, ItemId::COINS.id(), 500);
                        player.message(&s("You sell the Locating Crystal."));
                    }
                    ItemId::BEADS_OF_THE_DEAD => {
                        Functions::npcsay(player, npc, &arr!([s("Great item, here's 1000 Gold for it.")])).await;
                        player.get_carried_items().remove(&Item::new(ItemId::BEADS_OF_THE_DEAD.id()));
                        Functions::give(player, ItemId::COINS.id(), 1000);
                        player.message(&s("You sell Beads of the Dead."));
                    }
                    _ => {
                        player.message(&s("Nothing interesting happens"));
                    }
                }
            }
        })
    }
}
