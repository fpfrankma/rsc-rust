// Translated from com.openrsc.server.plugins.authentic.misc.Dummy by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Dummy(DummyFields): Obj, "com.openrsc.server.plugins.authentic.misc.Dummy" [OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| Dummy::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| Dummy::of(this).on_op_loc(player, obj, command);
    }
}

impl Dummy {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 49 || obj.get_id() == 562;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 49 {
                Functions::mes(&arr!([s("You swing at the dummy")]));
                Functions::delay_1(5).await;
                player.player_server_message(MessageType::QUEST, &s("You hit the dummy"));
                ActionSender::send_sound(player, &s("combat1"));
                if player.get_skills().get_level(Skill::ATTACK().get().id().unwrap()) <= 7 {
                    player.inc_exp(Skill::ATTACK().get().id().unwrap(), 20, true);
                } else {
                    player.player_server_message(MessageType::QUEST, &s("There is nothing more you can learn from hitting a dummy"));
                }
            } else if obj.get_id() == 562 {
                let mut grant_xp: bool = false;
                if player.get_cache().has_key(&s("combat_dummy")) {
                    if player.get_cache().get_int(&s("combat_dummy")) < 10 {
                        player.get_cache().set(&s("combat_dummy"), player.get_cache().get_int(&s("combat_dummy")) + 1);
                        grant_xp = true;
                    }
                } else {
                    player.get_cache().set(&s("combat_dummy"), 1);
                    grant_xp = true;
                }
                if grant_xp {
                    player.inc_exp(Skill::ATTACK().get().id().unwrap(), 200, true);
                }
                Functions::mes(&arr!([s("You swing at the dummy")]));
                Functions::delay_1(5).await;
                player.player_server_message(MessageType::QUEST, &s("You hit the dummy"));
                ActionSender::send_sound(player, &s("combat1"));
                if !grant_xp {
                    player.player_server_message(MessageType::QUEST, &s("There is nothing more you can learn from hitting this dummy"));
                }
            }
        })
    }
}
