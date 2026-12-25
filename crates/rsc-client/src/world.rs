//! The ground, walls and roofs around the player: four map sections, 96x96 tiles.

use crate::model::{Model, Options};
use crate::pool::ModelId;
use crate::random::Random;
use crate::scene::{Scene, fill};
use crate::surface::Surface;
use rsc_cache::{Result, defs::Definitions, landscape::{Landscape, SIZE as SECTION, Section}, model::NONE};
use std::{mem, sync::Arc};

/// Tiles across the loaded area.
pub const SIZE: i32 = 96;
/// Width of a tile in the 3D view.
pub const TILE: i32 = 128;

/// Bits of [`World::blocked`]. Sides are named by which neighbour they face.
pub mod blocked {
    pub const Y_BEFORE: i32 = 1;
    pub const X_BEFORE: i32 = 2;
    pub const Y_AFTER: i32 = 4;
    pub const X_AFTER: i32 = 8;
    pub const DIAGONAL_A: i32 = 0x10;
    pub const DIAGONAL_B: i32 = 0x20;
    pub const FULL: i32 = 0x40;
    /// Not blocked, but under a roof.
    pub const INDOORS: i32 = 0x80;
}
use blocked::*;

const ANY: i32 = DIAGONAL_A | DIAGONAL_B | FULL;

// Kinds of overlay.
const INDOOR_FLOOR: i32 = 2;
const HIDDEN_WATER_EDGE: i32 = 3;
const WATER: i32 = 4;
const BRIDGE: i32 = 5;

/// Face tags for the ground start here, so that a click can be traced to a tile.
pub const GROUND_TAG: i32 = 200_000;
const HIDDEN_WALL_TAG: i32 = 30_000;

/// Added to a corner's height once a wall or roof has raised it.
const RAISED: i32 = 80_000;
const ROOF_OVERHANG: i32 = 16;
/// Pieces the area is cut into, 8 each way.
const PIECES: usize = 64;
const PIECE: i32 = TILE * 12;
const LIGHT: [i32; 3] = [-50, -10, -50];
const MINIMAP_WALL: i32 = 0x606060;

type Tile = (i32, i32);

pub struct World {
    landscape: Landscape,
    defs: Arc<Definitions>,
    sections: [Section; 4],
    /// Which ways each tile is closed, by `x` then `y`. See the [`blocked`] module.
    pub blocked: Vec<[i32; SIZE as usize]>,
    heights: Vec<[i32; SIZE as usize]>,
    ground_colours: [i32; 256],
    /// Reused for every build. Its vertices keep their old shading, which carries over to walls.
    parent: Model,
    face_tiles: Vec<Tile>,
    pub ground: Vec<ModelId>,
    /// By floor.
    pub walls: [Vec<ModelId>; 4],
    pub roofs: [Vec<ModelId>; 4],
    scenery: Vec<ModelId>,
    pub show_hidden_walls: bool,
    /// Sprite slot that receives the minimap.
    pub minimap_sprite: usize,
}

fn four_corners(x: i32, y: i32) -> [Tile; 4] {
    [(x, y), (x + 1, y), (x + 1, y + 1), (x, y + 1)]
}

fn locate(x: i32, y: i32) -> Option<(usize, usize)> {
    if !(0..SIZE).contains(&x) || !(0..SIZE).contains(&y) {
        return None;
    }
    let (x, y) = (x as usize, y as usize);
    Some((x / SECTION + y / SECTION * 2, x % SECTION * SECTION + y % SECTION))
}

fn empty() -> Model {
    Model::new(0, 0, Options::default())
}

impl World {
    pub fn new(landscape: Landscape, defs: Arc<Definitions>, minimap_sprite: usize) -> Self {
        let ground_colours = std::array::from_fn(|i| {
            let i = i as i32;
            // Fades are worked out in halves and quarters and rounded towards zero.
            let level = i % 64;
            match i / 64 {
                0 => fill(255 - level * 4, 255 - level * 7 / 4, 255 - level * 4),
                1 => fill(level * 3, 144, 0),
                2 => fill(192 - level * 3 / 2, 144 - level * 3 / 2, 0),
                _ => fill(96 - level * 3 / 2, 48 + level * 3 / 2, 0),
            }
        });
        let options = Options { autocommit: true, isolated: true, ..Options::default() };
        Self {
            landscape,
            defs,
            sections: std::array::from_fn(|_| Section::blank(1)),
            blocked: vec![[0; SIZE as usize]; SIZE as usize],
            heights: vec![[0; SIZE as usize]; SIZE as usize],
            ground_colours,
            parent: Model::new(18688, 18688, options),
            face_tiles: vec![(0, 0); 18688],
            ground: Vec::new(),
            walls: Default::default(),
            roofs: Default::default(),
            scenery: Vec::new(),
            show_hidden_walls: false,
            minimap_sprite,
        }
    }

    // Tile lookups. Anything outside the area reads as 0.

    fn tile<T: Copy + Into<i32>>(&self, x: i32, y: i32, layer: impl Fn(&Section) -> &Vec<T>) -> i32 {
        locate(x, y).map_or(0, |(section, tile)| layer(&self.sections[section])[tile].into())
    }

    fn overlay(&self, x: i32, y: i32) -> i32 {
        self.tile(x, y, |section| &section.overlays)
    }

    fn overlay_kind(&self, x: i32, y: i32) -> Option<i32> {
        let overlay = self.overlay(x, y);
        (overlay > 0).then(|| self.defs.tiles[overlay as usize - 1].kind)
    }

    fn overlay_colour(&self, x: i32, y: i32, otherwise: i32) -> i32 {
        let overlay = self.overlay(x, y);
        if overlay == 0 { otherwise } else { self.defs.tiles[overlay as usize - 1].decoration }
    }

    fn roof(&self, x: i32, y: i32) -> i32 {
        self.tile(x, y, |section| &section.roofs)
    }

    fn diagonal(&self, x: i32, y: i32) -> i32 {
        self.tile(x, y, |section| &section.diagonals)
    }

    pub fn direction(&self, x: i32, y: i32) -> i32 {
        self.tile(x, y, |section| &section.directions)
    }

    fn corner_height(&self, x: i32, y: i32) -> i32 {
        self.tile(x, y, |section| &section.heights) * 3
    }

    fn corner(&self, (x, y): Tile) -> [i32; 3] {
        [x * TILE, -self.corner_height(x, y), y * TILE]
    }

    /// Height of the ground at a point in the 3D view.
    pub fn elevation(&self, x: i32, y: i32) -> i32 {
        let (tile_x, tile_y) = (x >> 7, y >> 7);
        if !(0..SIZE - 1).contains(&tile_x) || !(0..SIZE - 1).contains(&tile_y) {
            return 0;
        }
        let (mut x, mut y) = (x & 0x7f, y & 0x7f);
        let near = x <= TILE - y;
        let corner = |dx, dy| self.corner_height(tile_x + dx, tile_y + dy);
        let (base, along_x, along_y) =
            if near { (corner(0, 0), corner(1, 0), corner(0, 1)) } else { (corner(1, 1), corner(0, 1), corner(1, 0)) };
        if !near {
            (x, y) = (TILE - x, TILE - y);
        }
        base + (along_x - base) * x / TILE + (along_y - base) * y / TILE
    }

    /// Ground heights at tile corners, raised under roofs.
    pub fn heights(&self) -> &[[i32; SIZE as usize]] {
        &self.heights
    }

    /// The tile a ground face covers, from the face's tag.
    pub fn tile_of(&self, tag: i32) -> Option<Tile> {
        self.face_tiles.get(usize::try_from(tag - GROUND_TAG).ok()?).copied()
    }

    // Building

    /// Loads the sections around a tile and builds their models. At ground level this includes the
    /// two floors above.
    pub fn load(
        &mut self, x: i32, y: i32, floor: i32, scene: &mut Scene, surface: &mut Surface, random: &mut Random,
    ) -> Result<()> {
        self.clear(scene);
        self.load_floor(x, y, floor, scene, surface, Some(random))?;
        if floor == 0 {
            self.load_floor(x, y, 1, scene, surface, None)?;
            self.load_floor(x, y, 2, scene, surface, None)?;
            self.load_sections(x, y, 0)?;
        }
        Ok(())
    }

    /// Empties the scene and frees everything this world put there.
    pub fn clear(&mut self, scene: &mut Scene) {
        scene.hide_all();
        let floors = self.walls.iter_mut().chain(&mut self.roofs);
        for models in floors.chain([&mut self.ground, &mut self.scenery]) {
            for id in models.drain(..) {
                scene.models.remove(id);
            }
        }
    }

    fn load_sections(&mut self, x: i32, y: i32, floor: i32) -> Result<()> {
        let (x, y) = ((x + 24) / 48, (y + 24) / 48);
        for (section, (x, y)) in self.sections.iter_mut().zip([(x - 1, y - 1), (x, y - 1), (x - 1, y), (x, y)]) {
            *section = self.landscape.section(x, y, floor)?;
        }
        // Missing sections are water. Where one meets land that is not, it gets an edge instead.
        const MISSING: i32 = 250;
        for x in 0..SIZE {
            for y in 0..SIZE {
                if self.overlay(x, y) == MISSING {
                    let open = |overlay: i32| overlay != MISSING && overlay != 2;
                    let edge = x == 47 && open(self.overlay(x + 1, y)) || y == 47 && open(self.overlay(x, y + 1));
                    if let Some((section, tile)) = locate(x, y) {
                        self.sections[section].overlays[tile] = if edge { 9 } else { 2 };
                    }
                }
            }
        }
        Ok(())
    }

    /// `random` is given for the player's own floor, which also gets ground, collision and a minimap.
    fn load_floor(
        &mut self, x: i32, y: i32, floor: i32, scene: &mut Scene, surface: &mut Surface, random: Option<&mut Random>,
    ) -> Result<()> {
        self.load_sections(x, y, floor)?;
        let mut parent = mem::replace(&mut self.parent, empty());
        let own_floor = random.is_some();
        if let Some(random) = random {
            surface.black_screen();
            self.blocked.fill([0; SIZE as usize]);
            self.build_ground(&mut parent, floor, scene, surface, random);
            for x in 0..SIZE {
                for y in 0..SIZE {
                    self.heights[x as usize][y as usize] = self.corner_height(x, y);
                }
            }
        }

        self.build_walls(&mut parent, own_floor, scene, surface);
        if own_floor {
            surface.capture_columns(self.minimap_sprite, 0, 0, 285, 285);
        }
        parent.set_light(false, 60, 24, LIGHT);
        self.walls[floor as usize] = add_pieces(&mut parent, 338, true, scene);

        self.raise_corners();
        self.build_roofs(&mut parent);
        parent.set_light(true, 50, 50, LIGHT);
        self.roofs[floor as usize] = add_pieces(&mut parent, 169, true, scene);
        for height in self.heights.as_flattened_mut() {
            if *height >= RAISED {
                *height -= RAISED;
            }
        }
        self.parent = parent;
        Ok(())
    }

    fn add_ground_face(&mut self, parent: &mut Model, at: Tile, corners: Vec<usize>, front: i32, back: i32) {
        if let Some(face) = parent.create_face(corners, front, back) {
            self.face_tiles[face] = at;
            parent.faces[face].tag = GROUND_TAG + face as i32;
        }
    }

    fn build_ground(
        &mut self, parent: &mut Model, floor: i32, scene: &mut Scene, surface: &mut Surface, random: &mut Random,
    ) {
        let defs = Arc::clone(&self.defs);
        parent.clear();
        for x in 0..SIZE {
            for y in 0..SIZE {
                let mut corner = self.corner((x, y));
                let around = [(x, y), (x - 1, y), (x, y - 1), (x - 1, y - 1)];
                if around.iter().any(|&(x, y)| self.overlay_kind(x, y) == Some(WATER)) {
                    corner[1] = 0;
                }
                let shade = random.below(10) - 5;
                if let Some(vertex) = parent.vertex_at(corner) {
                    parent.vertex_ambience[vertex] = shade as i8;
                }
            }
        }

        for x in 0..SIZE - 1 {
            for y in 0..SIZE - 1 {
                // Upper floors have no ground of their own.
                let bare = if floor == 1 || floor == 2 {
                    NONE
                } else {
                    self.ground_colours[self.tile(x, y, |section| &section.colours) as usize]
                };
                // A tile can be two triangles of different colours, split one way or the other.
                let mut colours = [bare; 2];
                let mut other_way = false;
                let overlay = self.overlay(x, y);
                if overlay > 0 {
                    let tile = &defs.tiles[overlay as usize - 1];
                    (colours, other_way) = self.overlay_colours(x, y, overlay, bare);
                    let flags = &mut self.blocked[x as usize][y as usize];
                    if tile.adjacent != 0 {
                        *flags |= FULL;
                    }
                    if tile.kind == INDOOR_FLOOR {
                        *flags |= INDOORS;
                    }
                }
                draw_minimap_tile(scene, surface, x, y, other_way, colours);

                let at = |dx: i32, dy: i32| ((x + dx) * SIZE + y + dy) as usize;
                let slope = self.corner_height(x + 1, y + 1) - self.corner_height(x + 1, y) + self.corner_height(x, y + 1)
                    - self.corner_height(x, y);
                let faces = if colours[0] == colours[1] && slope == 0 {
                    vec![(vec![at(1, 0), at(0, 0), at(0, 1), at(1, 1)], colours[0])]
                } else if other_way {
                    vec![(vec![at(0, 1), at(1, 1), at(0, 0)], colours[0]), (vec![at(1, 0), at(0, 0), at(1, 1)], colours[1])]
                } else {
                    vec![(vec![at(1, 0), at(0, 0), at(0, 1)], colours[0]), (vec![at(0, 1), at(1, 1), at(1, 0)], colours[1])]
                };
                for (corners, colour) in faces.into_iter().filter(|(_, colour)| *colour != NONE) {
                    self.add_ground_face(parent, (x, y), corners, NONE, colour);
                }
            }
        }

        // Water lies flat, so its tiles and the banks beside them get a second, see-through layer.
        for x in 1..SIZE - 1 {
            for y in 1..SIZE - 1 {
                let kind = self.overlay_kind(x, y);
                let sources = if kind == Some(WATER) {
                    vec![(x, y)]
                } else if kind == Some(HIDDEN_WATER_EDGE) {
                    Vec::new()
                } else {
                    vec![(x, y + 1), (x, y - 1), (x + 1, y), (x - 1, y)]
                };
                for (from_x, from_y) in sources {
                    if self.overlay_kind(from_x, from_y) == Some(WATER) {
                        let colour = self.overlay_colour(from_x, from_y, NONE);
                        let corners = four_corners(x, y).into_iter().filter_map(|at| parent.vertex_at(self.corner(at)));
                        let corners = corners.collect();
                        self.add_ground_face(parent, (x, y), corners, colour, NONE);
                        draw_minimap_tile(scene, surface, x, y, false, [colour; 2]);
                    }
                }
            }
        }
        parent.set_light(true, 40, 48, LIGHT);
        self.ground = add_pieces(parent, 233, false, scene);
    }

    /// Colours of the two halves of a tile with an overlay, and which way it is split. Overlays
    /// give up a half where that makes a neater corner.
    fn overlay_colours(&self, x: i32, y: i32, overlay: i32, bare: i32) -> ([i32; 2], bool) {
        let tile = &self.defs.tiles[overlay as usize - 1];
        let mut colours = [tile.decoration; 2];
        let mut other_way = false;
        let has_wall = (1..24_000).contains(&self.diagonal(x, y));
        let neighbours = [(x - 1, y), (x, y - 1), (x + 1, y), (x, y + 1)];
        // Which half gives way, for each pair of neighbours that could decide it.
        let choices = [(0, 1, 0, false), (2, 3, 1, false), (2, 1, 1, true), (0, 3, 0, true)];
        if tile.kind == WATER {
            colours = if overlay == 12 { [31; 2] } else { [1; 2] };
        }
        if tile.kind == BRIDGE {
            let around = neighbours.map(|(x, y)| self.overlay_colour(x, y, bare));
            if has_wall && let Some(&(a, _, half, way)) = choices.iter().find(|c| around[c.0] != NONE && around[c.1] != NONE) {
                colours[half] = around[a];
                other_way = way;
            }
        } else if tile.kind != INDOOR_FLOOR || has_wall {
            let group = |x, y| self.overlay_kind(x, y).map(|kind| kind == INDOOR_FLOOR);
            let own = group(x, y);
            let differs = neighbours.map(|(x, y)| group(x, y) != own);
            if let Some(&(_, _, half, way)) = choices.iter().find(|c| differs[c.0] && differs[c.1]) {
                colours[half] = bare;
                other_way = way;
            }
        }
        (colours, other_way)
    }

    /// The walls of a tile: definition and both ends. The first two are its sides, the rest cross it.
    fn walls_of(&self, x: i32, y: i32) -> [Option<(usize, Tile, Tile)>; 4] {
        let wall = |id: i32, limit: i32| (1..limit).contains(&id).then(|| id as usize - 1);
        let diagonal = self.diagonal(x, y);
        [
            wall(self.tile(x, y, |section| &section.walls_east_west), 256).map(|id| (id, (x, y), (x + 1, y))),
            wall(self.tile(x, y, |section| &section.walls_north_south), 256).map(|id| (id, (x, y), (x, y + 1))),
            wall(diagonal, 12_000).map(|id| (id, (x, y), (x + 1, y + 1))),
            wall(diagonal - 12_000, 12_000).map(|id| (id, (x + 1, y), (x, y + 1))),
        ]
    }

    fn build_walls(&mut self, parent: &mut Model, own_floor: bool, scene: &mut Scene, surface: &mut Surface) {
        let defs = Arc::clone(&self.defs);
        parent.clear();
        for x in 0..SIZE - 1 {
            for y in 0..SIZE - 1 {
                for (side, wall) in self.walls_of(x, y).into_iter().enumerate() {
                    let Some((id, from, to)) = wall else { continue };
                    if defs.wall_objects[id].invisible != 0 && !self.show_hidden_walls {
                        continue;
                    }
                    self.build_wall(parent, id, from, to, scene);
                    if !own_floor {
                        continue;
                    }
                    if defs.wall_objects[id].adjacent != 0 {
                        self.block(x, y, [Y_BEFORE, X_BEFORE, DIAGONAL_B, DIAGONAL_A][side]);
                        match side {
                            0 => self.block(x, y - 1, Y_AFTER),
                            1 => self.block(x - 1, y, X_AFTER),
                            _ => {}
                        }
                    }
                    let (left, top) = (x * 3, y * 3);
                    match side {
                        0 => surface.draw_line_horizontal(left, top, 3, MINIMAP_WALL),
                        1 => surface.draw_line_vertical(left, top, 3, MINIMAP_WALL),
                        2 => (0..3).for_each(|i| surface.set_pixel(left + i, top + i, MINIMAP_WALL)),
                        _ => (0..3).for_each(|i| surface.set_pixel(left + 2 - i, top + i, MINIMAP_WALL)),
                    }
                }
            }
        }
    }

    fn build_wall(&mut self, parent: &mut Model, id: usize, from: Tile, to: Tile, scene: &mut Scene) {
        self.shade_ground(scene, from.0, from.1, 40);
        self.shade_ground(scene, to.0, to.1, 40);
        let wall = &self.defs.wall_objects[id];
        let foot = |(x, y): Tile| [x * TILE, -self.heights[x as usize][y as usize], y * TILE];
        let top = |at: Tile| {
            let [x, y, z] = foot(at);
            [x, y - wall.height, z]
        };
        let corners = [foot(from), top(from), top(to), foot(to)];
        let corners = corners.into_iter().filter_map(|point| parent.vertex_at(point)).collect();
        if let Some(face) = parent.create_face(corners, wall.texture_front, wall.texture_back) {
            parent.faces[face].tag = if wall.invisible == 5 { HIDDEN_WALL_TAG + id as i32 } else { 0 };
        }
    }

    /// Lifts tile corners to the tops of their walls, then levels each roofed tile.
    fn raise_corners(&mut self) {
        let defs = Arc::clone(&self.defs);
        for x in 0..SIZE - 1 {
            for y in 0..SIZE - 1 {
                for (id, from, to) in self.walls_of(x, y).into_iter().flatten() {
                    for (x, y) in [from, to] {
                        let height = &mut self.heights[x as usize][y as usize];
                        if *height < RAISED {
                            *height += RAISED + defs.wall_objects[id].height;
                        }
                    }
                }
            }
        }
        for x in 1..SIZE - 1 {
            for y in 1..SIZE - 1 {
                if self.roof(x, y) == 0 {
                    continue;
                }
                let corners = four_corners(x, y).map(|(x, y)| (x as usize, y as usize));
                let heights = corners.map(|(x, y)| self.heights[x][y]);
                let heights = heights.map(|height| if height > RAISED { height - RAISED } else { height });
                let highest = heights.into_iter().fold(0, i32::max);
                let highest = if highest >= RAISED { highest - RAISED } else { highest };
                for ((x, y), height) in corners.into_iter().zip(heights) {
                    if height < RAISED {
                        self.heights[x][y] = highest;
                    } else {
                        self.heights[x][y] -= RAISED;
                    }
                }
            }
        }
    }

    fn all_roofed(&self, x: i32, y: i32) -> bool {
        [(x, y), (x - 1, y), (x - 1, y - 1), (x, y - 1)].iter().all(|&(x, y)| self.roof(x, y) > 0)
    }

    fn any_roofed(&self, x: i32, y: i32) -> bool {
        [(x, y), (x - 1, y), (x - 1, y - 1), (x, y - 1)].iter().any(|&(x, y)| self.roof(x, y) > 0)
    }

    fn build_roofs(&mut self, parent: &mut Model) {
        let defs = Arc::clone(&self.defs);
        parent.clear();
        for x in 1..SIZE - 1 {
            for y in 1..SIZE - 1 {
                let roof = self.roof(x, y);
                if roof == 0 {
                    continue;
                }
                let roof = &defs.roofs[roof as usize - 1];
                let points = four_corners(x, y).map(|(x, y)| {
                    let mut height = self.heights[x as usize][y as usize];
                    if self.all_roofed(x, y) && height < RAISED {
                        height += roof.height + RAISED;
                        self.heights[x as usize][y as usize] = height;
                    }
                    if height >= RAISED {
                        height -= RAISED;
                    }
                    let overhang = |before: bool, after: bool| i32::from(!after) * ROOF_OVERHANG - i32::from(!before) * ROOF_OVERHANG;
                    [
                        x * TILE + overhang(self.any_roofed(x - 1, y), self.any_roofed(x + 1, y)),
                        -height,
                        y * TILE + overhang(self.any_roofed(x, y - 1), self.any_roofed(x, y + 1)),
                    ]
                });

                let diagonal = self.diagonal(x, y);
                let (wall_a, wall_b) = ((1..12_000).contains(&diagonal), (12_001..24_000).contains(&diagonal));
                let bare = |dx: i32, dy: i32| self.roof(x + dx, y + dy) == 0;
                let [a, b, c, d] = points.map(|[_, height, _]| height);
                // Corners by number, clockwise from this tile's own.
                let faces: &[&[usize]] = if wall_b && bare(-1, -1) {
                    &[&[2, 3, 1]]
                } else if wall_b && bare(1, 1) {
                    &[&[0, 1, 3]]
                } else if wall_a && bare(1, -1) {
                    &[&[3, 0, 2]]
                } else if wall_a && bare(-1, 1) {
                    &[&[1, 2, 0]]
                } else if a == b && c == d {
                    &[&[0, 1, 2, 3]]
                } else if a == d && b == c {
                    &[&[3, 0, 1, 2]]
                } else if bare(-1, -1) && bare(1, 1) {
                    &[&[0, 1, 3], &[2, 3, 1]]
                } else {
                    &[&[1, 2, 0], &[3, 0, 2]]
                };
                for face in faces {
                    let corners = face.iter().filter_map(|&corner| parent.vertex_at(points[corner])).collect();
                    parent.create_face(corners, roof.fill, NONE);
                }
            }
        }
    }

    // Shading at the foot of walls and objects

    fn shade_ground(&self, scene: &mut Scene, x: i32, y: i32, shade: i32) {
        let point = [x * TILE, y * TILE];
        let pieces = |at: i32| std::iter::once(at / 12).chain(((at - 1) / 12 != at / 12).then_some((at - 1) / 12));
        for piece_x in pieces(x) {
            for piece_y in pieces(y) {
                let Some(&id) = self.ground.get((piece_x + piece_y * 8) as usize) else { continue };
                let model = &mut scene.models[id];
                let vertices = &model.vertices[..model.num_vertices];
                if let Some(vertex) = vertices.iter().position(|&[x, _, z]| [x, z] == point) {
                    model.vertex_ambience[vertex] = shade as i8;
                }
            }
        }
    }

    fn shade_around(&self, scene: &mut Scene, x: i32, y: i32, width: i32, height: i32) {
        if x < 1 || y < 1 || x + width >= SIZE || y + height >= SIZE {
            return;
        }
        for x in x..=x + width {
            for y in y..=y + height {
                let touched = self.flags(x, y) & (FULL | DIAGONAL_B | X_BEFORE | Y_BEFORE) != 0
                    || self.flags(x - 1, y) & (FULL | DIAGONAL_A | X_AFTER | Y_BEFORE) != 0
                    || self.flags(x, y - 1) & (FULL | DIAGONAL_A | Y_AFTER | X_BEFORE) != 0
                    || self.flags(x - 1, y - 1) & (FULL | DIAGONAL_B | X_AFTER | Y_AFTER) != 0;
                self.shade_ground(scene, x, y, if touched { 35 } else { 0 });
            }
        }
    }

    // Collision

    pub fn flags(&self, x: i32, y: i32) -> i32 {
        locate(x, y).map_or(0, |_| self.blocked[x as usize][y as usize])
    }

    fn block(&mut self, x: i32, y: i32, flags: i32) {
        if locate(x, y).is_some() {
            self.blocked[x as usize][y as usize] |= flags;
        }
    }

    fn unblock(&mut self, x: i32, y: i32, flags: i32) {
        if locate(x, y).is_some() {
            self.blocked[x as usize][y as usize] &= 0xffff - flags;
        }
    }

    /// An object's size once turned to face the direction of its tile.
    pub fn footprint(&self, x: i32, y: i32, id: usize) -> (i32, i32) {
        let object = &self.defs.objects[id];
        if let 0 | 4 = self.direction(x, y) { (object.width, object.height) } else { (object.height, object.width) }
    }

    fn change_object(&mut self, scene: &mut Scene, x: i32, y: i32, id: usize, change: fn(&mut Self, i32, i32, i32)) {
        let kind = self.defs.objects[id].kind;
        if !(0..SIZE - 1).contains(&x) || !(0..SIZE - 1).contains(&y) || (kind != 1 && kind != 2) {
            return;
        }
        let (width, height) = self.footprint(x, y, id);
        for tile_x in x..x + width {
            for tile_y in y..y + height {
                if kind == 1 {
                    change(self, tile_x, tile_y, FULL);
                    continue;
                }
                let (side, dx, dy, back) = match self.direction(x, y) {
                    0 => (X_BEFORE, -1, 0, X_AFTER),
                    2 => (Y_AFTER, 0, 1, Y_BEFORE),
                    4 => (X_AFTER, 1, 0, X_BEFORE),
                    6 => (Y_BEFORE, 0, -1, Y_AFTER),
                    _ => continue,
                };
                change(self, tile_x, tile_y, side);
                change(self, tile_x + dx, tile_y + dy, back);
            }
        }
        self.shade_around(scene, x, y, width, height);
    }

    /// Closes the tiles an object stands on.
    pub fn add_object(&mut self, scene: &mut Scene, x: i32, y: i32, id: usize) {
        self.change_object(scene, x, y, id, Self::block);
    }

    pub fn remove_object(&mut self, scene: &mut Scene, x: i32, y: i32, id: usize) {
        self.change_object(scene, x, y, id, Self::unblock);
    }

    fn change_wall(
        &mut self, scene: &mut Scene, (x, y): Tile, direction: i32, id: usize, change: fn(&mut Self, i32, i32, i32),
    ) {
        if !(0..SIZE - 1).contains(&x) || !(0..SIZE - 1).contains(&y) || self.defs.wall_objects[id].adjacent != 1 {
            return;
        }
        match direction {
            0 => {
                change(self, x, y, Y_BEFORE);
                change(self, x, y - 1, Y_AFTER);
            }
            1 => {
                change(self, x, y, X_BEFORE);
                change(self, x - 1, y, X_AFTER);
            }
            2 => change(self, x, y, DIAGONAL_A),
            3 => change(self, x, y, DIAGONAL_B),
            _ => {}
        }
        self.shade_around(scene, x, y, 1, 1);
    }

    /// Closes the side of a tile that a door or similar stands on.
    pub fn add_wall_object(&mut self, scene: &mut Scene, x: i32, y: i32, direction: i32, id: usize) {
        self.change_wall(scene, (x, y), direction, id, Self::block);
    }

    pub fn remove_wall_object(&mut self, scene: &mut Scene, x: i32, y: i32, direction: i32, id: usize) {
        self.change_wall(scene, (x, y), direction, id, Self::unblock);
    }

    /// Adds the scenery stored in the map itself, as used behind the login screen.
    pub fn add_scenery(&mut self, scene: &mut Scene, models: &mut [Model]) {
        let defs = Arc::clone(&self.defs);
        for x in 0..SIZE - 2 {
            for y in 0..SIZE - 2 {
                let diagonal = self.diagonal(x, y);
                if !(48_001..60_000).contains(&diagonal) {
                    continue;
                }
                let id = diagonal as usize - 48_001;
                let (width, height) = self.footprint(x, y, id);
                self.add_object(scene, x, y, id);
                let mut model =
                    models[defs.objects[id].model].copy_with(Options { isolated: true, ..Options::default() });
                let (centre_x, centre_y) = ((x + x + width) * TILE / 2, (y + y + height) * TILE / 2);
                model.translate([centre_x, -self.elevation(centre_x, centre_y), centre_y]);
                model.orient(0, self.direction(x, y) * 32, 0);
                model.set_light_levels(48, 48, LIGHT);
                let model = scene.models.insert(model);
                scene.show(model);
                self.scenery.push(model);
                // Big objects are stored on every tile they cover, so blank the rest.
                for other_x in x..x + width {
                    for other_y in y..y + height {
                        if (other_x, other_y) != (x, y) && self.diagonal(other_x, other_y) == diagonal
                            && let Some((section, tile)) = locate(other_x, other_y)
                        {
                            self.sections[section].diagonals[tile] = 0;
                        }
                    }
                }
            }
        }
    }

    /// Shortest walk to any tile from `low` to `high`, as the end and then each turn back towards the
    /// start. With `beside`, standing next to the target is enough unless a wall is in the way.
    pub fn route(&self, start: Tile, low: Tile, high: Tile, beside: bool) -> Option<Vec<Tile>> {
        const LAST: i32 = SIZE - 1;
        let mut came = vec![[0; SIZE as usize]; SIZE as usize];
        let mut queue = std::collections::VecDeque::from([start]);
        came[start.0 as usize][start.1 as usize] = 99;
        let inside = |x: i32, y: i32| x >= low.0 && x <= high.0 && y >= low.1 && y <= high.1;
        let shut = |x: i32, y: i32, flags: i32| self.flags(x, y) & flags != 0;
        let (mut x, mut y) = loop {
            let (x, y) = queue.pop_front()?;
            if inside(x, y) {
                break (x, y);
            }
            let (left, right, up, down) = (x > 0, x < LAST, y > 0, y < LAST);
            if beside
                && (left && inside(x - 1, y) && !shut(x - 1, y, X_AFTER)
                    || right && inside(x + 1, y) && !shut(x + 1, y, X_BEFORE)
                    || up && inside(x, y - 1) && !shut(x, y - 1, Y_AFTER)
                    || down && inside(x, y + 1) && !shut(x, y + 1, Y_BEFORE))
            {
                break (x, y);
            }
            let can_left = left && !shut(x - 1, y, ANY | X_AFTER);
            let can_right = right && !shut(x + 1, y, ANY | X_BEFORE);
            let can_up = up && !shut(x, y - 1, ANY | Y_AFTER);
            let can_down = down && !shut(x, y + 1, ANY | Y_BEFORE);
            // Each step records the way back: 1 adds to y, 2 adds to x, 4 and 8 take away.
            let steps = [
                (can_left, -1, 0, 0, 2),
                (can_right, 1, 0, 0, 8),
                (can_up, 0, -1, 0, 1),
                (can_down, 0, 1, 0, 4),
                (can_left && can_up, -1, -1, ANY | X_AFTER | Y_AFTER, 3),
                (can_right && can_up, 1, -1, ANY | X_BEFORE | Y_AFTER, 9),
                (can_left && can_down, -1, 1, ANY | X_AFTER | Y_BEFORE, 6),
                (can_right && can_down, 1, 1, ANY | X_BEFORE | Y_BEFORE, 12),
            ];
            for (open, dx, dy, flags, back) in steps {
                if open && !shut(x + dx, y + dy, flags) {
                    let from = &mut came[(x + dx) as usize][(y + dy) as usize];
                    if *from == 0 {
                        *from = back;
                        queue.push_back((x + dx, y + dy));
                    }
                }
            }
        };

        let mut path = vec![(x, y)];
        let mut heading = came[x as usize][y as usize];
        while (x, y) != start {
            let step = came[x as usize][y as usize];
            if step != heading {
                heading = step;
                path.push((x, y));
            }
            x += i32::from(step & 2 != 0) - i32::from(step & 8 != 0);
            y += i32::from(step & 1 != 0) - i32::from(step & 4 != 0);
        }
        Some(path)
    }
}

/// Cuts a finished layer into pieces and shows them.
fn add_pieces(parent: &mut Model, max_vertices: usize, unpickable: bool, scene: &mut Scene) -> Vec<ModelId> {
    let pieces = parent.split(PIECE, PIECE, 8, PIECES, max_vertices, unpickable);
    let ids: Vec<ModelId> = pieces.into_iter().map(|piece| scene.models.insert(piece)).collect();
    ids.iter().for_each(|&id| scene.show(id));
    ids
}

/// Draws a tile's two halves, 3 pixels across, at half brightness.
fn draw_minimap_tile(scene: &Scene, surface: &mut Surface, x: i32, y: i32, other_way: bool, fills: [i32; 2]) {
    let (left, top) = (x * 3, y * 3);
    let [first, second] = fills.map(|fill| scene.flat_colour(fill) >> 1 & 0x7f7f7f);
    if other_way {
        surface.draw_line_horizontal(left, top, 3, second);
        surface.draw_line_horizontal(left + 1, top + 1, 2, second);
        surface.draw_line_horizontal(left + 2, top + 2, 1, second);
        surface.draw_line_horizontal(left, top + 1, 1, first);
        surface.draw_line_horizontal(left, top + 2, 2, first);
    } else {
        surface.draw_line_horizontal(left, top, 3, first);
        surface.draw_line_horizontal(left, top + 1, 2, first);
        surface.draw_line_horizontal(left, top + 2, 1, first);
        surface.draw_line_horizontal(left + 2, top + 1, 1, second);
        surface.draw_line_horizontal(left + 1, top + 2, 2, second);
    }
}
