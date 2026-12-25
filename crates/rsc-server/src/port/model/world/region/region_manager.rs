// Translated from com.openrsc.server.model.world.region.RegionManager by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub RegionManager(RegionManagerFields): Obj, "com.openrsc.server.model.world.region.RegionManager" [] {
        regions: Map<Option<i32>, Map<Option<i32>, Region>>,
        world: World,
    }
    methods {
    }
}

impl RegionManager {
    pub fn new(world: &World) -> Self {
        let this = Self::create();
        this.init(world);
        this
    }
    pub fn init(&self, world: &World) {
        self.f().world.set(world.clone());
        self.f().regions.set(Map::<Option<i32>, Map<Option<i32>, Region>>::new());
    }
    pub fn load(&self) {
        self.get_world().get_world_loader().load_world();
    }
    pub fn get_local_players(&self, entity: &Entity) -> List<Player> {
        let local_players: Set<Player> = Set::<Player>::new();
        for region in self.get_visible_regions(&entity.get_location()).each() {
            for player in region.get_players().each() {
                if player.within_range(entity) {
                    local_players.add(&player);
                }
            }
        }
        return local_players.list();
    }
    pub fn get_local_npcs(&self, entity: &Entity) -> List<Npc> {
        let local_npcs: Set<Npc> = Set::<Npc>::new();
        for region in self.get_visible_regions(&entity.get_location()).each() {
            for npc in region.get_npcs().each() {
                if npc.within_range(entity) {
                    local_npcs.add(&npc);
                }
            }
        }
        return local_npcs.list();
    }
    pub fn get_local_objects(&self, entity: &Mob) -> List<GameObject> {
        let local_objects: Set<GameObject> = Set::<GameObject>::new();
        {
            let region: Iter<Region> = self.get_visible_regions(&entity.get_location()).iterator();
            while region.has_next() {
                let objects: List<GameObject> = region.next().get_game_objects();
                {
                    {
                        let o: Iter<GameObject> = objects.iterator();
                        while o.has_next() {
                            let game_object: GameObject = o.next();
                            if game_object.get_location().within_grid_range(&entity.get_location(), 2) {
                                local_objects.add(&game_object);
                            }
                        }
                    }
                }
            }
        }
        return local_objects.list();
    }
    pub fn get_local_ground_items(&self, entity: &Mob) -> List<GroundItem> {
        let local_items: Set<GroundItem> = Set::<GroundItem>::new();
        for region in self.get_visible_regions(&entity.get_location()).each() {
            for o in region.get_ground_items().each() {
                if o.get_location().within_grid_range(&entity.get_location(), 2) {
                    local_items.add(&o);
                }
            }
        }
        return local_items.list();
    }
    pub fn get_visible_regions(&self, location: &Point) -> Set<Region> {
        let view_distance: i32 = 2 << 3;
        let region_x: i32 = location.get_x() / Constants::REGION_SIZE;
        let region_y: i32 = location.get_y() / Constants::REGION_SIZE;
        let offset_x: i32 = location.get_x() % Constants::REGION_SIZE;
        let offset_y: i32 = location.get_y() % Constants::REGION_SIZE;
        let x_mod: List<Option<i32>> = List::<Option<i32>>::new();
        let y_mod: List<Option<i32>> = List::<Option<i32>>::new();
        x_mod.add(&Some(0));
        y_mod.add(&Some(0));
        let visible: Set<Region> = Set::<Region>::new();
        if offset_x <= view_distance {
            x_mod.add(&Some(-1));
        } else if Constants::REGION_SIZE - offset_x <= view_distance {
            x_mod.add(&Some(1));
        }
        if offset_y <= view_distance {
            y_mod.add(&Some(-1));
        } else if Constants::REGION_SIZE - offset_y <= view_distance {
            y_mod.add(&Some(1));
        }
        for x in x_mod.each() {
            let x: i32 = x.unwrap();
            for y in y_mod.each() {
                let y: i32 = y.unwrap();
                let tmp_region: Region = self.get_region_from_sector_coordinates(region_x + x, region_y + y);
                if !tmp_region.is_null() {
                    visible.add(&tmp_region);
                }
            }
        }
        return visible.clone();
    }
    pub fn get_region_from_sector_coordinates(&self, region_x: i32, region_y: i32) -> Region {
        if !self.get_regions().contains_key(&Some(region_x)) {
            self.get_regions().put(&Some(region_x), &Map::<Option<i32>, Region>::new());
        }
        if !self.get_regions().get(&Some(region_x)).contains_key(&Some(region_y)) {
            self.get_regions().get(&Some(region_x)).put(&Some(region_y), &Region::new(self, region_x, region_y));
        }
        return self.get_regions().get(&Some(region_x)).get(&Some(region_y));
    }
    pub fn get_region_2(&self, x: i32, y: i32) -> Region {
        let region_x: i32 = x / Constants::REGION_SIZE;
        let region_y: i32 = y / Constants::REGION_SIZE;
        return self.get_region_from_sector_coordinates(region_x, region_y);
    }
    pub fn get_region(&self, object_coordinates: &Point) -> Region {
        return self.get_region_2(object_coordinates.get_x(), object_coordinates.get_y());
    }
    pub fn within_world(&self, x: i32, y: i32) -> bool {
        return x >= 0 && x < Constants::MAX_WIDTH && y >= 0 && y < Constants::MAX_HEIGHT;
    }
    pub fn get_tile_2(&self, x: i32, y: i32) -> TileValue {
        if !self.within_world(x, y) {
            return null();
        }
        return self.get_region_2(x, y).get_tile_value(x % Constants::REGION_SIZE, y % Constants::REGION_SIZE);
    }
    pub fn get_tile(&self, point: &Point) -> TileValue {
        return self.get_tile_2(point.get_x(), point.get_y());
    }
    pub fn get_regions(&self) -> Map<Option<i32>, Map<Option<i32>, Region>> {
        return self.f().regions.get();
    }
    pub fn get_world(&self) -> World {
        return self.f().world.get();
    }
}
