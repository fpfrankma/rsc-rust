//! The 3D view: loading the map around the player, the camera, and drawing a frame.

use super::{CLICK_MARK, Game, HEIGHT, MEDIA, PROJECTILES, SCRATCH, Tab, WIDTH, character::Target, paint::Painter};
use crate::{model::{Model, Options}, pool::ModelId, surface::rgb};
use std::error::Error;

/// How long a projectile flies.
pub(super) const FLIGHT: i32 = 40;
const LIGHT: [i32; 3] = [-50, -10, -50];
/// Set on tiles that have a roof above them.
const INDOORS: i32 = 128;
/// This object hangs in the air.
const FLOATING: usize = 74;

pub struct Placed {
    pub model: ModelId,
    pub x: i32,
    pub y: i32,
    pub id: usize,
    pub direction: i32,
}

pub struct GroundItem {
    pub x: i32,
    pub y: i32,
    pub id: usize,
    pub height: i32,
}

pub struct Bubble {
    pub kind: i32,
    pub time: i32,
    pub x: i32,
    pub y: i32,
}

/// Which frame each animated object shows.
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct Frames {
    pub fire: i32,
    pub torch: i32,
    pub claw: i32,
}

impl Game {
    /// Size on the map, which depends on how it is turned.
    pub(super) fn object_size(&self, id: usize, direction: i32) -> (i32, i32) {
        let object = &self.defs.objects[id];
        if let 0 | 4 = direction { (object.width, object.height) } else { (object.height, object.width) }
    }

    fn in_map(x: i32, y: i32) -> bool {
        (0..96).contains(&x) && (0..96).contains(&y)
    }

    fn put_object(&mut self, placed: &Placed) {
        let (x, y, id) = (placed.x, placed.y, placed.id);
        let (width, height) = self.object_size(id, placed.direction);
        let (centre_x, centre_y) = ((x + x + width) * 64, (y + y + height) * 64);
        self.scene.show(placed.model);
        let lift = if id == FLOATING { 480 } else { 0 };
        let elevation = -self.world.elevation(centre_x, centre_y) - lift;
        self.scene.models[placed.model].place([centre_x, elevation, centre_y]);
        self.world.add_object(&mut self.scene, x, y, id);
    }

    pub(super) fn add_object(&mut self, x: i32, y: i32, id: usize) {
        let direction = self.world.direction(x, y);
        let mut model = self.models[self.defs.objects[id].model].copy();
        model.key = self.objects.len() as i32;
        model.rotate(0, direction * 32, 0);
        model.set_light(true, 48, 48, LIGHT);
        let placed = Placed { model: self.scene.models.insert(model), x, y, id, direction };
        self.put_object(&placed);
        self.objects.push(placed);
    }

    pub(super) fn add_wall(&mut self, x: i32, y: i32, id: usize, direction: i32) {
        self.world.add_wall_object(&mut self.scene, x, y, direction, id);
        let model = self.wall_model(x, y, id, direction, self.walls.len());
        self.walls.push(Placed { model, x, y, id, direction });
    }

    fn wall_model(&mut self, x: i32, y: i32, id: usize, direction: i32, index: usize) -> ModelId {
        let wall = &self.defs.wall_objects[id];
        let ([x1, y1], [x2, y2]) = match direction {
            0 => ([x, y], [x + 1, y]),
            1 => ([x, y], [x, y + 1]),
            2 => ([x + 1, y], [x, y + 1]),
            3 => ([x, y], [x + 1, y + 1]),
            _ => ([x, y], [x, y]),
        };
        let mut model = Model::new(4, 1, Options::default());
        let corners = [(x1, y1, 0), (x1, y1, wall.height), (x2, y2, wall.height), (x2, y2, 0)];
        let vertices = corners.map(|(x, y, up)| {
            let (x, y) = (x * 128, y * 128);
            model.vertex_at([x, -self.world.elevation(x, y) - up, y]).expect("there is room for four corners")
        });
        model.create_face(vertices.to_vec(), wall.texture_front, wall.texture_back);
        model.set_light(false, 60, 24, LIGHT);
        model.key = index as i32 + 10000;
        let model = self.scene.models.insert(model);
        if Self::in_map(x, y) {
            self.scene.show(model);
        }
        model
    }

    /// Removes every object that `gone` picks.
    pub(super) fn drop_objects(&mut self, gone: impl Fn(&Placed) -> bool) {
        for placed in self.objects.extract_if(.., |placed| gone(placed)) {
            self.scene.remove(placed.model);
            self.world.remove_object(&mut self.scene, placed.x, placed.y, placed.id);
        }
        for (i, placed) in self.objects.iter().enumerate() {
            self.scene.models[placed.model].key = i as i32;
        }
    }

    pub(super) fn drop_walls(&mut self, gone: impl Fn(&Placed) -> bool) {
        for placed in self.walls.extract_if(.., |placed| gone(placed)) {
            self.scene.remove(placed.model);
            self.world.remove_wall_object(&mut self.scene, placed.x, placed.y, placed.direction, placed.id);
        }
        for (i, placed) in self.walls.iter().enumerate() {
            self.scene.models[placed.model].key = i as i32 + 10000;
        }
    }

    /// Loads the map around a tile if the player has walked near the edge of the current one.
    pub(super) fn load_region(&mut self, x: i32, y: i32) -> Result<bool, Box<dyn Error>> {
        self.world_ready = false;
        if self.death_time != 0 {
            return Ok(false);
        }
        self.new_world = false;
        let (x, y) = (x + self.plane[0], y + self.plane[1]);
        let near = |at: i32, middle: i32| (middle - 31..middle + 32).contains(&at);
        if self.loaded == Some((self.floor, self.region_middle)) && near(x, self.region_middle[0]) && near(y, self.region_middle[1]) {
            self.world_ready = true;
            return Ok(false);
        }
        self.surface.draw_string_centre("Loading... Please wait", 256, 192, 1, 0xffffff);
        self.draw_chat_tabs();
        let old = self.region;
        self.region_middle = [x, y].map(|at| (at + 24) / 48 * 48);
        self.loaded = Some((self.floor, self.region_middle));
        self.world.load(x, y, self.floor, &mut self.scene, &mut self.surface, &mut self.random)?;
        self.region = [0, 1].map(|i| self.region_middle[i] - 48 - self.plane[i]);
        let (dx, dy) = (self.region[0] - old[0], self.region[1] - old[1]);

        let mut objects = std::mem::take(&mut self.objects);
        for placed in &mut objects {
            placed.x -= dx;
            placed.y -= dy;
            if Self::in_map(placed.x, placed.y) {
                self.put_object(placed);
            }
        }
        self.objects = objects;
        let mut walls = std::mem::take(&mut self.walls);
        for (i, wall) in walls.iter_mut().enumerate() {
            wall.x -= dx;
            wall.y -= dy;
            self.world.add_wall_object(&mut self.scene, wall.x, wall.y, wall.direction, wall.id);
            self.scene.models.remove(wall.model);
            wall.model = self.wall_model(wall.x, wall.y, wall.id, wall.direction, i);
        }
        self.walls = walls;
        for item in &mut self.ground_items {
            item.x -= dx;
            item.y -= dy;
        }
        for cast in [&mut self.players, &mut self.npcs] {
            cast.for_each(|character| character.shift(dx * 128, dy * 128));
        }
        self.world_ready = true;
        Ok(true)
    }

    /// Turns the object into another frame of its animation if it is near the player.
    fn animate_object(&mut self, at: usize, name: &str) {
        let (x, y, old) = (self.objects[at].x, self.objects[at].y, self.objects[at].model);
        let me = self.me();
        let near = (x - me.x / 128).abs() < 7 && (y - me.y / 128).abs() < 7;
        let Some(frame) = self.defs.models.iter().position(|model| model.eq_ignore_ascii_case(name)) else { return };
        if !near || !Self::in_map(x, y) {
            return;
        }
        let mut model = self.models[frame].copy();
        model.set_light(true, 48, 48, LIGHT);
        model.copy_position(&self.scene.models[old]);
        model.key = at as i32;
        self.scene.remove(old);
        let model = self.scene.models.insert(model);
        self.scene.show(model);
        self.objects[at].model = model;
    }

    fn animate_objects(&mut self) {
        let (now, before) = (self.frames, std::mem::replace(&mut self.shown_frames, self.frames));
        let fires: &[_] =
            &[(97, "firea"), (274, "fireplacea"), (1031, "lightning"), (1036, "firespell"), (1147, "spellcharge")];
        // One kind after the other, because what is swapped last is drawn over what is just as far away.
        for (now, before, kinds) in [
            (now.fire, before.fire, fires),
            (now.torch, before.torch, &[(51, "torcha"), (143, "skulltorcha")]),
            (now.claw, before.claw, &[(1142, "clawspell")]),
        ] {
            if now == before {
                continue;
            }
            for at in 0..self.objects.len() {
                if let Some((_, name)) = kinds.iter().find(|(id, _)| *id == self.objects[at].id) {
                    self.animate_object(at, &format!("{name}{}", now + 1));
                }
            }
        }
    }

    /// Shows the roofs and upper floors unless the player is under one.
    fn update_roofs(&mut self) {
        let floor = self.loaded.map_or(0, |(floor, _)| floor as usize);
        let me = self.me();
        self.indoors = floor != 0 || self.world.flags(me.x / 128, me.y / 128) & INDOORS != 0;
        for i in 0..64 {
            let (walls, roofs) = (&self.world.walls, &self.world.roofs);
            let above = [&walls[1], &roofs[1], &walls[2], &roofs[2]];
            let above = above.into_iter().filter(|_| floor == 0);
            for models in std::iter::once(&roofs[floor]).chain(above) {
                let Some(&model) = models.get(i) else { continue };
                self.scene.hide(model);
                if !self.indoors {
                    self.scene.show(model);
                }
            }
        }
    }

    fn stand(&mut self, id: i32, at: [i32; 3], width: i32, height: i32, tag: i32) -> Option<usize> {
        self.sprite_count += 1;
        self.scene.add_sprite(id, at, width, height, tag)
    }

    fn stand_fighter(&mut self, id: i32, at: [i32; 3], width: i32, height: i32, tag: i32, facing: i32) -> Option<usize> {
        let sprite = self.stand(id, at, width, height, tag)?;
        match facing {
            8 => self.scene.set_pick_offset(sprite, -30),
            9 => self.scene.set_pick_offset(sprite, 30),
            _ => {}
        }
        Some(sprite)
    }

    fn add_sprites(&mut self) {
        self.scene.drop_sprites(std::mem::take(&mut self.sprite_count));
        for i in 0..self.players.here.len() {
            let player = self.players.at(i);
            if player.bottom == 255 {
                continue;
            }
            let (index, x, y, facing) = (player.index, player.x, player.y, player.facing);
            let at = [x, -self.world.elevation(x, y), y];
            let sprite = self.stand_fighter(5000 + i as i32, at, 145, 220, i as i32 + 10000, facing);
            if let Some(sprite) = sprite.filter(|_| index == self.my_index) {
                self.scene.set_local_player(sprite);
            }
        }
        for i in 0..self.players.here.len() {
            let player = self.players.at(i);
            let (time, projectile) = (player.projectile_time, player.projectile);
            let target = match player.projectile_target {
                Some(Target::Npc(index)) => self.npcs.get(index),
                Some(Target::Player(index)) => self.players.get(index),
                None => None,
            };
            let Some(target) = target.filter(|_| time > 0) else { continue };
            let from = [player.x, -self.world.elevation(player.x, player.y) - 110, player.y];
            let half = self.defs.npcs[target.npc].height / 2;
            let to = [target.x, -self.world.elevation(target.x, target.y) - half, target.y];
            let at = std::array::from_fn(|i| (from[i] * time + to[i] * (FLIGHT - time)) / FLIGHT);
            self.stand(PROJECTILES as i32 + projectile, at, 32, 32, 0);
        }
        for i in 0..self.npcs.here.len() {
            let npc = self.npcs.at(i);
            let (def, facing) = (&self.defs.npcs[npc.npc], npc.facing);
            let at = [npc.x, -self.world.elevation(npc.x, npc.y), npc.y];
            self.stand_fighter(20000 + i as i32, at, def.width, def.height, i as i32 + 30000, facing);
        }
        for i in 0..self.ground_items.len() {
            let item = &self.ground_items[i];
            let (x, y) = (item.x * 128 + 64, item.y * 128 + 64);
            let at = [x, -self.world.elevation(x, y) - item.height, y];
            self.stand(40000 + item.id as i32, at, 96, 64, i as i32 + 20000);
        }
        for i in 0..self.bubbles.len() {
            let bubble = &self.bubbles[i];
            let (x, y) = (bubble.x * 128 + 64, bubble.y * 128 + 64);
            let height = match bubble.kind {
                0 => 256,
                1 => 64,
                _ => continue,
            };
            self.stand(50000 + i as i32, [x, -self.world.elevation(x, y), y], 128, height, i as i32 + 50000);
        }
    }

    pub(super) fn camera_fits(&self, angle: i32) -> bool {
        let me = self.me();
        let (x, y) = (me.x / 128, me.y / 128);
        // The player's own tile does not matter.
        let open = |dx: i32, dy: i32| (dx, dy) == (0, 0) || self.world.flags(x + dx, y + dy) & INDOORS == 0;
        let (dx, dy) = match angle {
            0 => (0, -1),
            1 => (-1, -1),
            2 => (-1, 0),
            3 => (-1, 1),
            4 => (0, 1),
            5 => (1, 1),
            6 => (1, 0),
            7 => (1, -1),
            _ => return true,
        };
        (1..=2).all(|far| open(dx * far, 0) && open(0, dy * far) && open(dx * far, dy * far))
    }

    /// How far north of the Wilderness's edge the player is, or less than nothing outside it.
    pub(super) fn wilderness_depth(&self) -> i32 {
        let [x, y] = [0, 1].map(|i| self.here[i] + self.plane[i] + self.region[i]);
        if x >= 2640 { -50 } else { 2203 - y }
    }

    pub(super) fn draw_game(&mut self) {
        if self.death_time != 0 {
            self.surface.fade_to_black();
            self.surface.draw_string_centre("Oh dear! You are dead...", WIDTH / 2, HEIGHT / 2, 7, 0xff0000);
            self.draw_chat_tabs();
            return;
        }
        if self.choosing_looks {
            self.draw_appearance();
            return;
        }
        if self.sleeping {
            self.draw_sleep();
            return;
        }
        if !self.world_ready {
            return;
        }
        self.update_roofs();
        self.animate_objects();
        self.add_sprites();
        self.surface.interlace = false;
        self.surface.black_screen();
        self.surface.interlace = self.interlace;
        if self.loaded.is_some_and(|(floor, _)| floor == 3) {
            let (ambience, diffuse) = (40 + self.random.below(3), 40 + self.random.below(7));
            self.scene.set_light(ambience, diffuse, LIGHT);
        }
        if self.options.auto_camera && !self.indoors {
            self.turn_camera();
        }
        let far = if self.interlace { 2200 } else { 2400 };
        (self.scene.clip_far, self.scene.clip_far_sprites) = (far, far);
        (self.scene.fog_falloff, self.scene.fog_distance) = (1, far - 100);
        let (x, y) = (self.camera.x + self.camera.sway[0], self.camera.y + self.camera.sway[1]);
        let target = [x, -self.world.elevation(x, y), y];
        self.scene.set_camera(target, 912, self.camera.rotation * 4, 0, self.camera.zoom * 2);

        let mut painter = Painter::new(&self.defs, &self.players, &self.npcs, &self.bubbles, self.camera.rotation, self.timer);
        self.scene.render(&mut self.surface, &mut |surface, call| painter.draw(surface, call));
        let overhead = painter.overhead;
        self.draw_overhead(overhead);

        let mark = self.click_mark;
        let sprite = MEDIA + if mark.time > 0 { 14 } else { 18 } + (CLICK_MARK - mark.time.abs()) as usize / 6;
        if mark.time != 0 {
            self.surface.draw_sprite(mark.x - 8, mark.y - 8, sprite);
        }
        if self.system_update != 0 {
            let seconds = self.system_update / 50;
            let text = format!("System update in: {}:{:02}", seconds / 60, seconds % 60);
            self.surface.draw_string_centre(&text, 256, HEIGHT - 7, 1, 0xffff00);
        }
        if !self.new_world {
            let depth = self.wilderness_depth();
            if depth > 0 {
                self.surface.draw_sprite(453, HEIGHT - 56, MEDIA + 13);
                self.surface.draw_string_centre("Wilderness", 465, HEIGHT - 20, 1, 0xffff00);
                let level = format!("Level: {}", 1 + depth / 6);
                self.surface.draw_string_centre(&level, 465, HEIGHT - 7, 1, 0xffff00);
                if self.wilderness_warning == 0 {
                    self.wilderness_warning = 2;
                }
            }
            if self.wilderness_warning == 0 && depth > -10 && depth <= 0 {
                self.wilderness_warning = 1;
            }
        }
        self.draw_messages();
        self.surface.draw_sprite_alpha(WIDTH - 200, 3, MEDIA, 128);
        self.draw_interface();
        self.surface.logged_in = false;
        self.draw_chat_tabs();
    }

    fn draw_sleep(&mut self) {
        self.surface.fade_to_black();
        for side in [0, 512] {
            if self.random.fraction() < 0.15 {
                let (x, y) = (self.random.below(80), self.random.below(334));
                let colour = self.random.below(16_777_215);
                self.surface.draw_string_centre("ZZZ", (side - x).abs(), y, 5, colour);
            }
        }
        let s = &mut self.surface;
        let middle = WIDTH / 2;
        s.draw_box(middle - 100, 160, 200, 40, 0);
        s.draw_string_centre("You are sleeping", middle, 50, 7, 0xffff00);
        let fatigue = format!("Fatigue: {}%", self.sleeping_fatigue * 100 / 750);
        s.draw_string_centre(&fatigue, middle, 90, 7, 0xffff00);
        s.draw_string_centre("When you want to wake up just use your", middle, 140, 5, 0xffffff);
        s.draw_string_centre("keyboard to type the word in the box below", middle, 160, 5, 0xffffff);
        s.draw_string_centre(&format!("{}*", self.input.line), middle, 180, 5, 0xffff);
        match self.sleep_status {
            None => s.draw_sprite(middle - 127, 230, SCRATCH + 1),
            Some(status) => s.draw_string_centre(status, middle, 260, 5, 0xff0000),
        }
        s.draw_box_edge(middle - 128, 229, 257, 42, 0xffffff);
        self.draw_chat_tabs();
        let s = &mut self.surface;
        s.draw_string_centre("If you can't read the word", middle, 290, 1, 0xffffff);
        s.draw_string_centre("@yel@click here@whi@ to get a different one", middle, 305, 1, 0xffffff);
    }

    pub(super) fn draw_chat_tabs(&mut self) {
        self.surface.draw_sprite(0, HEIGHT - 4, MEDIA + 23);
        let tabs = [("All messages", 54), ("Chat history", 155), ("Quest history", 255), ("Private history", 355)];
        for (i, (name, x)) in tabs.into_iter().enumerate() {
            let mut colour = rgb(200, 200, 255);
            if self.chat.tab as usize == i {
                colour = rgb(255, 200, 50);
            }
            if self.chat.flash[i] % 30 > 15 {
                colour = rgb(255, 50, 50);
            }
            self.surface.draw_string_centre(name, x, HEIGHT + 6, 0, colour);
        }
        self.surface.draw_string_centre("Report abuse", 457, HEIGHT + 6, 0, 0xffffff);
    }

    fn draw_messages(&mut self) {
        if self.chat.tab == Tab::All {
            for (i, (text, time)) in self.chat.recent.iter().enumerate() {
                if *time > 0 {
                    self.surface.draw_string(text, 7, HEIGHT - 18 - i as i32 * 12, 1, 0xffff00);
                }
            }
        }
        for (tab, list) in [(Tab::Chat, self.chat.history), (Tab::Quest, self.chat.quest), (Tab::Private, self.chat.private)] {
            self.chat.panel.show(list, self.chat.tab == tab);
        }
        self.chat.panel.draw(&mut self.surface, 2);
    }
}
