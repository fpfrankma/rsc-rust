// Translated from com.openrsc.server.plugins.authentic.minigames.gnomeball.GnomeNpcs by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GnomeNpcs(GnomeNpcsFields): Obj, "com.openrsc.server.plugins.authentic.minigames.gnomeball.GnomeNpcs" [AttackNpcTrigger, SpellNpcTrigger, PlayerRangeNpcTrigger, TalkNpcTrigger, OpNpcTrigger] {
    }
    methods {
        PLAYER_RANGE_NPC_TRIGGER_BLOCK_PLAYER_RANGE_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| GnomeNpcs::of(this).block_player_range_npc(player, n);
        SPELL_NPC_TRIGGER_BLOCK_SPELL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| GnomeNpcs::of(this).block_spell_npc(player, n);
        ATTACK_NPC_TRIGGER_BLOCK_ATTACK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| GnomeNpcs::of(this).block_attack_npc(player, n);
        PLAYER_RANGE_NPC_TRIGGER_ON_PLAYER_RANGE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| GnomeNpcs::of(this).on_player_range_npc(player, n);
        SPELL_NPC_TRIGGER_ON_SPELL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| GnomeNpcs::of(this).on_spell_npc(player, n);
        ATTACK_NPC_TRIGGER_ON_ATTACK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| GnomeNpcs::of(this).on_attack_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| GnomeNpcs::of(this).block_talk_npc(player, n);
        OP_NPC_TRIGGER_BLOCK_OP_NPC: fn(&Obj, &Player, &Npc, &Str) -> bool = |this, player, n, command| GnomeNpcs::of(this).block_op_npc(player, n, command);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| GnomeNpcs::of(this).on_talk_npc(player, n);
        OP_NPC_TRIGGER_ON_OP_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Str) -> Later<'b, ()> = |this, player, n, command| GnomeNpcs::of(this).on_op_npc(player, n, command);
    }
}

impl GnomeNpcs {
    pub const GNOME_BALLER_NORTH: i32 = 609;
    pub const GNOME_BALLER_SOUTH: i32 = 610;
    pub const GOALIE: i32 = 596;
    pub const CHEERLEADER: i32 = 611;
    pub const REFEREE: i32 = 601;
    pub const OFFICIAL: i32 = 625;
    #[allow(non_snake_case)]
    pub fn GNOME_BALLERS_ZONE_PASS() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([605, 606, 607, 608]))
    }
    #[allow(non_snake_case)]
    pub fn GNOME_BALLERS_ZONE1XP_OUTER() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([603, 604]))
    }
    #[allow(non_snake_case)]
    pub fn GNOME_BALLERS_ZONE2XP_OUTER() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([595, 600, 602]))
    }
    #[allow(non_snake_case)]
    pub fn GNOME_BALLERS_ZONE1XP_INNER() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([597, 598, 599]))
    }
    #[allow(non_snake_case)]
    pub fn TACKLING_XP() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([15, 20]))
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_player_range_npc(&self, player: &Player, n: &Npc) -> bool {
        return DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE_PASS().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE1XP_OUTER().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE2XP_OUTER().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE1XP_INNER().get(), n.get_id());
    }
    pub fn block_spell_npc(&self, player: &Player, n: &Npc) -> bool {
        return DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE_PASS().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE1XP_OUTER().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE2XP_OUTER().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE1XP_INNER().get(), n.get_id());
    }
    pub fn block_attack_npc(&self, player: &Player, n: &Npc) -> bool {
        return DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE_PASS().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE1XP_OUTER().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE2XP_OUTER().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE1XP_INNER().get(), n.get_id());
    }
    pub fn on_player_range_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE_PASS().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE1XP_OUTER().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE2XP_OUTER().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE1XP_INNER().get(), n.get_id()) {
                Functions::mes(&arr!([s("you can't attack this gnome")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("that's cheating")]));
                Functions::delay_1(2).await;
            }
        })
    }
    pub fn on_spell_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE_PASS().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE1XP_OUTER().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE2XP_OUTER().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE1XP_INNER().get(), n.get_id()) {
                Functions::mes(&arr!([s("you can't attack this gnome")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("that's cheating")]));
                Functions::delay_1(2).await;
            }
        })
    }
    pub fn on_attack_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE_PASS().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE1XP_OUTER().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE2XP_OUTER().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE1XP_INNER().get(), n.get_id()) {
                Functions::mes(&arr!([s("you can't attack this gnome")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("that's cheating")]));
                Functions::delay_1(2).await;
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == GnomeNpcs::CHEERLEADER || n.get_id() == GnomeNpcs::OFFICIAL || n.get_id() == GnomeNpcs::REFEREE || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE_PASS().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE1XP_OUTER().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE2XP_OUTER().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE1XP_INNER().get(), n.get_id());
    }
    pub fn block_op_npc(&self, player: &Player, n: &Npc, command: &Str) -> bool {
        return n.get_id() == GnomeNpcs::GNOME_BALLER_NORTH || n.get_id() == GnomeNpcs::GNOME_BALLER_SOUTH || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE_PASS().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE1XP_OUTER().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE2XP_OUTER().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE1XP_INNER().get(), n.get_id());
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == GnomeNpcs::CHEERLEADER {
                Functions::say_3(player, n, &arr!([s("hello")])).await;
                Functions::npcsay(player, n, &arr!([s("hi there, how are you doing?")])).await;
                Functions::say_3(player, n, &arr!([s("not bad thanks")])).await;
                Functions::npcsay(player, n, &arr!([s("i just love the big games"), s("all those big muscle bound gnomes running around")])).await;
                Functions::say_3(player, n, &arr!([s("big?")])).await;
                Functions::npcsay(player, n, &arr!([s("do you play gnome ball?")])).await;
                let option: i32 = Functions::multi_4(player, n, false, &arr!([s("what is it?"), s("play! i'm a gnome ball master")])).await;
                if option == 0 {
                    Functions::say_3(player, n, &arr!([s("what is it?")])).await;
                    Functions::npcsay(player, n, &arr!([s("like, only the greatest gnome ball game ever made!")])).await;
                    Functions::say_3(player, n, &arr!([s("are there many gnome ball games")])).await;
                    Functions::npcsay(player, n, &arr!([s("no, there's just one"), s("and it's the best")])).await;
                    Functions::say_3(player, n, &arr!([s("ok, so how do you play?")])).await;
                    Functions::npcsay(player, n, &arr!([s("the attacker gets the ball and runs towards the goal net")])).await;
                    Functions::say_3(player, n, &arr!([s("and...?")])).await;
                    Functions::npcsay(player, n, &arr!([s("scores of course")])).await;
                    Functions::say_3(player, n, &arr!([s("sounds easy enough")])).await;
                    Functions::npcsay(player, n, &arr!([s("you'll be playing against the best defenders in the gnome ball league")])).await;
                    Functions::say_3(player, n, &arr!([s("really, are there many teams in the league?")])).await;
                    Functions::npcsay(player, n, &arr!([s("nope, just us!")])).await;
                } else if option == 1 {
                    Functions::say_3(player, n, &arr!([s("play! i'm a gnome ball master?")])).await;
                    Functions::npcsay(player, n, &arr!([s("really, that's amazing, you're not even a gnome")])).await;
                    Functions::say_3(player, n, &arr!([s("it does give me a height advantage")])).await;
                    Functions::npcsay(player, n, &arr!([s("i look forward to cheering you on")])).await;
                    Functions::say_3(player, n, &arr!([s("the first goal's for you")])).await;
                    Functions::npcsay(player, n, &arr!([s("wow!, thanks")])).await;
                }
            } else if n.get_id() == GnomeNpcs::OFFICIAL {
                Functions::say_3(player, n, &arr!([s("hello there")])).await;
                Functions::npcsay(player, n, &arr!([s("well hello adventurer, are you playing?")])).await;
                let option: i32 = Functions::multi_3(player, n, &arr!([s("not at the moment"), s("yes, i'm just having a break")])).await;
                if option == 0 {
                    Functions::npcsay(player, n, &arr!([s("well really you shouldn't be on the pitch"), s("some of these games get really rough")])).await;
                    let sub_option: i32 = Functions::multi_3(player, n, &arr!([s("how do you play?"), s("it looks like a silly game anyway")])).await;
                    if sub_option == 0 {
                        Functions::npcsay(player, n, &arr!([s("it's easy, you're given a ball from the ref"), s("the gnomes in orange are on your team"), s("you then charge at the gnome defense and try to throw the ball.."), s("..through the net to the goal catcher, it's a rough game but great fun"), s("it's also a great way to improve your agility")])).await;
                    } else if option == 1 {
                        Functions::npcsay(player, n, &arr!([s("gnome ball silly!, this my friend is the backbone of our community"), s("it also happens to be a great way to stay fit and agile")])).await;
                    }
                } else if option == 1 {
                    Functions::npcsay(player, n, &arr!([s("good stuff, there's nothing like chasing a pigs bladder.."), s("..to remind one that they're alive")])).await;
                }
            } else if n.get_id() == GnomeNpcs::REFEREE {
                if !player.get_cache().has_key(&s("gnomeball")) {
                    Functions::npcsay(player, n, &arr!([s("hi, welcome to gnome ball")])).await;
                    Functions::say_3(player, n, &arr!([s("gnome ball?, how do you play?")])).await;
                    Functions::npcsay(player, n, &arr!([s("it's pretty simple really, you take the ball from me"), s("charge at the gnome defense and try to throw the ball.."), s("..through the net to the goal catcher, it's a rough game but great fun"), s("it's also a great way to improve your agility"), s("so do you fancy a game?")])).await;
                    let option: i32 = Functions::multi_3(player, n, &arr!([s("looks too dangerous for me"), s("ok then i'll have a go")])).await;
                    if option == 0 {
                        Functions::npcsay(player, n, &arr!([s("you may be right, we've seen humans die on this field")])).await;
                    } else if option == 1 {
                        Functions::npcsay(player, n, &arr!([s("great stuff"), s("there are no rules to gnome ball, so it can get a bit rough"), s("you can pass to the winger gnomes if your behind the start line"), s("then you can make a run and they'll pass back"), s("otherwise, if you're feeling brave you, can just charge and dodge")])).await;
                        Functions::say_3(player, n, &arr!([s("sounds easy enough")])).await;
                        Functions::npcsay(player, n, &arr!([s("the main aim is to leave with no broken limbs"), s("i think you should be fine")])).await;
                        player.get_cache().store(&s("gnomeball"), Some(true));
                        Functions::npcsay(player, n, &arr!([s("ready ...  go")])).await;
                        Functions::mes(&arr!([s("the ref throws the ball into the air")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("you jump up and catch it")]));
                        Functions::delay_1(2).await;
                        Functions::give(player, ItemId::GNOME_BALL.id(), 1);
                    }
                } else {
                    if !player.get_carried_items().has_catalog_id_2(ItemId::GNOME_BALL.id(), &Optional::of(&Some(false))) {
                        self.load_if_not_memory(player, &s("gnomeball_npc"));
                        if Functions::in_array_object_objects(&player.get_attribute_2(&s("gnomeball_npc"), &Some(-1)).obj(), &arr!([Object::from(0_i32)])) {
                            player.set_attribute(&s("throwing_ball_game"), &Object::from(false));
                            Functions::npcsay(player, n, &arr!([s("ready ...  go")])).await;
                            Functions::mes(&arr!([s("the ref throws the ball into the air")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("you jump up and catch it")]));
                            Functions::delay_1(2).await;
                            Functions::give(player, ItemId::GNOME_BALL.id(), 1);
                        } else {
                            Functions::npcsay(player, n, &arr!([s("the ball's still in play")])).await;
                        }
                    } else {
                        Functions::npcsay(player, n, &arr!([s("the ball's still in play")])).await;
                    }
                }
            } else if DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE_PASS().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE1XP_OUTER().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE2XP_OUTER().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE1XP_INNER().get(), n.get_id()) {
                self.tackle_gnome_baller(player, n).await;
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
    pub fn on_op_npc<'a>(&'a self, player: &'a Player, n: &'a Npc, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            let baller: Npc = player.get_world().get_npc_5(n.get_id(), player.get_x() - 2, player.get_x() + 2, player.get_y() - 2, player.get_y() + 2);
            if baller.is_null() {
                return;
            }
            if n.get_id() == GnomeNpcs::GNOME_BALLER_NORTH || n.get_id() == GnomeNpcs::GNOME_BALLER_SOUTH {
                if command.equals_ignore_case(&s("pass to")) {
                    GnomeNpcs::pass_to_team(player, n).await;
                }
            } else if DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE_PASS().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE1XP_OUTER().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE2XP_OUTER().get(), n.get_id()) || DataConversions::in_array(&GnomeNpcs::GNOME_BALLERS_ZONE1XP_INNER().get(), n.get_id()) {
                self.tackle_gnome_baller(player, n).await;
            }
        })
    }
    pub fn pass_to_team<'a>(player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let current_zone: GnomeFieldZone = GnomeField::get_instance().resolve_position_to_zone(player);
            if current_zone == GnomeFieldZone::ZONE_NO_PASS {
                player.message(&s("you can't make the pass from here"));
            } else if current_zone == GnomeFieldZone::ZONE_PASS {
                if !player.get_carried_items().has_catalog_id_2(ItemId::GNOME_BALL.id(), &Optional::of(&Some(false))) {
                    player.message(&s("you need the ball first"));
                } else {
                    player.set_attribute(&s("throwing_ball_game"), &Object::from(true));
                    player.get_world().get_server().get_game_event_handler().add(&GnomeNpcsBallProjectileEvent1::new(&player.get_world(), player, n, 3));
                    player.message(&s("you pass the ball to the gnome"));
                    player.get_carried_items().remove(&Item::new(ItemId::GNOME_BALL.id()));
                    Functions::npcsay(player, n, &arr!([s("run long..")])).await;
                    player.get_world().get_server().get_game_event_handler().add(&GnomeNpcsSingleEvent1::new(&player.get_world(), player, 640 * 8, &s("Gnome Ball Pass Event")));
                }
            } else {
                if !player.get_carried_items().has_catalog_id_2(ItemId::GNOME_BALL.id(), &Optional::of(&Some(false))) {
                    player.message(&s("you need the ball first"));
                } else {
                    player.message(&s("you can't make the pass from here"));
                }
            }
        })
    }
    pub fn tackle_gnome_baller<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            self.load_if_not_memory(player, &s("gnomeball_npc"));
            if player.get_attribute_2(&s("gnomeball_npc"), &Some(-1)).unwrap() == 0 || n.get_id() != player.get_attribute_2(&s("gnomeball_npc"), &Some(-1)).unwrap() {
                player.message(&s("the gnome isn't carrying the ball"));
            } else {
                Functions::thinkbubble(&Item::new(ItemId::GNOME_BALL.id()));
                Functions::mes(&arr!([s("you attempt to tackle the gnome")]));
                Functions::delay_1(3).await;
                if DataConversions::random(0, 1) == 0 {
                    player.player_server_message(MessageType::QUEST, &s("You skillfully grab the ball"));
                    player.player_server_message(MessageType::QUEST, &s("and push the gnome to the floor"));
                    Functions::npcsay(player, n, &arr!([s("grrrr")])).await;
                    Functions::give(player, ItemId::GNOME_BALL.id(), 1);
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), GnomeNpcs::TACKLING_XP().get().at(DataConversions::random(0, 1)), true);
                    player.set_attribute(&s("gnomeball_npc"), &Object::from(0_i32));
                    n.set_combat_timer_1(-640 * 4);
                } else {
                    player.player_server_message(MessageType::QUEST, &s("You're pushed away by the gnome"));
                    Functions::say_3(player, n, &arr!([s("ouch")])).await;
                    player.damage(f64::ceil((player.get_skills().get_level(Skill::HITS().get().id().unwrap()) as f64) * 0.05) as i32);
                    Functions::npcsay(player, n, &arr!([s("hee hee")])).await;
                }
            }
        })
    }
}

class! {
    pub GnomeNpcsBallProjectileEvent1(GnomeNpcsBallProjectileEvent1Fields): BallProjectileEvent, "com.openrsc.server.plugins.authentic.minigames.gnomeball.GnomeNpcs$1" [] {
    }
    methods {
        BALL_PROJECTILE_EVENT_DO_SPELL: fn(&Obj) = |this| GnomeNpcsBallProjectileEvent1::of(this).do_spell();
    }
}

impl GnomeNpcsBallProjectileEvent1 {
    pub fn new(world: &World, caster: &Mob, opponent: &Mob, type_: i32) -> Self {
        let this = Self::create();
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
    pub GnomeNpcsSingleEvent1(GnomeNpcsSingleEvent1Fields): SingleEvent, "com.openrsc.server.plugins.authentic.minigames.gnomeball.GnomeNpcs$2" [] {
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| GnomeNpcsSingleEvent1::of(this).action();
    }
}

impl GnomeNpcsSingleEvent1 {
    pub fn new(world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        self.get_owner().message(&s("the gnome throws you a long ball"));
        Functions::give(&self.get_owner(), ItemId::GNOME_BALL.id(), 1);
        self.get_owner().set_attribute(&s("throwing_ball_game"), &Object::from(false));
    }
}
