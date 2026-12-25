//! The map, cut into sections of 48x48 tiles per floor. Tiles are stored column by column.

use crate::{Bytes, CacheError, Result, archive::Archive};

pub const SIZE: usize = 48;
pub const TILES: usize = SIZE * SIZE;

/// Overlays used where the map has no data: water at ground level, black underground.
const NO_GROUND: u8 = 250;
const NO_CAVE: u8 = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub heights: Vec<u8>,
    pub colours: Vec<u8>,
    pub walls_north_south: Vec<u8>,
    pub walls_east_west: Vec<u8>,
    /// 1 and up: diagonal wall. 12001 and up: the other diagonal. 48001 and up: scenery.
    pub diagonals: Vec<i32>,
    pub roofs: Vec<u8>,
    pub overlays: Vec<u8>,
    pub directions: Vec<u8>,
}

pub struct Landscape {
    pub land: Archive,
    pub maps: Archive,
    pub member_land: Option<Archive>,
    pub member_maps: Option<Archive>,
}

/// Values below 128 are tiles. Others repeat the last tile, or 0 if `repeat` is off.
fn runs(data: &mut Bytes, repeat: bool) -> Result<Vec<u8>> {
    let mut tiles = Vec::with_capacity(TILES);
    let mut last = 0;
    while tiles.len() < TILES {
        match data.u8()? {
            tile @ 0..128 => {
                tiles.push(tile);
                last = if repeat { tile } else { 0 };
            }
            run => tiles.resize(tiles.len() + usize::from(run - 128), last),
        }
    }
    if tiles.len() > TILES { Err(CacheError::Corrupt("map run past the section")) } else { Ok(tiles) }
}

/// Undoes the difference coding, which runs along rows rather than columns.
fn add_up(mut tiles: Vec<u8>, start: u8) -> Vec<u8> {
    let mut last = start;
    for y in 0..SIZE {
        for x in 0..SIZE {
            let tile = &mut tiles[x * SIZE + y];
            last = tile.wrapping_add(last) & 0x7f;
            *tile = last * 2;
        }
    }
    tiles
}

fn plain(data: &mut Bytes) -> Result<Vec<u8>> {
    (0..TILES).map(|_| data.u8()).collect()
}

fn find(name: &str, free: &Archive, members: Option<&Archive>) -> Result<Vec<u8>> {
    match (free.load(name), members) {
        (Err(CacheError::Missing(_)), Some(members)) => find(name, members, None),
        (Err(CacheError::Missing(_)), None) => Ok(Vec::new()),
        (found, _) => found,
    }
}

impl Section {
    pub fn blank(floor: i32) -> Self {
        let overlay = match floor {
            0 => NO_GROUND,
            3 => NO_CAVE,
            _ => 0,
        };
        Self {
            heights: vec![0; TILES],
            colours: vec![0; TILES],
            walls_north_south: vec![0; TILES],
            walls_east_west: vec![0; TILES],
            diagonals: vec![0; TILES],
            roofs: vec![0; TILES],
            overlays: vec![overlay; TILES],
            directions: vec![0; TILES],
        }
    }
}

impl Landscape {
    /// Loads a section, or a blank one if the map does not cover it.
    pub fn section(&self, x: i32, y: i32, floor: i32) -> Result<Section> {
        let name = format!("m{floor}{}{}{}{}", x / 10, x % 10, y / 10, y % 10);
        let map = find(&format!("{name}.dat"), &self.maps, self.member_maps.as_ref())?;
        let mut section = Section::blank(floor);
        if map.is_empty() {
            return Ok(section);
        }

        let land = find(&format!("{name}.hei"), &self.land, self.member_land.as_ref())?;
        if !land.is_empty() {
            let data = &mut Bytes { data: &land, pos: 0, what: "map heights" };
            section.heights = add_up(runs(data, true)?, 64);
            section.colours = add_up(runs(data, true)?, 35);
        }

        let data = &mut Bytes { data: &map, pos: 0, what: "map tiles" };
        section.walls_north_south = plain(data)?;
        section.walls_east_west = plain(data)?;
        section.diagonals = plain(data)?.into_iter().map(i32::from).collect();
        for (diagonal, other) in section.diagonals.iter_mut().zip(plain(data)?) {
            if other > 0 {
                *diagonal = i32::from(other) + 12_000;
            }
        }
        section.roofs = runs(data, false)?;
        section.overlays = runs(data, true)?;
        section.directions = runs(data, false)?;

        // Scenery only ever comes from the free map. The server sends the rest.
        let scenery = find(&format!("{name}.loc"), &self.maps, None)?;
        if !scenery.is_empty() {
            let data = &mut Bytes { data: &scenery, pos: 0, what: "map scenery" };
            let mut tile = 0;
            while tile < TILES {
                match data.u8()? {
                    id @ 0..128 => {
                        section.diagonals[tile] = i32::from(id) + 48_000;
                        tile += 1;
                    }
                    run => tile += usize::from(run - 128),
                }
            }
        }
        Ok(section)
    }
}
