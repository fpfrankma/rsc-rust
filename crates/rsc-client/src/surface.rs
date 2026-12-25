//! 2D drawing. Edge cases, such as clips that lose the last row and column, match the original.

use crate::{random::Random, sine_table};
use rsc_cache::sprite::{Pixels, Sprite};
use std::sync::LazyLock;

static SINE: LazyLock<[i32; 512]> = LazyLock::new(|| sine_table(0.02454369));

const CHARSET: &str =
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!\"\u{a3}$%^&*()-_=+[{]};:'@#~,<.>/?\\| ";

/// Offset of each character's 9-byte record in a font. Unknown characters use slot 74.
static GLYPHS: LazyLock<[usize; 256]> = LazyLock::new(|| {
    std::array::from_fn(|code| CHARSET.chars().position(|c| c as usize == code).unwrap_or(74) * 9)
});

fn glyph(c: char) -> usize {
    GLYPHS.get(c as usize).copied().unwrap_or(74 * 9)
}

fn font_byte(font: &[u8], at: usize) -> i32 {
    font.get(at).map_or(0, |&byte| i32::from(byte as i8))
}

pub fn rgb(red: i32, green: i32, blue: i32) -> i32 {
    (red << 16) + (green << 8) + blue
}

fn split(colour: i32) -> [i32; 3] {
    [colour >> 16 & 0xff, colour >> 8 & 0xff, colour & 0xff]
}

/// Blend used for solid shapes.
fn shade(colour: i32, under: i32, alpha: i32) -> i32 {
    let (top, bottom) = (split(colour), split(under));
    let [r, g, b] = std::array::from_fn(|i| (top[i] * alpha + bottom[i] * (256 - alpha)) >> 8);
    rgb(r, g, b)
}

/// Blend used for sprites. It rounds differently from [`shade`] and can set the unused top byte.
fn mix(colour: i32, under: i32, alpha: i32) -> i32 {
    let rest = 256 - alpha;
    let red_blue = ((colour & 0xff00ff) * alpha + (under & 0xff00ff) * rest) & 0xff00ff00_u32 as i32;
    let green = ((colour & 0xff00) * alpha + (under & 0xff00) * rest) & 0xff0000;
    (red_blue + green) >> 8
}

fn scale_channels(colour: i32, tint: i32) -> i32 {
    let (c, t) = (split(colour), split(tint));
    rgb((c[0] * t[0]) >> 8, (c[1] * t[1]) >> 8, (c[2] * t[2]) >> 8)
}

/// Recolours greys only.
fn tint_grey(colour: i32, tint: i32) -> i32 {
    let [r, g, b] = split(colour);
    if r == g && g == b { scale_channels(colour, tint) } else { colour }
}

/// Outer `None` is out of range, inner `None` is see-through.
#[inline]
fn texel(pixels: &Pixels, at: i32) -> Option<Option<i32>> {
    let at = at as usize;
    match pixels {
        Pixels::Empty => None,
        Pixels::Rgb(colours) => colours.get(at).map(|&colour| (colour != 0).then_some(colour)),
        Pixels::Indexed { indices, palette } => match *indices.get(at)? {
            0 => Some(None),
            index => palette.get(usize::from(index)).map(|&colour| Some(colour)),
        },
    }
}

/// A clipped, unscaled copy.
struct Blit {
    y: i32,
    width: i32,
    height: i32,
    src: i32,
    dst: i32,
    src_skip: i32,
    dst_skip: i32,
    step: usize,
}

impl Blit {
    fn run(
        &self,
        target: &mut [i32],
        source: impl Fn(i32) -> Option<Option<i32>>,
        blend: impl Fn(i32, i32) -> i32,
    ) -> Option<()> {
        let (mut src, mut dst) = (self.src, self.dst);
        for _ in (0..self.height).step_by(self.step) {
            for _ in 0..self.width {
                if let Some(colour) = source(src)? {
                    let pixel = target.get_mut(dst as usize)?;
                    *pixel = blend(colour, *pixel);
                }
                src += 1;
                dst += 1;
            }
            src += self.src_skip;
            dst += self.dst_skip;
        }
        Some(())
    }
}

/// A clipped, scaled copy. Source positions are 16.16 fixed point.
struct Scaled {
    width: i32,
    height: i32,
    src: [i32; 2],
    step: [i32; 2],
    dst: i32,
    dst_skip: i32,
    row_step: usize,
}

impl Scaled {
    /// Stops at the first pixel out of range, as the original did by catching the exception.
    fn run(&self, target: &mut [i32], sprite: &Sprite, blend: impl Fn(i32, i32) -> i32) -> Option<()> {
        if !matches!(sprite.pixels, Pixels::Rgb(_)) {
            return None;
        }
        let (mut dst, mut src_y) = (self.dst, self.src[1]);
        for _ in (0..self.height).step_by(self.row_step) {
            let row = (src_y >> 16) * sprite.width;
            let mut src_x = self.src[0];
            for _ in 0..self.width {
                if let Some(colour) = texel(&sprite.pixels, (src_x >> 16) + row)? {
                    let pixel = target.get_mut(dst as usize)?;
                    *pixel = blend(colour, *pixel);
                }
                dst += 1;
                src_x += self.step[0];
            }
            src_y += self.step[1];
            dst += self.dst_skip;
        }
        Some(())
    }
}

/// Left and right ends of each row of a rotated sprite, with their texture positions.
#[derive(Clone, Copy)]
struct Span {
    left: i32,
    right: i32,
    left_uv: [i32; 2],
    right_uv: [i32; 2],
}

#[derive(Clone, Copy)]
struct Bounds {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

pub struct Surface {
    pub width: i32,
    pub height: i32,
    pub pixels: Vec<i32>,
    pub sprites: Vec<Sprite>,
    pub fonts: Vec<Vec<u8>>,
    /// Draws every other row only.
    pub interlace: bool,
    /// Puts a shadow behind text.
    pub logged_in: bool,
    bounds: Bounds,
    /// For `@ran@` text.
    pub random: Random,
}

impl Surface {
    pub fn new(width: i32, height: i32, sprite_limit: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![0; (width * height) as usize],
            sprites: vec![Sprite::default(); sprite_limit],
            fonts: Vec::new(),
            interlace: false,
            logged_in: false,
            bounds: Bounds { left: 0, top: 0, right: width, bottom: height },
            random: Random::new(1),
        }
    }

    pub fn set_bounds(&mut self, left: i32, top: i32, right: i32, bottom: i32) {
        self.bounds = Bounds {
            left: left.max(0),
            top: top.max(0),
            right: right.min(self.width),
            bottom: bottom.min(self.height),
        };
    }

    pub fn reset_bounds(&mut self) {
        self.bounds = Bounds { left: 0, top: 0, right: self.width, bottom: self.height };
    }

    /// Puts sprites into consecutive slots starting at `first`.
    pub fn store(&mut self, first: usize, sprites: Vec<Sprite>) {
        for (slot, sprite) in self.sprites[first..].iter_mut().zip(sprites) {
            *slot = sprite;
        }
    }

    pub fn clear_sprites(&mut self) {
        for sprite in &mut self.sprites {
            (sprite.width, sprite.height, sprite.pixels) = (0, 0, Pixels::Empty);
        }
    }

    // Shapes

    pub fn black_screen(&mut self) {
        let step = if self.interlace { 2 } else { 1 };
        for row in self.pixels.chunks_exact_mut(self.width as usize).step_by(step) {
            row.fill(0);
        }
    }

    fn row(&mut self, x: i32, y: i32, width: i32) -> &mut [i32] {
        let start = (x + y * self.width).max(0) as usize;
        let end = (start + width.max(0) as usize).min(self.pixels.len());
        self.pixels.get_mut(start..end).unwrap_or_default()
    }

    /// First row, row count and row step once interlacing is applied.
    fn rows(&self, y: i32, height: i32) -> impl Iterator<Item = i32> + use<> {
        let (first, count, step) = match (self.interlace, y & 1) {
            (false, _) => (y, height, 1),
            (true, 0) => (y, height, 2),
            (true, _) => (y + 1, height - 1, 2),
        };
        (0..count).step_by(step).map(move |row| first + row)
    }

    fn clip_box(&self, x: i32, y: i32, width: i32, height: i32) -> (i32, i32, i32, i32) {
        let (left, top) = (x.max(self.bounds.left), y.max(self.bounds.top));
        let (right, bottom) = ((x + width).min(self.bounds.right), (y + height).min(self.bounds.bottom));
        (left, top, right - left, bottom - top)
    }

    pub fn draw_circle(&mut self, x: i32, y: i32, radius: i32, colour: i32, alpha: i32) {
        let mut top = (y - radius).max(0);
        let bottom = (y + radius).min(self.height - 1);
        if self.interlace && top & 1 != 0 {
            top += 1;
        }
        for row in (top..=bottom).step_by(if self.interlace { 2 } else { 1 }) {
            let dy = row - y;
            let half = f64::from(radius * radius - dy * dy).sqrt() as i32;
            let (left, right) = ((x - half).max(0), (x + half).min(self.width - 1));
            for pixel in self.row(left, row, right - left + 1) {
                *pixel = shade(colour, *pixel, alpha);
            }
        }
    }

    pub fn draw_box_alpha(&mut self, x: i32, y: i32, width: i32, height: i32, colour: i32, alpha: i32) {
        let (x, y, width, height) = self.clip_box(x, y, width, height);
        for row in self.rows(y, height) {
            for pixel in self.row(x, row, width) {
                *pixel = shade(colour, *pixel, alpha);
            }
        }
    }

    pub fn draw_box(&mut self, x: i32, y: i32, width: i32, height: i32, colour: i32) {
        let (x, y, width, height) = self.clip_box(x, y, width, height);
        for row in self.rows(y, height) {
            self.row(x, row, width).fill(colour);
        }
    }

    pub fn draw_gradient(&mut self, x: i32, y: i32, width: i32, height: i32, top: i32, bottom: i32) {
        let left = x.max(self.bounds.left);
        let width = (x + width).min(self.bounds.right) - left;
        let (mut y, mut height, mut step) = (y, height, 1);
        if self.interlace {
            step = 2;
            if y & 1 != 0 {
                y += 1;
                height -= 1;
            }
        }
        let (top, bottom) = (split(top), split(bottom));
        let mut target = y; // falls behind the row being shaded when interlaced rows are clipped
        for row in (0..height).step_by(step) {
            if row + y >= self.bounds.top && row + y < self.bounds.bottom {
                let [r, g, b] = std::array::from_fn(|i| (bottom[i] * row + top[i] * (height - row)) / height);
                self.row(left, target, width).fill(rgb(r, g, b));
                target += step as i32;
            } else {
                target += 1;
            }
        }
    }

    pub fn draw_box_edge(&mut self, x: i32, y: i32, width: i32, height: i32, colour: i32) {
        self.draw_line_horizontal(x, y, width, colour);
        self.draw_line_horizontal(x, y + height - 1, width, colour);
        self.draw_line_vertical(x, y, height, colour);
        self.draw_line_vertical(x + width - 1, y, height, colour);
    }

    pub fn draw_line_horizontal(&mut self, x: i32, y: i32, width: i32, colour: i32) {
        if y >= self.bounds.top && y < self.bounds.bottom {
            let left = x.max(self.bounds.left);
            let right = (x + width).min(self.bounds.right);
            self.row(left, y, right - left).fill(colour);
        }
    }

    pub fn draw_line_vertical(&mut self, x: i32, y: i32, height: i32, colour: i32) {
        if x < self.bounds.left || x >= self.bounds.right {
            return;
        }
        let top = y.max(self.bounds.top);
        let mut end = y + height;
        // The original compares against the right edge here, not the bottom one.
        if end > self.bounds.right {
            end = self.bounds.bottom;
        }
        for row in top..end.min(self.height) {
            self.pixels[(x + row * self.width) as usize] = colour;
        }
    }

    pub fn set_pixel(&mut self, x: i32, y: i32, colour: i32) {
        let b = self.bounds;
        if x >= b.left && y >= b.top && x < b.right && y < b.bottom {
            self.pixels[(x + y * self.width) as usize] = colour;
        }
    }

    pub fn fade_to_black(&mut self) {
        for pixel in &mut self.pixels {
            let c = *pixel & 0xffffff;
            *pixel = (c >> 1 & 0x7f7f7f) + (c >> 2 & 0x3f3f3f) + (c >> 3 & 0x1f1f1f) + (c >> 4 & 0xf0f0f);
        }
    }

    /// Averages each pixel with its neighbours, in place, column by column.
    pub fn blur(&mut self, range_x: i32, range_y: i32, x: i32, y: i32, width: i32, height: i32) {
        for column in x.max(0)..(x + width).min(self.width) {
            for row in y.max(0)..(y + height).min(self.height) {
                let (mut sum, mut count) = ([0; 3], 0);
                for xx in (column - range_x).max(0)..=(column + range_x).min(self.width - 1) {
                    for yy in (row - range_y).max(0)..=(row + range_y).min(self.height - 1) {
                        let parts = split(self.pixels[(xx + self.width * yy) as usize]);
                        for (total, part) in sum.iter_mut().zip(parts) {
                            *total += part;
                        }
                        count += 1;
                    }
                }
                if count > 0 {
                    let [r, g, b] = sum.map(|total| total / count);
                    self.pixels[(column + self.width * row) as usize] = rgb(r, g, b);
                }
            }
        }
    }

    // Sprites

    fn capture_with(&mut self, sprite: usize, width: i32, height: i32, pixels: Vec<i32>) {
        self.sprites[sprite] = Sprite {
            width,
            height,
            full_width: width,
            full_height: height,
            pixels: Pixels::Rgb(pixels),
            ..Sprite::default()
        };
    }

    fn pixel(&self, x: i32, y: i32) -> i32 {
        self.pixels.get((x + y * self.width) as usize).copied().unwrap_or(0)
    }

    /// Copies part of the screen into a sprite.
    pub fn capture(&mut self, sprite: usize, x: i32, y: i32, width: i32, height: i32) {
        let pixels = (y..y + height).flat_map(|row| (x..x + width).map(move |column| (column, row)));
        let pixels = pixels.map(|(column, row)| self.pixel(column, row)).collect();
        self.capture_with(sprite, width, height, pixels);
    }

    /// Same as [`Self::capture`] with rows and columns swapped, as the minimap needs.
    pub fn capture_columns(&mut self, sprite: usize, x: i32, y: i32, width: i32, height: i32) {
        let pixels = (x..x + width).flat_map(|column| (y..y + height).map(move |row| (column, row)));
        let pixels = pixels.map(|(column, row)| self.pixel(column, row)).collect();
        self.capture_with(sprite, width, height, pixels);
    }

    /// Decodes the run-length encoded sleep word.
    pub fn read_sleep_word(&mut self, sprite: usize, data: &[u8]) {
        const WIDTH: usize = 255;
        let mut pixels = Vec::with_capacity(WIDTH * 40);
        let mut runs = data.iter().map(|&run| usize::from(run));
        let mut colour = 0;
        while pixels.len() < WIDTH {
            let Some(run) = runs.next() else { return };
            pixels.resize(pixels.len() + run, colour);
            colour = 0xffffff - colour;
        }
        for row in 1..40 {
            while pixels.len() < (row + 1) * WIDTH {
                let Some(run) = runs.next() else { return };
                for _ in 0..run {
                    pixels.push(pixels[pixels.len() - WIDTH]);
                }
                if pixels.len() < (row + 1) * WIDTH {
                    pixels.push(0xffffff - pixels[pixels.len() - WIDTH]);
                }
            }
        }
        pixels.truncate(WIDTH * 40);
        self.capture_with(sprite, WIDTH as i32, 40, pixels);
    }

    /// Reduces a sprite to its 255 most common colours plus see-through.
    pub fn quantise(&mut self, sprite: usize) {
        let Pixels::Rgb(pixels) = &self.sprites[sprite].pixels else { return };
        let bucket = |c: i32| (((c & 0xf80000) >> 9) + ((c & 0xf800) >> 6) + ((c & 0xf8) >> 3)) as usize;
        let mut uses = vec![0; 32768];
        for &pixel in pixels {
            uses[bucket(pixel)] += 1;
        }
        let mut palette = [0; 256];
        palette[0] = 0xff00ff;
        let mut best = [0; 256];
        for (i, &count) in uses.iter().enumerate() {
            if count > best[255] && let Some(slot) = (1..256).find(|&slot| count > best[slot]) {
                palette[slot..].rotate_right(1);
                best[slot..].rotate_right(1);
                let i = i as i32;
                palette[slot] = ((i & 0x7c00) << 9) + ((i & 0x3e0) << 6) + ((i & 0x1f) << 3) + 0x40404;
                best[slot] = count;
            }
        }
        let mut nearest = vec![None; 32768];
        let mut indices = Vec::with_capacity(pixels.len());
        for &pixel in pixels {
            // The first pixel seen in a bucket decides for the whole bucket.
            let index = *nearest[bucket(pixel)].get_or_insert_with(|| {
                let c = split(pixel);
                let distance = |&i: &usize| {
                    let p = split(palette[i]);
                    (0..3).map(|k| (c[k] - p[k]) * (c[k] - p[k])).sum::<i32>()
                };
                (0..256).min_by_key(distance).unwrap_or(0) as u8
            });
            indices.push(index);
        }
        self.sprites[sprite].pixels = Pixels::Indexed { indices, palette: palette.into() };
    }

    fn clip(&self, mut x: i32, mut y: i32, width: i32, height: i32) -> Option<Blit> {
        let b = self.bounds;
        let mut blit = Blit {
            y,
            width,
            height,
            src: 0,
            dst: x + y * self.width,
            src_skip: 0,
            dst_skip: self.width - width,
            step: 1,
        };
        if y < b.top {
            let cut = b.top - y;
            blit.height -= cut;
            blit.src += cut * width;
            blit.dst += cut * self.width;
            y = b.top;
        }
        if y + blit.height >= b.bottom {
            blit.height -= y + blit.height - b.bottom + 1;
        }
        let mut narrow = |cut: i32| {
            blit.width -= cut;
            blit.src_skip += cut;
            blit.dst_skip += cut;
        };
        if x < b.left {
            let cut = b.left - x;
            narrow(cut);
            blit.src += cut;
            blit.dst += cut;
            x = b.left;
        }
        if x + blit.width >= b.right {
            let cut = x + blit.width - b.right + 1;
            blit.width -= cut;
            blit.src_skip += cut;
            blit.dst_skip += cut;
        }
        blit.y = y;
        (blit.width > 0 && blit.height > 0).then_some(blit)
    }

    fn blit_sprite(&mut self, x: i32, y: i32, id: usize, blend: impl Fn(i32, i32) -> i32) {
        let sprite = &self.sprites[id];
        let (dx, dy) = if sprite.has_gaps { (sprite.offset_x, sprite.offset_y) } else { (0, 0) };
        let Some(mut blit) = self.clip(x + dx, y + dy, sprite.width, sprite.height) else { return };
        if self.interlace {
            blit.step = 2;
            blit.dst_skip += self.width;
            blit.src_skip += sprite.width;
            if blit.y & 1 != 0 {
                blit.dst += self.width;
                blit.height -= 1;
            }
        }
        blit.run(&mut self.pixels, |at| texel(&sprite.pixels, at), blend);
    }

    pub fn draw_sprite(&mut self, x: i32, y: i32, id: usize) {
        self.blit_sprite(x, y, id, |colour, _| colour);
    }

    pub fn draw_sprite_alpha(&mut self, x: i32, y: i32, id: usize, alpha: i32) {
        self.blit_sprite(x, y, id, |colour, under| mix(colour, under, alpha));
    }

    fn scale(&self, sprite: &Sprite, mut x: i32, mut y: i32, mut width: i32, mut height: i32) -> Option<Scaled> {
        if width == 0 || height == 0 {
            return None;
        }
        let mut src = [0, 0];
        let mut step = [(sprite.width << 16) / width, (sprite.height << 16) / height];
        if sprite.has_gaps {
            let (full_width, full_height) = (sprite.full_width, sprite.full_height);
            if full_width == 0 || full_height == 0 {
                return None;
            }
            step = [(full_width << 16) / width, (full_height << 16) / height];
            let (offset_x, offset_y) = (sprite.offset_x * width, sprite.offset_y * height);
            x += (offset_x + full_width - 1) / full_width;
            y += (offset_y + full_height - 1) / full_height;
            if offset_x % full_width != 0 {
                src[0] = ((full_width - offset_x % full_width) << 16) / width;
            }
            if offset_y % full_height != 0 {
                src[1] = ((full_height - offset_y % full_height) << 16) / height;
            }
            width = width * (sprite.width - (src[0] >> 16)) / full_width;
            height = height * (sprite.height - (src[1] >> 16)) / full_height;
        }
        let b = self.bounds;
        let mut dst = x + y * self.width;
        let mut dst_skip = self.width - width;
        // Clipping resets the position to 0 rather than to the bound, as the original does.
        if y < b.top {
            let cut = b.top - y;
            height -= cut;
            y = 0;
            dst += cut * self.width;
            src[1] += step[1] * cut;
        }
        if y + height >= b.bottom {
            height -= y + height - b.bottom + 1;
        }
        if x < b.left {
            let cut = b.left - x;
            width -= cut;
            x = 0;
            dst += cut;
            src[0] += step[0] * cut;
            dst_skip += cut;
        }
        if x + width >= b.right {
            let cut = x + width - b.right + 1;
            width -= cut;
            dst_skip += cut;
        }
        let mut row_step = 1;
        if self.interlace {
            row_step = 2;
            dst_skip += self.width;
            step[1] += step[1];
            if y & 1 != 0 {
                dst += self.width;
                height -= 1;
            }
        }
        Some(Scaled { width, height, src, step, dst, dst_skip, row_step })
    }

    fn scale_sprite(&mut self, at: [i32; 4], id: usize, blend: impl Fn(i32, i32) -> i32) {
        let sprite = &self.sprites[id];
        if let Some(scaled) = self.scale(sprite, at[0], at[1], at[2], at[3]) {
            scaled.run(&mut self.pixels, sprite, blend);
        }
    }

    pub fn draw_sprite_scaled(&mut self, x: i32, y: i32, width: i32, height: i32, id: usize) {
        self.scale_sprite([x, y, width, height], id, |colour, _| colour);
    }

    pub fn draw_sprite_scaled_alpha(&mut self, x: i32, y: i32, width: i32, height: i32, id: usize, alpha: i32) {
        self.scale_sprite([x, y, width, height], id, |colour, under| mix(colour, under, alpha));
    }

    pub fn draw_sprite_scaled_tinted(&mut self, x: i32, y: i32, width: i32, height: i32, id: usize, tint: i32) {
        self.scale_sprite([x, y, width, height], id, |colour, _| tint_grey(colour, tint));
    }

    /// Draws a character layer: greys take `tint`, skin tones take `skin`, and `skew` leans the top sideways.
    #[expect(clippy::too_many_arguments)]
    pub fn draw_sprite_skewed(
        &mut self, mut x: i32, mut y: i32, mut width: i32, mut height: i32, id: usize, tint: i32, skin: i32,
        skew: i32, flip: bool,
    ) {
        let white = |colour| if colour == 0 { 0xffffff } else { colour };
        let (tint, skin) = (white(tint), white(skin));
        let sprite = &self.sprites[id];
        if width == 0 || height == 0 {
            return;
        }
        let mut src = [0, 0];
        let mut lean = skew << 16;
        let mut step = [(sprite.width << 16) / width, (sprite.height << 16) / height];
        let lean_step = -(skew << 16) / height;
        if sprite.has_gaps {
            let (full_width, full_height) = (sprite.full_width, sprite.full_height);
            if full_width == 0 || full_height == 0 {
                return;
            }
            step = [(full_width << 16) / width, (full_height << 16) / height];
            if step[0] == 0 || step[1] == 0 {
                return;
            }
            let offset_x = if flip { full_width - sprite.width - sprite.offset_x } else { sprite.offset_x };
            let (offset_x, offset_y) = (offset_x * width, sprite.offset_y * height);
            x += (offset_x + full_width - 1) / full_width;
            let down = (offset_y + full_height - 1) / full_height;
            y += down;
            lean += down * lean_step;
            if offset_x % full_width != 0 {
                src[0] = ((full_width - offset_x % full_width) << 16) / width;
            }
            if offset_y % full_height != 0 {
                src[1] = ((full_height - offset_y % full_height) << 16) / height;
            }
            width = ((sprite.width << 16) - src[0] + step[0] - 1) / step[0];
            height = ((sprite.height << 16) - src[1] + step[1] - 1) / step[1];
        }
        let b = self.bounds;
        let mut dst = y * self.width;
        lean += x << 16;
        if y < b.top {
            let cut = b.top - y;
            height -= cut;
            y = b.top;
            dst += cut * self.width;
            src[1] += step[1] * cut;
            lean += lean_step * cut;
        }
        if y + height >= b.bottom {
            height -= y + height - b.bottom + 1;
        }
        let mut skip_row = self.interlace && (dst / self.width) & 1 != 0;
        if flip {
            src[0] = (sprite.width << 16) - src[0] - 1;
            step[0] = -step[0];
        }
        let recolour = |colour: i32| {
            let [r, g, b] = split(colour);
            if r == g && g == b {
                scale_channels(colour, tint)
            } else if skin != 0xffffff && r == 255 && g == b {
                scale_channels(colour, skin)
            } else {
                colour
            }
        };
        let mut src_y = src[1];
        for _ in 0..height {
            let row = (src_y >> 16) * sprite.width;
            let (mut left, mut span, mut src_x) = (lean >> 16, width, src[0]);
            if left < b.left {
                let cut = b.left - left;
                span -= cut;
                left = b.left;
                src_x += step[0] * cut;
            }
            span = span.min(b.right - left);
            if !skip_row {
                for column in left..left + span {
                    match texel(&sprite.pixels, (src_x >> 16) + row) {
                        None => return,
                        Some(None) => {}
                        Some(Some(colour)) => match self.pixels.get_mut((column + dst) as usize) {
                            None => return,
                            Some(pixel) => *pixel = recolour(colour),
                        },
                    }
                    src_x += step[0];
                }
            }
            skip_row = self.interlace && !skip_row;
            src_y += step[1];
            dst += self.width;
            lean += lean_step;
        }
    }

    /// Draws a sprite rotated about its centre. `scale` is 128 for actual size.
    pub fn draw_sprite_rotated(&mut self, x: i32, y: i32, id: usize, rotation: i32, scale: i32) {
        let sprite = &self.sprites[id];
        let Pixels::Rgb(texels) = &sprite.pixels else { return };
        let b = self.bounds;
        let (mut left, mut top) = (-sprite.full_width / 2, -sprite.full_height / 2);
        if sprite.has_gaps {
            left += sprite.offset_x;
            top += sprite.offset_y;
        }
        let (right, bottom) = (left + sprite.width, top + sprite.height);
        let rotation = (rotation & 0xff) as usize;
        let (sin, cos) = (SINE[rotation] * scale, SINE[rotation + 256] * scale);
        let turn = |cx: i32, cy: i32| [x + ((cy * sin + cx * cos) >> 22), y + ((cy * cos - cx * sin) >> 22)];
        let corners = [turn(left, top), turn(right, top), turn(right, bottom), turn(left, bottom)];
        let (u, v) = (sprite.width - 1, sprite.height - 1);
        let uvs = [[0, 0], [u, 0], [u, v], [0, v]];

        // Any corner above the first one stops the test for being below it, but not for the next corner.
        let (mut first, mut last) = (corners[0][1], corners[0][1]);
        for corner in &corners[1..] {
            first = first.min(corner[1]);
            last = last.max(corner[1]);
        }
        let (first, last) = (first.max(b.top), last.min(b.bottom));
        let empty = Span { left: 99_999_999, right: -99_999_999, left_uv: [0; 2], right_uv: [0; 2] };
        let mut spans = vec![empty; self.height as usize + 1];

        // Slopes carry over from the previous edge when an edge is level.
        let (mut slope_x, mut slope_uv) = (0, [0, 0]);
        // Each edge: its two corners, and which texture axis changes along it.
        for (edge, (from, to, axis)) in [(0, 3, 1), (0, 1, 0), (1, 2, 1), (2, 3, 0)].into_iter().enumerate() {
            let ([x0, y0], [x1, y1]) = (corners[from], corners[to]);
            if y1 != y0 {
                slope_x = ((x1 - x0) << 8) / (y1 - y0);
                slope_uv[axis] = ((uvs[to][axis] - uvs[from][axis]) << 8) / (y1 - y0);
            }
            let (start, mut row, end) = if y0 > y1 { (to, y1, y0) } else { (from, y0, y1) };
            let mut edge_x = corners[start][0] << 8;
            let mut uv = uvs[start].map(|value| value << 8);
            if row < 0 {
                edge_x -= slope_x * row;
                uv[axis] -= slope_uv[axis] * row;
                row = 0;
            }
            for span in spans.iter_mut().take((end.min(self.height - 1) + 1).max(0) as usize).skip(row as usize) {
                if edge == 0 || edge_x < span.left {
                    (span.left, span.left_uv) = (edge_x, uv);
                }
                if edge == 0 || edge_x > span.right {
                    (span.right, span.right_uv) = (edge_x, uv);
                }
                edge_x += slope_x;
                uv[axis] += slope_uv[axis];
            }
        }

        for row in first..last {
            let span = spans[row as usize];
            let (mut left, mut right) = (span.left >> 8, span.right >> 8);
            if right - left <= 0 {
                continue;
            }
            let mut uv = span.left_uv.map(|value| value << 9);
            let step: [i32; 2] = std::array::from_fn(|i| ((span.right_uv[i] << 9) - uv[i]) / (right - left));
            if left < b.left {
                uv = std::array::from_fn(|i| uv[i] + (b.left - left) * step[i]);
                left = b.left;
            }
            right = right.min(b.right);
            if self.interlace && row & 1 != 0 {
                continue;
            }
            for column in left..right {
                let at = (uv[0] >> 17) + (uv[1] >> 17) * sprite.width;
                if let Some(&colour) = texels.get(at as usize) && (colour != 0 || !sprite.has_gaps) {
                    self.pixels[(column + row * self.width) as usize] = colour;
                }
                uv = std::array::from_fn(|i| uv[i] + step[i]);
            }
        }
    }

    // Text

    fn draw_glyph(&mut self, font: usize, glyph: usize, x: i32, y: i32, colour: i32) {
        let data = &self.fonts[font];
        let byte = |i: usize| font_byte(data, glyph + i);
        let start = byte(0) * 16384 + byte(1) * 128 + byte(2);
        let Some(blit) = self.clip(x + byte(5), y - byte(6), byte(3), byte(4)) else { return };
        let ink = |at: i32| data.get((start + at) as usize).map(|&bit| (bit != 0).then_some(colour));
        blit.run(&mut self.pixels, ink, |colour, _| colour);
    }

    /// Text may hold `@red@` style colour codes and `~123~` codes that jump to an x position.
    pub fn draw_string(&mut self, text: &str, x: i32, y: i32, font: usize, colour: i32) {
        let text: Vec<char> = text.chars().collect();
        self.draw_chars(&text, x, y, font, colour);
    }

    fn draw_chars(&mut self, text: &[char], mut x: i32, y: i32, font: usize, mut colour: i32) {
        let mut at = 0;
        while at < text.len() {
            if let Some((mark, code)) = control_code(text, at) {
                if mark == '~' {
                    if code.iter().all(char::is_ascii_digit) {
                        x = code.iter().fold(0, |total, &digit| total * 10 + digit as i32 - '0' as i32);
                    }
                } else if code.iter().collect::<String>().eq_ignore_ascii_case("ran") {
                    colour = self.random.below(16_777_215);
                } else {
                    colour = named_colour(code).unwrap_or(colour);
                }
                at += 5;
                continue;
            }
            let glyph = glyph(text[at]);
            if self.logged_in && colour != 0 {
                self.draw_glyph(font, glyph, x + 1, y, 0);
                self.draw_glyph(font, glyph, x, y + 1, 0);
            }
            self.draw_glyph(font, glyph, x, y, colour);
            x += font_byte(&self.fonts[font], glyph + 7);
            at += 1;
        }
    }

    pub fn draw_string_right(&mut self, text: &str, x: i32, y: i32, font: usize, colour: i32) {
        self.draw_string(text, x - self.text_width(text, font), y, font, colour);
    }

    pub fn draw_string_centre(&mut self, text: &str, x: i32, y: i32, font: usize, colour: i32) {
        let text: Vec<char> = text.chars().collect();
        self.draw_chars_centre(&text, x, y, font, colour);
    }

    fn draw_chars_centre(&mut self, text: &[char], x: i32, y: i32, font: usize, colour: i32) {
        self.draw_chars(text, x - self.chars_width(text, font) / 2, y, font, colour);
    }

    /// Centred text wrapped at `max` pixels. `%` forces a new line.
    pub fn draw_paragraph(&mut self, text: &str, x: i32, mut y: i32, font: usize, colour: i32, max: i32) {
        let text: Vec<char> = text.chars().collect();
        let (mut width, mut start, mut end, mut at) = (0, 0, 0, 0);
        while at < text.len() {
            if control_code(&text, at).is_some() {
                at += 4;
            } else {
                width += font_byte(&self.fonts[font], glyph(text[at]) + 7);
            }
            if text[at] == ' ' {
                end = at;
            }
            if text[at] == '%' {
                end = at;
                width = 1000;
            }
            if width > max {
                if end <= start {
                    end = at;
                }
                self.draw_chars_centre(&text[start..end], x, y, font, colour);
                // The first character of the new line is not counted towards its width.
                width = 0;
                at = end + 1;
                start = at;
                y += self.text_height(font);
            }
            at += 1;
        }
        if width > 0 {
            self.draw_chars_centre(&text[start..], x, y, font, colour);
        }
    }

    pub fn text_height(&self, font: usize) -> i32 {
        match font {
            0 => 12,
            1 | 2 => 14,
            3 | 4 => 15,
            5 => 19,
            6 => 24,
            7 => 29,
            _ => font_byte(&self.fonts[font], 8) - 1,
        }
    }

    pub fn text_width(&self, text: &str, font: usize) -> i32 {
        let text: Vec<char> = text.chars().collect();
        self.chars_width(&text, font)
    }

    fn chars_width(&self, text: &[char], font: usize) -> i32 {
        let (mut total, mut at) = (0, 0);
        while at < text.len() {
            if control_code(text, at).is_some() {
                at += 5;
            } else {
                total += font_byte(&self.fonts[font], glyph(text[at]) + 7);
                at += 1;
            }
        }
        total
    }
}

/// Recognises a five-character `@xxx@` or `~xxx~` code.
fn control_code(text: &[char], at: usize) -> Option<(char, &[char])> {
    let mark = text[at];
    (matches!(mark, '@' | '~') && text.get(at + 4) == Some(&mark)).then(|| (mark, &text[at + 1..at + 4]))
}

fn named_colour(code: &[char]) -> Option<i32> {
    let code: String = code.iter().collect::<String>().to_ascii_lowercase();
    Some(match code.as_str() {
        "red" => 0xff0000,
        "lre" | "ora" => 0xff9040,
        "yel" => 0xffff00,
        "gre" => 0x00ff00,
        "blu" => 0x0000ff,
        "cya" => 0x00ffff,
        "mag" => 0xff00ff,
        "whi" => 0xffffff,
        "bla" => 0,
        "dre" => 0xc00000,
        "or1" => 0xffb000,
        "or2" => 0xff7000,
        "or3" => 0xff3000,
        "gr1" => 0xc0ff00,
        "gr2" => 0x80ff00,
        "gr3" => 0x40ff00,
        _ => return None,
    })
}
