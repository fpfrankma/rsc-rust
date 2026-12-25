// Translated from com.openrsc.server.plugins.authentic.misc.StrangeBarrels by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub StrangeBarrels(StrangeBarrelsFields): Obj, "com.openrsc.server.plugins.authentic.misc.StrangeBarrels" [OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| StrangeBarrels::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| StrangeBarrels::of(this).on_op_loc(player, obj, command);
    }
}

impl StrangeBarrels {
    pub const STRANGE_BARREL: i32 = 1178;
    #[allow(non_snake_case)]
    pub fn FOOD() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::BREAD.id(), ItemId::SPINACH_ROLL.id(), ItemId::SLICE_OF_CAKE.id(), ItemId::HALF_A_MEAT_PIE.id(), ItemId::CHEESE.id(), ItemId::HALF_A_REDBERRY_PIE.id(), ItemId::HALF_AN_APPLE_PIE.id(), ItemId::FRESH_PINEAPPLE.id()]))
    }
    #[allow(non_snake_case)]
    pub fn POTION() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::ONE_DEFENSE_POTION.id(), ItemId::ONE_STRENGTH_POTION.id(), ItemId::ONE_RESTORE_PRAYER_POTION.id(), ItemId::ONE_ATTACK_POTION.id()]))
    }
    #[allow(non_snake_case)]
    pub fn OTHER() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::ROPE.id(), ItemId::ROCKS.id(), ItemId::SHIP_TICKET.id(), ItemId::UNIDENTIFIED_SNAKE_WEED.id(), ItemId::COINS.id(), ItemId::BOW_STRING.id(), ItemId::BRONZE_PICKAXE.id(), ItemId::CASKET.id(), ItemId::GOLD_BAR.id(), ItemId::LOGS.id(), ItemId::PARAMAYA_REST_TICKET.id(), ItemId::STEEL_PICKAXE.id(), ItemId::TINDERBOX.id(), ItemId::LIT_TORCH.id()]))
    }
    #[allow(non_snake_case)]
    pub fn WEAPON() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::BRONZE_THROWING_DART.id(), ItemId::BRONZE_THROWING_KNIFE.id(), ItemId::RUNE_THROWING_KNIFE.id(), ItemId::MITHRIL_THROWING_KNIFE.id(), ItemId::STEEL_THROWING_DART.id(), ItemId::IRON_THROWING_DART.id(), ItemId::MITHRIL_THROWING_DART.id(), ItemId::IRON_THROWING_KNIFE.id(), ItemId::STEEL_THROWING_KNIFE.id(), ItemId::ADAMANTITE_THROWING_KNIFE.id(), ItemId::ADAMANTITE_THROWING_DART.id()]))
    }
    #[allow(non_snake_case)]
    pub fn RUNES() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::EARTH_RUNE.id(), ItemId::WATER_RUNE.id(), ItemId::AIR_RUNE.id(), ItemId::FIRE_RUNE.id()]))
    }
    #[allow(non_snake_case)]
    pub fn CERTIFICATE() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::COAL_CERTIFICATE.id(), ItemId::MITHRIL_ORE_CERTIFICATE.id(), ItemId::RAW_BASS_CERTIFICATE.id(), ItemId::RAW_LOBSTER_CERTIFICATE.id(), ItemId::SWORDFISH_CERTIFICATE.id(), ItemId::RAW_SHARK_CERTIFICATE.id(), ItemId::SHARK_CERTIFICATE.id(), ItemId::WILLOW_LOGS_CERTIFICATE.id(), ItemId::YEW_LOGS_CERTIFICATE.id()]))
    }
    #[allow(non_snake_case)]
    pub fn MONSTER() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([NpcId::CHAOS_DWARF.id(), NpcId::DARK_WARRIOR.id(), NpcId::DARKWIZARD_LVL13.id(), NpcId::DEADLY_RED_SPIDER.id(), NpcId::DEATH_WING.id(), NpcId::GIANT.id(), NpcId::GIANT_BAT.id(), NpcId::MUGGER.id(), NpcId::GIANT_SPIDER_LVL8.id(), NpcId::ZOMBIE_LVL24_GEN.id(), NpcId::SKELETON_LVL25.id(), NpcId::SKELETON_LVL21.id(), NpcId::RAT_LVL13.id(), NpcId::HOBGOBLIN_LVL32.id(), NpcId::MOSS_GIANT.id(), NpcId::BLACK_KNIGHT.id(), NpcId::SKELETON_LVL31.id(), NpcId::RAT_LVL8.id(), NpcId::SCORPION.id()]))
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == StrangeBarrels::STRANGE_BARREL;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == StrangeBarrels::STRANGE_BARREL {
                let action: i32 = DataConversions::random(0, 4);
                if action != 0 {
                    player.message(&s("You smash the barrel open."));
                    Functions::delloc(obj);
                    player.get_world().get_server().get_game_event_handler().add(&StrangeBarrelsSingleEvent1::new(self, player, obj, &player.get_world(), &null(), 40000, &s("Smash Strange Barrel")));
                    if action == 1 {
                        self.spawn_monster(player, obj.get_x(), obj.get_y()).await;
                    } else if action == 2 {
                        self.spawn_item(player, obj.get_x(), obj.get_y());
                    } else if action == 3 {
                        self.spawn_item(player, obj.get_x(), obj.get_y());
                        self.spawn_monster(player, obj.get_x(), obj.get_y()).await;
                    } else if action == 4 {
                        player.message(&s("The barrel explodes..."));
                        player.message(&s("...you take some damage..."));
                        Functions::display_teleport_bubble(player, obj.get_x(), obj.get_y(), true);
                        player.damage(DataConversions::random(0, 14));
                    }
                } else {
                    if DataConversions::random(0, 1) != 1 {
                        player.message(&s("You smash the barrel open."));
                        Functions::delloc(obj);
                        Functions::addloc_3(&obj.get_world(), &obj.get_loc(), 40000);
                    } else {
                        if DataConversions::random(0, 1) != 0 {
                            player.message(&s("You were unable to smash this barrel open."));
                            Functions::mes(&arr!([s("You hit the barrel at the wrong angle.")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("You're heavily jarred from the vibrations of the blow.")]));
                            Functions::delay_1(2).await;
                            let reduce_attack: i32 = DataConversions::random(1, 3);
                            let send_update: bool = player.get_client_limitations().f().supports_skill_update.get();
                            player.message(&cat!("Your attack is reduced by ", reduce_attack, "."));
                            player.get_skills().set_level_3(Skill::ATTACK().get().id().unwrap(), player.get_skills().get_level(Skill::ATTACK().get().id().unwrap()) - reduce_attack, send_update);
                            if !send_update {
                                player.get_skills().send_update_all();
                            }
                        } else {
                            player.message(&s("You were unable to smash this barrel open."));
                        }
                    }
                }
            }
        })
    }
    pub fn spawn_monster<'a>(&'a self, player: &'a Player, x: i32, y: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let randomize_monster: i32 = DataConversions::random(0, StrangeBarrels::MONSTER().get().len() - 1);
            let selected_monster: i32 = StrangeBarrels::MONSTER().get().at(randomize_monster);
            let monster: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), selected_monster, x, y, 60000 * 3);
            Functions::delay().await;
            if !monster.is_null() {
                monster.start_combat(player);
            }
        })
    }
    pub fn spawn_item(&self, player: &Player, x: i32, y: i32) {
        let randomize_reward: i32 = DataConversions::random(0, 100);
        let mut select_item_array: Array<i32> = StrangeBarrels::OTHER().get();
        if randomize_reward >= 0 && randomize_reward <= 14 {
            select_item_array = StrangeBarrels::FOOD().get();
        } else if randomize_reward >= 15 && randomize_reward <= 29 {
            select_item_array = StrangeBarrels::POTION().get();
        } else if randomize_reward >= 30 && randomize_reward <= 44 {
            select_item_array = StrangeBarrels::RUNES().get();
        } else if randomize_reward >= 45 && randomize_reward <= 59 {
            select_item_array = StrangeBarrels::CERTIFICATE().get();
        } else if randomize_reward >= 60 && randomize_reward <= 89 {
            select_item_array = StrangeBarrels::OTHER().get();
        } else if randomize_reward >= 90 && randomize_reward <= 100 {
            select_item_array = StrangeBarrels::WEAPON().get();
        }
        let randomize_item: i32 = DataConversions::random(0, select_item_array.len() - 1);
        let selected_item: i32 = select_item_array.at(randomize_item);
        if selected_item == 10 {
            Functions::addobject(selected_item, 100, x, y, player);
        } else {
            Functions::addobject(selected_item, 1, x, y, player);
        }
    }
}

class! {
    pub StrangeBarrelsSingleEvent1(StrangeBarrelsSingleEvent1Fields): SingleEvent, "com.openrsc.server.plugins.authentic.misc.StrangeBarrels$1" [] {
        outer: StrangeBarrels,
        c_player: Player,
        c_obj: GameObject,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| StrangeBarrelsSingleEvent1::of(this).action();
    }
}

impl StrangeBarrelsSingleEvent1 {
    pub fn new(outer: &StrangeBarrels, c_player: &Player, c_obj: &GameObject, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_obj.set(c_obj.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        let new_object_x: i32 = DataConversions::random(467, 476);
        let new_object_y: i32 = DataConversions::random(3699, 3714);
        if !self.f().c_player.get().get_world().get_region_manager().get_region(&Point::location(new_object_x, new_object_y)).get_game_object_2(&Point::location(new_object_x, new_object_y), &self.f().c_player.get()).is_null() {
            Functions::addloc(&GameObject::new(&self.f().c_obj.get().get_world(), &self.f().c_obj.get().get_loc()));
        } else {
            Functions::addloc(&GameObject::new_5(&self.f().c_obj.get().get_world(), &Point::location(new_object_x, new_object_y), 1178, 0, 0));
        }
    }
}
