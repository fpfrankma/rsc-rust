// Translated from com.openrsc.server.plugins.authentic.skills.woodcutting.Woodcutting by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Woodcutting(WoodcuttingFields): Obj, "com.openrsc.server.plugins.authentic.skills.woodcutting.Woodcutting" [OpLocTrigger, UseLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| Woodcutting::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, object, command| Woodcutting::of(this).on_op_loc(player, object, command);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, object, item| Woodcutting::of(this).on_use_loc(player, object, item);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| Woodcutting::of(this).block_use_loc(player, obj, item);
    }
}

impl Woodcutting {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        let def: ObjectWoodcuttingDef = player.get_world().get_server().get_entity_handler().get_object_woodcutting_def(obj.get_id());
        return command.equals(&s("chop")) && !def.is_null() && obj.get_id() != 245;
    }
    pub fn handle_woodcutting<'a>(&'a self, object: &'a GameObject, player: &'a Player, click: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let def: ObjectWoodcuttingDef = player.get_world().get_server().get_entity_handler().get_object_woodcutting_def(object.get_id());
            if !player.within_range_gameobject_int(object, 2) {
                return;
            }
            if def.is_null() {
                player.message(&s("Nothing interesting happens"));
                return;
            }
            if def.get_req_level() > 1 && !Functions::config().f().member_world.get() {
                player.message(&player.f().member_message.get());
                return;
            }
            if player.get_fatigue() >= 150000 {
                player.player_server_message(MessageType::QUEST, &s("You are too tired to cut the tree"));
                return;
            }
            if player.get_skills().get_level(Skill::WOODCUTTING().get().id().unwrap()) < def.get_req_level() {
                player.message(&cat!("You need a woodcutting level of ", def.get_req_level(), " to axe this tree"));
                return;
            }
            let mut axe_id: i32 = -1;
            for a in Formulae::woodcuttingAxeIDs().get().each() {
                if player.get_carried_items().has_catalog_id_2(a, &Optional::of(&Some(false))) {
                    axe_id = a;
                    break;
                }
            }
            if axe_id < 0 {
                player.player_server_message(MessageType::QUEST, &s("You need an axe to chop this tree down"));
                return;
            }
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_woodcutting(player, object, &def, axe_id).await;
        })
    }
    pub fn batch_woodcutting<'a>(&'a self, player: &'a Player, object: &'a GameObject, def: &'a ObjectWoodcuttingDef, axe_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            player.player_server_message(MessageType::QUEST, &cat!("You swing your ", player.get_world().get_server().get_entity_handler().get_item_def(axe_id).get_name().to_lower_case(), " at the tree..."));
            Functions::thinkbubble(&Item::new(axe_id));
            Functions::delay_1(3).await;
            let log: Item = Item::new(def.get_log_id());
            if player.get_fatigue() >= 150000 {
                player.player_server_message(MessageType::QUEST, &s("You are too tired to cut the tree"));
                return;
            }
            if player.get_skills().get_level(Skill::WOODCUTTING().get().id().unwrap()) < def.get_req_level() {
                player.message(&cat!("You need a woodcutting level of ", def.get_req_level(), " to axe this tree"));
                return;
            }
            let is_old_woodcut: bool = false;
            if !is_old_woodcut && self.get_log(def, player.get_skills().get_level(Skill::WOODCUTTING().get().id().unwrap()), axe_id) || is_old_woodcut && Formulae::chop_logs(player.get_skills().get_level(Skill::WOODCUTTING().get().id().unwrap())) {
                let obj: GameObject = player.get_view_area().get_game_object_3(object.get_id(), object.get_x(), object.get_y());
                player.get_carried_items().get_inventory().add(&log);
                player.player_server_message(MessageType::QUEST, &s("You get some wood"));
                if is_old_woodcut {
                    player.inc_exp(Skill::WOODCUTTING().get().id().unwrap(), Woodcutting::get_exp_retro(player.get_skills().get_max_stat(Skill::WOODCUTTING().get().id().unwrap()), 25), true);
                } else {
                    player.inc_exp(Skill::WOODCUTTING().get().id().unwrap(), def.get_exp(), true);
                }
                if EnchantedCrowns::should_activate(player, ItemId::CROWN_OF_THE_ITEMS) {
                    player.player_server_message(MessageType::QUEST, &s("Your crown shines and an extra item appears on the ground"));
                    player.get_world().register_item_2(&GroundItem::new_6(&player.get_world(), log.get_catalog_id(), player.get_x(), player.get_y(), 1, player), 640 * 50);
                    EnchantedCrowns::use_charge(player, ItemId::CROWN_OF_THE_ITEMS);
                }
                if DataConversions::random(1, 100) <= def.get_fell() && !self.woodcutting_skillcape(player) {
                    let mut stump_id: i32 = 0;
                    if def.get_log_id() == ItemId::LOGS.id() || def.get_log_id() == ItemId::MAGIC_LOGS.id() {
                        stump_id = 4;
                    } else {
                        stump_id = 314;
                    }
                    if !obj.is_null() && obj.get_id() == object.get_id() && def.get_respawn_time() > 0 {
                        let new_object: GameObject = GameObject::new_5(&player.get_world(), &object.get_location(), stump_id, object.get_direction(), object.get_type());
                        player.get_world().replace_game_object(object, &new_object);
                        player.get_world().delayed_spawn_object(&obj.get_loc(), def.get_respawn_time() * 1000);
                    }
                    return;
                }
            } else {
                player.player_server_message(MessageType::QUEST, &s("You slip and fail to hit the tree"));
                if !Functions::isbatchcomplete() {
                    let check_obj: GameObject = player.get_view_area().get_game_object_3(object.get_id(), object.get_x(), object.get_y());
                    if check_obj.is_null() {
                        return;
                    }
                }
            }
            let obj: GameObject = player.get_view_area().get_game_object_3(object.get_id(), object.get_x(), object.get_y());
            if obj.is_null() {
                Functions::stopbatch();
                return;
            }
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                Functions::delay().await;
                self.batch_woodcutting(player, object, def, axe_id).await;
            }
        })
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, object: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            let def: ObjectWoodcuttingDef = player.get_world().get_server().get_entity_handler().get_object_woodcutting_def(object.get_id());
            if command.equals(&s("chop")) && !def.is_null() && object.get_id() != 245 {
                self.handle_woodcutting(object, player, player.f().click.get()).await;
            }
        })
    }
    pub fn get_log(&self, def: &ObjectWoodcuttingDef, woodcut_level: i32, axe_id: i32) -> bool {
        let roll: f64 = Math::random();
        return def.get_rate(woodcut_level, axe_id) > roll;
    }
    pub fn get_exp_retro(level: i32, base_exp: i32) -> i32 {
        return (((base_exp as f64) + (level as f64) * 1.75) * 4.0) as i32;
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, object: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let def: ObjectWoodcuttingDef = player.get_world().get_server().get_entity_handler().get_object_woodcutting_def(object.get_id());
            if Functions::in_array(item.get_catalog_id(), &Formulae::woodcuttingAxeIDs().get()) && !player.get_client_limitations().f().supports_click_woodcut.get() && !def.is_null() && object.get_id() != 245 {
                self.handle_woodcutting(object, player, 0).await;
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        let def: ObjectWoodcuttingDef = player.get_world().get_server().get_entity_handler().get_object_woodcutting_def(obj.get_id());
        return Functions::in_array(item.get_catalog_id(), &Formulae::woodcuttingAxeIDs().get()) && !player.get_client_limitations().f().supports_click_woodcut.get() && !def.is_null() && obj.get_id() != 245;
    }
    pub fn woodcutting_skillcape(&self, player: &Player) -> bool {
        if SkillCapes::should_activate(player, ItemId::WOODCUTTING_CAPE) {
            Functions::mes(&arr!([s("@gre@Your woodcutting cape prevents the tree from falling")]));
            return true;
        }
        return false;
    }
}
