// Translated from com.openrsc.server.plugins.AbstractShop by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub AbstractShop(AbstractShopFields): Obj, "com.openrsc.server.plugins.AbstractShop" [OpNpcTrigger, TalkNpcTrigger] {
    }
    methods {
        OP_NPC_TRIGGER_ON_OP_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Str) -> Later<'b, ()> = |this, player, n, command| AbstractShop::of(this).abstract_shop_on_op_npc(player, n, command);
        OP_NPC_TRIGGER_BLOCK_OP_NPC: fn(&Obj, &Player, &Npc, &Str) -> bool = |this, player, n, command| AbstractShop::of(this).abstract_shop_block_op_npc(player, n, command);
    }
}

impl AbstractShop {
    pub fn init(&self) {
    }
    pub fn get_shops(&self, world: &World) -> Array<Shop> {
        match self.find::<fn(&Obj, &World) -> Array<Shop>>(ABSTRACT_SHOP_GET_SHOPS) {
            Some(found) => found(self.obj_ref(), world),
            None => missing("plugins.AbstractShop.getShops(com.openrsc.server.model.world.World)"),
        }
    }
    pub fn is_members(&self) -> bool {
        match self.find::<fn(&Obj) -> bool>(ABSTRACT_SHOP_IS_MEMBERS) {
            Some(found) => found(self.obj_ref()),
            None => missing("plugins.AbstractShop.isMembers()"),
        }
    }
    pub fn get_shop(&self) -> Shop {
        match self.find::<fn(&Obj) -> Shop>(ABSTRACT_SHOP_GET_SHOP) {
            Some(found) => found(self.obj_ref()),
            None => missing("plugins.AbstractShop.getShop()"),
        }
    }
    pub fn on_op_npc<'a>(&'a self, player: &'a Player, n: &'a Npc, command: &'a Str) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Str) -> Later<'b, ()>>(OP_NPC_TRIGGER_ON_OP_NPC) {
            Some(found) => found(self.obj_ref(), player, n, command),
            None => self.abstract_shop_on_op_npc(player, n, command),
        }
    }
    pub fn abstract_shop_on_op_npc<'a>(&'a self, player: &'a Player, n: &'a Npc, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            let store_owner: Npc = player.get_world().get_npc_5(n.get_id(), player.get_x() - 2, player.get_x() + 2, player.get_y() - 2, player.get_y() + 2);
            if store_owner.is_null() {
                return;
            }
            if !player.get_world().get_server().get_config().f().member_world.get() && player.get_world().get_server().get_entity_handler().get_npc_def(n.get_id()).is_members() {
                player.message(&s("you must be on a members' world to do that"));
                return;
            }
        })
    }
    pub fn block_op_npc(&self, player: &Player, n: &Npc, command: &Str) -> bool {
        match self.find::<fn(&Obj, &Player, &Npc, &Str) -> bool>(OP_NPC_TRIGGER_BLOCK_OP_NPC) {
            Some(found) => found(self.obj_ref(), player, n, command),
            None => self.abstract_shop_block_op_npc(player, n, command),
        }
    }
    pub fn abstract_shop_block_op_npc(&self, player: &Player, n: &Npc, command: &Str) -> bool {
        return self.up::<TalkNpcTrigger>().block_talk_npc(player, n);
    }
}
