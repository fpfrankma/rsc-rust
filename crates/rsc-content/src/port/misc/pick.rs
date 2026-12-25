// Translated from com.openrsc.server.plugins.authentic.misc.Pick by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Pick(PickFields): Obj, "com.openrsc.server.plugins.authentic.misc.Pick" [OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| Pick::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, object, command| Pick::of(this).on_op_loc(player, object, command);
    }
}

impl Pick {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return command.equals(&s("pick")) || obj.get_id() == 313;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, object: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            match object.get_id() {
                72 => {
                    self.handle_crop_pickup(player, ItemId::GRAIN.id(), &s("You get some grain")).await;
                }
                191 => {
                    self.handle_crop_pickup(player, ItemId::POTATO.id(), &s("You pick a potato")).await;
                }
                313 => {
                    self.handle_crop_pickup(player, ItemId::FLAX.id(), &s("You uproot a flax plant")).await;
                }
                _ => {
                    player.message(&s("Nothing interesting happens"));
                }
            }
        })
    }
    pub fn handle_crop_pickup<'a>(&'a self, player: &'a Player, obj_id: i32, pick_message: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_crop_pickup(player, obj_id, pick_message).await;
        })
    }
    pub fn batch_crop_pickup<'a>(&'a self, player: &'a Player, obj_id: i32, pick_message: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            player.player_server_message(MessageType::QUEST, pick_message);
            Functions::give(player, obj_id, 1);
            player.play_sound(&s("potato"));
            if player.get_carried_items().get_inventory().full() {
                return;
            }
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                Functions::delay().await;
                self.batch_crop_pickup(player, obj_id, pick_message).await;
            }
        })
    }
}
