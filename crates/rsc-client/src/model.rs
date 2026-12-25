//! 3D models: placement, lighting and projection to the screen.

use crate::sine_table;
use rsc_cache::model::{ModelData, NONE};
use std::sync::LazyLock;

static SINE_256: LazyLock<[i32; 512]> = LazyLock::new(|| sine_table(0.02454369));
pub(crate) static SINE_1024: LazyLock<Box<[i32; 2048]>> = LazyLock::new(|| Box::new(sine_table(0.00613592315)));

type Point = [i32; 3];

/// Turns (a, b) by the angle whose sine and cosine are given.
pub(crate) fn turn(a: i32, b: i32, sin: i32, cos: i32) -> (i32, i32) {
    ((b * sin + a * cos) >> 15, (b * cos - a * sin) >> 15)
}

#[derive(Debug, Clone, Default)]
pub struct Face {
    pub vertices: Vec<usize>,
    pub front: i32,
    pub back: i32,
    pub normal_magnitude: i32,
    pub normal_scale: i32,
    /// Light level, or [`NONE`] when lit per vertex.
    pub intensity: i32,
    pub normal: Point,
    pub min: Point,
    pub max: Point,
    pub tag: i32,
    pub is_local_player: i8,
}

/// The visible volume. A model is drawn if it reaches into every limit.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Frustum {
    pub min: Point,
    pub max: Point,
}

#[derive(Debug, Clone, Copy)]
pub struct Camera {
    pub position: Point,
    pub pitch: usize,
    pub yaw: usize,
    pub roll: usize,
    pub view_distance: i32,
    pub clip_near: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pending {
    Nothing,
    Transform,
    /// Take the vertices as they are, and never skip the model for being out of view.
    Everywhere,
}

/// How a model behaves once built.
#[derive(Debug, Clone, Copy, Default)]
pub struct Options {
    /// Transforms change the model's own vertices.
    pub autocommit: bool,
    /// Faces keep no bounds of their own.
    pub isolated: bool,
    pub unlit: bool,
    pub unpickable: bool,
}

/// Slots past `num_vertices` and `num_faces` keep their old contents, which the original relies on.
#[derive(Debug, Clone)]
pub struct Model {
    pub num_vertices: usize,
    pub num_faces: usize,
    pub vertices: Vec<Point>,
    pub transformed: Vec<Point>,
    pub projected: Vec<Point>,
    pub view: Vec<[i32; 2]>,
    pub vertex_intensity: Vec<i32>,
    pub vertex_ambience: Vec<i8>,
    pub faces: Vec<Face>,
    pub options: Options,
    pub depth: i32,
    pub visible: bool,
    pub min: Point,
    pub max: Point,
    pub texture_translucent: bool,
    pub transparent: bool,
    pub key: i32,
    pub light_diffuse: i32,
    pub light_ambience: i32,
    pending: Pending,
    base: Point,
    /// Yaw, pitch and roll.
    orientation: [usize; 3],
    diameter: i32,
    light_direction: Point,
    light_magnitude: i32,
}

impl Model {
    pub fn new(vertices: usize, faces: usize, options: Options) -> Self {
        Self {
            num_vertices: 0,
            num_faces: 0,
            vertices: vec![[0; 3]; vertices],
            transformed: vec![[0; 3]; vertices],
            projected: vec![[0; 3]; vertices],
            view: vec![[0; 2]; vertices],
            vertex_intensity: vec![0; vertices],
            vertex_ambience: vec![0; vertices],
            faces: vec![Face::default(); faces],
            options,
            depth: 0,
            visible: true,
            min: [0; 3],
            max: [0; 3],
            texture_translucent: false,
            transparent: false,
            key: -1,
            light_diffuse: 512,
            light_ambience: 32,
            pending: Pending::Transform,
            base: [0; 3],
            orientation: [0; 3],
            diameter: NONE,
            light_direction: [180, 155, 95],
            light_magnitude: 256,
        }
    }

    pub fn from_data(data: &ModelData) -> Self {
        let mut model = Self::new(data.vertices.len(), data.faces.len(), Options::default());
        model.vertices.clone_from(&data.vertices);
        model.num_vertices = data.vertices.len();
        model.num_faces = data.faces.len();
        for (face, source) in model.faces.iter_mut().zip(&data.faces) {
            face.vertices.clone_from(&source.vertices);
            (face.front, face.back) = (source.front, source.back);
            face.intensity = if source.gouraud { NONE } else { 0 };
        }
        model
    }

    /// Joins models into one, sharing vertices at the same place.
    pub fn merge(pieces: &mut [&mut Model], options: Options) -> Self {
        let vertices = pieces.iter().map(|piece| piece.num_vertices).sum();
        let faces = pieces.iter().map(|piece| piece.num_faces).sum();
        let mut model = Self::new(vertices, faces, options);
        for piece in pieces {
            piece.commit();
            model.light_ambience = piece.light_ambience;
            model.light_diffuse = piece.light_diffuse;
            model.light_direction = piece.light_direction;
            model.light_magnitude = piece.light_magnitude;
            for source in &piece.faces[..piece.num_faces] {
                let shared = source.vertices.iter().filter_map(|&v| model.vertex_at(piece.vertices[v])).collect();
                if let Some(face) = model.create_face(shared, source.front, source.back) {
                    let face = &mut model.faces[face];
                    face.intensity = source.intensity;
                    face.normal_scale = source.normal_scale;
                    face.normal_magnitude = source.normal_magnitude;
                }
            }
        }
        model
    }

    /// Copies the model. This also commits the source's own transform.
    pub fn copy(&mut self) -> Self {
        let (depth, transparent) = (self.depth, self.transparent);
        Self { depth, transparent, ..Self::merge(&mut [self], Options::default()) }
    }

    pub fn copy_with(&mut self, options: Options) -> Self {
        let depth = self.depth;
        Self { depth, ..Self::merge(&mut [self], options) }
    }

    pub fn clear(&mut self) {
        self.num_faces = 0;
        self.num_vertices = 0;
    }

    pub fn reduce(&mut self, faces: usize, vertices: usize) {
        self.num_faces = self.num_faces.saturating_sub(faces);
        self.num_vertices = self.num_vertices.saturating_sub(vertices);
    }

    /// Finds the vertex at `point`, adding it if needed. `None` means the model is full.
    pub fn vertex_at(&mut self, point: Point) -> Option<usize> {
        let found = self.vertices[..self.num_vertices].iter().position(|&vertex| vertex == point);
        found.or_else(|| self.create_vertex(point))
    }

    pub fn create_vertex(&mut self, point: Point) -> Option<usize> {
        *self.vertices.get_mut(self.num_vertices)? = point;
        self.num_vertices += 1;
        Some(self.num_vertices - 1)
    }

    pub fn create_face(&mut self, vertices: Vec<usize>, front: i32, back: i32) -> Option<usize> {
        let face = self.faces.get_mut(self.num_faces)?;
        (face.vertices, face.front, face.back) = (vertices, front, back);
        self.pending = Pending::Transform;
        self.num_faces += 1;
        Some(self.num_faces - 1)
    }

    /// Cuts terrain into a grid of pieces, so that far ones can be skipped.
    pub fn split(
        &mut self, piece_dx: i32, piece_dz: i32, rows: i32, count: usize, max_vertices: usize, unpickable: bool,
    ) -> Vec<Self> {
        self.commit();
        let piece_of = |model: &Self, face: &Face| {
            let n = face.vertices.len() as i32;
            let sum = |axis: usize| face.vertices.iter().map(|&v| model.vertices[v][axis]).sum::<i32>();
            (sum(0) / (n * piece_dx) + sum(2) / (n * piece_dz) * rows) as usize
        };
        let mut sizes = vec![(0, 0); count];
        for face in &self.faces[..self.num_faces] {
            let size = &mut sizes[piece_of(self, face)];
            size.0 += face.vertices.len();
            size.1 += 1;
        }
        let options = Options { autocommit: true, isolated: true, unlit: true, unpickable };
        let mut pieces: Vec<Self> = sizes
            .into_iter()
            .map(|(vertices, faces)| Self {
                light_diffuse: self.light_diffuse,
                light_ambience: self.light_ambience,
                ..Self::new(vertices.min(max_vertices), faces, options)
            })
            .collect();
        for face in &self.faces[..self.num_faces] {
            self.copy_lit_face(&mut pieces[piece_of(self, face)], face);
        }
        pieces
    }

    fn copy_lit_face(&self, target: &mut Self, source: &Face) {
        let mut vertices = Vec::with_capacity(source.vertices.len());
        for &from in &source.vertices {
            let Some(to) = target.vertex_at(self.vertices[from]) else { return };
            target.vertex_intensity[to] = self.vertex_intensity[from];
            target.vertex_ambience[to] = self.vertex_ambience[from];
            vertices.push(to);
        }
        if let Some(face) = target.create_face(vertices, source.front, source.back) {
            let face = &mut target.faces[face];
            if !target.options.unpickable && !self.options.unpickable {
                face.tag = source.tag;
            }
            face.intensity = source.intensity;
            face.normal_scale = source.normal_scale;
            face.normal_magnitude = source.normal_magnitude;
        }
    }

    // Light

    /// Sets light levels, direction and whether faces are lit per vertex.
    pub fn set_light(&mut self, gouraud: bool, ambience: i32, diffuse: i32, direction: Point) {
        if !self.options.unlit {
            for face in &mut self.faces[..self.num_faces] {
                face.intensity = if gouraud { NONE } else { 0 };
            }
        }
        self.set_light_levels(ambience, diffuse, direction);
    }

    pub fn set_light_levels(&mut self, ambience: i32, diffuse: i32, direction: Point) {
        self.light_ambience = 256 - ambience * 4;
        self.light_diffuse = (64 - diffuse) * 16 + 128;
        self.set_light_direction(direction);
    }

    pub fn set_light_direction(&mut self, direction: Point) {
        if !self.options.unlit {
            self.light_direction = direction;
            self.light_magnitude = f64::from(direction.iter().map(|d| d * d).sum::<i32>()).sqrt() as i32;
            self.light();
        }
    }

    fn light(&mut self) {
        if self.options.unlit {
            return;
        }
        let divisor = (self.light_diffuse * self.light_magnitude) >> 8;
        if divisor == 0 {
            return;
        }
        let direction = self.light_direction;
        let facing = |normal: Point| (0..3).map(|i| normal[i] * direction[i]).fold(0, i32::wrapping_add);
        let mut sums = vec![([0; 3], 0); self.num_vertices];
        for face in &mut self.faces[..self.num_faces] {
            if face.intensity != NONE {
                face.intensity = facing(face.normal) / divisor;
                continue;
            }
            for &v in &face.vertices {
                let (normal, count) = &mut sums[v];
                *normal = std::array::from_fn(|i| normal[i] + face.normal[i]);
                *count += 1;
            }
        }
        for (intensity, (normal, count)) in self.vertex_intensity.iter_mut().zip(sums) {
            if count > 0 {
                *intensity = facing(normal) / (divisor * count);
            }
        }
    }

    fn relight(&mut self) {
        if self.options.unlit && self.options.isolated {
            return;
        }
        for face in &mut self.faces[..self.num_faces] {
            let [a, b, c] = std::array::from_fn(|i| self.transformed[face.vertices[i]]);
            let b: Point = std::array::from_fn(|i| b[i] - a[i]);
            let c: Point = std::array::from_fn(|i| c[i] - a[i]);
            let mut n = [b[1] * c[2] - c[1] * b[2], b[2] * c[0] - c[2] * b[0], b[0] * c[1] - c[0] * b[1]];
            while n.iter().any(|part| !(-8192..=8192).contains(part)) {
                n = n.map(|part| part >> 1);
            }
            let length = f64::from(n.iter().map(|part| part * part).sum::<i32>()).sqrt();
            let magnitude = ((256.0 * length) as i32).max(1);
            // The z part really is scaled by one less in the original.
            face.normal = [n[0] * 65536 / magnitude, n[1] * 65536 / magnitude, n[2] * 65535 / magnitude];
            face.normal_scale = -1;
        }
        self.light();
    }

    // Placement

    pub fn rotate(&mut self, yaw: i32, pitch: i32, roll: i32) {
        let [y, p, r] = self.orientation.map(|angle| angle as i32);
        self.orient(y + yaw, p + pitch, r + roll);
    }

    pub fn orient(&mut self, yaw: i32, pitch: i32, roll: i32) {
        self.orientation = [yaw, pitch, roll].map(|angle| (angle & 0xff) as usize);
        self.pending = Pending::Transform;
    }

    pub fn translate(&mut self, by: Point) {
        self.place(std::array::from_fn(|i| self.base[i] + by[i]));
    }

    pub fn place(&mut self, at: Point) {
        self.base = at;
        self.pending = Pending::Transform;
    }

    pub fn copy_position(&mut self, other: &Self) {
        (self.orientation, self.base) = (other.orientation, other.base);
        self.pending = Pending::Transform;
    }

    /// Sums up where every corner is, to compare with the original.
    #[cfg(test)]
    pub(crate) fn shape(&self) -> i64 {
        self.transformed[..self.num_vertices].iter().fold(0, |sum: i64, [x, y, z]| {
            sum.wrapping_mul(31).wrapping_add((x * 7 + y * 3 + z).into())
        })
    }

    pub(crate) fn place_everywhere(&mut self) {
        self.pending = Pending::Everywhere;
    }

    fn apply(&mut self) {
        if self.pending == Pending::Nothing {
            return;
        }
        if std::mem::replace(&mut self.pending, Pending::Nothing) == Pending::Everywhere {
            self.transformed[..self.num_vertices].copy_from_slice(&self.vertices[..self.num_vertices]);
            (self.min, self.max) = ([-9_999_999; 3], [9_999_999; 3]);
            self.diameter = 9_999_999;
            return;
        }
        let [yaw, pitch, roll] = self.orientation;
        for (point, &vertex) in self.transformed.iter_mut().zip(&self.vertices[..self.num_vertices]) {
            let [mut x, mut y, mut z] = vertex;
            if roll != 0 {
                (x, y) = turn(x, y, SINE_256[roll], SINE_256[roll + 256]);
            }
            if yaw != 0 {
                (z, y) = turn(z, y, SINE_256[yaw], SINE_256[yaw + 256]);
            }
            if pitch != 0 {
                (x, z) = turn(x, z, SINE_256[pitch], SINE_256[pitch + 256]);
            }
            *point = [x + self.base[0], y + self.base[1], z + self.base[2]];
        }
        if self.options.autocommit {
            self.vertices[..self.num_vertices].copy_from_slice(&self.transformed[..self.num_vertices]);
        }
        self.compute_bounds();
        self.relight();
    }

    fn compute_bounds(&mut self) {
        (self.min, self.max) = ([999_999; 3], [-999_999; 3]);
        self.diameter = -999_999;
        for face in &mut self.faces[..self.num_faces] {
            let first = self.transformed[face.vertices[0]];
            let (mut min, mut max) = (first, first);
            for &v in &face.vertices {
                let point = self.transformed[v];
                for axis in 0..3 {
                    min[axis] = min[axis].min(point[axis]);
                    max[axis] = max[axis].max(point[axis]);
                }
            }
            if !self.options.isolated {
                (face.min, face.max) = (min, max);
            }
            for axis in 0..3 {
                self.diameter = self.diameter.max(max[axis] - min[axis]);
                self.min[axis] = self.min[axis].min(min[axis]);
                self.max[axis] = self.max[axis].max(max[axis]);
            }
        }
    }

    /// Makes the current placement permanent and resets it.
    pub fn commit(&mut self) {
        self.apply();
        self.vertices[..self.num_vertices].copy_from_slice(&self.transformed[..self.num_vertices]);
        self.base = [0; 3];
        self.orientation = [0; 3];
    }

    pub fn project(&mut self, camera: &Camera, frustum: &Frustum) {
        self.apply();
        self.visible = (0..3).all(|i| self.min[i] <= frustum.max[i] && self.max[i] >= frustum.min[i]);
        if !self.visible {
            return;
        }
        let sine = |angle: usize| (SINE_1024[angle], SINE_1024[angle + 1024]);
        for v in 0..self.num_vertices {
            let [mut x, mut y, mut z] = std::array::from_fn(|i| self.transformed[v][i] - camera.position[i]);
            if camera.roll != 0 {
                let (sin, cos) = sine(camera.roll);
                (x, y) = turn(x, y, sin, cos);
            }
            if camera.yaw != 0 {
                let (sin, cos) = sine(camera.yaw);
                (x, z) = turn(x, z, sin, cos);
            }
            if camera.pitch != 0 {
                let (sin, cos) = sine(camera.pitch);
                (z, y) = turn(z, y, sin, cos);
            }
            let divide = |value: i32| {
                let value = value << camera.view_distance;
                if z >= camera.clip_near { value / z } else { value }
            };
            self.view[v] = [divide(x), divide(y)];
            self.projected[v] = [x, y, z];
        }
    }
}
