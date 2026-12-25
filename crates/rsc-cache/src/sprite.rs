//! 2D sprites: frames share one palette, stored apart from the pixels in `index.dat`.

use crate::{Bytes, CacheError, Result};
use std::sync::Arc;

#[derive(Debug, Clone, Default, PartialEq)]
pub enum Pixels {
    #[default]
    Empty,
    /// Palette indices, where 0 is see-through.
    Indexed { indices: Vec<u8>, palette: Arc<[i32]> },
    /// 0xRRGGBB, where 0 is see-through.
    Rgb(Vec<i32>),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sprite {
    pub width: i32,
    pub height: i32,
    pub offset_x: i32,
    pub offset_y: i32,
    /// Size of the whole picture this frame was trimmed from.
    pub full_width: i32,
    pub full_height: i32,
    /// The frame was trimmed or has see-through pixels.
    pub has_gaps: bool,
    pub pixels: Pixels,
}

pub fn parse(data: &[u8], index: &[u8], frames: usize) -> Result<Vec<Sprite>> {
    let mut data = Bytes { data, pos: 0, what: "sprite pixels" };
    let start = usize::from(data.u16()?);
    let mut index = Bytes { data: index, pos: start, what: "sprite index" };
    let (full_width, full_height) = (i32::from(index.u16()?), i32::from(index.u16()?));
    let mut palette = vec![0xff00ff];
    for _ in 1..index.u8()? {
        palette.push(i32::from_be_bytes([0, index.u8()?, index.u8()?, index.u8()?]));
    }
    let palette: Arc<[i32]> = palette.into();

    let mut sprites = Vec::with_capacity(frames);
    for _ in 0..frames {
        let (offset_x, offset_y) = (index.u8()?, index.u8()?);
        let (width, height) = (usize::from(index.u16()?), usize::from(index.u16()?));
        let mut indices = vec![0; width * height];
        match index.u8()? {
            0 => {
                for pixel in &mut indices {
                    *pixel = data.u8()?;
                }
            }
            1 => {
                for x in 0..width {
                    for y in 0..height {
                        indices[x + y * width] = data.u8()?;
                    }
                }
            }
            _ => return Err(CacheError::Corrupt("sprite pixel order")),
        }
        sprites.push(Sprite {
            width: width as i32,
            height: height as i32,
            offset_x: offset_x.into(),
            offset_y: offset_y.into(),
            full_width,
            full_height,
            has_gaps: offset_x != 0 || offset_y != 0 || indices.contains(&0),
            pixels: Pixels::Indexed { indices, palette: palette.clone() },
        });
    }
    Ok(sprites)
}

impl Pixels {
    /// Turns palette indices into colours, keeping black apart from see-through.
    pub fn expand(&mut self) {
        if let Self::Indexed { indices, palette } = self {
            let colour = |&index: &u8| match palette.get(usize::from(index)) {
                Some(0) => 1,
                Some(0xff00ff) | None => 0,
                Some(&colour) => colour,
            };
            *self = Self::Rgb(indices.iter().map(colour).collect());
        }
    }
}
