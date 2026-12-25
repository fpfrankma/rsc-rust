//! Players and NPCs in view.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Npc(usize),
    Player(usize),
}

#[derive(Debug, Clone)]
pub struct Character {
    pub index: usize,
    /// Goes up each time a player changes looks.
    pub version: i32,
    pub hash: i64,
    pub name: String,
    pub npc: usize,
    pub x: i32,
    pub y: i32,
    pub steps: i32,
    /// 0 to 7 is a direction. 8 and 9 are the two sides of a fight.
    pub facing: i32,
    pub next_facing: i32,
    /// A ring of places to walk through, from `walked` to `path_end`.
    pub path: [[i32; 2]; 10],
    pub path_end: usize,
    pub walked: usize,
    pub worn: [i32; 12],
    pub hair: i32,
    pub top: i32,
    pub bottom: i32,
    pub skin: i32,
    pub level: i32,
    pub skull: bool,
    pub message: String,
    pub message_time: i32,
    pub bubble_item: usize,
    pub bubble_time: i32,
    pub damage: i32,
    pub health: i32,
    pub max_health: i32,
    pub fight_time: i32,
    pub projectile: i32,
    pub projectile_target: Option<Target>,
    pub projectile_time: i32,
}

impl Default for Character {
    fn default() -> Self {
        Self {
            index: 0, version: 0, hash: 0, name: String::new(), npc: 0, x: 0, y: 0, steps: 0, facing: 0,
            next_facing: 0, path: [[0; 2]; 10], path_end: 0, walked: 0, worn: [0; 12], hair: 0, top: 0, bottom: 0,
            skin: 0, level: -1, skull: false, message: String::new(), message_time: 0, bubble_item: 0,
            bubble_time: 0, damage: 0, health: 0, max_health: 0, fight_time: 0, projectile: 0,
            projectile_target: None, projectile_time: 0,
        }
    }
}

impl Character {
    /// Adds a place to walk to, one tile from the last one.
    pub fn step(&mut self, direction: i32) {
        let [mut x, mut y] = self.path[self.path_end];
        match direction {
            1..=3 => x += 128,
            5..=7 => x -= 128,
            _ => {}
        }
        match direction {
            3..=5 => y += 128,
            0 | 1 | 7 => y -= 128,
            _ => {}
        }
        self.next_facing = direction;
        self.path_end = (self.path_end + 1) % 10;
        self.path[self.path_end] = [x, y];
    }

    /// Moves one tick along the path. Returns whether there was anywhere to go.
    pub fn advance(&mut self) -> bool {
        let end = (self.path_end + 1) % 10;
        if self.walked == end {
            self.facing = self.next_facing;
            return false;
        }
        let [to_x, to_y] = self.path[self.walked];
        let behind = ((10 + end - self.walked - 1) % 10 + 1) as i32;
        let speed = if behind > 2 { (behind - 1) * 4 } else { 4 };
        let far = |to: i32, at: i32| (to - at).abs() > 128 * 3;
        if far(to_x, self.x) || far(to_y, self.y) || behind > 8 {
            [self.x, self.y] = [to_x, to_y];
        } else {
            let (across, down) = ((to_x - self.x).signum(), (to_y - self.y).signum());
            for (at, to, way) in [(&mut self.x, to_x, across), (&mut self.y, to_y, down)] {
                *at += speed * way;
                self.steps += way.abs();
                if (*at - to).abs() < speed {
                    *at = to;
                }
            }
            self.facing = match (across, down) {
                (0, -1) => 0,
                (1, -1) => 1,
                (1, 0) => 2,
                (1, 1) => 3,
                (0, 1) => 4,
                (-1, 1) => 5,
                (-1, 0) => 6,
                (-1, -1) => 7,
                _ => self.facing,
            };
        }
        if [self.x, self.y] == [to_x, to_y] {
            self.walked = (self.walked + 1) % 10;
        }
        true
    }

    pub fn fade(&mut self) {
        for time in [&mut self.message_time, &mut self.bubble_time, &mut self.fight_time] {
            *time = (*time - 1).max(0);
        }
    }

    pub fn say(&mut self, message: String) {
        (self.message, self.message_time) = (message, 150);
    }

    pub fn hurt(&mut self, damage: i32, health: i32, max_health: i32) {
        (self.damage, self.health, self.max_health, self.fight_time) = (damage, health, max_health, 200);
    }

    /// Follows the map when it moves.
    pub fn shift(&mut self, x: i32, y: i32) {
        self.x -= x;
        self.y -= y;
        for place in &mut self.path[..=self.path_end] {
            place[0] -= x;
            place[1] -= y;
        }
    }
}

/// Everyone the server has told us about, and who of them is in view.
pub struct Cast {
    by_index: Vec<Option<Box<Character>>>,
    pub here: Vec<usize>,
}

impl Cast {
    pub fn new(limit: usize) -> Self {
        Self { by_index: vec![None; limit], here: Vec::new() }
    }

    pub fn clear(&mut self) {
        self.by_index.fill(None);
        self.here.clear();
    }

    pub fn get(&self, index: usize) -> Option<&Character> {
        self.by_index.get(index)?.as_deref()
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut Character> {
        self.by_index.get_mut(index)?.as_deref_mut()
    }

    pub fn holds(&self, index: usize) -> bool {
        index < self.by_index.len()
    }

    /// The character at a position in the list of those in view.
    pub fn at(&self, position: usize) -> &Character {
        self.get(self.here[position]).expect("characters in view exist")
    }

    pub fn iter(&self) -> impl Iterator<Item = &Character> {
        self.here.iter().filter_map(|&index| self.get(index))
    }

    pub fn for_each(&mut self, mut change: impl FnMut(&mut Character)) {
        for &index in &self.here {
            if let Some(character) = self.by_index[index].as_deref_mut() {
                change(character);
            }
        }
    }

    /// Puts a character in view. One that was not in view before starts where it is.
    pub fn arrive(&mut self, known: &[usize], index: usize, at: [i32; 2], facing: i32) -> &mut Character {
        self.here.push(index);
        let character =
            self.by_index[index].get_or_insert_with(|| Box::new(Character { index, ..Character::default() }));
        character.next_facing = facing;
        if known.contains(&index) {
            if character.path[character.path_end] != at {
                character.path_end = (character.path_end + 1) % 10;
                character.path[character.path_end] = at;
            }
        } else {
            (character.walked, character.path_end, character.steps) = (0, 0, 0);
            (character.path[0], character.facing) = (at, facing);
            [character.x, character.y] = at;
        }
        character
    }
}
