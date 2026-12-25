//! The 3D view: a list of models and standing sprites, drawn far to near.

use crate::model::{Camera, Frustum, Model, Options, SINE_1024, turn};
use crate::order::{Order, Polygon};
use crate::pool::{ModelId, Pool};
use crate::raster::{self, Span, Texture};
use crate::surface::Surface;
use rsc_cache::model::NONE;

const SPRITE_LIMIT: usize = 1000;
const PICK_LIMIT: usize = 100;
/// Faces with this fill are never drawn.
const SKIPPED_FILL: i32 = -2;
/// How far apart in the depth order two overlapping faces can be and still get fixed.
const SORT_REACH: usize = 100;

/// Start and end of an edge row that nothing has touched yet, in 1/256 pixels.
const NO_START: i32 = 0xa0000;
const NO_END: i32 = -0xa0000;

/// The fill number for a plain colour, which keeps 5 bits per channel.
pub const fn fill(red: i32, green: i32, blue: i32) -> i32 {
    -1 - (red / 8) * 1024 - (green / 8) * 32 - blue / 8
}

/// A standing sprite to draw, scaled for its distance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpriteCall {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub id: i32,
    /// How far the top leans sideways.
    pub lean: i32,
    pub scale: i32,
}

/// A face under the mouse. Sprites belong to [`Scene::view`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pick {
    pub model: ModelId,
    pub face: usize,
}

#[derive(Debug, Clone, Copy)]
struct Standing {
    id: i32,
    width: i32,
    height: i32,
    pick_offset: i32,
}

/// The part of one screen row that a face covers.
#[derive(Debug, Clone, Copy, Default)]
struct Row {
    start: i32,
    end: i32,
    start_shade: i32,
    end_shade: i32,
}

/// One side of a face, followed downwards.
#[derive(Debug, Clone, Copy)]
struct Edge {
    x: i32,
    x_step: i32,
    shade: i32,
    shade_step: i32,
    top: i32,
    bottom: i32,
}

#[derive(Debug, Clone, Copy, Default)]
struct Corner {
    x: i32,
    y: i32,
    shade: i32,
}

impl Edge {
    fn new(from: Corner, to: Corner) -> Option<Self> {
        if from.y == to.y {
            return None;
        }
        let rows = to.y - from.y;
        let first = if from.y < to.y { from } else { to };
        let mut edge = Self {
            x: first.x << 8,
            x_step: ((to.x - from.x) << 8).wrapping_div(rows),
            shade: first.shade << 8,
            shade_step: ((to.shade - from.shade) << 8).wrapping_div(rows),
            top: first.y,
            bottom: from.y.max(to.y),
        };
        if edge.top < 0 {
            edge.x -= edge.x_step * edge.top;
            edge.shade -= edge.shade_step * edge.top;
            edge.top = 0;
        }
        Some(edge)
    }

    fn advance(&mut self) {
        self.x += self.x_step;
        self.shade += self.shade_step;
    }
}

impl Row {
    fn widen(&mut self, edge: &Edge) {
        if edge.x < self.start {
            (self.start, self.start_shade) = (edge.x, edge.shade);
        }
        if edge.x > self.end {
            (self.end, self.end_shade) = (edge.x, edge.shade);
        }
    }

    /// First column, pixel count, first shade and shade step, cut to the screen's sides.
    fn clip(&self, side: i32) -> Option<(i32, i32, i32, i32)> {
        let (mut start, end) = (self.start >> 8, self.end >> 8);
        if end - start <= 0 {
            return None;
        }
        let mut shade = self.start_shade;
        let step = (self.end_shade - shade).wrapping_div(end - start);
        if start < -side {
            shade += (-side - start) * step;
            start = -side;
        }
        let len = end.min(side) - start;
        (len > 0).then_some((start, len, shade, step))
    }
}

pub struct Scene {
    pub models: Pool,
    /// The model that holds one face per standing sprite.
    pub view: ModelId,
    pub clip_near: i32,
    pub clip_far: i32,
    pub clip_far_sprites: i32,
    pub fog_falloff: i32,
    pub fog_distance: i32,
    /// Changes shades every 2 pixels instead of 4.
    pub fine_shading: bool,
    pub textures: Vec<Texture>,
    shown: Vec<ModelId>,
    standing: Vec<Standing>,
    centre: [i32; 2],
    half: [i32; 2],
    width: i32,
    view_distance: i32,
    camera: Camera,
    mouse: Option<[i32; 2]>,
    picks: Vec<Pick>,
    polygons: Vec<Polygon>,
    rows: Vec<Row>,
    ramps: Vec<Option<Box<[i32; 256]>>>,
}

impl Scene {
    pub fn new() -> Self {
        let mut models = Pool::default();
        let view = models.insert(Model::new(SPRITE_LIMIT * 2, SPRITE_LIMIT, Options::default()));
        Self {
            models,
            view,
            clip_near: 5,
            clip_far: 1000,
            clip_far_sprites: 1000,
            fog_falloff: 20,
            fog_distance: 10,
            fine_shading: false,
            textures: Vec::new(),
            shown: Vec::new(),
            standing: Vec::new(),
            centre: [256; 2],
            half: [256, 192],
            width: 512,
            view_distance: 8,
            camera: Camera { position: [0; 3], pitch: 0, yaw: 0, roll: 0, view_distance: 8, clip_near: 5 },
            mouse: None,
            picks: Vec::new(),
            polygons: Vec::new(),
            rows: Vec::new(),
            ramps: (0..32768).map(|_| None).collect(),
        }
    }

    pub fn set_bounds(&mut self, centre: [i32; 2], half: [i32; 2], width: i32, view_distance: i32) {
        (self.centre, self.half, self.width, self.view_distance) = (centre, half, width, view_distance);
        self.rows = vec![Row::default(); (half[1] + centre[1]) as usize];
    }

    // Contents

    pub fn show(&mut self, model: ModelId) {
        self.shown.push(model);
    }

    pub fn hide(&mut self, model: ModelId) {
        self.shown.retain(|&shown| shown != model);
    }

    pub fn shown(&self) -> &[ModelId] {
        &self.shown
    }

    /// Hides everything. The models themselves are kept.
    pub fn hide_all(&mut self) {
        self.standing.clear();
        self.models[self.view].clear();
        self.shown.clear();
    }

    /// Hides a model and frees it.
    pub fn remove(&mut self, model: ModelId) {
        self.hide(model);
        self.models.remove(model);
    }

    /// Drops the newest `count` sprites.
    pub fn drop_sprites(&mut self, count: usize) {
        self.standing.truncate(self.standing.len().saturating_sub(count));
        self.models[self.view].reduce(count, count * 2);
    }

    /// Stands a sprite with its feet at `at`. Returns its face in [`Scene::view`], or nothing if full.
    pub fn add_sprite(&mut self, id: i32, at: [i32; 3], width: i32, height: i32, tag: i32) -> Option<usize> {
        let view = &mut self.models[self.view];
        let foot = view.create_vertex(at)?;
        let head = view.create_vertex([at[0], at[1] - height, at[2]])?;
        let face = view.create_face(vec![foot, head], 0, 0)?;
        view.faces[face].tag = tag;
        view.faces[face].is_local_player = 0;
        self.standing.truncate(face);
        self.standing.push(Standing { id, width, height, pick_offset: 0 });
        Some(face)
    }

    /// Stops the mouse from picking this sprite.
    pub fn set_local_player(&mut self, sprite: usize) {
        self.models[self.view].faces[sprite].is_local_player = 1;
    }

    pub fn set_pick_offset(&mut self, sprite: usize, offset: i32) {
        self.standing[sprite].pick_offset = offset;
    }

    pub fn set_light_direction(&mut self, direction: [i32; 3]) {
        let direction = if direction == [0; 3] { [32, 0, 0] } else { direction };
        for id in &self.shown {
            self.models[*id].set_light_direction(direction);
        }
    }

    pub fn set_light(&mut self, ambience: i32, diffuse: i32, direction: [i32; 3]) {
        let direction = if direction == [0; 3] { [32, 0, 0] } else { direction };
        for id in &self.shown {
            self.models[*id].set_light_levels(ambience, diffuse, direction);
        }
    }

    /// The colour that stands for a fill on the minimap.
    pub fn flat_colour(&self, fill: i32) -> i32 {
        if fill == NONE {
            0
        } else if fill >= 0 {
            self.textures.get(fill as usize).map_or(0, Texture::first_pixel)
        } else {
            let colour = -1 - fill;
            ((colour >> 10 & 0x1f) << 19) + ((colour >> 5 & 0x1f) << 11) + ((colour & 0x1f) << 3)
        }
    }

    // Camera and mouse

    /// Points the camera at `target` from `distance` away.
    pub fn set_camera(&mut self, target: [i32; 3], pitch: i32, yaw: i32, roll: i32, distance: i32) {
        let [pitch, yaw, roll] = [pitch, yaw, roll].map(|angle| (angle & 0x3ff) as usize);
        let (mut x, mut y, mut z) = (0, 0, distance);
        let sine = |angle: usize| (SINE_1024[angle], SINE_1024[angle + 1024]);
        if pitch != 0 {
            let (sin, cos) = sine(pitch);
            (z, y) = turn(z, y, sin, cos);
        }
        if yaw != 0 {
            let (sin, cos) = sine(yaw);
            (x, z) = turn(x, z, sin, cos);
        }
        if roll != 0 {
            let (sin, cos) = sine(roll);
            (x, y) = turn(x, y, sin, cos);
        }
        self.camera.position = [target[0] - x, target[1] - y, target[2] - z];
        [self.camera.pitch, self.camera.yaw, self.camera.roll] = [pitch, yaw, roll].map(|angle| (1024 - angle) & 0x3ff);
    }

    /// Asks the next [`Scene::render`] to note what is under the mouse.
    pub fn set_mouse(&mut self, x: i32, y: i32) {
        self.mouse = Some([x - self.centre[0], y]);
        self.picks.clear();
    }

    /// Everything under the mouse, far to near.
    pub fn picks(&self) -> &[Pick] {
        &self.picks
    }

    /// A box around everything the camera can see.
    fn frustum(&self) -> Frustum {
        let sine = |angle: usize| (SINE_1024[angle], SINE_1024[angle + 1024]);
        let [pitch, yaw, roll] = [self.camera.pitch, self.camera.yaw, self.camera.roll].map(|a| (1024 - a) & 0x3ff);
        let mut frustum = Frustum::default();
        let [far_x, far_y] = self.half.map(|half| (half * self.clip_far) >> self.view_distance);
        let [near_x, near_y] = self.half;
        for (x, y, z) in [(far_x, far_y, self.clip_far), (near_x, near_y, 0)] {
            for (x, y) in [(-x, -y), (-x, y), (x, -y), (x, y)] {
                let mut point = [x, y, z];
                if roll != 0 {
                    let (sin, cos) = sine(roll);
                    (point[0], point[1]) = turn(point[0], point[1], sin, cos);
                }
                if pitch != 0 {
                    let (sin, cos) = sine(pitch);
                    (point[2], point[1]) = turn(point[2], point[1], sin, cos);
                }
                if yaw != 0 {
                    let (sin, cos) = sine(yaw);
                    (point[0], point[2]) = turn(point[0], point[2], sin, cos);
                }
                for (axis, at) in point.into_iter().enumerate() {
                    frustum.min[axis] = frustum.min[axis].min(at);
                    frustum.max[axis] = frustum.max[axis].max(at);
                }
            }
        }
        for axis in 0..3 {
            frustum.min[axis] += self.camera.position[axis];
            frustum.max[axis] += self.camera.position[axis];
        }
        frustum
    }

    // Drawing

    /// Draws the scene over what is already on `surface`. Sprites are handed to `draw_sprite`.
    pub fn render(&mut self, surface: &mut Surface, draw_sprite: &mut dyn FnMut(&mut Surface, SpriteCall)) {
        self.camera.view_distance = self.view_distance;
        self.camera.clip_near = self.clip_near;
        let frustum = self.frustum();
        self.models[self.view].place_everywhere();
        for id in self.shown.iter().chain([&self.view]) {
            self.models.at_mut(id.slot).project(&self.camera, &frustum);
        }

        self.polygons.clear();
        for i in 0..self.shown.len() {
            let slot = self.shown[i].slot;
            let model = self.models.at(slot);
            let faces = if model.visible { model.num_faces } else { 0 };
            for face in 0..faces {
                if let Some(polygon) = self.face_polygon(slot, face) {
                    self.polygons.push(polygon);
                }
            }
        }
        self.sprite_polygons();
        if self.polygons.is_empty() {
            return;
        }

        let mut order: Vec<usize> = (0..self.polygons.len()).collect();
        let mut sorter = Order::new(&self.models, &mut self.polygons, &mut order);
        sorter.by_depth(0, sorter.order.len() as isize - 1);
        sorter.by_overlap(SORT_REACH);

        let ids: Vec<ModelId> = self.shown.iter().chain([&self.view]).copied().collect();
        for index in order {
            let polygon = std::mem::take(&mut self.polygons[index]);
            let picked = if polygon.model == self.view.slot {
                self.draw_standing(surface, &polygon, draw_sprite)
            } else {
                self.draw_face(surface, &polygon)
            };
            if picked && self.picks.len() < PICK_LIMIT && let Some(&model) = ids.iter().find(|id| id.slot == polygon.model) {
                self.picks.push(Pick { model, face: polygon.face });
            }
        }
        self.mouse = None;
    }

    fn face_polygon(&mut self, slot: usize, index: usize) -> Option<Polygon> {
        let model = self.models.at_mut(slot);
        let face = &mut model.faces[index];
        let vertices = &face.vertices;
        if !vertices.iter().any(|&v| model.projected[v][2] > self.clip_near && model.projected[v][2] < self.clip_far) {
            return None;
        }
        for axis in 0..2 {
            let half = self.half[axis];
            let reaches = |test: fn(i32, i32) -> bool| vertices.iter().any(|&v| test(model.view[v][axis], half));
            if !reaches(|at, half| at > -half) || !reaches(|at, half| at < half) {
                return None;
            }
        }

        let [a, b, c] = std::array::from_fn(|i| model.projected[vertices[i]]);
        let b: [i32; 3] = std::array::from_fn(|i| b[i] - a[i]);
        let c: [i32; 3] = std::array::from_fn(|i| c[i] - a[i]);
        let mut normal = [b[1] * c[2] - c[1] * b[2], b[2] * c[0] - c[2] * b[0], b[0] * c[1] - c[0] * b[1]];
        if face.normal_scale == -1 {
            face.normal_scale = 0;
            while normal.iter().any(|part| !(-25000..=25000).contains(part)) {
                face.normal_scale += 1;
                normal = normal.map(|part| part >> 1);
            }
            let length = f64::from(normal.iter().map(|part| part * part).sum::<i32>()).sqrt();
            face.normal_magnitude = (4.0 * length) as i32;
        } else {
            normal = normal.map(|part| part >> face.normal_scale);
        }
        let visibility = a[0] * normal[0] + a[1] * normal[1] + a[2] * normal[2];
        let fill = if visibility < 0 { face.front } else { face.back };
        if fill == NONE {
            return None;
        }

        let mut polygon = Polygon { model: slot, face: index, normal, visibility, fill, ..Polygon::default() };
        (polygon.min, polygon.max) = ([i32::MAX; 2], [i32::MIN; 2]);
        (polygon.near, polygon.far) = (i32::MAX, i32::MIN);
        let mut depth = 0;
        for &v in vertices {
            for axis in 0..2 {
                polygon.min[axis] = polygon.min[axis].min(model.view[v][axis]);
                polygon.max[axis] = polygon.max[axis].max(model.view[v][axis]);
            }
            let z = model.projected[v][2];
            polygon.near = polygon.near.min(z);
            polygon.far = polygon.far.max(z);
            depth += z;
        }
        polygon.depth = depth / vertices.len() as i32 + model.depth;
        Some(polygon)
    }

    fn sprite_polygons(&mut self) {
        let view = self.models.at_mut(self.view.slot);
        for (index, sprite) in self.standing.iter().enumerate().take(view.num_faces) {
            let face = &mut view.faces[index];
            let (foot, head) = (face.vertices[0], face.vertices[1]);
            let ([x, y], z) = (view.view[foot], view.projected[foot][2]);
            if z <= self.clip_near || z >= self.clip_far_sprites {
                continue;
            }
            let width = (sprite.width << self.view_distance) / z;
            let height = (sprite.height << self.view_distance) / z;
            let [half_width, half_height] = self.half;
            if x - width / 2 > half_width || x + width / 2 < -half_width || y - height > half_height || y < -half_height {
                continue;
            }
            (face.normal_magnitude, face.normal_scale) = (1, 0);
            let ([head_x, head_y], head_z) = (view.view[head], view.projected[head][2]);
            self.polygons.push(Polygon {
                model: self.view.slot,
                face: index,
                min: [x.min(head_x) - 20, head_y],
                max: [x.max(head_x) + 20, y.max(head_y)],
                near: z.min(head_z),
                far: z.max(head_z),
                depth: (z + head_z) / 2,
                normal: [0, 0, 1],
                visibility: z,
                ..Polygon::default()
            });
        }
    }

    /// Returns whether the mouse is on the sprite.
    fn draw_standing(
        &self, surface: &mut Surface, polygon: &Polygon, draw_sprite: &mut dyn FnMut(&mut Surface, SpriteCall),
    ) -> bool {
        let view = self.models.at(self.view.slot);
        let (sprite, face) = (self.standing[polygon.face], &view.faces[polygon.face]);
        let (foot, head) = (face.vertices[0], face.vertices[1]);
        let ([x, y], z) = (view.view[foot], view.projected[foot][2]);
        let scaled = |size: i32| (size << self.view_distance) / z;
        let (width, height) = (scaled(sprite.width), scaled(sprite.height));
        let (left, top) = (x - width / 2, self.centre[1] + y - height);
        draw_sprite(surface, SpriteCall {
            x: left + self.centre[0],
            y: top,
            width,
            height,
            id: sprite.id,
            lean: view.view[head][0] - x,
            scale: scaled(256),
        });
        let left = left + scaled(sprite.pick_offset);
        self.mouse.is_some_and(|[x, y]| (left..=left + width).contains(&x) && (top..=top + height).contains(&y))
            && !view.options.unpickable
            && face.is_local_player == 0
    }

    /// Returns whether the mouse is on the face.
    fn draw_face(&mut self, surface: &mut Surface, polygon: &Polygon) -> bool {
        let model = self.models.at(polygon.model);
        let face = &model.faces[polygon.face];
        let count = face.vertices.len();
        let towards = if polygon.visibility < 0 { -1 } else { 1 };
        let mut corners: Vec<Corner> = Vec::with_capacity(count + 1);
        for (i, &v) in face.vertices.iter().enumerate() {
            let light = if face.intensity == NONE {
                model.vertex_intensity[v] * towards + i32::from(model.vertex_ambience[v])
            } else {
                face.intensity * towards
            };
            let mut shade = model.light_ambience + light;
            let [x, y, z] = model.projected[v];
            if z >= self.clip_near {
                if z > self.fog_distance {
                    shade += (z - self.fog_distance) / self.fog_falloff;
                }
                corners.push(Corner { x: model.view[v][0], y: model.view[v][1], shade });
                continue;
            }
            // Behind the camera, so cut the two sides that meet here where they pass the near limit.
            for neighbour in [(i + count - 1) % count, (i + 1) % count] {
                let [to_x, to_y, to_z] = model.projected[face.vertices[neighbour]];
                if to_z >= self.clip_near {
                    let cut = |from: i32, to: i32| from - ((from - to) * (z - self.clip_near)).wrapping_div(z - to_z);
                    let onto_screen = |at: i32| (at << self.view_distance) / self.clip_near;
                    corners.push(Corner { x: onto_screen(cut(x, to_x)), y: onto_screen(cut(y, to_y)), shade });
                }
            }
        }
        // Cutting can add a corner, and the original forgets to scale the shade of that last one.
        for corner in corners.iter_mut().take(count) {
            corner.shade = corner.shade.clamp(0, 255);
            if let Some(texture) = usize::try_from(polygon.fill).ok().and_then(|fill| self.textures.get(fill)) {
                corner.shade <<= if texture.wide { 9 } else { 6 };
            }
        }

        let Some((top, bottom)) = self.trace(&mut corners) else { return false };
        let (model, face) = (self.models.at(polygon.model), &self.models.at(polygon.model).faces[polygon.face]);
        let picked = self.mouse.is_some_and(|[x, y]| {
            (top..bottom).contains(&y) && {
                let row = self.rows[y as usize];
                x >= row.start >> 8 && x <= row.end >> 8 && row.start <= row.end
            }
        }) && !model.options.unpickable && face.is_local_player == 0;

        if bottom > top && polygon.fill != SKIPPED_FILL {
            if polygon.fill >= 0 {
                let last = face.vertices[count - 1];
                let points = [model.projected[face.vertices[0]], model.projected[face.vertices[1]], model.projected[last]];
                self.fill_textured(surface, top, bottom, polygon.fill, points, model.texture_translucent);
            } else {
                let transparent = model.transparent;
                self.fill_shaded(surface, top, bottom, polygon.fill, transparent);
            }
        }
        picked
    }

    /// Works out which pixels of each row a face covers. Returns the first row and the one after the last.
    fn trace(&mut self, corners: &mut [Corner]) -> Option<(i32, i32)> {
        let (screen_top, screen_bottom) = (self.centre[1] - self.half[1], self.centre[1] + self.half[1] - 1);
        for corner in corners.iter_mut() {
            corner.y += self.centre[1];
        }
        let last = *corners.last()?;
        // The side from the first corner to the last comes first, then the others in turn.
        let sides = std::iter::once((corners[0], last)).chain(corners.windows(2).map(|pair| (pair[0], pair[1])));

        if let 3 | 4 = corners.len() {
            let mut edges = [None; 5];
            for (slot, (from, to)) in edges.iter_mut().zip(sides) {
                *slot = Edge::new(from, to);
                if let Some(edge) = slot {
                    edge.bottom = edge.bottom.min(screen_bottom);
                }
            }
            let top = edges.iter().flatten().map(|edge| edge.top).min()?;
            let bottom = edges.iter().flatten().map(|edge| edge.bottom).max()?;
            let mut row = Row::default();
            for y in top..bottom {
                (row.start, row.end) = (NO_START, NO_END);
                for (i, edge) in edges.iter_mut().enumerate() {
                    let Some(edge) = edge.as_mut().filter(|edge| (edge.top..edge.bottom).contains(&y)) else { continue };
                    if i == 0 {
                        row = Row { start: edge.x, end: edge.x, start_shade: edge.shade, end_shade: edge.shade };
                    } else {
                        row.widen(edge);
                    }
                    edge.advance();
                }
                self.rows[y as usize] = row;
            }
            return Some((top.max(screen_top), bottom));
        }

        let top = corners.iter().map(|corner| corner.y).min()?.max(screen_top);
        let bottom = corners.iter().map(|corner| corner.y).max()?.min(screen_bottom);
        if top >= bottom {
            return None;
        }
        for row in &mut self.rows[top as usize..bottom as usize] {
            (row.start, row.end) = (NO_START, NO_END);
        }
        for (i, (from, to)) in sides.enumerate() {
            let Some(mut edge) = Edge::new(from, to) else { continue };
            for y in edge.top..=edge.bottom.min(bottom) {
                let row = &mut self.rows[y as usize];
                if i == 0 {
                    *row = Row { start: edge.x, end: edge.x, start_shade: edge.shade, end_shade: edge.shade };
                } else {
                    row.widen(&edge);
                }
                edge.advance();
            }
        }
        Some((top, bottom))
    }

    fn drawn_rows(&self, surface: &Surface, top: i32, bottom: i32) -> impl Iterator<Item = i32> + use<> {
        let (skip, step) = if surface.interlace { (top & 1, 2) } else { (0, 1) };
        (top + skip..bottom).step_by(step)
    }

    fn fill_shaded(&mut self, surface: &mut Surface, top: i32, bottom: i32, fill: i32, transparent: bool) {
        let rows = self.drawn_rows(surface, top, bottom);
        let ramp = self.ramps[((-1 - fill) & 0x7fff) as usize].get_or_insert_with(|| Box::new(raster::ramp(fill)));
        let band = if self.fine_shading { 2 } else { 4 };
        for y in rows {
            let Some((x, len, shade, shade_step)) = self.rows[y as usize].clip(self.half[0]) else { continue };
            let at = (self.centre[0] + y * self.width + x) as usize;
            if transparent {
                raster::fill_shaded_translucent(&mut surface.pixels, at, len as usize, ramp, shade, shade_step);
            } else {
                raster::fill_shaded(&mut surface.pixels[at..at + len as usize], ramp, shade, shade_step, band);
            }
        }
    }

    /// `points` are the first, second and last corner. They fix how the texture lies on the face.
    fn fill_textured(
        &self, surface: &mut Surface, top: i32, bottom: i32, fill: i32, points: [[i32; 3]; 3], translucent: bool,
    ) {
        let Some(texture) = self.textures.get(fill as usize).or(self.textures.first()) else { return };
        let [origin, second, last] = points;
        let up: [i32; 3] = std::array::from_fn(|i| origin[i] - second[i]);
        let along: [i32; 3] = std::array::from_fn(|i| last[i] - origin[i]);
        let cross = |a: [i32; 3], b: [i32; 3]| {
            [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
        };
        let bits = if texture.wide { 7 } else { 6 };
        let zoom = 5 - self.view_distance;
        let shift = |value: i32, by: i32| value.wrapping_shl(by as u32);
        let (u, v, w) = (cross(along, origin), cross(up, origin), cross(along, up));
        let step = [shift(u[0], zoom + bits + 4), shift(v[0], zoom + bits + 4), shift(w[0], zoom + 4)];
        let down = [shift(u[1], zoom + bits), shift(v[1], zoom + bits), w[1].wrapping_shr(-zoom as u32)];
        let middle = [shift(u[2], 5 + bits), shift(v[2], 5 + bits), shift(w[2], 5)];
        for y in self.drawn_rows(surface, top, bottom) {
            let Some((x, len, shade, shade_step)) = self.rows[y as usize].clip(self.half[0]) else { continue };
            let position = std::array::from_fn(|i| middle[i] + down[i] * (y - self.centre[1]) + (step[i] >> 4) * x);
            let at = (self.centre[0] + y * self.width + x) as usize;
            let span = Span { at, len, position, step, shade, shade_step: shade_step << 2 };
            raster::fill_textured(&mut surface.pixels, texture, &span, translucent);
        }
    }
}

impl Default for Scene {
    fn default() -> Self {
        Self::new()
    }
}
