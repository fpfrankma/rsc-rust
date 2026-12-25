// Translated from com.openrsc.server.model.entity.Entity by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Entity(EntityFields): Obj, "com.openrsc.server.model.entity.Entity" [] {
        world: World,
        attributes: Map<Str, Object>,
        id: i32,
        index: i32,
        location: Shared<Point>,
        region: Shared<Region>,
        removed: bool,
        entity_type: EntityEntityType,
    }
    methods {
    }
}

impl Entity {
    pub fn init(&self, world: &World, entity_type: EntityEntityType) {
        self.f().attributes.set(Map::<Str, Object>::new());
        self.f().location.set(Shared::<Point>::new());
        self.f().region.set(Shared::<Region>::new());
        self.f().removed.set(false);
        self.f().world.set(world.clone());
        self.f().entity_type.set(entity_type);
    }
    pub fn update_region(&self) {
        self.update_region_1(&null());
    }
    pub fn update_region_1(&self, old_location: &Point) {
        if !self.get_region().is_null() && !old_location.is_null() {
            self.f().region.get().get().remove_entity_2(old_location, self);
        }
        let new_region: Region = self.get_world().get_region_manager().get_region(&self.get_location());
        if !self.is_removed() {
            self.f().region.get().set(&new_region);
            self.f().region.get().get().add_entity(self);
        }
    }
    pub fn within_range_gameobject_int(&self, game_object: &GameObject, radius: i32) -> bool {
        return self.within_range_point_int(&game_object.closest_bound(&self.get_location()), radius);
    }
    pub fn within_range_entity_int(&self, e: &Entity, radius: i32) -> bool {
        return self.within_range_point_int(&e.get_location(), radius);
    }
    pub fn within_range_point_int(&self, point: &Point, radius: i32) -> bool {
        let x_diff: i32 = i32::abs(self.get_location().get_x() - point.get_x());
        let y_diff: i32 = i32::abs(self.get_location().get_y() - point.get_y());
        return x_diff <= radius && y_diff <= radius;
    }
    pub fn within_range90_deg(&self, e: &Entity, radius: i32) -> bool {
        return self.within_range90_deg_point_int(&e.get_location(), radius);
    }
    pub fn within_range90_deg_point_int(&self, point: &Point, radius: i32) -> bool {
        let x_diff: i32 = i32::abs(self.get_location().get_x() - point.get_x());
        let y_diff: i32 = i32::abs(self.get_location().get_y() - point.get_y());
        return x_diff <= radius && y_diff == 0 || x_diff == 0 && y_diff <= radius;
    }
    pub fn get_attribute<T: Java>(&self, string: &Str) -> T {
        return self.f().attributes.get().get(string).cast();
    }
    pub fn get_attribute_2<T: Java>(&self, string: &Str, fail: &T) -> T {
        let object: T = self.f().attributes.get().get(string).cast();
        if !object.is_null() {
            return object.clone();
        }
        return fail.clone();
    }
    pub fn remove_attribute(&self, string: &Str) {
        self.f().attributes.get().remove(string);
    }
    pub fn set_attribute(&self, string: &Str, object: &Object) {
        self.f().attributes.get().put(string, object);
    }
    pub fn get_world(&self) -> World {
        return self.f().world.get();
    }
    pub fn get_config(&self) -> ServerConfiguration {
        return self.get_world().get_server().get_config();
    }
    pub fn get_id(&self) -> i32 {
        return self.f().id.get();
    }
    pub fn set_id(&self, newid: i32) {
        self.f().id.set(newid);
    }
    pub fn get_index(&self) -> i32 {
        return self.f().index.get();
    }
    pub fn set_index(&self, new_index: i32) {
        self.f().index.set(new_index);
    }
    pub fn get_location(&self) -> Point {
        return self.f().location.get().get();
    }
    pub fn set_location(&self, point: &Point) {
        match self.find::<fn(&Obj, &Point)>(ENTITY_SET_LOCATION) {
            Some(found) => found(self.obj_ref(), point),
            None => self.entity_set_location(point),
        }
    }
    pub fn entity_set_location(&self, point: &Point) {
        let old_location: Point = self.f().location.get().get_and_set(point);
        self.update_region_1(&old_location);
    }
    pub fn set_initial_location(&self, player: &Point) {
        self.f().location.get().set(player);
    }
    pub fn get_region(&self) -> Region {
        return self.f().region.get().get();
    }
    pub fn get_x(&self) -> i32 {
        return self.f().location.get().get().get_x();
    }
    pub fn get_y(&self) -> i32 {
        return self.f().location.get().get().get_y();
    }
    pub fn is_removed(&self) -> bool {
        return self.f().removed.get();
    }
    pub fn set_removed(&self, removed: bool) {
        self.f().removed.set(removed);
    }
    pub fn remove(&self) {
        match self.find::<fn(&Obj)>(ENTITY_REMOVE) {
            Some(found) => found(self.obj_ref()),
            None => self.entity_remove(),
        }
    }
    pub fn entity_remove(&self) {
        if self.f().region.get().get().is_null() {
            throw(Throwable::new("IllegalStateException", &s("Region should not be null if remove() is called.").obj().text()));
        }
        self.get_region().remove_entity(self);
        self.set_removed(true);
    }
    pub fn is_on(&self, x: i32, y: i32) -> bool {
        match self.find::<fn(&Obj, i32, i32) -> bool>(ENTITY_IS_ON) {
            Some(found) => found(self.obj_ref(), x, y),
            None => missing("model.entity.Entity.isOn(int,int)"),
        }
    }
    pub fn is_invisible_to(&self, observer: &Entity) -> bool {
        match self.find::<fn(&Obj, &Entity) -> bool>(ENTITY_IS_INVISIBLE_TO) {
            Some(found) => found(self.obj_ref(), observer),
            None => self.entity_is_invisible_to(observer),
        }
    }
    pub fn entity_is_invisible_to(&self, observer: &Entity) -> bool {
        return false;
    }
    pub fn get_entity_type(&self) -> EntityEntityType {
        return self.f().entity_type.get();
    }
    pub fn is_player(&self) -> bool {
        return self.f().entity_type.get() == EntityEntityType::PLAYER;
    }
    pub fn is_npc(&self) -> bool {
        return self.f().entity_type.get() == EntityEntityType::NPC;
    }
}
