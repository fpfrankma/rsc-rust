// Translated from com.openrsc.server.plugins.authentic.npcs.alkharid.BorderGuard by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BorderGuard(BorderGuardFields): Obj, "com.openrsc.server.plugins.authentic.npcs.alkharid.BorderGuard" [TalkNpcTrigger, OpLocTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| BorderGuard::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| BorderGuard::of(this).block_talk_npc(player, n);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| BorderGuard::of(this).on_op_loc(player, obj, command);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| BorderGuard::of(this).block_op_loc(player, obj, command);
    }
}

impl BorderGuard {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_quest_stage(ServerConstantsQuests::PRINCE_ALI_RESCUE) == -1 || player.get_quest_stage(ServerConstantsQuests::PRINCE_ALI_RESCUE) == 3 {
                Functions::say_3(player, n, &arr!([s("Can I come through this gate?")])).await;
                Functions::npcsay(player, n, &arr!([s("You may pass for free, you are a friend of Al Kharid")])).await;
                player.message(&s("The gate swings open"));
                if player.get_x() > 91 {
                    player.teleport_3(90, 649, false);
                } else {
                    player.teleport_3(93, 649, false);
                }
                return;
            }
            Functions::say_3(player, n, &arr!([s("Can I come through this gate?")])).await;
            Functions::npcsay(player, n, &arr!([s("You must pay a toll of 10 gold coins to pass")])).await;
            let option: i32 = Functions::multi_4(player, n, false, &arr!([s("No thankyou, I'll walk round"), s("Who does my money go to?"), s("yes ok")])).await;
            match option {
                0 => {
                    Functions::say_3(player, n, &arr!([s("No thankyou")])).await;
                    Functions::npcsay(player, n, &arr!([s("Ok suit yourself")])).await;
                }
                1 => {
                    Functions::say_3(player, n, &arr!([s("Who does my money go to?")])).await;
                    Functions::npcsay(player, n, &arr!([s("The money goes to the city of Al Kharid")])).await;
                }
                2 => {
                    Functions::say_3(player, n, &arr!([s("Yes ok")])).await;
                    if player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 10)) > -1 {
                        player.message(&s("You pay the guard"));
                        Functions::npcsay(player, n, &arr!([s("You may pass")])).await;
                        player.message(&s("The gate swings open"));
                        if player.get_x() > 91 {
                            BorderGuard::walk_then_teleport(player, 92, 649, 91, 649, false).await;
                        } else {
                            BorderGuard::walk_then_teleport(player, 91, 649, 92, 649, false).await;
                        }
                    } else {
                        Functions::say_3(player, n, &arr!([s("Oh dear I don't actually seem to have enough money")])).await;
                    }
                }
                _ => {}
            }
        })
    }
    pub fn walk_then_teleport<'a>(player: &'a Player, x1: i32, y1: i32, x2: i32, y2: i32, bubble: bool) -> Later<'a, ()> {
        Box::pin(async move {
            player.walk(x1, y1);
            while !player.get_walking_queue().finished() {
                Functions::delay().await;
            }
            player.teleport_3(x2, y2, bubble);
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::BORDER_GUARD_ALKHARID.id() || n.get_id() == NpcId::BORDER_GUARD_LUMBRIDGE.id();
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 180 && command.equals(&s("open")) {
                player.message(&s("You need to talk to the border guard"));
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 180 && command.equals(&s("open"));
    }
}
