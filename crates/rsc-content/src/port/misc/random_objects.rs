// Translated from com.openrsc.server.plugins.authentic.misc.RandomObjects by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub RandomObjects(RandomObjectsFields): Obj, "com.openrsc.server.plugins.authentic.misc.RandomObjects" [OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, object, command| RandomObjects::of(this).on_op_loc(player, object, command);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| RandomObjects::of(this).block_op_loc(player, obj, command);
    }
}

impl RandomObjects {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, object: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if command.equals(&s("search")) && object.get_id() == 17 {
                player.message(&s("You search the chest, but find nothing"));
                return;
            }
            match object.get_id() {
                79 => {
                    if command.equals(&s("close")) {
                        player.player_server_message(MessageType::QUEST, &s("You slide the cover back over the manhole"));
                        Functions::changeloc(object, &GameObject::new_5(&object.get_world(), &object.get_location(), 78, object.get_direction(), object.get_type()));
                    } else {
                        player.message(&s("Nothing interesting happens"));
                    }
                }
                78 => {
                    if command.equals(&s("open")) {
                        player.player_server_message(MessageType::QUEST, &s("You slide open the manhole cover"));
                        Functions::changeloc(object, &GameObject::new_5(&object.get_world(), &object.get_location(), 79, object.get_direction(), object.get_type()));
                    }
                }
                203 => {
                    if command.equals(&s("close")) {
                        Functions::changeloc(object, &GameObject::new_5(&object.get_world(), &object.get_location(), 202, object.get_direction(), object.get_type()));
                    } else {
                        player.message(&s("the coffin is empty."));
                    }
                }
                202 => {
                    Functions::changeloc(object, &GameObject::new_5(&object.get_world(), &object.get_location(), 203, object.get_direction(), object.get_type()));
                }
                613 => {
                    if object.get_x() != 384 || object.get_y() != 851 {
                        return;
                    }
                    if player.get_x() >= 386 {
                        Functions::mes(&arr!([s("You climb up onto the cart.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You nimbly jump from one side of the cart...")]));
                        Functions::delay_1(3).await;
                        player.teleport(383, 852);
                        player.player_server_message(MessageType::QUEST, &s("...to the other and climb down again."));
                        return;
                    }
                    if command.to_lower_case().equals(&s("search")) || player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == -1 {
                        Functions::mes(&arr!([s("It looks as if you can climb across.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You search the cart.")]));
                        Functions::delay_1(3).await;
                        if player.get_fatigue() >= 150000 {
                            player.message(&s("You are too fatigued to attempt climb across"));
                            return;
                        }
                        Functions::mes(&arr!([s("You may be able to climb across the cart.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("Would you like to try?")]));
                        Functions::delay_1(3).await;
                        let menu: i32 = Functions::multi(player, &arr!([s("Yes, I am am very nimble and agile!"), s("No, I am happy where I am thanks!")])).await;
                        if menu == 0 {
                            Functions::mes(&arr!([s("You climb up onto the cart")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("You nimbly jump from one side of the cart to the other.")]));
                            Functions::delay_1(3).await;
                            player.teleport(386, 852);
                            player.player_server_message(MessageType::QUEST, &s("And climb down again"));
                        } else if menu == 1 {
                            Functions::mes(&arr!([s("You think better of clambering over the cart, you might get dirty.")]));
                            Functions::delay_1(3).await;
                            Functions::say_3(player, &null(), &arr!([s("I'd probably have just scraped my knees up as well.")])).await;
                        }
                    } else {
                        Functions::mes(&arr!([s("You approach the cart and see undead creatures gathering by the village gates.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("There is a note attached to the cart.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("The note says,")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("@gre@Danger deadly green mist do not enter if you value your life")]));
                        Functions::delay_1(3).await;
                        let mosol: Npc = Functions::ifnearvisnpc(player, NpcId::MOSOL.id(), 15);
                        if !mosol.is_null() {
                            Functions::npcsay(player, &mosol, &arr!([s("You must be a maniac to go in there!")])).await;
                        }
                    }
                }
                643 => {
                    if object.get_x() != 416 || object.get_y() != 161 {
                        return;
                    }
                    player.message(&s("You twist the stone tile to one side"));
                    if player.get_quest_stage(ServerConstantsQuests::GRAND_TREE) == -1 {
                        Functions::delay_1(2).await;
                        player.message(&s("It reveals a ladder, you climb down"));
                        player.teleport_3(703, 3284, false);
                    } else {
                        player.message(&s("but nothing happens"));
                    }
                }
                417 => {
                    player.message(&s("you enter the cave"));
                    player.teleport(617, 3479);
                    player.message(&s("it leads downwards to the sewer"));
                }
                241 | 242 | 243 => {
                    Functions::mes(&arr!([s("You board the ship")]));
                    Functions::delay_1(3).await;
                    player.teleport_3(263, 660, false);
                    Functions::delay_1(4).await;
                    player.message(&s("The ship arrives at Port Sarim"));
                }
                1241 => {
                    if player.get_cache().has_key(&s("scotruth_to_chaos_altar")) {
                        player.message(&s("You step into the tunnel..."));
                        player.teleport_3(331, 213, false);
                        Functions::delay_1(4).await;
                        player.message(&s("And find your way into the wilderness"));
                    } else {
                        player.message(&s("You don't have permission to use this"));
                    }
                }
                1242 => {
                    player.message(&s("You enter the rowboat..."));
                    Functions::delay_1(3).await;
                    player.teleport(206, 449);
                    player.message(&s("And stop in Edgeville"));
                }
                _ => {}
            }
            if object.get_x() == 94 && object.get_y() == 521 && object.get_id() == 60 {
                let x: i32 = if player.get_x() == 94 { 93 } else { 94 };
                let y: i32 = player.get_y();
                player.teleport_3(x, y, false);
            }
            if object.get_id() == 450 {
                Functions::mes(&arr!([s("you pull on the large wooden doors")]));
                Functions::delay_1(3).await;
                if player.get_quest_stage(ServerConstantsQuests::BIOHAZARD) == -1 {
                    player.message(&s("you open it and walk through"));
                    let gate_mourner: Npc = Functions::ifnearvisnpc(player, NpcId::MOURNER_BYENTRANCE.id(), 15);
                    if !gate_mourner.is_null() {
                        Functions::npcsay(player, &gate_mourner, &arr!([s("go through")])).await;
                    }
                    if player.get_x() >= 624 {
                        player.teleport(620, 589);
                    } else {
                        player.teleport(626, 588);
                    }
                } else {
                    player.message(&s("but it will not open"));
                }
            }
            if object.get_id() == 400 {
                player.player_server_message(MessageType::QUEST, &s("The plant takes a bite at you!"));
                player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 10 + 2);
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        if obj.get_id() == 417 {
            return true;
        }
        if obj.get_id() == 78 && command.equals(&s("open")) || obj.get_id() == 79 && command.equals(&s("close")) {
            return true;
        }
        if obj.get_id() == 613 || obj.get_id() == 643 {
            return true;
        }
        if obj.get_id() == 202 || obj.get_id() == 203 || Functions::in_array_object_objects(&obj.get_id().obj(), &arr!([Object::from(241_i32), Object::from(242_i32), Object::from(243_i32)])) {
            return true;
        }
        if obj.get_location().get_x() == 94 && obj.get_location().get_y() == 521 && obj.get_id() == 60 {
            if player.get_config().f().member_world.get() {
                return true;
            }
        }
        if obj.get_id() == 400 {
            return true;
        }
        if obj.get_id() == 450 {
            return true;
        }
        if obj.get_id() == 1241 {
            return true;
        }
        if obj.get_id() == 1242 {
            return true;
        }
        return false;
    }
}
