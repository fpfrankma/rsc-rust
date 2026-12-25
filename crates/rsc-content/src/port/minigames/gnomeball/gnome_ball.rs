// Translated from com.openrsc.server.plugins.authentic.minigames.gnomeball.GnomeBall by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GnomeBall(GnomeBallFields): Obj, "com.openrsc.server.plugins.authentic.minigames.gnomeball.GnomeBall" [MiniGameInterface, UsePlayerTrigger, TakeObjTrigger, OpInvTrigger, OpLocTrigger] {
    }
    methods {
        MINI_GAME_INTERFACE_GET_MINI_GAME_ID: fn(&Obj) -> i32 = |this| GnomeBall::of(this).get_mini_game_id();
        MINI_GAME_INTERFACE_GET_MINI_GAME_NAME: fn(&Obj) -> Str = |this| GnomeBall::of(this).get_mini_game_name();
        MINI_GAME_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| GnomeBall::of(this).is_members();
        MINI_GAME_INTERFACE_HANDLE_REWARD: fn(&Obj, &Player) = |this, player| GnomeBall::of(this).handle_reward(player);
        USE_PLAYER_TRIGGER_ON_USE_PLAYER: for<'b> fn(&'b Obj, &'b Player, &'b Player, &'b Item) -> Later<'b, ()> = |this, player, other_player, item| GnomeBall::of(this).on_use_player(player, other_player, item);
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| GnomeBall::of(this).on_op_inv(player, inv_index, item, command);
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, item| GnomeBall::of(this).on_take_obj(player, item);
        USE_PLAYER_TRIGGER_BLOCK_USE_PLAYER: fn(&Obj, &Player, &Player, &Item) -> bool = |this, player, other_player, item| GnomeBall::of(this).block_use_player(player, other_player, item);
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, item| GnomeBall::of(this).block_take_obj(player, item);
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| GnomeBall::of(this).block_op_inv(player, inv_index, item, command);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| GnomeBall::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| GnomeBall::of(this).on_op_loc(player, obj, command);
    }
}

impl GnomeBall {
    #[allow(non_snake_case)]
    pub fn SCORES_XP() -> &'static Field<Array<Array<i32>>> {
        static_field!(Array<Array<i32>> = arr!([arr!([20, 30, 35, 40, 220]), arr!([40, 50, 60, 70, 220])]))
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_mini_game_id(&self) -> i32 {
        return Minigames::GNOME_BALL;
    }
    pub fn get_mini_game_name(&self) -> Str {
        return s("Gnome Ball (members)");
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward(&self, player: &Player) {
    }
    pub fn on_use_player<'a>(&'a self, player: &'a Player, other_player: &'a Player, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::GNOME_BALL.id() {
                player.get_world().get_server().get_game_event_handler().add(&GnomeBallBallProjectileEvent1::new(self, other_player, player, item, &player.get_world(), player, other_player, 3));
            }
        })
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            let player_zone: GnomeFieldZone = GnomeField::get_instance().resolve_position_to_zone(player);
            if player_zone == GnomeFieldZone::ZONE_NO_PASS {
                player.message(&s("you can't make the pass from here"));
            } else if player_zone == GnomeFieldZone::ZONE_PASS {
                let mut gnome_team: Npc = null();
                if player.get_y() <= 449 {
                    gnome_team = Functions::ifnearvisnpc(player, GnomeNpcs::GNOME_BALLER_NORTH, 10);
                } else {
                    gnome_team = Functions::ifnearvisnpc(player, GnomeNpcs::GNOME_BALLER_SOUTH, 10);
                }
                if !gnome_team.is_null() {
                    GnomeNpcs::pass_to_team(player, &gnome_team).await;
                }
            } else if player_zone == GnomeFieldZone::ZONE_1XP_OUTER || player_zone == GnomeFieldZone::ZONE_1XP_INNER {
                player.set_attribute(&s("throwing_ball_game"), &Object::from(true));
                let goalie: Npc = Functions::ifnearvisnpc(player, GnomeNpcs::GOALIE, 15);
                player.get_world().get_server().get_game_event_handler().add(&GnomeBallBallProjectileEvent2::new(self, &player.get_world(), player, &goalie, 3));
                Functions::thinkbubble(&Item::new(ItemId::GNOME_BALL.id()));
                Functions::mes(&arr!([s("you throw the ball at the goal")]));
                Functions::delay_1(3).await;
                player.get_carried_items().remove(&Item::new(ItemId::GNOME_BALL.id()));
                let random: i32 = DataConversions::random(0, 4);
                if random < 2 + (if player_zone == GnomeFieldZone::ZONE_1XP_INNER { 2 } else { 0 }) {
                    Functions::mes(&arr!([s("it flys through the net...")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("into the hands of the goal catcher")]));
                    Functions::delay_1(3).await;
                    let cheerleader: Npc = Functions::ifnearvisnpc(player, GnomeNpcs::CHEERLEADER, 10);
                    if !cheerleader.is_null() {
                        self.cheer_leader_celebrate(player, &cheerleader).await;
                    }
                    self.handle_score(player, 0);
                } else {
                    if DataConversions::random(0, 2) < 2 || player_zone == GnomeFieldZone::ZONE_1XP_OUTER {
                        Functions::mes(&arr!([s("the ball flys way over the net")]));
                        Functions::delay_1(3).await;
                    } else {
                        Functions::mes(&arr!([s("the ball just misses the net")]));
                        Functions::delay_1(3).await;
                    }
                }
            } else if player_zone == GnomeFieldZone::ZONE_2XP_OUTER || player_zone == GnomeFieldZone::ZONE_2XP_INNER {
                player.set_attribute(&s("throwing_ball_game"), &Object::from(true));
                let goalie: Npc = Functions::ifnearvisnpc(player, GnomeNpcs::GOALIE, 15);
                player.get_world().get_server().get_game_event_handler().add(&GnomeBallBallProjectileEvent3::new(self, &player.get_world(), player, &goalie, 3));
                Functions::thinkbubble(&Item::new(ItemId::GNOME_BALL.id()));
                Functions::mes(&arr!([s("you throw the ball at the goal")]));
                Functions::delay_1(3).await;
                player.get_carried_items().remove(&Item::new(ItemId::GNOME_BALL.id()));
                let random: i32 = DataConversions::random(0, 9);
                if random < 4 + (if player_zone == GnomeFieldZone::ZONE_2XP_INNER { 2 } else { 0 }) {
                    Functions::mes(&arr!([s("it flys through the net...")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("into the hands of the goal catcher")]));
                    Functions::delay_1(3).await;
                    let cheerleader: Npc = Functions::ifnearvisnpc(player, GnomeNpcs::CHEERLEADER, 10);
                    if !cheerleader.is_null() {
                        self.cheer_leader_celebrate(player, &cheerleader).await;
                    }
                    self.handle_score(player, 1);
                } else {
                    if DataConversions::random(0, 2) < 2 || player_zone == GnomeFieldZone::ZONE_2XP_OUTER {
                        Functions::mes(&arr!([s("you miss by a mile!")]));
                        Functions::delay_1(3).await;
                    } else {
                        Functions::mes(&arr!([s("the ball flys way over the net")]));
                        Functions::delay_1(3).await;
                    }
                }
            } else if player_zone == GnomeFieldZone::ZONE_NOT_VISIBLE || player_zone == GnomeFieldZone::ZONE_OUTSIDE_THROWABLE {
                Functions::thinkbubble(&Item::new(ItemId::GNOME_BALL.id()));
                Functions::mes(&arr!([s("you throw the ball at the goal")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("you miss by a mile!")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("maybe you should try playing on the pitch!")]));
                Functions::delay_1(3).await;
            }
        })
    }
    pub fn cheer_leader_celebrate<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            match DataConversions::random(0, 2) {
                0 => {
                    Functions::npcsay(player, n, &arr!([s("yeah"), s("good goal")])).await;
                }
                1 => {
                    Functions::npcsay(player, n, &arr!([s("yahoo"), s("go go traveller")])).await;
                }
                2 => {
                    Functions::npcsay(player, n, &arr!([s("yeah baby"), s("gimme a g, gimme an o, gimme an a, gimme an l")])).await;
                }
                _ => {}
            }
        })
    }
    pub fn load_if_not_memory(&self, player: &Player, cache_name: &Str) {
        if player.get_attribute_2(cache_name, &Some(-1)).unwrap() == -1 && player.get_cache().has_key(cache_name) {
            player.set_attribute(cache_name, &player.get_cache().get_int(cache_name).obj());
        } else if player.get_attribute_2(cache_name, &Some(-1)).unwrap() == -1 {
            player.set_attribute(cache_name, &Object::from(0_i32));
        }
    }
    pub fn handle_score(&self, player: &Player, score_zone: i32) {
        let mut total_xp: i32 = 0;
        let mut total_goals: i32 = 1;
        if player.get_cache().has_key(&s("gnomeball_total_goals")) {
            total_goals += player.get_cache().get_int(&s("gnomeball_total_goals"));
        }
        if player.get_cache().has_key(&s("gnomeball_xp")) {
            total_xp += player.get_cache().get_int(&s("gnomeball_xp"));
        }
        self.load_if_not_memory(player, &s("gnomeball_goals"));
        let prev_goal_count: i32 = player.get_attribute_2(&s("gnomeball_goals"), &Some(0)).unwrap();
        player.inc_exp(Skill::RANGED().get().id().unwrap(), GnomeBall::SCORES_XP().get().at(score_zone).at(prev_goal_count), true);
        player.inc_exp(Skill::AGILITY().get().id().unwrap(), GnomeBall::SCORES_XP().get().at(score_zone).at(prev_goal_count), true);
        total_xp += GnomeBall::SCORES_XP().get().at(score_zone).at(prev_goal_count);
        self.show_score_window(player, prev_goal_count + 1);
        if prev_goal_count + 1 == 5 {
            ActionSender::send_tele_bubble(player, player.get_x(), player.get_y(), true);
        }
        player.set_attribute(&s("gnomeball_goals"), &Object::from((prev_goal_count + 1) % 5));
        player.get_cache().set(&s("gnomeball_xp"), total_xp);
        player.get_cache().set(&s("gnomeball_total_goals"), total_goals);
    }
    pub fn show_score_window(&self, player: &Player, goal_num: i32) {
        let mut text: Str = s("@yel@goal");
        if goal_num > 1 {
            text = cat!(text, cat!(" ", goal_num));
        }
        if goal_num == 5 {
            text = cat!(text, "% %Well Done% %@red@Agility Bonus");
        }
        ActionSender::send_box(player, &text, false);
    }
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, item: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_id() == ItemId::GNOME_BALL.id() {
                if player.get_carried_items().has_catalog_id_2(ItemId::GNOME_BALL.id(), &Optional::of(&Some(false))) {
                    Functions::mes(&arr!([s("you can only carry one ball at a time")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("otherwise it would be too easy")]));
                    Functions::delay_1(2).await;
                } else {
                    player.get_world().unregister_item(item);
                    Functions::give(player, ItemId::GNOME_BALL.id(), 1);
                }
            }
        })
    }
    pub fn block_use_player(&self, player: &Player, other_player: &Player, item: &Item) -> bool {
        return item.get_catalog_id() == ItemId::GNOME_BALL.id();
    }
    pub fn block_take_obj(&self, player: &Player, item: &GroundItem) -> bool {
        return item.get_id() == ItemId::GNOME_BALL.id();
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return item.get_catalog_id() == ItemId::GNOME_BALL.id();
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 702;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 702 {
                if player.get_y() > 456 || !player.get_carried_items().has_catalog_id_2(ItemId::GNOME_BALL.id(), &Optional::of(&Some(false))) {
                    player.message(&s("you open the gate"));
                    player.message(&s("and walk through"));
                    Functions::do_gate_3(player, obj, 357).await;
                } else {
                    player.message(&s("you have to leave the ball here"));
                }
            }
        })
    }
}

class! {
    pub GnomeBallBallProjectileEvent1(GnomeBallBallProjectileEvent1Fields): BallProjectileEvent, "com.openrsc.server.plugins.authentic.minigames.gnomeball.GnomeBall$1" [] {
        outer: GnomeBall,
        c_other_player: Player,
        c_player: Player,
        c_item: Item,
    }
    methods {
        BALL_PROJECTILE_EVENT_DO_SPELL: fn(&Obj) = |this| GnomeBallBallProjectileEvent1::of(this).do_spell();
    }
}

impl GnomeBallBallProjectileEvent1 {
    pub fn new(outer: &GnomeBall, c_other_player: &Player, c_player: &Player, c_item: &Item, world: &World, caster: &Mob, opponent: &Mob, type_: i32) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_other_player.set(c_other_player.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_item.set(c_item.clone());
        this.init(world, caster, opponent, type_);
        this
    }
    pub fn init(&self, world: &World, caster: &Mob, opponent: &Mob, type_: i32) {
        BallProjectileEvent::init(self, world, caster, opponent, type_);
    }
    pub fn do_spell(&self) {
        if self.f().c_other_player.get().is_player() {
            self.f().c_player.get().get_carried_items().remove(&self.f().c_item.get());
            self.f().c_player.get().message(&s("you throw the ball"));
            if self.f().c_other_player.get().accessing_shop() {
                self.f().c_other_player.get().reset_shop();
            }
            self.f().c_other_player.get().get_carried_items().get_inventory().add(&self.f().c_item.get());
            self.f().c_other_player.get().message(&cat!("Warning! ", self.f().c_player.get().get_username(), " is shooting at you!"));
            self.f().c_other_player.get().message(&s("you catch the ball"));
            at_once(Functions::say(&self.f().c_player.get(), &s("good catch")));
        }
    }
}

class! {
    pub GnomeBallBallProjectileEvent2(GnomeBallBallProjectileEvent2Fields): BallProjectileEvent, "com.openrsc.server.plugins.authentic.minigames.gnomeball.GnomeBall$2" [] {
        outer: GnomeBall,
    }
    methods {
        BALL_PROJECTILE_EVENT_DO_SPELL: fn(&Obj) = |this| GnomeBallBallProjectileEvent2::of(this).do_spell();
    }
}

impl GnomeBallBallProjectileEvent2 {
    pub fn new(outer: &GnomeBall, world: &World, caster: &Mob, opponent: &Mob, type_: i32) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init(world, caster, opponent, type_);
        this
    }
    pub fn init(&self, world: &World, caster: &Mob, opponent: &Mob, type_: i32) {
        BallProjectileEvent::init(self, world, caster, opponent, type_);
    }
    pub fn do_spell(&self) {
    }
}

class! {
    pub GnomeBallBallProjectileEvent3(GnomeBallBallProjectileEvent3Fields): BallProjectileEvent, "com.openrsc.server.plugins.authentic.minigames.gnomeball.GnomeBall$3" [] {
        outer: GnomeBall,
    }
    methods {
        BALL_PROJECTILE_EVENT_DO_SPELL: fn(&Obj) = |this| GnomeBallBallProjectileEvent3::of(this).do_spell();
    }
}

impl GnomeBallBallProjectileEvent3 {
    pub fn new(outer: &GnomeBall, world: &World, caster: &Mob, opponent: &Mob, type_: i32) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init(world, caster, opponent, type_);
        this
    }
    pub fn init(&self, world: &World, caster: &Mob, opponent: &Mob, type_: i32) {
        BallProjectileEvent::init(self, world, caster, opponent, type_);
    }
    pub fn do_spell(&self) {
    }
}
