// Translated from com.openrsc.server.plugins.authentic.quests.members.digsite.DigsiteWinch by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DigsiteWinch(DigsiteWinchFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.digsite.DigsiteWinch" [OpLocTrigger, UseLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| DigsiteWinch::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| DigsiteWinch::of(this).on_op_loc(player, obj, command);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| DigsiteWinch::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| DigsiteWinch::of(this).on_use_loc(player, obj, item);
    }
}

impl DigsiteWinch {
    #[allow(non_snake_case)]
    pub fn WINCH() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([1095, 1053]))
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return Functions::in_array(obj.get_id(), &DigsiteWinch::WINCH().get());
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::in_array(obj.get_id(), &DigsiteWinch::WINCH().get()) {
                match player.get_quest_stage(ServerConstantsQuests::DIGSITE) {
                    -1 => {
                        player.player_server_message(MessageType::QUEST, &s("You find yourself in a cavern..."));
                        player.teleport(19, 3385);
                    }
                    0 | 1 | 2 | 3 | 4 | 5 | 6 => {
                        if obj.get_id() == DigsiteWinch::WINCH().get().at(0) {
                            if !player.get_cache().has_key(&s("digsite_winshaft")) {
                                self.handle_cant_use_winch(player, obj).await;
                            } else if !player.get_cache().has_key(&s("winch_rope_1")) {
                                player.player_server_message(MessageType::QUEST, &s("You operate the winch"));
                                player.message(&s("The bucket descends, but does not reach the bottom"));
                                Functions::say_3(player, &null(), &arr!([s("Hey I think I could fit down here..."), s("I need something to help me get all the way down")])).await;
                            } else {
                                if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 10 {
                                    player.message(&s("You need an agility level of 10 to do this"));
                                    return;
                                }
                                Functions::mes(&arr!([s("You try to climb down the rope")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("You lower yourself into the shaft")]));
                                Functions::delay_1(3).await;
                                player.inc_exp(Skill::AGILITY().get().id().unwrap(), 20, true);
                                player.teleport(26, 3346);
                                player.player_server_message(MessageType::QUEST, &s("You find yourself in a cavern..."));
                            }
                        } else if obj.get_id() == DigsiteWinch::WINCH().get().at(1) {
                            if !player.get_cache().has_key(&s("digsite_winshaft")) {
                                self.handle_cant_use_winch(player, obj).await;
                            } else if !player.get_cache().has_key(&s("winch_rope_2")) {
                                player.player_server_message(MessageType::QUEST, &s("You operate the winch"));
                                player.message(&s("The bucket descends, but does not reach the bottom"));
                                Functions::say_3(player, &null(), &arr!([s("Hey I think I could fit down here..."), s("I need something to help me get all the way down")])).await;
                            } else {
                                if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 10 {
                                    player.message(&s("You need an agility level of 10 to do this"));
                                    return;
                                }
                                Functions::mes(&arr!([s("You try to climb down the rope")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("You lower yourself into the shaft")]));
                                Functions::delay_1(3).await;
                                player.inc_exp(Skill::AGILITY().get().id().unwrap(), 20, true);
                                if player.get_quest_stage(ServerConstantsQuests::DIGSITE) >= 6 {
                                    player.teleport(19, 3385);
                                } else {
                                    player.teleport(19, 3337);
                                }
                                player.player_server_message(MessageType::QUEST, &s("You find yourself in a cavern..."));
                            }
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return Functions::in_array(obj.get_id(), &DigsiteWinch::WINCH().get()) && item.get_catalog_id() == ItemId::ROPE.id();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::in_array(obj.get_id(), &DigsiteWinch::WINCH().get()) && item.get_catalog_id() == ItemId::ROPE.id() {
                if obj.get_id() == DigsiteWinch::WINCH().get().at(0) {
                    if player.get_cache().has_key(&s("digsite_winshaft")) {
                        if !player.get_cache().has_key(&s("winch_rope_1")) {
                            player.message(&s("You tie the rope to the bucket"));
                            player.get_cache().store(&s("winch_rope_1"), Some(true));
                            player.get_carried_items().remove(&Item::new(ItemId::ROPE.id()));
                        } else {
                            player.message(&s("There is already a rope tied to this bucket"));
                        }
                    } else {
                        Functions::say_3(player, &null(), &arr!([s("Err... I have no idea why I am doing this !")])).await;
                    }
                } else if obj.get_id() == DigsiteWinch::WINCH().get().at(1) {
                    if player.get_cache().has_key(&s("digsite_winshaft")) {
                        if !player.get_cache().has_key(&s("winch_rope_2")) {
                            player.message(&s("You tie the rope to the bucket"));
                            player.get_cache().store(&s("winch_rope_2"), Some(true));
                            player.get_carried_items().remove(&Item::new(ItemId::ROPE.id()));
                        } else {
                            player.message(&s("There is already a rope tied to this bucket"));
                        }
                    } else {
                        Functions::say_3(player, &null(), &arr!([s("Err... I have no idea why I am doing this !")])).await;
                    }
                }
            }
        })
    }
    pub fn handle_cant_use_winch<'a>(&'a self, player: &'a Player, obj: &'a GameObject) -> Later<'a, ()> {
        Box::pin(async move {
            let mut workman_was_spawned: bool = false;
            let mut workman: Npc = Functions::ifnearvisnpc(player, NpcId::WORKMAN.id(), 5);
            if workman.is_null() {
                workman = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::WORKMAN.id(), player.get_x(), player.get_y(), 60000);
                workman_was_spawned = true;
            } else {
                workman_was_spawned = false;
                workman.reset_path();
                workman.teleport(player.get_x(), player.get_y());
            }
            Functions::npcsay(player, &workman, &arr!([s("Sorry, this area is private")])).await;
            workman.teleport(player.get_x() + (if obj.get_id() == DigsiteWinch::WINCH().get().at(0) { 1 } else { -1 }), player.get_y());
            Functions::npcsay(player, &workman, &arr!([s("The only way you'll get to use these"), s("Is by impressing the expert"), s("Up at the centre"), s("Find something worthwhile..."), s("And he might let you use the winches"), s("Until then, get lost !")])).await;
            if workman_was_spawned {
                workman.remove();
            }
        })
    }
}
