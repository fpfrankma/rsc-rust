// Translated from com.openrsc.server.plugins.authentic.npcs.varrock.AuburysRunes by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub AuburysRunes(AuburysRunesFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.varrock.AuburysRunes" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| AuburysRunes::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| AuburysRunes::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| AuburysRunes::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| AuburysRunes::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| AuburysRunes::of(this).on_talk_npc(player, n);
        OP_NPC_TRIGGER_ON_OP_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Str) -> Later<'b, ()> = |this, player, n, command| AuburysRunes::of(this).on_op_npc(player, n, command);
        OP_NPC_TRIGGER_BLOCK_OP_NPC: fn(&Obj, &Player, &Npc, &Str) -> bool = |this, player, n, command| AuburysRunes::of(this).block_op_npc(player, n, command);
    }
}

impl AuburysRunes {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 3000, 100, 70, 2, &arr!([Item::new_int_int(ItemId::FIRE_RUNE.id(), 50), Item::new_int_int(ItemId::WATER_RUNE.id(), 50), Item::new_int_int(ItemId::AIR_RUNE.id(), 50), Item::new_int_int(ItemId::EARTH_RUNE.id(), 50), Item::new_int_int(ItemId::MIND_RUNE.id(), 50), Item::new_int_int(ItemId::BODY_RUNE.id(), 50)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::AUBURY.id();
    }
    pub fn get_shops(&self, world: &World) -> Array<Shop> {
        return arr!([self.f().shop.get()]);
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn get_shop(&self) -> Shop {
        return self.f().shop.get();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let menu: List<Str> = List::<Str>::new();
            menu.add(&s("Yes please"));
            menu.add(&s("Oh it's a rune shop. No thank you, then."));
            Functions::npcsay(player, n, &arr!([s("Do you want to buy some runes?")])).await;
            let opt: i32 = Functions::multi_4(player, n, false, &menu.to_array()).await;
            if opt == 0 {
                Functions::say_3(player, n, &arr!([s("Yes Please")])).await;
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            } else if opt == 1 {
                Functions::say_3(player, n, &arr!([s("Oh it's a rune shop. No thank you, then")])).await;
                Functions::npcsay(player, n, &arr!([s("Well if you find someone who does want runes,"), s("send them my way")])).await;
            } else if opt == 2 {
            }
        })
    }
    pub fn on_op_npc<'a>(&'a self, player: &'a Player, n: &'a Npc, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            let aubury: Npc = player.get_world().get_npc_5(n.get_id(), player.get_x() - 2, player.get_x() + 2, player.get_y() - 2, player.get_y() + 2);
            if aubury.is_null() {
                return;
            }
        })
    }
    pub fn block_op_npc(&self, player: &Player, n: &Npc, command: &Str) -> bool {
        let runecraft: bool = false;
        let trade: bool = command.equals_ignore_case(&s("Trade"));
        return n.get_id() == NpcId::AUBURY.id() && (runecraft || trade);
    }
}
