// Translated from com.openrsc.server.plugins.authentic.quests.members.undergroundpass.obstacles.UndergroundPassObstaclesMap3 by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub UndergroundPassObstaclesMap3(UndergroundPassObstaclesMap3Fields): Obj, "com.openrsc.server.plugins.authentic.quests.members.undergroundpass.obstacles.UndergroundPassObstaclesMap3" [OpLocTrigger] {
        base_tick: i32,
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| UndergroundPassObstaclesMap3::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| UndergroundPassObstaclesMap3::of(this).on_op_loc(player, obj, command);
    }
}

impl UndergroundPassObstaclesMap3 {
    pub const DEMONS_CHEST_OPEN: i32 = 911;
    pub const DEMONS_CHEST_CLOSED: i32 = 912;
    #[allow(non_snake_case)]
    pub fn CAGES() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([888, 887]))
    }
    #[allow(non_snake_case)]
    pub fn ZAMORAKIAN_TEMPLE_DOOR() -> &'static Field<i32> {
        static_field!(i32 = 869)
    }
    #[allow(non_snake_case)]
    pub fn boundArea() -> &'static Field<Area> {
        static_field!(Area = Area::new(794, 800, 3467, 3471))
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().base_tick.set(640);
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return Functions::in_array(obj.get_id(), &UndergroundPassObstaclesMap3::CAGES().get()) || obj.get_id() == UndergroundPassObstaclesMap3::DEMONS_CHEST_CLOSED || obj.get_id() == UndergroundPassObstaclesMap3::ZAMORAKIAN_TEMPLE_DOOR().get();
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::in_array(obj.get_id(), &UndergroundPassObstaclesMap3::CAGES().get()) {
                if obj.get_id() == UndergroundPassObstaclesMap3::CAGES().get().at(1) {
                    player.message(&s("the man seems to be entranced"));
                    Functions::mes(&arr!([s("the cage is locked")]));
                    Functions::delay_1(3).await;
                    let souless: Npc = Functions::ifnearvisnpc(player, NpcId::SOULESS_HUMAN.id(), 6);
                    if !souless.is_null() {
                        Functions::npcsay(player, &souless, &arr!([s("kuluf ali monopiate")])).await;
                    }
                    Functions::mes(&arr!([s("you search through the bottom of the cage")]));
                    Functions::delay_1(3).await;
                    if !player.get_cache().has_key(&s("cons_on_doll")) {
                        player.message(&s("but the souless bieng bites into your arm"));
                        if player.get_carried_items().get_equipment().has_equipped(ItemId::KLANKS_GAUNTLETS.id()) {
                            player.message(&s("klanks gaunlett protects you"));
                        } else {
                            player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 10 + 5);
                            Functions::say_3(player, &null(), &arr!([s("aaarrgghh")])).await;
                        }
                    }
                    if !player.get_carried_items().has_catalog_id_2(ItemId::IBANS_CONSCIENCE.id(), &Optional::of(&Some(false))) && !player.get_cache().has_key(&s("cons_on_doll")) {
                        player.message(&s("you find the remains of a dove"));
                        Functions::give(player, ItemId::IBANS_CONSCIENCE.id(), 1);
                    } else {
                        if player.get_carried_items().get_equipment().has_equipped(ItemId::KLANKS_GAUNTLETS.id()) {
                            player.message(&s("but you find find nothing"));
                        } else {
                            player.message(&s("you find nothing"));
                        }
                    }
                } else if obj.get_id() == UndergroundPassObstaclesMap3::CAGES().get().at(0) {
                    player.message(&s("the man seems to be entranced"));
                    Functions::mes(&arr!([s("the cage is locked")]));
                    Functions::delay_1(3).await;
                    let souless: Npc = Functions::ifnearvisnpc(player, NpcId::SOULESS_HUMAN.id(), 6);
                    if !souless.is_null() {
                        Functions::npcsay(player, &souless, &arr!([s("kuluf ali monopiate")])).await;
                    }
                    Functions::mes(&arr!([s("you search through the bottom of the cage")]));
                    Functions::delay_1(3).await;
                    player.message(&s("but the souless bieng bites into your arm"));
                    if player.get_carried_items().get_equipment().has_equipped(ItemId::KLANKS_GAUNTLETS.id()) {
                        player.message(&s("klanks gaunlett protects you"));
                        player.message(&s("but you find find nothing"));
                    } else {
                        player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 10 + 5);
                        Functions::say_3(player, &null(), &arr!([s("aaarrgghh")])).await;
                        player.message(&s("you find nothing"));
                    }
                }
            } else if obj.get_id() == UndergroundPassObstaclesMap3::DEMONS_CHEST_CLOSED {
                Functions::mes(&arr!([s("you attempt to open the chest")]));
                Functions::delay_1(3).await;
                if player.get_carried_items().has_catalog_id_2(ItemId::AMULET_OF_OTHAINIAN.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::AMULET_OF_DOOMION.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::AMULET_OF_HOLTHION.id(), &Optional::of(&Some(false))) && !player.get_cache().has_key(&s("shadow_on_doll")) {
                    Functions::mes(&arr!([s("the three amulets glow red in your satchel")]));
                    Functions::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(ItemId::AMULET_OF_OTHAINIAN.id()));
                    player.get_carried_items().remove(&Item::new(ItemId::AMULET_OF_DOOMION.id()));
                    player.get_carried_items().remove(&Item::new(ItemId::AMULET_OF_HOLTHION.id()));
                    player.message(&s("you place them on the chest and the chest opens"));
                    Functions::changeloc(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), UndergroundPassObstaclesMap3::DEMONS_CHEST_OPEN, obj.get_direction(), obj.get_type()));
                    Functions::addloc_3(&obj.get_world(), &obj.get_loc(), 2000);
                    Functions::delay_1(2).await;
                    player.message(&s("inside you find a strange dark liquid"));
                    Functions::give(player, ItemId::IBANS_SHADOW.id(), 1);
                } else {
                    player.message(&s("but it's magically sealed"));
                }
            } else if obj.get_id() == UndergroundPassObstaclesMap3::ZAMORAKIAN_TEMPLE_DOOR().get() {
                if player.get_x() <= 792 {
                    if player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) == -1 {
                        Functions::mes(&arr!([s("the temple is in ruins...")]));
                        Functions::delay_1(3).await;
                        player.message(&s("...you cannot enter"));
                        return;
                    }
                    if player.get_carried_items().get_equipment().has_equipped(ItemId::ROBE_OF_ZAMORAK_TOP.id()) && player.get_carried_items().get_equipment().has_equipped(ItemId::ROBE_OF_ZAMORAK_BOTTOM.id()) {
                        Functions::changeloc(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), 914, obj.get_direction(), obj.get_type()));
                        Functions::addloc_3(&obj.get_world(), &obj.get_loc(), 3000);
                        player.teleport(792, 3469);
                        Functions::delay().await;
                        player.teleport(795, 3469);
                        Functions::mes(&arr!([s("you pull open the large doors")]));
                        Functions::delay_1(3).await;
                        player.message(&s("and walk into the temple"));
                        if player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) == 7 || player.get_cache().has_key(&s("poison_on_doll")) && player.get_cache().has_key(&s("cons_on_doll")) && player.get_cache().has_key(&s("ash_on_doll")) && player.get_cache().has_key(&s("shadow_on_doll")) {
                            if player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) == 6 {
                                player.update_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS, 7);
                            }
                            player.message(&s("Iban seems to sense danger"));
                            Functions::mes(&arr!([s("@yel@Iban: who dares bring the witches magic into my temple")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("his eyes fixate on you as he raises his arm")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("@yel@Iban: an imposter dares desecrate this sacred place..")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("@yel@Iban: ..home to the only true child of zamorak")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("@yel@Iban: join the damned, mortal")]));
                            Functions::delay_1(3).await;
                            player.message(&s("iban raises his staff to the air"));
                            Functions::mes(&arr!([s("a blast of energy comes from ibans staff")]));
                            Functions::delay_1(3).await;
                            player.message(&s("you are hit by ibans magic bolt"));
                            Functions::display_teleport_bubble(player, player.get_x() + 1, player.get_y(), true);
                            player.damage((f64::floor((Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) as f64) / 10.0) as i32) + 4 + DataConversions::random(-1, 1));
                            Functions::say_3(player, &null(), &arr!([s("aarrgh")])).await;
                            Functions::mes(&arr!([s("@yel@Iban:die foolish mortal")]));
                            Functions::delay_1(3).await;
                            let start: i64 = System::current_time_millis();
                            let area: Area = Areas::get_area(&s("ibans_room"));
                            let delay_ms: i32 = 640;
                            player.get_world().get_server().get_game_event_handler().add(&UndergroundPassObstaclesMap3DelayedEvent1::new(self, start, &area, &player.get_world(), player, delay_ms as i64, &s("Iban's chamber event"), DuplicationStrategy::ONE_PER_MOB));
                        } else {
                            player.message(&s("inside iban stands preaching at the alter"));
                        }
                    } else {
                        Functions::mes(&arr!([s("The door refuses to open")]));
                        Functions::delay_1(3).await;
                        player.message(&s("only followers of zamorak may enter"));
                    }
                } else {
                    Functions::changeloc(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), 914, obj.get_direction(), obj.get_type()));
                    Functions::addloc_3(&obj.get_world(), &obj.get_loc(), 640 * 5);
                    player.teleport(794, 3469);
                    Functions::delay().await;
                    player.teleport(791, 3469);
                    Functions::delay_1(2).await;
                    player.message(&s("you pull open the large doors"));
                    player.message(&s("and walk out of the temple"));
                }
            }
        })
    }
}

class! {
    pub UndergroundPassObstaclesMap3DelayedEvent1(UndergroundPassObstaclesMap3DelayedEvent1Fields): DelayedEvent, "com.openrsc.server.plugins.authentic.quests.members.undergroundpass.obstacles.UndergroundPassObstaclesMap3$1" [] {
        outer: UndergroundPassObstaclesMap3,
        c_start: i64,
        c_area: Area,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| UndergroundPassObstaclesMap3DelayedEvent1::of(this).run();
    }
}

impl UndergroundPassObstaclesMap3DelayedEvent1 {
    pub fn new(outer: &UndergroundPassObstaclesMap3, c_start: i64, c_area: &Area, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str, duplication_strategy: DuplicationStrategy) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_start.set(c_start);
        this.f().c_area.set(c_area.clone());
        this.init(world, owner, delay_ms, descriptor, duplication_strategy);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str, duplication_strategy: DuplicationStrategy) {
        DelayedEvent::init_5(self, world, owner, delay_ms, descriptor, duplication_strategy);
    }
    pub fn run(&self) {
        if System::current_time_millis() - self.f().c_start.get() > ((1000 * 60 * 2) as i64) && self.get_owner().get_location().in_bounds(UndergroundPassObstaclesMap3::boundArea().get().get_min_x(), UndergroundPassObstaclesMap3::boundArea().get().get_min_y(), UndergroundPassObstaclesMap3::boundArea().get().get_max_x(), UndergroundPassObstaclesMap3::boundArea().get().get_max_y()) {
            self.get_owner().message(&s("you're blasted out of the temple"));
            self.get_owner().message(&s("@yel@Iban: and stay out"));
            self.get_owner().teleport(790, 3469);
            self.stop();
        } else if self.get_owner().is_removed() || !self.get_owner().get_location().in_bounds(UndergroundPassObstaclesMap3::boundArea().get().get_min_x(), UndergroundPassObstaclesMap3::boundArea().get().get_min_y() - 3, UndergroundPassObstaclesMap3::boundArea().get().get_max_x() + 4, UndergroundPassObstaclesMap3::boundArea().get().get_max_y() + 3) {
            self.stop();
        } else if self.get_owner().get_attribute_2(&s("iban_bubble_show"), &Some(false)).unwrap() {
            self.stop();
        } else {
            let blast_position: Point = Point::new(DataConversions::random(self.f().c_area.get().get_min_x(), self.f().c_area.get().get_max_x()), DataConversions::random(self.f().c_area.get().get_min_y(), self.f().c_area.get().get_max_y()));
            ActionSender::send_tele_bubble(&self.get_owner(), blast_position.get_x(), blast_position.get_y(), true);
            if self.get_owner().get_location().within_range(&blast_position, 1) {
                let iban_dmg: i32 = (f64::floor((Functions::get_current_level(&self.get_owner(), Skill::HITS().get().id().unwrap()) as f64) / 10.0) as i32) + 4 + DataConversions::random(-1, 1);
                let will_die: bool = iban_dmg >= Functions::get_current_level(&self.get_owner(), Skill::HITS().get().id().unwrap());
                self.get_owner().damage(iban_dmg);
                if !will_die {
                    self.get_owner().teleport(795, 3469);
                    self.get_owner().get_update_flags().set_chat_message(&ChatMessage::new(&self.get_owner(), &s("aarrgh")));
                    self.get_owner().message(&s("you're blasted back to the door"));
                }
            }
        }
    }
}
