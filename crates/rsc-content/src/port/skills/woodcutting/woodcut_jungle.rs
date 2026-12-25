// Translated from com.openrsc.server.plugins.authentic.skills.woodcutting.WoodcutJungle by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WoodcutJungle(WoodcutJungleFields): Obj, "com.openrsc.server.plugins.authentic.skills.woodcutting.WoodcutJungle" [OpLocTrigger, OpBoundTrigger, UseLocTrigger, UseBoundTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| WoodcutJungle::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| WoodcutJungle::of(this).on_op_loc(player, obj, command);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| WoodcutJungle::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| WoodcutJungle::of(this).on_op_bound(player, obj, click);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, object, item| WoodcutJungle::of(this).on_use_loc(player, object, item);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| WoodcutJungle::of(this).block_use_loc(player, obj, item);
        USE_BOUND_TRIGGER_ON_USE_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, object, item| WoodcutJungle::of(this).on_use_bound(player, object, item);
        USE_BOUND_TRIGGER_BLOCK_USE_BOUND: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| WoodcutJungle::of(this).block_use_bound(player, obj, item);
    }
}

impl WoodcutJungle {
    #[allow(non_snake_case)]
    pub fn JUNGLE_TREES() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([1086, 1100, 1099, 1092, 1091]))
    }
    #[allow(non_snake_case)]
    pub fn JUNGLE_VINE() -> &'static Field<i32> {
        static_field!(i32 = 204)
    }
    #[allow(non_snake_case)]
    pub fn JUNGLE_TREE_STUMP() -> &'static Field<i32> {
        static_field!(i32 = 1087)
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return Functions::in_array(obj.get_id(), &WoodcutJungle::JUNGLE_TREES().get()) || obj.get_id() == WoodcutJungle::JUNGLE_TREE_STUMP().get();
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::in_array(obj.get_id(), &WoodcutJungle::JUNGLE_TREES().get()) {
                self.handle_jungle_woodcut(obj, player).await;
            }
            if obj.get_id() == WoodcutJungle::JUNGLE_TREE_STUMP().get() {
                player.teleport(obj.get_x(), obj.get_y());
            }
        })
    }
    pub fn handle_jungle_woodcut<'a>(&'a self, obj: &'a GameObject, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_fatigue() >= 150000 {
                player.player_server_message(MessageType::QUEST, &cat!("You are too tired to cut the ", if obj.get_id() == WoodcutJungle::JUNGLE_VINE().get() { s("jungle vines") } else { s("tree") }));
                if player.get_y() < 866 {
                    return;
                } else if player.get_y() >= 866 {
                    player.message(&s("It takes you some time, but you eventually make your way"));
                    player.message(&s("out of the Khazari jungle."));
                    self.cut_jungle(0, obj, player, true).await;
                    return;
                }
            }
            if Functions::get_current_level(player, Skill::WOODCUTTING().get().id().unwrap()) < 50 {
                player.message(&s("You need a woodcutting level of 50 to axe this tree"));
                return;
            }
            if !player.get_carried_items().has_catalog_id_2(ItemId::MACHETTE.id(), &Optional::of(&Some(false))) {
                Functions::mes(&arr!([s("This jungle is very thick, you'll need a machette to cut through.")]));
                Functions::delay_1(3).await;
                return;
            }
            let mut axe_id: i32 = -1;
            if obj.get_id() != WoodcutJungle::JUNGLE_VINE().get() {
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
            } else {
                axe_id = ItemId::MACHETTE.id();
            }
            Functions::thinkbubble(&Item::new(axe_id));
            player.player_server_message(MessageType::QUEST, &cat!("You swing your ", player.get_world().get_server().get_entity_handler().get_item_def(axe_id).get_name().to_lower_case(), " at the ", if obj.get_id() == WoodcutJungle::JUNGLE_VINE().get() { s("jungle vines") } else { s("tree") }, "..."));
            if player.get_fatigue() >= 149840 {
                if player.get_fatigue() < 150000 {
                    player.message(&s("You are getting very tired, you may get stuck if you continue into the jungle."));
                }
            }
            self.cut_jungle(axe_id, obj, player, false).await;
        })
    }
    pub fn cut_jungle<'a>(&'a self, axe_id: i32, obj: &'a GameObject, player: &'a Player, force: bool) -> Later<'a, ()> {
        Box::pin(async move {
            if force || self.get_log(50, player.get_skills().get_level(Skill::WOODCUTTING().get().id().unwrap()), axe_id) {
                let jungle_object: GameObject = player.get_view_area().get_game_object_3(obj.get_id(), obj.get_x(), obj.get_y());
                if !jungle_object.is_null() && jungle_object.get_id() == obj.get_id() {
                    if obj.get_id() == WoodcutJungle::JUNGLE_VINE().get() {
                        player.get_world().unregister_game_object(&jungle_object);
                        player.get_world().delayed_spawn_object(&obj.get_loc(), 5500);
                        if !force {
                            Functions::mes(&arr!([s("You hack your way through the jungle.")]));
                        }
                        Functions::delay_1(2).await;
                    } else {
                        player.get_world().replace_game_object(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), WoodcutJungle::JUNGLE_TREE_STUMP().get(), obj.get_direction(), obj.get_type()));
                        player.get_world().delayed_spawn_object(&obj.get_loc(), 60 * 1000);
                    }
                    if !force {
                        player.inc_exp(Skill::WOODCUTTING().get().id().unwrap(), 20, true);
                    }
                }
                if DataConversions::random(0, 10) == 8 {
                    let log: Item = Item::new(ItemId::LOGS.id());
                    player.get_carried_items().get_inventory().add(&log);
                    player.player_server_message(MessageType::QUEST, &s("You get some wood"));
                }
                player.teleport(obj.get_x(), obj.get_y());
                if player.get_y() > 871 {
                    if obj.get_id() == WoodcutJungle::JUNGLE_VINE().get() {
                        Functions::delay_1(6).await;
                    }
                    player.message(&s("You manage to hack your way into the Kharazi Jungle."));
                }
            } else {
                player.player_server_message(MessageType::QUEST, &cat!("You slip and fail to hit the ", if obj.get_id() == WoodcutJungle::JUNGLE_VINE().get() { s("jungle vines") } else { s("tree") }));
            }
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return obj.get_id() == WoodcutJungle::JUNGLE_VINE().get();
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == WoodcutJungle::JUNGLE_VINE().get() {
                self.handle_jungle_woodcut(obj, player).await;
            }
        })
    }
    pub fn calc_axe_bonus(&self, axe_id: i32) -> i32 {
        let mut axe_bonus: i32 = 0;
        match ItemId::get_by_id(Some(axe_id)).checked() {
            ItemId::BRONZE_AXE => {
                axe_bonus = 0;
            }
            ItemId::IRON_AXE => {
                axe_bonus = 1;
            }
            ItemId::STEEL_AXE => {
                axe_bonus = 2;
            }
            ItemId::BLACK_AXE => {
                axe_bonus = 3;
            }
            ItemId::MITHRIL_AXE => {
                axe_bonus = 4;
            }
            ItemId::ADAMANTITE_AXE => {
                axe_bonus = 8;
            }
            ItemId::RUNE_AXE => {
                axe_bonus = 16;
            }
            _ => {
            }
        }
        return axe_bonus;
    }
    pub fn get_log(&self, req_level: i32, woodcut_level: i32, axe_id: i32) -> bool {
        return Formulae::calc_gathering_successful_legacy_3(req_level, woodcut_level, self.calc_axe_bonus(axe_id));
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, object: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::in_array(item.get_catalog_id(), &Formulae::woodcuttingAxeIDs().get()) && !player.get_client_limitations().f().supports_click_woodcut.get() {
                if Functions::in_array(object.get_id(), &WoodcutJungle::JUNGLE_TREES().get()) {
                    self.handle_jungle_woodcut(object, player).await;
                }
                if object.get_id() == WoodcutJungle::JUNGLE_TREE_STUMP().get() {
                    player.teleport(object.get_x(), object.get_y());
                }
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return Functions::in_array(item.get_catalog_id(), &Formulae::woodcuttingAxeIDs().get()) && (Functions::in_array(obj.get_id(), &WoodcutJungle::JUNGLE_TREES().get()) || obj.get_id() == WoodcutJungle::JUNGLE_TREE_STUMP().get()) && !player.get_client_limitations().f().supports_click_woodcut.get();
    }
    pub fn on_use_bound<'a>(&'a self, player: &'a Player, object: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::in_array(item.get_catalog_id(), &Formulae::woodcuttingAxeIDs().get()) && !player.get_client_limitations().f().supports_click_woodcut.get() {
                if object.get_id() == WoodcutJungle::JUNGLE_VINE().get() {
                    self.handle_jungle_woodcut(object, player).await;
                }
            }
        })
    }
    pub fn block_use_bound(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return Functions::in_array(item.get_catalog_id(), &Formulae::woodcuttingAxeIDs().get()) && obj.get_id() == WoodcutJungle::JUNGLE_VINE().get() && !player.get_client_limitations().f().supports_click_woodcut.get();
    }
}
