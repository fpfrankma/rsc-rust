// Translated from com.openrsc.server.util.rsc.CollisionFlag by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub CollisionFlag(CollisionFlagFields): Obj, "com.openrsc.server.util.rsc.CollisionFlag" [] {
    }
    methods {
    }
}

impl CollisionFlag {
    pub const WALL_NORTH: i32 = 1;
    pub const WALL_EAST: i32 = 2;
    pub const WALL_SOUTH: i32 = 4;
    pub const WALL_WEST: i32 = 8;
    pub const FULL_BLOCK_A: i32 = 16;
    pub const FULL_BLOCK_B: i32 = 32;
    pub const FULL_BLOCK_C: i32 = 64;
    pub const OBJECT: i32 = 128;
    pub const WALL_NORTH_EAST: i32 = 3;
    pub const WALL_NORTH_WEST: i32 = 9;
    pub const WALL_SOUTH_EAST: i32 = 6;
    pub const WALL_SOUTH_WEST: i32 = 12;
    pub const FULL_BLOCK: i32 = 112;
    pub const WEST_BLOCKED: i32 = 120;
    pub const SOUTH_BLOCKED: i32 = 116;
    pub const NORTH_BLOCKED: i32 = 113;
    pub const EAST_BLOCKED: i32 = 114;
}
