// Translated from com.openrsc.server.plugins.authentic.misc.Sleeping by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Sleeping(SleepingFields): Obj, "com.openrsc.server.plugins.authentic.misc.Sleeping" [OpLocTrigger, OpInvTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, owner, object, command| Sleeping::of(this).on_op_loc(owner, object, command);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| Sleeping::of(this).block_op_loc(player, obj, command);
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| Sleeping::of(this).on_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| Sleeping::of(this).block_op_inv(player, inv_index, item, command);
    }
}

impl Sleeping {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_op_loc<'a>(&'a self, owner: &'a Player, object: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if command.equals_ignore_case(&s("rest")) || command.equals_ignore_case(&s("sleep")) || command.equals_ignore_case(&s("lie in")) {
                ActionSender::send_enter_sleep(owner);
                if object.get_id() == 1035 || object.get_id() == 1162 {
                    owner.start_sleep_event(false);
                } else {
                    owner.start_sleep_event(true);
                }
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return command.equals(&s("rest")) || command.equals(&s("sleep")) || command.equals(&s("lie in"));
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::SLEEPING_BAG.id() {
                ActionSender::send_enter_sleep(player);
                player.start_sleep_event(false);
            }
        })
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return item.get_catalog_id() == ItemId::SLEEPING_BAG.id();
    }
}
