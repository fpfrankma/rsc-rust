//! Sorts faces from far to near so that nearer ones are drawn over the others.

use crate::pool::Pool;

type Point = [i32; 3];

/// A face as seen by the camera this frame.
#[derive(Debug, Clone, Default)]
pub struct Polygon {
    pub model: usize,
    pub face: usize,
    /// Bounds on the screen.
    pub min: [i32; 2],
    pub max: [i32; 2],
    pub near: i32,
    pub far: i32,
    pub depth: i32,
    pub normal: Point,
    /// Negative when the front of the face is towards the camera.
    pub visibility: i32,
    pub fill: i32,
    pub placed: bool,
    pub index: Option<usize>,
    pub moved_for: Option<usize>,
}

pub struct Order<'a> {
    pub models: &'a Pool,
    pub polygons: &'a mut [Polygon],
    pub order: &'a mut [usize],
    ends: (usize, usize),
    outlines: [Vec<[i32; 2]>; 2],
}

impl<'a> Order<'a> {
    pub fn new(models: &'a Pool, polygons: &'a mut [Polygon], order: &'a mut [usize]) -> Self {
        Self { models, polygons, order, ends: (0, 0), outlines: Default::default() }
    }

    fn polygon(&self, position: usize) -> &Polygon {
        &self.polygons[self.order[position]]
    }

    /// This quicksort is not stable, and the order it leaves equal depths in shows on screen.
    pub fn by_depth(&mut self, low: isize, high: isize) {
        if low >= high {
            return;
        }
        let (mut min, mut max) = (low - 1, high + 1);
        self.order.swap(low as usize, ((low + high) / 2) as usize);
        let pivot = self.polygon(low as usize).depth;
        while min < max {
            max -= 1;
            while self.polygon(max as usize).depth < pivot {
                max -= 1;
            }
            min += 1;
            while self.polygon(min as usize).depth > pivot {
                min += 1;
            }
            if min < max {
                self.order.swap(min as usize, max as usize);
            }
        }
        self.by_depth(low, max);
        self.by_depth(max + 1, high);
    }

    /// Moves faces that would wrongly cover one up to `reach` places later.
    pub fn by_overlap(&mut self, reach: usize) {
        let count = self.order.len();
        for (index, &polygon) in self.order.iter().enumerate() {
            let polygon = &mut self.polygons[polygon];
            (polygon.placed, polygon.index, polygon.moved_for) = (false, Some(index), None);
        }
        let mut next = 0;
        loop {
            while next < count && self.polygon(next).placed {
                next += 1;
            }
            if next == count {
                return;
            }
            let current = self.order[next];
            self.polygons[current].placed = true;
            let mut start = next;
            let mut at = (next + reach).min(count - 1);
            while at > start {
                let other = self.order[at];
                let (a, b) = (&self.polygons[current], &self.polygons[other]);
                let overlap = (0..2).all(|i| a.min[i] < b.max[i] && b.min[i] < a.max[i]);
                if overlap && a.index != b.moved_for && !self.separate(current, other) && self.clear(other, current) {
                    self.reorder(start, at);
                    if self.order[at] != other {
                        at += 1;
                    }
                    start = self.ends.0;
                    self.polygons[other].moved_for = self.polygons[current].index;
                }
                at -= 1;
            }
        }
    }

    /// Tries to move the last face before the first, leaving where they ended up in `ends`.
    fn reorder(&mut self, mut start: usize, mut end: usize) -> bool {
        loop {
            let first = self.order[start];
            for k in start + 1..=end {
                let other = self.order[k];
                if !self.separate(other, first) {
                    break;
                }
                self.order.swap(start, k);
                start = k;
                if start == end {
                    self.ends = (start, start - 1);
                    return true;
                }
            }
            let last = self.order[end];
            for k in (start..end).rev() {
                let other = self.order[k];
                if !self.separate(last, other) {
                    break;
                }
                self.order.swap(end, k);
                end = k;
                if start == end {
                    self.ends = (end + 1, end);
                    return true;
                }
            }
            if start + 1 >= end {
                self.ends = (start, end);
                return false;
            }
            if !self.reorder(start + 1, end) {
                self.ends.0 = start;
                return false;
            }
            end = self.ends.1;
        }
    }

    /// Whether a corner of `other` lies clear of `plane`, on the camera's side or the far side.
    fn crosses(&self, plane: &Polygon, other: &Polygon, far_side: bool) -> bool {
        let (plane_model, other_model) = (self.models.at(plane.model), self.models.at(other.model));
        let face = &plane_model.faces[plane.face];
        let origin = plane_model.projected[face.vertices[0]];
        let facing = if far_side { -plane.visibility.signum() } else { plane.visibility.signum() };
        other_model.faces[other.face].vertices.iter().any(|&v| {
            let point = other_model.projected[v];
            let side = (0..3).map(|i| (origin[i] - point[i]) * plane.normal[i]).fold(0, i32::wrapping_add);
            side < -face.normal_magnitude && facing < 0 || side > face.normal_magnitude && facing > 0
        })
    }

    /// Whether either face lies wholly on the right side of the other to be drawn in this order.
    fn clear(&self, a: usize, b: usize) -> bool {
        let (a, b) = (&self.polygons[a], &self.polygons[b]);
        !self.crosses(b, a, false) || !self.crosses(a, b, true)
    }

    fn separate(&mut self, a: usize, b: usize) -> bool {
        let (first, second) = (&self.polygons[a], &self.polygons[b]);
        if (0..2).any(|i| first.min[i] >= second.max[i] || second.min[i] >= first.max[i]) || first.near >= second.far {
            return true;
        }
        if second.near > first.far {
            return false;
        }
        if self.clear(a, b) {
            return true;
        }
        let mut outlines = std::mem::take(&mut self.outlines);
        for (outline, id) in outlines.iter_mut().zip([a, b]) {
            self.outline(id, outline);
        }
        let overlap = overlap(&outlines[0], &outlines[1]);
        self.outlines = outlines;
        !overlap
    }

    fn outline(&self, polygon: usize, outline: &mut Vec<[i32; 2]>) {
        let polygon = &self.polygons[polygon];
        let model = self.models.at(polygon.model);
        let vertices = &model.faces[polygon.face].vertices;
        outline.clear();
        if let [foot, head] = vertices[..] {
            let ([x1, y1], [x2, y2]) = (model.view[foot], model.view[head]);
            outline.extend([[x1 - 20, y1], [x2 - 20, y2], [x2 + 20, y2], [x1 + 20, y1]]);
        } else {
            outline.extend(vertices.iter().map(|&v| model.view[v]));
        }
    }
}

/// An outline walked from its top corner down both sides at once.
struct Walk<'a> {
    points: &'a [[i32; 2]],
    back: usize,
    ahead: usize,
}

impl Walk<'_> {
    fn previous(&self, i: usize) -> usize {
        (i + self.points.len() - 1) % self.points.len()
    }

    fn next(&self, i: usize) -> usize {
        (i + 1) % self.points.len()
    }

    /// Where the line between two corners is at height `y`.
    fn cross(&self, from: usize, to: usize, y: i32) -> i32 {
        let ([x1, y1], [x2, y2]) = (self.points[from], self.points[to]);
        if y1 == y2 { x1 } else { x1 + ((x2 - x1) * (y - y1)).wrapping_div(y2 - y1) }
    }

    fn back_x(&self, y: i32) -> i32 {
        self.cross(self.next(self.back), self.back, y)
    }

    fn ahead_x(&self, y: i32) -> i32 {
        self.cross(self.previous(self.ahead), self.ahead, y)
    }

    fn back_y(&self) -> i32 {
        self.points[self.back][1]
    }

    fn ahead_y(&self) -> i32 {
        self.points[self.ahead][1]
    }

    fn met(&self) -> bool {
        self.back == self.ahead
    }
}

/// Whether the pair (a, b) is not wholly on the side of (c, d) that `left` says it started on.
fn swapped(a: i32, b: i32, c: i32, d: i32, left: bool) -> bool {
    if left && a <= c || a < c {
        a > d || b > c || b > d || !left
    } else {
        a < d || b < c || b < d || left
    }
}

/// The same for a pair against a single point.
fn swapped_point(a: i32, b: i32, c: i32, left: bool) -> bool {
    if left && a <= c || a < c { b > c || !left } else { b < c || left }
}

/// Whether two convex outlines overlap on screen. Walks both from top to bottom, comparing sides
/// at every corner.
fn overlap(a: &[[i32; 2]], b: &[[i32; 2]]) -> bool {
    let range = |points: &[[i32; 2]]| {
        let (mut top, mut bottom, mut corner) = (points[0][1], points[0][1], 0);
        for (i, &[_, y]) in points.iter().enumerate().skip(1) {
            if y < top {
                (top, corner) = (y, i);
            } else if y > bottom {
                bottom = y;
            }
        }
        (top, bottom, corner)
    };
    let ((a_top, a_bottom, a_corner), (b_top, b_bottom, b_corner)) = (range(a), range(b));
    if b_top >= a_bottom || a_top >= b_bottom {
        return false;
    }
    let mut a = Walk { points: a, back: a_corner, ahead: a_corner };
    let mut b = Walk { points: b, back: b_corner, ahead: b_corner };
    // Which outline has been walked to its last corner.
    let mut a_done = false;
    let mut b_done = false;
    let left;
    if a_top < b_top {
        while a.ahead_y() < b_top {
            a.ahead = a.next(a.ahead);
        }
        while a.back_y() < b_top {
            a.back = a.previous(a.back);
        }
        let (back, ahead, point) = (a.back_x(b_top), a.ahead_x(b_top), b.points[b.back][0]);
        left = back < point || ahead < point;
        if swapped_point(back, ahead, point, left) {
            return true;
        }
        b.ahead = b.next(b.back);
        b.back = b.previous(b.back);
        a_done = a.met();
    } else {
        while b.ahead_y() < a_top {
            b.ahead = b.next(b.ahead);
        }
        while b.back_y() < a_top {
            b.back = b.previous(b.back);
        }
        let (point, back, ahead) = (a.points[a.back][0], b.back_x(a_top), b.ahead_x(a_top));
        left = point < back || point < ahead;
        if swapped_point(back, ahead, point, !left) {
            return true;
        }
        a.ahead = a.next(a.back);
        a.back = a.previous(a.back);
        b_done = b.met();
    }

    loop {
        // Take the highest remaining corner. Once an outline is done only its last corner is left,
        // and reaching it ends the walk.
        let a_back = a_done || a.back_y() < a.ahead_y();
        let a_y = if a_back { a.back_y() } else { a.ahead_y() };
        let b_back = b.back_y() < b.ahead_y();
        if b_done {
            if b.back_y() < a.back_y() && b.back_y() < a.ahead_y() {
                break;
            }
        } else if a_done && a_y < b.back_y() && a_y < b.ahead_y() {
            break;
        }
        let take_a = b_done || a_y < b.back_y() && a_y < b.ahead_y();
        let y = match (take_a, b_back) {
            (true, _) => a_y,
            (false, true) => b.back_y(),
            (false, false) => b.ahead_y(),
        };
        let (mut a1, mut a2, mut b1, mut b2) = (a.back_x(y), a.ahead_x(y), b.back_x(y), b.ahead_x(y));
        match (take_a, a_back, b_back) {
            (true, true, _) => a1 = a.points[a.back][0],
            (true, false, _) => a2 = a.points[a.ahead][0],
            (false, _, true) => b1 = b.points[b.back][0],
            (false, _, false) => b2 = b.points[b.ahead][0],
        }
        if swapped(a1, a2, b1, b2, left) {
            return true;
        }
        match (take_a, a_back, b_back) {
            (true, true, _) => a.back = a.previous(a.back),
            (true, false, _) => a.ahead = a.next(a.ahead),
            (false, _, true) => b.back = b.previous(b.back),
            (false, _, false) => b.ahead = b.next(b.ahead),
        }
        let met = if take_a { a.met() } else { b.met() };
        if met {
            if a_done || b_done {
                break;
            }
            (a_done, b_done) = (take_a, !take_a);
        }
    }
    if a.back_y() < b.back_y() {
        let y = a.back_y();
        swapped_point(b.back_x(y), b.ahead_x(y), a.points[a.back][0], !left)
    } else {
        let y = b.back_y();
        swapped_point(a.back_x(y), a.ahead_x(y), b.points[b.back][0], left)
    }
}
