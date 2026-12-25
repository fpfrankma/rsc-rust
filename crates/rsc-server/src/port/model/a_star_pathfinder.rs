// Translated from com.openrsc.server.model.AStarPathfinder by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub AStarPathfinder(AStarPathfinderFields): Obj, "com.openrsc.server.model.AStarPathfinder" [] {
        debug: bool,
        depth: i32,
        cost_board: Array<Array<AStarPathfinderNode>>,
        world_start: Point,
        point_start: Point,
        point_end: Point,
        starttime: i64,
        endtime: i64,
        path: Path,
        open_nodes: List<AStarPathfinderNode>,
        closed_nodes: List<AStarPathfinderNode>,
    }
    methods {
    }
}

impl AStarPathfinder {
    pub const basicCost: i32 = 10;
    pub const diagCost: i32 = 14;
    pub fn new(world: &World, start: &Point, end: &Point, depth: i32) -> Self {
        let this = Self::create();
        this.init(world, start, end, depth);
        this
    }
    pub fn init(&self, world: &World, start: &Point, end: &Point, depth: i32) {
        self.f().debug.set(false);
        self.f().cost_board.set(null());
        self.f().open_nodes.set(List::<AStarPathfinderNode>::new());
        self.f().closed_nodes.set(List::<AStarPathfinderNode>::new());
        self.f().world_start.set(start.clone());
        self.f().point_start.set(Point::new(depth, depth));
        self.f().point_end.set(Point::new(start.get_x() + depth - end.get_x(), end.get_y() - (start.get_y() - depth)));
        self.f().depth.set(depth);
        self.generate_traversal_info(world, start, depth);
    }
    pub fn feed_path(&self, path: &Path) {
        self.f().path.set(path.clone());
    }
    pub fn generate_traversal_info(&self, world: &World, center: &Point, depth: i32) {
        if depth < 1 {
            return;
        }
        self.f().cost_board.set(Array::filled(2 * depth + 1, || Array::<AStarPathfinderNode>::new(2 * depth + 1)));
        self.init_board(&self.f().cost_board.get());
        let mut curposx: i32 = 0;
        let mut curposy: i32 = 0;
        for x in -depth..=depth {
            for y in -depth..=depth {
                let tile: TileValue = world.get_tile_2(center.get_x() - x, center.get_y() + y);
                if tile.is_null() {
                    continue;
                }
                curposx = x + depth;
                curposy = y + depth;
                if (tile.f().traversal_mask.get() as i32) & (CollisionFlag::FULL_BLOCK_A | CollisionFlag::FULL_BLOCK_B | CollisionFlag::FULL_BLOCK_C) != 0 {
                    if y < depth {
                        self.f().cost_board.get().at(curposx).at(curposy + 1).f().north_blocked.set(true);
                    }
                    if x > -depth {
                        self.f().cost_board.get().at(curposx - 1).at(curposy).f().east_blocked.set(true);
                    }
                    if y > -depth {
                        self.f().cost_board.get().at(curposx).at(curposy - 1).f().south_blocked.set(true);
                    }
                    if x < depth {
                        self.f().cost_board.get().at(curposx + 1).at(curposy).f().west_blocked.set(true);
                    }
                } else {
                    if !self.f().cost_board.get().at(curposx).at(curposy).f().south_blocked.get() {
                        self.f().cost_board.get().at(curposx).at(curposy).f().south_blocked.set((tile.f().traversal_mask.get() as i32) & CollisionFlag::SOUTH_BLOCKED != 0);
                    }
                    if !self.f().cost_board.get().at(curposx).at(curposy).f().west_blocked.get() {
                        self.f().cost_board.get().at(curposx).at(curposy).f().west_blocked.set((tile.f().traversal_mask.get() as i32) & CollisionFlag::WEST_BLOCKED != 0);
                    }
                    if !self.f().cost_board.get().at(curposx).at(curposy).f().north_blocked.get() {
                        self.f().cost_board.get().at(curposx).at(curposy).f().north_blocked.set((tile.f().traversal_mask.get() as i32) & CollisionFlag::NORTH_BLOCKED != 0);
                    }
                    if !self.f().cost_board.get().at(curposx).at(curposy).f().east_blocked.get() {
                        self.f().cost_board.get().at(curposx).at(curposy).f().east_blocked.set((tile.f().traversal_mask.get() as i32) & CollisionFlag::EAST_BLOCKED != 0);
                    }
                }
            }
        }
    }
    pub fn calc_distance(&self, one: &Point, two: &Point) -> i32 {
        let xdiff: i32 = i32::abs(one.get_x() - two.get_x());
        let ydiff: i32 = i32::abs(one.get_y() - two.get_y());
        let short_l: i32 = if xdiff > ydiff { ydiff } else { xdiff };
        let long_l: i32 = if xdiff > ydiff { xdiff } else { ydiff };
        return short_l * AStarPathfinder::diagCost + (long_l - short_l) * AStarPathfinder::basicCost;
    }
    pub fn find_next_node(&self) -> AStarPathfinderNode {
        let mut minimum: i32 = i32::MAX;
        let mut min_node: AStarPathfinderNode = null();
        for node in self.f().open_nodes.get().each() {
            if node.f().h_cost.get() < minimum {
                minimum = node.f().h_cost.get();
                min_node = node.clone();
            } else if node.f().h_cost.get() == minimum && node.f().f_cost.get() < min_node.f().f_cost.get() {
                min_node = node.clone();
            }
        }
        return min_node.clone();
    }
    pub fn build_path(&self) -> Path {
        let parent: Point = self.f().closed_nodes.get().get(self.f().closed_nodes.get().size() - 1).f().parent.get();
        let mut end_node: AStarPathfinderNode = self.f().cost_board.get().at(parent.get_x()).at(parent.get_y());
        while !end_node.is_null() {
            let world_x: i32 = self.f().world_start.get().get_x() + self.f().depth.get() - end_node.f().position.get().get_x();
            let world_y: i32 = self.f().world_start.get().get_y() - self.f().depth.get() + end_node.f().position.get().get_y();
            if end_node.f().parent.get().is_null() {
                end_node = null();
            } else {
                self.f().path.get().add_direct(world_x, world_y);
                end_node = self.f().cost_board.get().at(end_node.f().parent.get().get_x()).at(end_node.f().parent.get().get_y());
            }
        }
        return self.f().path.get();
    }
    pub fn find_path(&self) -> Path {
        if self.f().depth.get() < 1 {
            return null();
        }
        if self.f().point_start.get().get_x() == self.f().point_end.get().get_x() && self.f().point_start.get().get_y() == self.f().point_end.get().get_y() {
            return null();
        }
        let quit: bool = false;
        self.f().starttime.set(System::current_time_millis());
        self.f().cost_board.get().at(self.f().depth.get()).at(self.f().depth.get()).select_node();
        loop {
            let next: AStarPathfinderNode = self.find_next_node();
            self.f().endtime.set(System::current_time_millis());
            if next.is_null() {
                return null();
            }
            if next.f().position.get().get_x() == self.f().point_end.get().get_x() && next.f().position.get().get_y() == self.f().point_end.get().get_y() {
                self.f().closed_nodes.get().add(&next);
                return self.build_path();
            }
            next.select_node();
            if self.f().debug.get() {
            }
        }
        unreachable!()
    }
    pub fn init_board(&self, board: &Array<Array<AStarPathfinderNode>>) {
        if board.is_null() {
            return;
        }
        {
            let mut i: i32 = 0;
            while i < board.at(0).len() {
                {
                    let mut j: i32 = 0;
                    while j < board.at(0).len() {
                        board.at(i).set(j, AStarPathfinderNode::new(self, i, j));
                        j += 1;
                    }
                }
                i += 1;
            }
        }
    }
    pub fn diag_blocked(&self, node: &AStarPathfinderNode, dir: AStarPathfinderadjacentdirection) -> bool {
        let mut neighbor1: AStarPathfinderNode = null();
        let mut neighbor2: AStarPathfinderNode = null();
        if dir == AStarPathfinderadjacentdirection::SOUTHWEST {
            neighbor1 = node.get_neighbor(AStarPathfinderadjacentdirection::WEST);
            if !neighbor1.is_null() {
                neighbor2 = node.get_neighbor(AStarPathfinderadjacentdirection::SOUTH);
                if !neighbor2.is_null() {
                    if !neighbor1.f().south_blocked.get() && !neighbor2.f().west_blocked.get() {
                        return false;
                    }
                }
            }
        } else if dir == AStarPathfinderadjacentdirection::NORTHWEST {
            neighbor1 = node.get_neighbor(AStarPathfinderadjacentdirection::WEST);
            if !neighbor1.is_null() {
                neighbor2 = node.get_neighbor(AStarPathfinderadjacentdirection::NORTH);
                if !neighbor2.is_null() {
                    if !neighbor1.f().north_blocked.get() && !neighbor2.f().west_blocked.get() {
                        return false;
                    }
                }
            }
        } else if dir == AStarPathfinderadjacentdirection::NORTHEAST {
            neighbor1 = node.get_neighbor(AStarPathfinderadjacentdirection::EAST);
            if !neighbor1.is_null() {
                neighbor2 = node.get_neighbor(AStarPathfinderadjacentdirection::NORTH);
                if !neighbor2.is_null() {
                    if !neighbor1.f().north_blocked.get() && !neighbor2.f().east_blocked.get() {
                        return false;
                    }
                }
            }
        } else if dir == AStarPathfinderadjacentdirection::SOUTHEAST {
            neighbor1 = node.get_neighbor(AStarPathfinderadjacentdirection::EAST);
            if !neighbor1.is_null() {
                neighbor2 = node.get_neighbor(AStarPathfinderadjacentdirection::SOUTH);
                if !neighbor2.is_null() {
                    if !neighbor1.f().south_blocked.get() && !neighbor2.f().east_blocked.get() {
                        return false;
                    }
                }
            }
        }
        return true;
    }
}

class! {
    pub AStarPathfinderNode(AStarPathfinderNodeFields): Obj, "com.openrsc.server.model.AStarPathfinder$Node" [] {
        f_cost: i32,
        g_cost: i32,
        h_cost: i32,
        state: AStarPathfindernodestate,
        south_blocked: bool,
        north_blocked: bool,
        west_blocked: bool,
        east_blocked: bool,
        position: Point,
        parent: Point,
        outer: AStarPathfinder,
    }
    methods {
    }
}

impl AStarPathfinderNode {
    pub fn new(outer: &AStarPathfinder, x: i32, y: i32) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init(x, y);
        this
    }
    pub fn init(&self, x: i32, y: i32) {
        self.f().south_blocked.set(false);
        self.f().north_blocked.set(false);
        self.f().west_blocked.set(false);
        self.f().east_blocked.set(false);
        self.f().position.set(Point::new(x, y));
        self.f().f_cost.set(0);
        self.f().g_cost.set(0);
        self.f().h_cost.set(0);
        self.f().state.set(AStarPathfindernodestate::INIT);
    }
    pub fn set_state(&self, state: AStarPathfindernodestate) {
        self.f().state.set(state);
    }
    pub fn update(&self, node: &AStarPathfinderNode, cost: i32) {
        if self.f().state.get() == AStarPathfindernodestate::INIT {
            self.set_state(AStarPathfindernodestate::OPEN);
            self.f().f_cost.set(node.f().f_cost.get() + cost);
            self.calc_g_cost();
            self.f().outer.get().f().open_nodes.get().add(self);
        } else if self.f().state.get() == AStarPathfindernodestate::CLOSED {
            return;
        } else {
            let new_fcost: i32 = node.f().f_cost.get() + cost;
            if new_fcost > self.f().f_cost.get() {
                return;
            }
            self.f().f_cost.set(new_fcost);
        }
        self.calc_h_cost();
        self.f().parent.set(node.f().position.get());
    }
    pub fn calc_g_cost(&self) {
        self.f().g_cost.set(self.f().outer.get().calc_distance(&self.f().position.get(), &self.f().outer.get().f().point_end.get()));
    }
    pub fn calc_h_cost(&self) {
        self.f().h_cost.set(self.f().f_cost.get() + self.f().g_cost.get());
    }
    pub fn get_neighbor(&self, dir: AStarPathfinderadjacentdirection) -> AStarPathfinderNode {
        match dir.checked() {
            AStarPathfinderadjacentdirection::SOUTH => {
                if self.f().position.get().get_y() < 2 * self.f().outer.get().f().depth.get() {
                    return self.f().outer.get().f().cost_board.get().at(self.f().position.get().get_x()).at(self.f().position.get().get_y() + 1);
                } else {
                    return null();
                }
            }
            AStarPathfinderadjacentdirection::SOUTHWEST => {
                if self.f().position.get().get_y() < 2 * self.f().outer.get().f().depth.get() && self.f().position.get().get_x() > 0 {
                    return self.f().outer.get().f().cost_board.get().at(self.f().position.get().get_x() - 1).at(self.f().position.get().get_y() + 1);
                } else {
                    return null();
                }
            }
            AStarPathfinderadjacentdirection::WEST => {
                if self.f().position.get().get_x() > 0 {
                    return self.f().outer.get().f().cost_board.get().at(self.f().position.get().get_x() - 1).at(self.f().position.get().get_y());
                } else {
                    return null();
                }
            }
            AStarPathfinderadjacentdirection::NORTHWEST => {
                if self.f().position.get().get_y() > 0 && self.f().position.get().get_x() > 0 {
                    return self.f().outer.get().f().cost_board.get().at(self.f().position.get().get_x() - 1).at(self.f().position.get().get_y() - 1);
                } else {
                    return null();
                }
            }
            AStarPathfinderadjacentdirection::NORTH => {
                if self.f().position.get().get_y() > 0 {
                    return self.f().outer.get().f().cost_board.get().at(self.f().position.get().get_x()).at(self.f().position.get().get_y() - 1);
                } else {
                    return null();
                }
            }
            AStarPathfinderadjacentdirection::NORTHEAST => {
                if self.f().position.get().get_y() > 0 && self.f().position.get().get_x() < 2 * self.f().outer.get().f().depth.get() {
                    return self.f().outer.get().f().cost_board.get().at(self.f().position.get().get_x() + 1).at(self.f().position.get().get_y() - 1);
                } else {
                    return null();
                }
            }
            AStarPathfinderadjacentdirection::EAST => {
                if self.f().position.get().get_x() < 2 * self.f().outer.get().f().depth.get() {
                    return self.f().outer.get().f().cost_board.get().at(self.f().position.get().get_x() + 1).at(self.f().position.get().get_y());
                } else {
                    return null();
                }
            }
            AStarPathfinderadjacentdirection::SOUTHEAST => {
                if self.f().position.get().get_y() < 2 * self.f().outer.get().f().depth.get() && self.f().position.get().get_x() < 2 * self.f().outer.get().f().depth.get() {
                    return self.f().outer.get().f().cost_board.get().at(self.f().position.get().get_x() + 1).at(self.f().position.get().get_y() + 1);
                } else {
                    return null();
                }
            }
            _ => {}
        }
        return null();
    }
    pub fn select_node(&self) {
        if self.f().state.get() == AStarPathfindernodestate::OPEN {
            self.f().outer.get().f().open_nodes.get().remove(self);
        }
        self.set_state(AStarPathfindernodestate::CLOSED);
        self.f().outer.get().f().closed_nodes.get().add(self);
        let mut neighbor: AStarPathfinderNode = null();
        if !self.f().south_blocked.get() && !({ let given: AStarPathfinderNode = self.get_neighbor(AStarPathfinderadjacentdirection::SOUTH); neighbor = given.clone(); given }).is_null() {
            neighbor.update(self, AStarPathfinder::basicCost);
        }
        if !self.f().west_blocked.get() && !({ let given: AStarPathfinderNode = self.get_neighbor(AStarPathfinderadjacentdirection::WEST); neighbor = given.clone(); given }).is_null() {
            neighbor.update(self, AStarPathfinder::basicCost);
        }
        if !self.f().north_blocked.get() && !({ let given: AStarPathfinderNode = self.get_neighbor(AStarPathfinderadjacentdirection::NORTH); neighbor = given.clone(); given }).is_null() {
            neighbor.update(self, AStarPathfinder::basicCost);
        }
        if !self.f().east_blocked.get() && !({ let given: AStarPathfinderNode = self.get_neighbor(AStarPathfinderadjacentdirection::EAST); neighbor = given.clone(); given }).is_null() {
            neighbor.update(self, AStarPathfinder::basicCost);
        }
        if !(self.f().south_blocked.get() || self.f().west_blocked.get()) && !self.f().outer.get().diag_blocked(self, AStarPathfinderadjacentdirection::SOUTHWEST) && !({ let given: AStarPathfinderNode = self.get_neighbor(AStarPathfinderadjacentdirection::SOUTHWEST); neighbor = given.clone(); given }).is_null() {
            neighbor.update(self, AStarPathfinder::diagCost);
        }
        if !(self.f().north_blocked.get() || self.f().west_blocked.get()) && !self.f().outer.get().diag_blocked(self, AStarPathfinderadjacentdirection::NORTHWEST) && !({ let given: AStarPathfinderNode = self.get_neighbor(AStarPathfinderadjacentdirection::NORTHWEST); neighbor = given.clone(); given }).is_null() {
            neighbor.update(self, AStarPathfinder::diagCost);
        }
        if !(self.f().north_blocked.get() || self.f().east_blocked.get()) && !self.f().outer.get().diag_blocked(self, AStarPathfinderadjacentdirection::NORTHEAST) && !({ let given: AStarPathfinderNode = self.get_neighbor(AStarPathfinderadjacentdirection::NORTHEAST); neighbor = given.clone(); given }).is_null() {
            neighbor.update(self, AStarPathfinder::diagCost);
        }
        if !(self.f().south_blocked.get() || self.f().east_blocked.get()) && !self.f().outer.get().diag_blocked(self, AStarPathfinderadjacentdirection::SOUTHEAST) && !({ let given: AStarPathfinderNode = self.get_neighbor(AStarPathfinderadjacentdirection::SOUTHEAST); neighbor = given.clone(); given }).is_null() {
            neighbor.update(self, AStarPathfinder::diagCost);
        }
    }
}

java_enum! {
    pub AStarPathfinderadjacentdirection(AStarPathfinderadjacentdirectionFields) "com.openrsc.server.model.AStarPathfinder$adjacent_direction" [] {
    }
    constants {
        SOUTH = 0 => |it| it.init();
        SOUTHWEST = 1 => |it| it.init();
        WEST = 2 => |it| it.init();
        NORTHWEST = 3 => |it| it.init();
        NORTH = 4 => |it| it.init();
        NORTHEAST = 5 => |it| it.init();
        EAST = 6 => |it| it.init();
        SOUTHEAST = 7 => |it| it.init();
    }
}

impl AStarPathfinderadjacentdirection {
    pub fn init(&self) {
    }
}

java_enum! {
    pub AStarPathfindernodestate(AStarPathfindernodestateFields) "com.openrsc.server.model.AStarPathfinder$node_state" [] {
    }
    constants {
        INIT = 0 => |it| it.init();
        OPEN = 1 => |it| it.init();
        CLOSED = 2 => |it| it.init();
    }
}

impl AStarPathfindernodestate {
    pub fn init(&self) {
    }
}
