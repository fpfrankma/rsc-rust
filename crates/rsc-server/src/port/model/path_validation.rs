// Translated from com.openrsc.server.model.PathValidation by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PathValidation(PathValidationFields): Obj, "com.openrsc.server.model.PathValidation" [] {
    }
    methods {
    }
}

impl PathValidation {
    #[allow(non_snake_case)]
    pub fn DEBUG_DISTANCE() -> &'static Field<bool> {
        static_field!(bool = false)
    }
    #[allow(non_snake_case)]
    pub fn DEBUG() -> &'static Field<bool> {
        static_field!(bool = false)
    }
    pub fn check_path(world: &World, src: &Point, dest: &Point) -> bool {
        let path: List<Point> = List::<Point>::new();
        let cur_point: Point = Point::new(src.get_x(), src.get_y());
        let mut diff_x: i32 = dest.get_x() - src.get_x();
        let mut diff_y: i32 = dest.get_y() - src.get_y();
        let max: i32 = i32::max(i32::abs(diff_x), i32::abs(diff_y));
        for current_point in 0..max {
            if diff_x > 0 {
                diff_x -= 1;
            } else if diff_x < 0 {
                diff_x += 1;
            }
            if diff_y > 0 {
                diff_y -= 1;
            } else if diff_y < 0 {
                diff_y += 1;
            }
            path.add_last(&Point::new(dest.get_x() - diff_x, dest.get_y() - diff_y));
        }
        let mut next_point: Point = null();
        while !({ let given: Point = path.poll(); next_point = given.clone(); given }).is_null() {
            if !PathValidation::check_adjacent_distance(world, &cur_point, &next_point, false) {
                return false;
            }
            cur_point.f().x.set(next_point.f().x.get());
            cur_point.f().y.set(next_point.f().y.get());
        }
        return true;
    }
    pub fn check_adjacent_distance(world: &World, cur_point: &Point, next_point: &Point, ignore_projectile_allowed: bool) -> bool {
        return PathValidation::check_adjacent_distance_5(world, cur_point, next_point, ignore_projectile_allowed, true);
    }
    pub fn check_adjacent_distance_5(world: &World, cur_point: &Point, next_point: &Point, ignore_projectile_allowed: bool, want_diag_check: bool) -> bool {
        let coords: Array<i32> = arr!([cur_point.get_x(), cur_point.get_y()]);
        let start_x: i32 = cur_point.get_x();
        let start_y: i32 = cur_point.get_y();
        let dest_x: i32 = next_point.get_x();
        let dest_y: i32 = next_point.get_y();
        let mut my_x_blocked: bool = false;
        let mut my_y_blocked: bool = false;
        let mut new_x_blocked: bool = false;
        let mut new_y_blocked: bool = false;
        if start_x > dest_x {
            my_x_blocked = PathValidation::check_blocking_distance(world, start_x, start_y, CollisionFlag::WALL_EAST, true, ignore_projectile_allowed);
            new_x_blocked = PathValidation::check_blocking_distance(world, start_x - 1, start_y, CollisionFlag::WALL_WEST, false, ignore_projectile_allowed);
            coords.set(0, start_x - 1);
        } else if start_x < dest_x {
            my_x_blocked = PathValidation::check_blocking_distance(world, start_x, start_y, CollisionFlag::WALL_WEST, true, ignore_projectile_allowed);
            new_x_blocked = PathValidation::check_blocking_distance(world, start_x + 1, start_y, CollisionFlag::WALL_EAST, false, ignore_projectile_allowed);
            coords.set(0, start_x + 1);
        }
        if start_y > dest_y {
            my_y_blocked = PathValidation::check_blocking_distance(world, start_x, start_y, CollisionFlag::WALL_NORTH, true, ignore_projectile_allowed);
            new_y_blocked = PathValidation::check_blocking_distance(world, start_x, start_y - 1, CollisionFlag::WALL_SOUTH, false, ignore_projectile_allowed);
            coords.set(1, start_y - 1);
        } else if start_y < dest_y {
            my_y_blocked = PathValidation::check_blocking_distance(world, start_x, start_y, CollisionFlag::WALL_SOUTH, true, ignore_projectile_allowed);
            new_y_blocked = PathValidation::check_blocking_distance(world, start_x, start_y + 1, CollisionFlag::WALL_NORTH, false, ignore_projectile_allowed);
            coords.set(1, start_y + 1);
        }
        if PathValidation::DEBUG_DISTANCE().get() {
        }
        if my_x_blocked && my_y_blocked {
            return false;
        }
        if PathValidation::DEBUG_DISTANCE().get() {
        }
        if my_x_blocked && start_y == dest_y {
            return false;
        }
        if PathValidation::DEBUG_DISTANCE().get() {
        }
        if my_y_blocked && start_x == dest_x {
            return false;
        }
        if PathValidation::DEBUG_DISTANCE().get() {
        }
        if new_x_blocked && new_y_blocked {
            return false;
        }
        if coords.at(0) > start_x {
            new_x_blocked = PathValidation::check_blocking_distance(world, coords.at(0), coords.at(1), CollisionFlag::WALL_EAST, false, ignore_projectile_allowed);
        } else if coords.at(0) < start_x {
            new_x_blocked = PathValidation::check_blocking_distance(world, coords.at(0), coords.at(1), CollisionFlag::WALL_WEST, false, ignore_projectile_allowed);
        }
        if coords.at(1) > start_y {
            new_y_blocked = PathValidation::check_blocking_distance(world, coords.at(0), coords.at(1), CollisionFlag::WALL_NORTH, false, ignore_projectile_allowed);
        } else if coords.at(1) < start_y {
            new_y_blocked = PathValidation::check_blocking_distance(world, coords.at(0), coords.at(1), CollisionFlag::WALL_SOUTH, false, ignore_projectile_allowed);
        }
        if PathValidation::DEBUG_DISTANCE().get() {
        }
        if new_x_blocked && new_y_blocked {
            return false;
        }
        if PathValidation::DEBUG_DISTANCE().get() {
        }
        if new_x_blocked && start_y == coords.at(1) {
            return false;
        }
        if PathValidation::DEBUG_DISTANCE().get() {
        }
        if new_y_blocked && start_x == coords.at(0) {
            return false;
        }
        if PathValidation::DEBUG_DISTANCE().get() {
        }
        if my_x_blocked && new_x_blocked {
            return false;
        }
        if PathValidation::DEBUG_DISTANCE().get() {
        }
        if my_y_blocked && new_y_blocked {
            return false;
        }
        let mut diagonal_blocked: bool = false;
        let mut bit: i32 = 0;
        if start_x + 1 == dest_x && start_y + 1 == dest_y {
            if PathValidation::DEBUG_DISTANCE().get() {
            }
            bit = if want_diag_check { CollisionFlag::WALL_NORTH + CollisionFlag::WALL_EAST } else { -1 };
            diagonal_blocked = PathValidation::check_blocking_distance(world, start_x + 1, start_y + 1, bit, false, ignore_projectile_allowed);
        } else if start_x + 1 == dest_x && start_y - 1 == dest_y {
            if PathValidation::DEBUG_DISTANCE().get() {
            }
            bit = if want_diag_check { CollisionFlag::WALL_SOUTH + CollisionFlag::WALL_EAST } else { -1 };
            diagonal_blocked = PathValidation::check_blocking_distance(world, start_x + 1, start_y - 1, bit, false, ignore_projectile_allowed);
        } else if start_x - 1 == dest_x && start_y + 1 == dest_y {
            if PathValidation::DEBUG_DISTANCE().get() {
            }
            bit = if want_diag_check { CollisionFlag::WALL_NORTH + CollisionFlag::WALL_WEST } else { -1 };
            diagonal_blocked = PathValidation::check_blocking_distance(world, start_x - 1, start_y + 1, bit, false, ignore_projectile_allowed);
        } else if start_x - 1 == dest_x && start_y - 1 == dest_y {
            if PathValidation::DEBUG_DISTANCE().get() {
            }
            bit = if want_diag_check { CollisionFlag::WALL_SOUTH + CollisionFlag::WALL_WEST } else { -1 };
            diagonal_blocked = PathValidation::check_blocking_distance(world, start_x - 1, start_y - 1, bit, false, ignore_projectile_allowed);
        }
        if diagonal_blocked {
            return false;
        }
        let x_diff: i32 = dest_x - start_x;
        let y_diff: i32 = dest_y - start_y;
        let mut diagonal_wall_blocks_diagonal_movement: bool = false;
        if i32::abs(x_diff) == 1 && i32::abs(y_diff) == 1 {
            if PathValidation::DEBUG_DISTANCE().get() {
            }
            diagonal_wall_blocks_diagonal_movement = PathValidation::check_blocking_distance(world, start_x + x_diff, start_y, -2, false, ignore_projectile_allowed) || PathValidation::check_blocking_distance(world, start_x, start_y + y_diff, -2, false, ignore_projectile_allowed);
        }
        if diagonal_wall_blocks_diagonal_movement {
            return false;
        }
        if PathValidation::DEBUG_DISTANCE().get() {
        }
        return true;
    }
    pub fn check_blocking_distance(world: &World, x: i32, y: i32, bit: i32, is_current_tile: bool, ignore_projectile_allowed: bool) -> bool {
        let t: TileValue = world.get_tile_2(x, y);
        if !ignore_projectile_allowed && t.f().projectile_allowed.get() {
            return false;
        }
        return PathValidation::is_blocking(t.f().traversal_mask.get() as i32, bit as i8, is_current_tile);
    }
    pub fn is_blocking(object_value: i32, bit: i8, is_current_tile: bool) -> bool {
        if (bit as i32) > -1 && object_value & (bit as i32) != 0 {
            return true;
        }
        if !is_current_tile && object_value & CollisionFlag::FULL_BLOCK_A != 0 {
            return true;
        }
        if !is_current_tile && object_value & CollisionFlag::FULL_BLOCK_B != 0 {
            return true;
        }
        return (bit as i32) > -2 && !is_current_tile && object_value & CollisionFlag::FULL_BLOCK_C != 0;
    }
    pub fn check_diagonal_pass_through_collisions(world: &World, cur_point: &Point, next_point: &Point) -> bool {
        let x: i32 = cur_point.get_x();
        let y: i32 = cur_point.get_y();
        let x_next: i32 = next_point.get_x();
        let y_next: i32 = next_point.get_y();
        if x_next == x - 1 && y_next == y - 1 {
            return PathValidation::check_northeast(world, cur_point);
        } else if x_next == x + 1 && y_next == y - 1 {
            return PathValidation::check_northwest(world, cur_point);
        } else if x_next == x - 1 && y_next == y + 1 {
            return PathValidation::check_southeast(world, cur_point);
        } else if x_next == x + 1 && y_next == y + 1 {
            return PathValidation::check_southwest(world, cur_point);
        }
        return false;
    }
    pub fn check_northeast(world: &World, cur_point: &Point) -> bool {
        let x: i32 = cur_point.get_x();
        let y: i32 = cur_point.get_y();
        let mut mask: i32 = world.get_tile_2(x - 1, y).f().traversal_mask.get() as i32;
        let mut blocking: bool = mask & CollisionFlag::FULL_BLOCK_A + CollisionFlag::FULL_BLOCK_C != 0;
        if blocking {
            mask = world.get_tile_2(x, y - 1).f().traversal_mask.get() as i32;
            blocking = mask & CollisionFlag::WALL_EAST != 0;
            if blocking {
                return true;
            }
            mask = world.get_tile_2(x - 1, y - 1).f().traversal_mask.get() as i32;
            blocking = mask & CollisionFlag::WALL_WEST != 0;
            if blocking {
                return true;
            }
        }
        mask = world.get_tile_2(x, y - 1).f().traversal_mask.get() as i32;
        blocking = mask & CollisionFlag::FULL_BLOCK_A + CollisionFlag::FULL_BLOCK_C != 0;
        if blocking {
            mask = world.get_tile_2(x - 1, y).f().traversal_mask.get() as i32;
            blocking = mask & CollisionFlag::WALL_NORTH != 0;
            if blocking {
                return true;
            }
            mask = world.get_tile_2(x - 1, y - 1).f().traversal_mask.get() as i32;
            blocking = mask & CollisionFlag::WALL_SOUTH != 0;
            return blocking;
        }
        return false;
    }
    pub fn check_northwest(world: &World, cur_point: &Point) -> bool {
        let x: i32 = cur_point.get_x();
        let y: i32 = cur_point.get_y();
        let mut mask: i32 = world.get_tile_2(x + 1, y).f().traversal_mask.get() as i32;
        let mut blocking: bool = mask & CollisionFlag::FULL_BLOCK_B + CollisionFlag::FULL_BLOCK_C != 0;
        if blocking {
            mask = world.get_tile_2(x, y - 1).f().traversal_mask.get() as i32;
            blocking = mask & CollisionFlag::WALL_WEST != 0;
            if blocking {
                return true;
            }
            mask = world.get_tile_2(x + 1, y + 1).f().traversal_mask.get() as i32;
            blocking = mask & CollisionFlag::WALL_EAST != 0;
            if blocking {
                return true;
            }
        }
        mask = world.get_tile_2(x, y - 1).f().traversal_mask.get() as i32;
        blocking = mask & CollisionFlag::FULL_BLOCK_B + CollisionFlag::FULL_BLOCK_C != 0;
        if blocking {
            mask = world.get_tile_2(x + 1, y).f().traversal_mask.get() as i32;
            blocking = mask & CollisionFlag::WALL_NORTH != 0;
            if blocking {
                return true;
            }
            mask = world.get_tile_2(x + 1, y - 1).f().traversal_mask.get() as i32;
            blocking = mask & CollisionFlag::WALL_SOUTH != 0;
            return blocking;
        }
        return false;
    }
    pub fn check_southeast(world: &World, cur_point: &Point) -> bool {
        let x: i32 = cur_point.get_x();
        let y: i32 = cur_point.get_y();
        let mut mask: i32 = world.get_tile_2(x - 1, y).f().traversal_mask.get() as i32;
        let mut blocking: bool = mask & CollisionFlag::FULL_BLOCK_B + CollisionFlag::FULL_BLOCK_C != 0;
        if blocking {
            mask = world.get_tile_2(x, y + 1).f().traversal_mask.get() as i32;
            blocking = mask & CollisionFlag::WALL_EAST != 0;
            if blocking {
                return true;
            }
            mask = world.get_tile_2(x - 1, y + 1).f().traversal_mask.get() as i32;
            blocking = mask & CollisionFlag::WALL_WEST != 0;
            if blocking {
                return true;
            }
        }
        mask = world.get_tile_2(x, y + 1).f().traversal_mask.get() as i32;
        blocking = mask & CollisionFlag::FULL_BLOCK_B + CollisionFlag::FULL_BLOCK_C != 0;
        if blocking {
            mask = world.get_tile_2(x - 1, y).f().traversal_mask.get() as i32;
            blocking = mask & CollisionFlag::WALL_SOUTH != 0;
            if blocking {
                return true;
            }
            mask = world.get_tile_2(x - 1, y + 1).f().traversal_mask.get() as i32;
            blocking = mask & CollisionFlag::WALL_NORTH != 0;
            return blocking;
        }
        return false;
    }
    pub fn check_southwest(world: &World, cur_point: &Point) -> bool {
        let x: i32 = cur_point.get_x();
        let y: i32 = cur_point.get_y();
        let mut mask: i32 = world.get_tile_2(x + 1, y).f().traversal_mask.get() as i32;
        let mut blocking: bool = mask & CollisionFlag::FULL_BLOCK_A + CollisionFlag::FULL_BLOCK_C != 0;
        if blocking {
            mask = world.get_tile_2(x, y + 1).f().traversal_mask.get() as i32;
            blocking = mask & CollisionFlag::WALL_WEST != 0;
            if blocking {
                return true;
            }
            mask = world.get_tile_2(x + 1, y + 1).f().traversal_mask.get() as i32;
            blocking = mask & CollisionFlag::WALL_EAST != 0;
            if blocking {
                return true;
            }
        }
        mask = world.get_tile_2(x, y + 1).f().traversal_mask.get() as i32;
        blocking = mask & CollisionFlag::FULL_BLOCK_A + CollisionFlag::FULL_BLOCK_C != 0;
        if blocking {
            mask = world.get_tile_2(x + 1, y).f().traversal_mask.get() as i32;
            blocking = mask & CollisionFlag::WALL_SOUTH != 0;
            if blocking {
                return true;
            }
            mask = world.get_tile_2(x + 1, y + 1).f().traversal_mask.get() as i32;
            blocking = mask & CollisionFlag::WALL_NORTH != 0;
            return blocking;
        }
        return false;
    }
    pub fn check_adjacent(mob: &Mob, cur_point: &Point, next_point: &Point) -> bool {
        let coords: Array<i32> = arr!([cur_point.get_x(), cur_point.get_y()]);
        let start_x: i32 = cur_point.get_x();
        let start_y: i32 = cur_point.get_y();
        let dest_x: i32 = next_point.get_x();
        let dest_y: i32 = next_point.get_y();
        let mut my_x_blocked: bool = false;
        let mut my_y_blocked: bool = false;
        let mut new_x_blocked: bool = false;
        let mut new_y_blocked: bool = false;
        if start_x > dest_x {
            my_x_blocked = PathValidation::check_blocking(mob, start_x, start_y, CollisionFlag::WALL_EAST, true);
            new_x_blocked = PathValidation::check_blocking(mob, start_x - 1, start_y, CollisionFlag::WALL_WEST, false);
            coords.set(0, start_x - 1);
        } else if start_x < dest_x {
            my_x_blocked = PathValidation::check_blocking(mob, start_x, start_y, CollisionFlag::WALL_WEST, true);
            new_x_blocked = PathValidation::check_blocking(mob, start_x + 1, start_y, CollisionFlag::WALL_EAST, false);
            coords.set(0, start_x + 1);
        }
        if start_y > dest_y {
            my_y_blocked = PathValidation::check_blocking(mob, start_x, start_y, CollisionFlag::WALL_NORTH, true);
            new_y_blocked = PathValidation::check_blocking(mob, start_x, start_y - 1, CollisionFlag::WALL_SOUTH, false);
            coords.set(1, start_y - 1);
        } else if start_y < dest_y {
            my_y_blocked = PathValidation::check_blocking(mob, start_x, start_y, CollisionFlag::WALL_SOUTH, true);
            new_y_blocked = PathValidation::check_blocking(mob, start_x, start_y + 1, CollisionFlag::WALL_NORTH, false);
            coords.set(1, start_y + 1);
        }
        if PathValidation::DEBUG().get() && mob.is_player() {
        }
        if my_x_blocked && my_y_blocked {
            return false;
        }
        if PathValidation::DEBUG().get() && mob.is_player() {
        }
        if my_x_blocked && start_y == dest_y {
            return false;
        }
        if PathValidation::DEBUG().get() && mob.is_player() {
        }
        if my_y_blocked && start_x == dest_x {
            return false;
        }
        if PathValidation::DEBUG().get() && mob.is_player() {
        }
        if new_x_blocked && new_y_blocked {
            return false;
        }
        if PathValidation::DEBUG().get() && mob.is_player() {
        }
        if new_x_blocked && start_y == coords.at(1) {
            return false;
        }
        if PathValidation::DEBUG().get() && mob.is_player() {
        }
        if new_y_blocked && start_x == coords.at(0) {
            return false;
        }
        if PathValidation::DEBUG().get() && mob.is_player() {
        }
        if my_x_blocked && new_x_blocked || my_y_blocked && new_y_blocked {
            return false;
        }
        if PathValidation::DEBUG().get() && mob.is_player() {
        }
        if coords.at(0) > start_x {
            new_x_blocked = PathValidation::check_blocking(mob, coords.at(0), coords.at(1), CollisionFlag::WALL_EAST, false);
        } else if coords.at(0) < start_x {
            new_x_blocked = PathValidation::check_blocking(mob, coords.at(0), coords.at(1), CollisionFlag::WALL_WEST, false);
        }
        if coords.at(1) > start_y {
            new_y_blocked = PathValidation::check_blocking(mob, coords.at(0), coords.at(1), CollisionFlag::WALL_NORTH, false);
        } else if coords.at(1) < start_y {
            new_y_blocked = PathValidation::check_blocking(mob, coords.at(0), coords.at(1), CollisionFlag::WALL_SOUTH, false);
        }
        if new_x_blocked && new_y_blocked {
            return false;
        }
        if PathValidation::DEBUG().get() && mob.is_player() {
        }
        if new_x_blocked && start_y == coords.at(1) {
            return false;
        }
        if PathValidation::DEBUG().get() && mob.is_player() {
        }
        if new_y_blocked && start_x == coords.at(0) {
            return false;
        }
        if PathValidation::DEBUG().get() && mob.is_player() {
        }
        if my_x_blocked && new_x_blocked {
            return false;
        }
        if PathValidation::DEBUG().get() && mob.is_player() {
        }
        if my_y_blocked && new_y_blocked {
            return false;
        }
        if PathValidation::DEBUG().get() && mob.is_player() {
        }
        let mut diagonal_blocked: bool = false;
        if start_x + 1 == dest_x && start_y + 1 == dest_y {
            diagonal_blocked = PathValidation::check_blocking(mob, start_x + 1, start_y + 1, CollisionFlag::WALL_NORTH + CollisionFlag::WALL_EAST, false);
        } else if start_x + 1 == dest_x && start_y - 1 == dest_y {
            diagonal_blocked = PathValidation::check_blocking(mob, start_x + 1, start_y - 1, CollisionFlag::WALL_SOUTH + CollisionFlag::WALL_EAST, false);
        } else if start_x - 1 == dest_x && start_y + 1 == dest_y {
            diagonal_blocked = PathValidation::check_blocking(mob, start_x - 1, start_y + 1, CollisionFlag::WALL_NORTH + CollisionFlag::WALL_WEST, false);
        } else if start_x - 1 == dest_x && start_y - 1 == dest_y {
            diagonal_blocked = PathValidation::check_blocking(mob, start_x - 1, start_y - 1, CollisionFlag::WALL_SOUTH + CollisionFlag::WALL_WEST, false);
        }
        if diagonal_blocked {
            return false;
        }
        if PathValidation::DEBUG().get() && mob.is_player() {
        }
        return !PathValidation::check_diagonal_pass_through_collisions(&mob.get_world(), cur_point, next_point);
    }
    pub fn check_blocking(mob: &Mob, x: i32, y: i32, bit: i32, is_current_tile: bool) -> bool {
        let t: TileValue = mob.get_world().get_tile_2(x, y);
        let mut blocked_path: bool = PathValidation::is_blocking(t.f().traversal_mask.get() as i32, bit as i8, is_current_tile);
        blocked_path |= PathValidation::is_mob_blocking(mob, x, y);
        return blocked_path;
    }
    pub fn is_player_blocking(local_player: &Player, x: i32, y: i32) -> bool {
        local_player.set_last_tile_clicked(&Point::new(x, y));
        match 1 {
            0 => {
                return false;
            }
            1 | 2 => {
                let region: Region = local_player.get_world().get_region_manager().get_region(&Point::location(x, y));
                let player: Player = region.get_player(x, y, local_player, false);
                if !player.is_null() {
                    local_player.face(&player);
                    return true;
                }
                return false;
            }
            _ => {
                return false;
            }
        }
        unreachable!()
    }
    pub fn is_mob_blocking(mob: &Mob, x: i32, y: i32) -> bool {
        let region: Region = mob.get_world().get_region_manager().get_region(&Point::location(x, y));
        if mob.get_x() == x && mob.get_y() == y {
            return false;
        }
        let npc: Npc = region.get_npc(&Point::location(x, y), mob);
        if !npc.is_null() && !Mob::f(&npc).killed.get() && !npc.is_removed() {
            let npc_blocking: i32 = 2;
            if npc_blocking == 0 {
                return false;
            } else if npc_blocking == 1 {
                let combat_lvl_more_than_double: bool = mob.get_combat_level() < npc.get_npc_combat_level() * 2 + 1;
                return combat_lvl_more_than_double && npc.get_def().is_aggressive();
            } else if npc_blocking == 2 {
                return npc.get_def().is_aggressive();
            } else if npc_blocking == 3 {
                return npc.get_def().is_attackable();
            } else if npc_blocking == 4 {
                return true;
            }
        }
        if mob.is_npc() {
            let player: Player = region.get_player(x, y, mob, false);
            return !player.is_null();
        }
        return false;
    }
}
