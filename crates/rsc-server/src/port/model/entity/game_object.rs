// Translated from com.openrsc.server.model.entity.GameObject by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GameObject(GameObjectFields): Entity, "com.openrsc.server.model.entity.GameObject" [] {
        direction: i32,
        loc: GameObjectLoc,
        game_object_type: GameObjectType,
    }
    methods {
        ENTITY_IS_ON: fn(&Obj, i32, i32) -> bool = |this, x, y| GameObject::of(this).is_on(x, y);
        EQUALS: fn(&Obj, &Object) -> bool = |this, o| GameObject::of(this).equals(o);
        TO_STRING: fn(&Obj) -> Str = |this| GameObject::of(this).to_string();
    }
}

impl GameObject {
    pub fn new(world: &World, loc: &GameObjectLoc) -> Self {
        let this = Self::create();
        this.init(world, loc);
        this
    }
    pub fn init(&self, world: &World, loc: &GameObjectLoc) {
        Entity::init(self, world, EntityEntityType::GAME_OBJECT);
        self.f().direction.set(loc.get_direction());
        self.f().game_object_type.set(GameObjectType::from_int(loc.get_type()));
        self.f().loc.set(loc.clone());
        Entity::set_id(self, loc.get_id());
    }
    pub fn new_5(world: &World, location: &Point, id: i32, direction: i32, type_: i32) -> Self {
        let this = Self::create();
        this.init_5(world, location, id, direction, type_);
        this
    }
    pub fn init_5(&self, world: &World, location: &Point, id: i32, direction: i32, type_: i32) {
        self.init(world, &GameObjectLoc::new_int_int_int_int_int(id, location.get_x(), location.get_y(), direction, type_));
    }
    pub fn new_world_point_int_int_int_int(world: &World, location: &Point, id: i32, perm_id: i32, direction: i32, type_: i32) -> Self {
        let this = Self::create();
        this.init_world_point_int_int_int_int(world, location, id, perm_id, direction, type_);
        this
    }
    pub fn init_world_point_int_int_int_int(&self, world: &World, location: &Point, id: i32, perm_id: i32, direction: i32, type_: i32) {
        self.init(world, &GameObjectLoc::new_int_int_int_int_int_int(id, perm_id, location.get_x(), location.get_y(), direction, type_));
    }
    pub fn new_world_point_int_int_int_string(world: &World, location: &Point, id: i32, direction: i32, type_: i32, owner: &Str) -> Self {
        let this = Self::create();
        this.init_world_point_int_int_int_string(world, location, id, direction, type_, owner);
        this
    }
    pub fn init_world_point_int_int_int_string(&self, world: &World, location: &Point, id: i32, direction: i32, type_: i32, owner: &Str) {
        self.init(world, &GameObjectLoc::new_int_int_int_int_int_string(id, location.get_x(), location.get_y(), direction, type_, owner));
    }
    pub fn get_object_boundary(&self) -> Array<Point> {
        let dir: i32 = self.get_direction();
        let mut min_x: i32 = self.get_x();
        let mut min_y: i32 = self.get_y();
        let mut max_x: i32 = min_x;
        let mut max_y: i32 = min_y;
        if self.is_scenery() {
            let mut world_width: i32 = 0;
            let mut world_height: i32 = 0;
            if dir != 0 && dir != 4 {
                world_width = self.get_game_object_def().get_height();
                world_height = self.get_game_object_def().get_width();
            } else {
                world_height = self.get_game_object_def().get_height();
                world_width = self.get_game_object_def().get_width();
            }
            max_x = world_width + self.get_x() - 1;
            max_y = world_height + self.get_y() - 1;
            if self.get_game_object_def().get_type() == 2 || self.get_game_object_def().get_type() == 3 {
                if dir == 0 {
                    world_width += 1;
                    min_x -= 1;
                }
                if dir == 2 {
                    world_height += 1;
                }
                if dir == 6 {
                    min_y -= 1;
                    world_height += 1;
                }
                if dir == 4 {
                    world_width += 1;
                }
                max_x = world_width + self.get_x() - 1;
                max_y = world_height + self.get_y() - 1;
            }
        } else if self.is_boundary() {
            if dir == 0 {
                min_x = self.get_x();
                min_y = self.get_y() - 1;
                max_x = self.get_x();
                max_y = self.get_y();
            } else if dir != 1 {
                min_x = self.get_x();
                min_y = self.get_y();
                max_x = self.get_x();
                max_y = self.get_y();
                if dir == 3 || dir == 2 {
                    min_x = self.get_x() - 1;
                    min_y = self.get_y() - 1;
                    max_x = self.get_x() + 1;
                    max_y = self.get_y() + 1;
                }
            } else {
                min_x = self.get_x() - 1;
                min_y = self.get_y();
                max_x = self.get_x();
                max_y = self.get_y();
            }
        }
        return arr!([Point::location(min_x, min_y), Point::location(max_x, max_y)]);
    }
    pub fn extrapolate_all_covered_coordinates(&self, bounds: &Array<Point>) -> List<Point> {
        let extrapolated: List<Point> = List::<Point>::new();
        let x_values: i32 = i32::abs(bounds.at(0).get_x() - bounds.at(1).get_x()) + 1;
        let y_values: i32 = i32::abs(bounds.at(0).get_y() - bounds.at(1).get_y()) + 1;
        let smaller_x: i32 = i32::min(bounds.at(0).get_x(), bounds.at(1).get_x());
        let smaller_y: i32 = i32::min(bounds.at(0).get_y(), bounds.at(1).get_y());
        for x in 0..x_values {
            for y in 0..y_values {
                extrapolated.add(&Point::new(smaller_x + x, smaller_y + y));
            }
        }
        return extrapolated.clone();
    }
    pub fn closest_bound(&self, point: &Point) -> Point {
        let object_points: List<Point> = self.extrapolate_all_covered_coordinates(&self.get_object_boundary());
        if object_points.size() == 0 {
            return null();
        }
        let mut closest: Point = object_points.get(object_points.size() - 1);
        let mut closest_total: i32 = i32::abs(closest.get_x() - point.get_x()) + i32::abs(closest.get_y() - point.get_y());
        for object_point in object_points.each() {
            let current: i32 = i32::abs(object_point.get_x() - point.get_x()) + i32::abs(object_point.get_y() - point.get_y());
            if current < closest_total {
                closest_total = current;
                closest = object_point.clone();
            }
        }
        return closest.clone();
    }
    pub fn is_on(&self, x: i32, y: i32) -> bool {
        let mut width: i32 = 0;
        let mut height: i32 = 0;
        if self.is_boundary() {
            width = { let given: i32 = 1; height = given.clone(); given };
        } else if self.f().direction.get() == 0 || self.f().direction.get() == 4 {
            width = self.get_game_object_def().get_width();
            height = self.get_game_object_def().get_height();
        } else {
            height = self.get_game_object_def().get_width();
            width = self.get_game_object_def().get_height();
        }
        if self.is_boundary() {
            return x >= self.get_x() && x <= self.get_x() + width && y >= self.get_y() && y <= self.get_y() + height;
        } else {
            return x == self.get_x() && y == self.get_y();
        }
        unreachable!()
    }
    pub fn equals(&self, o: &Object) -> bool {
        if o.is::<GameObject>() {
            let go: GameObject = o.cast::<GameObject>();
            return go.get_location().obj().equals(&self.get_location().obj()) && go.get_id() == self.get_id() && go.get_direction() == self.get_direction() && go.get_type() == self.get_type();
        }
        return false;
    }
    pub fn to_string(&self) -> Str {
        return cat!(self.get_type(), ":id = ", self.get_id(), "; dir = ", self.f().direction.get(), "; location = ", self.get_location().to_string(), ";");
    }
    pub fn get_owner(&self) -> Str {
        return self.f().loc.get().get_owner();
    }
    pub fn get_direction(&self) -> i32 {
        return self.f().direction.get();
    }
    pub fn get_door_def(&self) -> DoorDef {
        return self.get_world().get_server().get_entity_handler().get_door_def(Entity::get_id(self));
    }
    pub fn get_game_object_def(&self) -> GameObjectDef {
        return self.get_world().get_server().get_entity_handler().get_game_object_def(Entity::get_id(self));
    }
    pub fn get_loc(&self) -> GameObjectLoc {
        return self.f().loc.get();
    }
    pub fn get_game_object_type(&self) -> GameObjectType {
        return self.f().game_object_type.get();
    }
    pub fn get_type(&self) -> i32 {
        return self.get_game_object_type().get_id();
    }
    pub fn is_boundary(&self) -> bool {
        return self.get_game_object_type() == GameObjectType::BOUNDARY;
    }
    pub fn is_scenery(&self) -> bool {
        return self.get_game_object_type() == GameObjectType::SCENERY;
    }
}
