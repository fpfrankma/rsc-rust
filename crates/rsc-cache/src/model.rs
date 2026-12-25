//! 3D models (`.ob3`).

use crate::{Bytes, Result};

/// Marks a face side with no fill, and a face lit per vertex instead of flat.
pub const NONE: i32 = 12_345_678;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FaceData {
    pub vertices: Vec<usize>,
    /// Texture id if positive, packed colour if negative, or [`NONE`].
    pub front: i32,
    pub back: i32,
    pub gouraud: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModelData {
    pub vertices: Vec<[i32; 3]>,
    pub faces: Vec<FaceData>,
}

impl ModelData {
    pub fn parse(data: &[u8]) -> Result<Self> {
        let mut r = Bytes { data, pos: 0, what: "model" };
        let mut vertices = vec![[0; 3]; r.u16()?.into()];
        let mut faces = vec![FaceData::default(); r.u16()?.into()];
        for axis in 0..3 {
            for vertex in &mut vertices {
                vertex[axis] = (r.u16()? as i16).into();
            }
        }
        for face in &mut faces {
            face.vertices = vec![0; r.u8()?.into()];
        }
        let fill = |value: u16| if value == 32767 { NONE } else { (value as i16).into() };
        for face in &mut faces {
            face.front = fill(r.u16()?);
        }
        for face in &mut faces {
            face.back = fill(r.u16()?);
        }
        for face in &mut faces {
            face.gouraud = r.u8()? != 0;
        }
        for vertex in faces.iter_mut().flat_map(|face| &mut face.vertices) {
            *vertex = if vertices.len() < 256 { r.u8()?.into() } else { r.u16()?.into() };
        }
        Ok(Self { vertices, faces })
    }
}
