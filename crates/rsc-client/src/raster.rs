//! Fills rows of pixels with textures and shaded colours.

/// A square texture, 64 or 128 across, stored at four brightness levels one after another.
pub struct Texture {
    pixels: Vec<i32>,
    pub wide: bool,
    /// Some pixels are 0, which means see-through.
    pub has_gaps: bool,
}

impl Texture {
    pub fn new(indices: &[u8], palette: &[i32], wide: bool) -> Self {
        let size = if wide { 128 * 128 } else { 64 * 64 };
        let mut pixels = vec![0; size * 4];
        let mut has_gaps = false;
        for (pixel, &index) in pixels[..size].iter_mut().zip(indices) {
            *pixel = match palette[usize::from(index)] & 0xf8f8ff {
                0 => 1,
                0xf800ff => {
                    has_gaps = true;
                    0
                }
                colour => colour,
            };
        }
        let mut texture = Self { pixels, wide, has_gaps };
        texture.darken();
        texture
    }

    fn darken(&mut self) {
        let size = self.pixels.len() / 4;
        for i in 0..size {
            let colour = self.pixels[i];
            self.pixels[size + i] = (colour - (colour >> 3)) & 0xf8f8ff;
            self.pixels[size * 2 + i] = (colour - (colour >> 2)) & 0xf8f8ff;
            self.pixels[size * 3 + i] = (colour - (colour >> 2) - (colour >> 3)) & 0xf8f8ff;
        }
    }

    /// Moves a small texture down one row, for running water.
    pub fn scroll(&mut self) {
        if !self.wide {
            self.pixels[..64 * 64].rotate_right(64);
            self.darken();
        }
    }

    pub fn pixels(&self) -> &[i32] {
        &self.pixels
    }

    pub fn first_pixel(&self) -> i32 {
        self.pixels[0]
    }
}

/// One row of a textured face. Texture positions are stored before the perspective divide.
pub struct Span {
    pub at: usize,
    pub len: i32,
    pub position: [i32; 3],
    /// Change in `position` every 16 pixels.
    pub step: [i32; 3],
    pub shade: i32,
    /// Change in `shade` every 4 pixels.
    pub shade_step: i32,
}

/// Half the brightness of the pixel to the right, which is what the original blends with.
fn half_next(raster: &[i32], at: usize) -> i32 {
    raster.get(at + 1).map_or(0, |pixel| pixel >> 1 & 0x7f7f7f)
}

pub fn fill_textured(raster: &mut [i32], texture: &Texture, span: &Span, translucent: bool) {
    let solid = |raster: &mut [i32], at: usize, texel: i32| raster[at] = texel;
    let blend = |raster: &mut [i32], at: usize, texel: i32| raster[at] = texel + half_next(raster, at);
    let gaps = |raster: &mut [i32], at: usize, texel: i32| {
        if texel != 0 {
            raster[at] = texel;
        }
    };
    match (texture.wide, translucent, texture.has_gaps) {
        (true, true, _) => fill_with::<7>(raster, texture, span, true, blend),
        (true, false, false) => fill_with::<7>(raster, texture, span, true, solid),
        (true, false, true) => fill_with::<7>(raster, texture, span, false, gaps),
        (false, true, _) => fill_with::<6>(raster, texture, span, false, blend),
        (false, false, false) => fill_with::<6>(raster, texture, span, false, solid),
        (false, false, true) => fill_with::<6>(raster, texture, span, false, gaps),
    }
}

/// `BITS` is the base-2 log of the texture size. With `zero_first`, a first block that ends at zero
/// depth aims for the texture's corner instead of staying put.
#[inline(always)]
fn fill_with<const BITS: u32>(
    raster: &mut [i32], texture: &Texture, span: &Span, zero_first: bool, put: impl Fn(&mut [i32], usize, i32),
) {
    let size = 1 << BITS;
    let inside = (size << BITS) - 1;
    let row = inside & !(size - 1);
    let bank = 3 << (3 * BITS);
    let divide = |[u, v, w]: [i32; 3], otherwise: [i32; 2]| {
        let [u, v] = if w == 0 { otherwise } else { [u.wrapping_div(w) << BITS, v.wrapping_div(w) << BITS] };
        [u.clamp(0, row), v]
    };
    let mut position = span.position;
    let mut next = divide(position, [0; 2]);
    let (mut shade, mut darker) = (span.shade, 0);
    for start in (0..span.len).step_by(16) {
        for (part, step) in position.iter_mut().zip(span.step) {
            *part += step;
        }
        let [mut u, mut v] = next;
        next = divide(position, if start == 0 && zero_first { [0; 2] } else { next });
        let (du, dv) = ((next[0] - u) >> 4, (next[1] - v) >> 4);
        for i in start..span.len.min(start + 16) {
            if i & 3 == 0 {
                u = (u & inside) + (shade & bank);
                darker = (shade >> (3 * BITS + 2)) as u32;
                shade += span.shade_step;
            }
            let texel = texture.pixels[((v & row) + (u >> BITS)) as usize];
            put(raster, span.at + i as usize, (texel as u32).wrapping_shr(darker) as i32);
            u += du;
            v += dv;
        }
    }
}

/// 256 shades of a colour, brightest first.
pub fn ramp(fill: i32) -> [i32; 256] {
    let colour = -1 - fill;
    let channels = [colour >> 10, colour >> 5, colour].map(|channel| (channel & 0x1f) * 8);
    std::array::from_fn(|i| {
        let level = 255 - i as i32;
        let [r, g, b] = channels.map(|channel| channel * level * level / 0x10000);
        (r << 16) + (g << 8) + b
    })
}

/// Colours change every `band` pixels.
pub fn fill_shaded(row: &mut [i32], ramp: &[i32; 256], mut shade: i32, step: i32, band: usize) {
    for pixels in row.chunks_mut(band) {
        pixels.fill(ramp[(shade >> 8 & 0xff) as usize]);
        shade += step * band as i32;
    }
}

pub fn fill_shaded_translucent(raster: &mut [i32], at: usize, len: usize, ramp: &[i32; 256], mut shade: i32, step: i32) {
    let mut colour = 0;
    let tail = len - len % 16;
    for i in 0..len {
        if i % 4 == 0 {
            colour = ramp[(shade >> 8 & 0xff) as usize];
            // The original steps twice as far here in the last few pixels.
            shade += if i > tail { step * 8 } else { step * 4 };
        }
        raster[at + i] = colour + half_next(raster, at + i);
    }
}
