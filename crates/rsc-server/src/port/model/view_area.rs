// Translated from com.openrsc.server.model.ViewArea by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ViewArea(ViewAreaFields): Obj, "com.openrsc.server.model.ViewArea" [] {
        mob: Mob,
    }
    methods {
    }
}

impl ViewArea {
    pub fn new(mob: &Mob) -> Self {
        let this = Self::create();
        this.init(mob);
        this
    }
    pub fn init(&self, mob: &Mob) {
        self.f().mob.set(mob.clone());
    }
    pub fn get_game_objects_in_view(&self) -> List<GameObject> {
        return self.f().mob.get().get_world().get_region_manager().get_local_objects(&self.f().mob.get());
    }
    pub fn get_items_in_view(&self) -> List<GroundItem> {
        return self.f().mob.get().get_world().get_region_manager().get_local_ground_items(&self.f().mob.get());
    }
    pub fn get_npcs_in_view(&self) -> List<Npc> {
        return self.f().mob.get().get_world().get_region_manager().get_local_npcs(&self.f().mob.get());
    }
    pub fn get_players_in_view(&self) -> List<Player> {
        return self.f().mob.get().get_world().get_region_manager().get_local_players(&self.f().mob.get());
    }
    pub fn get_game_object(&self, location: &Point) -> GameObject {
        for o in self.get_game_objects_in_view().each() {
            if o.get_location().obj().equals(&location.obj()) && o.get_type() != 1 {
                return o.clone();
            }
        }
        return null();
    }
    pub fn get_game_object_3(&self, id: i32, x: i32, y: i32) -> GameObject {
        for o in self.get_game_objects_in_view().each() {
            if o.get_id() == id && o.get_x() == x && o.get_y() == y {
                return o.clone();
            }
        }
        return null();
    }
    pub fn get_wall_object_with_dir(&self, location: &Point, dir: i32) -> GameObject {
        for o in self.get_game_objects_in_view().each() {
            if o.get_direction() == dir && o.get_location().obj().equals(&location.obj()) && o.get_type() != 0 {
                return o.clone();
            }
        }
        return null();
    }
    pub fn get_visible_ground_item(&self, id: i32, location: &Point, player: &Player) -> GroundItem {
        for o in self.get_items_in_view().each() {
            if !o.is_invisible_to_player(player) && o.get_id() == id && o.get_location().obj().equals(&location.obj()) {
                return o.clone();
            }
        }
        return null();
    }
}
