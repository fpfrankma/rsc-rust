// Translated from com.openrsc.server.model.WalkingQueue by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WalkingQueue(WalkingQueueFields): Obj, "com.openrsc.server.model.WalkingQueue" [] {
        debug: bool,
        mob: Mob,
        path: Path,
        player_was_walking: bool,
    }
    methods {
    }
}

impl WalkingQueue {
    pub fn new(entity: &Mob) -> Self {
        let this = Self::create();
        this.init(entity);
        this
    }
    pub fn init(&self, entity: &Mob) {
        self.f().debug.set(false);
        self.f().mob.set(entity.clone());
    }
    pub fn handle_player_finished_walking(&self) {
        if self.f().player_was_walking.get() {
            let current_player: Player = if self.f().mob.get().is_player() { self.f().mob.get().cast::<Player>() } else { null() };
            if !current_player.is_null() && !current_player.is_busy() {
                let target_tile: Point = current_player.get_last_tile_clicked();
                if !target_tile.is_null() {
                    let region: Region = current_player.get_world().get_region_manager().get_region(&target_tile);
                    let target: Player = region.get_player(target_tile.get_x(), target_tile.get_y(), &current_player, false);
                    if !target.is_null() && !target.same(&current_player) {
                        let target_within_one_tile: bool = current_player.within_range_point_int(&target_tile, 1);
                        if target_within_one_tile {
                            current_player.face(&target);
                        }
                    }
                    current_player.set_last_tile_clicked(&null());
                }
            }
        }
        self.f().player_was_walking.set(false);
    }
    pub fn process_next_movement(&self) {
        if self.f().path.get().is_null() {
            self.handle_player_finished_walking();
            return;
        } else if self.f().path.get().is_empty() {
            self.handle_player_finished_walking();
            self.reset();
            return;
        }
        self.f().player_was_walking.set(true);
        let mut walk_point: Point = self.f().path.get().poll();
        if self.f().mob.get().get_attribute_2(&s("blink"), &Some(false)).unwrap() {
            if self.f().path.get().size() >= 1 {
                walk_point = self.f().path.get().get_last_point();
                self.f().mob.get().cast::<Player>().teleport_3(walk_point.get_x(), walk_point.get_y(), false);
            }
            return;
        }
        let dest_x: i32 = walk_point.get_x();
        let dest_y: i32 = walk_point.get_y();
        let start_x: i32 = self.f().mob.get().get_x();
        let start_y: i32 = self.f().mob.get().get_y();
        if !PathValidation::check_adjacent(&self.f().mob.get(), &Point::new(start_x, start_y), &Point::new(dest_x, dest_y)) {
            self.reset();
            if self.f().debug.get() && self.f().mob.get().is_player() {
            }
            return;
        }
        if self.f().mob.get().is_npc() {
            let loc: NPCLoc = self.f().mob.get().cast::<Npc>().get_loc();
            if Point::location(dest_x, dest_y).in_bounds(loc.min_x() - 12, loc.min_y() - 12, loc.max_x() + 12, loc.max_y() + 12) || dest_x == 0 && dest_y == 0 {
                self.f().mob.get().face_point(&Point::location(dest_x, dest_y));
                self.f().mob.get().set_location(&Point::location(dest_x, dest_y));
            }
        } else {
            let player: Player = self.f().mob.get().cast::<Player>();
            player.face_point(&Point::location(dest_x, dest_y));
            player.set_location(&Point::location(dest_x, dest_y));
            player.step_increment_activity();
        }
    }
    pub fn get_next_movement(&self) -> Point {
        if self.f().path.get().is_null() || self.f().path.get().is_empty() {
            return self.f().mob.get().get_location();
        }
        let dest_point: Point = self.f().path.get().get_next_point();
        let cur_point: Point = self.f().mob.get().get_location();
        if !PathValidation::check_adjacent(&self.f().mob.get(), &cur_point, &dest_point) {
            return cur_point.clone();
        } else {
            return dest_point.clone();
        }
        unreachable!()
    }
    pub fn reset(&self) {
        self.f().path.set(null());
        if self.f().mob.get().is_player() {
            if !self.f().mob.get().get_drop_item_event().is_null() {
                self.f().mob.get().run_drop_event(true);
            }
        }
        if !self.f().mob.get().get_talk_to_npc_event().is_null() {
            self.f().mob.get().run_talk_to_npc_event();
        }
    }
    pub fn finished(&self) -> bool {
        return self.f().path.get().is_null() || self.f().path.get().is_empty();
    }
    pub fn set_path(&self, path: &Path) {
        self.f().path.set(path.clone());
    }
}
