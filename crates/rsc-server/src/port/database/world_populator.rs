// Translated from com.openrsc.server.database.WorldPopulator by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WorldPopulator(WorldPopulatorFields): Obj, "com.openrsc.server.database.WorldPopulator" [] {
        world: World,
        gameobjlocs: List<GameObjectLoc>,
        npclocs: List<NPCLoc>,
        itemlocs: List<ItemLoc>,
    }
    methods {
    }
}

impl WorldPopulator {
    pub fn new(world: &World) -> Self {
        let this = Self::create();
        this.init(world);
        this
    }
    pub fn init(&self, world: &World) {
        self.f().gameobjlocs.set(List::<GameObjectLoc>::new());
        self.f().npclocs.set(List::<NPCLoc>::new());
        self.f().itemlocs.set(List::<ItemLoc>::new());
        self.f().world.set(world.clone());
    }
    pub fn populate_world(&self) {
        self.f().gameobjlocs.get().clear();
        self.f().npclocs.get().clear();
        self.f().itemlocs.get().clear();
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            let mut count_obj: i32 = 0;
            let mut authentic_scenery_file: Str = null();
            let mut authentic_boundary_file: Str = null();
            let mut authentic_ground_items_file: Str = null();
            let mut authentic_mob_file: Str = null();
            authentic_scenery_file = s("/defs/locs/SceneryLocs.json");
            authentic_boundary_file = s("/defs/locs/BoundaryLocs.json");
            authentic_ground_items_file = s("/defs/locs/GroundItems.json");
            authentic_mob_file = s("/defs/locs/NpcLocs.json");
            self.load_game_obj_locs(&cat!(self.get_world().get_server().get_config().f().config_dir.get(), authentic_boundary_file), WorldPopulatorLocType::Boundary);
            self.load_game_obj_locs(&cat!(self.get_world().get_server().get_config().f().config_dir.get(), authentic_scenery_file), WorldPopulatorLocType::Scenery);
            self.load_custom_locs(WorldPopulatorLocType::Boundary);
            self.load_custom_locs(WorldPopulatorLocType::Scenery);
            for loc in self.f().gameobjlocs.get().each() {
                let object: GameObjectLoc = loc.clone();
                if Formulae::is_p2_p(false, &arr!([object.get_location().get_x().obj(), object.get_location().get_y().obj()])) && !self.get_world().get_server().get_config().f().member_world.get() && !EntityDef::f(&self.get_world().get_server().get_entity_handler().get_game_object_def(object.get_id())).description.get().contains(&s("members server")) {
                    continue;
                }
                let obj: GameObject = GameObject::new_5(&self.get_world(), &object.f().location.get(), object.f().id.get(), object.f().direction.get(), object.f().type_.get());
                self.get_world().register_game_object(&obj);
                if obj.get_type() == 0 {
                    self.get_world().add_scenery_loc(&obj.get_location(), Some(obj.get_id()));
                }
                count_obj += 1;
            }
            self.load_npc_locs(&cat!(self.get_world().get_server().get_config().f().config_dir.get(), authentic_mob_file));
            self.load_custom_locs(WorldPopulatorLocType::NPC);
            for loc in self.f().npclocs.get().each() {
                let mut n: NPCLoc = loc.clone();
                if Formulae::is_p2_p(false, &arr!([n.start_x().obj(), n.start_y().obj()])) && !self.get_world().get_server().get_config().f().member_world.get() {
                    n = null();
                    continue;
                }
                if self.get_world().get_server().get_entity_handler().get_npc_def(n.f().id.get()).is_members() && self.get_world().get_server().get_entity_handler().get_npc_def(n.f().id.get()).is_attackable() && !self.get_world().get_server().get_config().f().member_world.get() {
                    n = null();
                    continue;
                }
                self.get_world().register_npc(&Npc::new(&self.get_world(), &n));
            }
            let mut count_gi: i32 = 0;
            self.load_item_locs(&cat!(self.get_world().get_server().get_config().f().config_dir.get(), authentic_ground_items_file));
            self.load_custom_locs(WorldPopulatorLocType::GroundItem);
            for loc in self.f().itemlocs.get().each() {
                let mut i: ItemLoc = loc.clone();
                if !self.get_world().get_server().get_config().f().member_world.get() {
                    if self.get_world().get_server().get_entity_handler().get_item_def(i.f().id.get()).is_members_only() {
                        continue;
                    }
                }
                if Formulae::is_p2_p(false, &arr!([i.obj()])) && !self.get_world().get_server().get_config().f().member_world.get() {
                    i = null();
                    continue;
                }
                self.get_world().register_item(&GroundItem::new(&self.get_world(), &i));
                count_gi += 1;
            }
            let in_use_item_ids: Array<Option<i64>> = self.get_world().get_server().get_database().get_in_use_item_ids();
            for item_id in in_use_item_ids.each() {
                self.get_world().get_server().get_database().get_item_id_list().add(&item_id);
            }
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let e = thrown;
                    SystemUtil::exit(1);
                }
            }
        }
    }
    pub fn get_world(&self) -> World {
        return self.f().world.get();
    }
    pub fn load_custom_locs(&self, type_: WorldPopulatorLocType) {
        match type_.checked() {
            WorldPopulatorLocType::Boundary => {
                return;
            }
            WorldPopulatorLocType::Scenery => {
                self.load_game_obj_locs(&cat!(self.get_world().get_server().get_config().f().config_dir.get(), "/defs/locs/SceneryLocsDiscontinued.json"), type_);
                return;
            }
            WorldPopulatorLocType::NPC => {
                self.load_npc_locs(&cat!(self.get_world().get_server().get_config().f().config_dir.get(), "/defs/locs/NpcLocsDiscontinued.json"));
                return;
            }
            WorldPopulatorLocType::GroundItem => {
                return;
            }
            _ => {}
        }
    }
    pub fn load_npc_locs(&self, filename: &Str) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            let object: JSONObject = JSONObject::new_string(&Str::new_bytes(&Files::read_all_bytes(&Paths::get(filename, &Array::<Str>::new(0)))));
            let loc_defs: JSONArray = object.get_json_array(&JSONObject::get_names(&object).at(0));
            let mut loc_obj: JSONObject = null();
            let mut start: JSONObject = null();
            let mut min: JSONObject = null();
            let mut max: JSONObject = null();
            {
                let mut i: i32 = 0;
                while i < loc_defs.length() {
                    let loc: NPCLoc = NPCLoc::new();
                    loc_obj = loc_defs.get_json_object(i);
                    loc.f().id.set(loc_obj.get_int(&s("id")));
                    start = loc_obj.get_json_object(&s("start"));
                    loc.f().start_x.set(start.get_int(&s("X")));
                    loc.f().start_y.set(start.get_int(&s("Y")));
                    min = loc_obj.get_json_object(&s("min"));
                    loc.f().min_x.set(min.get_int(&s("X")));
                    loc.f().min_y.set(min.get_int(&s("Y")));
                    max = loc_obj.get_json_object(&s("max"));
                    loc.f().max_x.set(max.get_int(&s("X")));
                    loc.f().max_y.set(max.get_int(&s("Y")));
                    if self.f().npclocs.get().stream().any_match(|x: &NPCLoc| x.f().start_x.get() == loc.f().start_x.get() && x.f().start_y.get() == loc.f().start_y.get()) {
                    }
                    self.f().npclocs.get().add(&loc);
                    i += 1;
                }
            }
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let e = thrown;
                }
            }
        }
    }
    pub fn load_item_locs(&self, filename: &Str) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            let object: JSONObject = JSONObject::new_string(&Str::new_bytes(&Files::read_all_bytes(&Paths::get(filename, &Array::<Str>::new(0)))));
            let loc_defs: JSONArray = object.get_json_array(&JSONObject::get_names(&object).at(0));
            let mut loc_obj: JSONObject = null();
            let mut pos: JSONObject = null();
            {
                let mut i: i32 = 0;
                while i < loc_defs.length() {
                    let loc: ItemLoc = ItemLoc::new();
                    loc_obj = loc_defs.get_json_object(i);
                    loc.f().id.set(loc_obj.get_int(&s("id")));
                    pos = loc_obj.get_json_object(&s("pos"));
                    loc.f().x.set(pos.get_int(&s("X")));
                    loc.f().y.set(pos.get_int(&s("Y")));
                    loc.f().amount.set(loc_obj.get_int(&s("amount")));
                    loc.f().respawn_time.set(loc_obj.get_int(&s("respawn")));
                    if self.f().itemlocs.get().stream().any_match(|it: &ItemLoc| it.f().x.get() == loc.f().x.get() && it.f().y.get() == loc.f().y.get()) {
                        self.f().itemlocs.get().remove_if(|it: &ItemLoc| it.f().x.get() == loc.f().x.get() && it.f().y.get() == loc.f().y.get());
                    }
                    self.f().itemlocs.get().add(&loc);
                    i += 1;
                }
            }
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let e = thrown;
                }
            }
        }
    }
    pub fn load_game_obj_locs(&self, filename: &Str, type_: WorldPopulatorLocType) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            let object: JSONObject = JSONObject::new_string(&Str::new_bytes(&Files::read_all_bytes(&Paths::get(filename, &Array::<Str>::new(0)))));
            let loc_defs: JSONArray = object.get_json_array(&JSONObject::get_names(&object).at(0));
            let mut loc_obj: JSONObject = null();
            let mut pos: JSONObject = null();
            {
                let mut i: i32 = 0;
                while i < loc_defs.length() {
                    let loc: GameObjectLoc = GameObjectLoc::new();
                    loc_obj = loc_defs.get_json_object(i);
                    loc.f().id.set(loc_obj.get_int(&s("id")));
                    pos = loc_obj.get_json_object(&s("pos"));
                    loc.f().location.set(Point::new(pos.get_int(&s("X")), pos.get_int(&s("Y"))));
                    loc.f().direction.set(loc_obj.get_int(&s("direction")));
                    if type_ == WorldPopulatorLocType::Scenery {
                        loc.f().type_.set(0);
                    } else if type_ == WorldPopulatorLocType::Boundary {
                        loc.f().type_.set(1);
                    }
                    self.f().gameobjlocs.get().add(&loc);
                    i += 1;
                }
            }
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let e = thrown;
                }
            }
        }
    }
}

java_enum! {
    pub WorldPopulatorLocType(WorldPopulatorLocTypeFields) "com.openrsc.server.database.WorldPopulator$LocType" [] {
    }
    constants {
        Boundary = 0 => |it| it.init();
        GroundItem = 1 => |it| it.init();
        NPC = 2 => |it| it.init();
        Scenery = 3 => |it| it.init();
    }
}

impl WorldPopulatorLocType {
    pub fn init(&self) {
    }
}
