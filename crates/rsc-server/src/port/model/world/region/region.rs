// Translated from com.openrsc.server.model.world.region.Region by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Region(RegionFields): Obj, "com.openrsc.server.model.world.region.Region" [] {
        region_manager: RegionManager,
        players: Multimap<Point, Player>,
        npcs: Multimap<Point, Npc>,
        objects: Multimap<Point, GameObject>,
        items: Multimap<Point, GroundItem>,
        tiles: Array<Array<TileValue>>,
        tile: TileValue,
        region_x: i32,
        region_y: i32,
    }
    methods {
        TO_STRING: fn(&Obj) -> Str = |this| Region::of(this).to_string();
        EQUALS: fn(&Obj, &Object) -> bool = |this, obj| Region::of(this).equals(obj);
        HASH_CODE: fn(&Obj) -> i32 = |this| Region::of(this).hash_code();
    }
}

impl Region {
    pub fn new(region_manager: &RegionManager, region_x: i32, region_y: i32) -> Self {
        let this = Self::create();
        this.init(region_manager, region_x, region_y);
        this
    }
    pub fn init(&self, region_manager: &RegionManager, region_x: i32, region_y: i32) {
        self.f().players.set(Multimaps::synchronized_multimap(&LinkedHashMultimap::create()));
        self.f().npcs.set(Multimaps::synchronized_multimap(&LinkedHashMultimap::create()));
        self.f().objects.set(Multimaps::synchronized_multimap(&LinkedHashMultimap::create()));
        self.f().items.set(Multimaps::synchronized_multimap(&LinkedHashMultimap::create()));
        self.f().region_manager.set(region_manager.clone());
        self.f().region_x.set(region_x);
        self.f().region_y.set(region_y);
        self.f().tiles.set(Array::filled(Constants::REGION_SIZE, || Array::<TileValue>::new(Constants::REGION_SIZE)));
        self.f().tile.set(null());
        for i in 0..Constants::REGION_SIZE {
            for j in 0..Constants::REGION_SIZE {
                self.f().tiles.get().at(i).set(j, TileValue::new());
            }
        }
    }
    pub fn get_players(&self) -> List<Player> {
        return self.f().players.get().values();
    }
    pub fn get_npcs(&self) -> List<Npc> {
        return self.f().npcs.get().values();
    }
    pub fn get_game_objects(&self) -> List<GameObject> {
        return self.f().objects.get().values();
    }
    pub fn get_ground_items(&self) -> List<GroundItem> {
        return self.f().items.get().values();
    }
    pub fn remove_entity(&self, entity: &Entity) {
        self.remove_entity_2(&entity.get_location(), entity);
    }
    pub fn remove_entity_2(&self, location: &Point, entity: &Entity) {
        if entity.is_player() {
            self.f().players.get().remove_pair(location, &entity.up());
        } else if entity.is_npc() {
            self.f().npcs.get().remove_pair(location, &entity.up());
        } else if entity.is::<GameObject>() {
            self.f().objects.get().remove_pair(location, &entity.up());
        } else if entity.is::<GroundItem>() {
            self.f().items.get().remove_pair(location, &entity.up());
        }
    }
    pub fn add_entity(&self, entity: &Entity) {
        if entity.is_removed() {
            return;
        }
        match entity.get_entity_type().checked() {
            EntityEntityType::PLAYER => {
                self.f().players.get().put(&entity.get_location(), &entity.cast::<Player>());
            }
            EntityEntityType::NPC => {
                self.f().npcs.get().put(&entity.get_location(), &entity.cast::<Npc>());
            }
            EntityEntityType::GAME_OBJECT => {
                self.f().objects.get().put(&entity.get_location(), &entity.cast::<GameObject>());
            }
            EntityEntityType::GROUND_ITEM => {
                self.f().items.get().put(&entity.get_location(), &entity.cast::<GroundItem>());
            }
            _ => {}
        }
    }
    pub fn stringify_entities(&self, title: &Str, multimap: &Multimap<Point, Entity>) -> Str {
        let sb: StringBuilder = StringBuilder::new_int(2000);
        sb.append(title).append(":\n");
        for entity in multimap.values().each() {
            sb.append("\t").append(&entity).append("\n");
        }
        return sb.text();
    }
    pub fn to_string(&self) -> Str {
        return self.to_string_4(true, true, true, true);
    }
    pub fn to_string_4(&self, debug_players: bool, debug_npcs: bool, debug_items: bool, debug_objects: bool) -> Str {
        let sb: StringBuilder = StringBuilder::new_int(2000);
        if debug_players {
            sb.append(&self.stringify_entities(&s("Players"), &self.f().players.get().multimap_of())).append("\n");
        }
        if debug_npcs {
            sb.append(&self.stringify_entities(&s("Npcs"), &self.f().npcs.get().multimap_of())).append("\n");
        }
        if debug_items {
            sb.append(&self.stringify_entities(&s("Items"), &self.f().items.get().multimap_of())).append("\n");
        }
        if debug_objects {
            sb.append(&self.stringify_entities(&s("Objects"), &self.f().objects.get().multimap_of())).append("\n");
        }
        return sb.text();
    }
    pub fn get_game_object_4(&self, location: &Point, observer: &Entity, type_: GameObjectType, direction: Option<i32>) -> GameObject {
        return self.f().objects.get().get(location).stream().filter(|obj: &GameObject| type_.is_null() || obj.get_game_object_type() == type_).filter(|obj: &GameObject| observer.is_null() || !obj.is_invisible_to(observer)).filter(|obj: &GameObject| direction.is_null() || obj.get_direction() == direction.unwrap()).find_first().or_else(&null::<GameObject>());
    }
    pub fn get_game_object(&self, location: &Point) -> GameObject {
        return self.get_game_object_4(location, &null(), null(), null());
    }
    pub fn get_game_object_2(&self, location: &Point, entity: &Entity) -> GameObject {
        return self.get_game_object_4(location, entity, GameObjectType::SCENERY, null());
    }
    pub fn get_wall_game_object(&self, location: &Point, direction: i32) -> GameObject {
        return self.get_game_object_4(location, &null(), GameObjectType::BOUNDARY, Some(direction));
    }
    pub fn get_npc(&self, location: &Point, observer: &Entity) -> Npc {
        return self.f().npcs.get().get(location).stream().filter(|npc: &Npc| observer.is_null() || !npc.is_invisible_to(observer)).find_first().or_else(&null::<Npc>());
    }
    pub fn get_player(&self, x: i32, y: i32, observer: &Entity, include_self: bool) -> Player {
        return self.f().players.get().get(&Point::new(x, y)).stream().filter(|player: &Player| observer.is_null() || !player.is_invisible_to(observer)).filter(|player: &Player| observer.is_null() || (!include_self || player.obj().equals(&observer.obj()))).find_first().or_else(&null::<Player>());
    }
    pub fn get_item(&self, id: i32, location: &Point, observer: &Entity) -> GroundItem {
        return self.f().items.get().get(location).stream().filter(|item: &GroundItem| id == item.get_id()).filter(|item: &GroundItem| observer.is_null() || !item.is_invisible_to(observer)).find_first().or_else(&null::<GroundItem>());
    }
    pub fn get_tile_value(&self, region_x: i32, region_y: i32) -> TileValue {
        return if !self.f().tile.get().is_null() { self.f().tile.get() } else { self.f().tiles.get().at(region_x).at(region_y) };
    }
    pub fn get_region_y(&self) -> i32 {
        return self.f().region_y.get();
    }
    pub fn check_region_values(&self) {
        let mut all_tiles_equal: bool = true;
        let first_tile: TileValue = self.f().tiles.get().at(0).at(0);
        {
            let mut i: i32 = 0;
            while i < Constants::REGION_SIZE && all_tiles_equal {
                {
                    let mut j: i32 = 0;
                    while j < Constants::REGION_SIZE && all_tiles_equal {
                        all_tiles_equal = all_tiles_equal && first_tile.equals(&self.f().tiles.get().at(i).at(j));
                        j += 1;
                    }
                }
                i += 1;
            }
        }
        if all_tiles_equal {
            self.f().tile.set(self.f().tiles.get().at(0).at(0));
            self.f().tiles.set(null());
        }
    }
    pub fn equals(&self, obj: &Object) -> bool {
        if obj.obj().same(&self.obj()) {
            return true;
        }
        if obj.is::<Region>() {
            let other: Region = obj.cast::<Region>();
            return other.f().region_x.get() == self.f().region_x.get() && other.f().region_y.get() == other.get_region_y();
        }
        return false;
    }
    pub fn hash_code(&self) -> i32 {
        return Point::new(self.f().region_x.get(), self.f().region_y.get()).hash_code();
    }
}
