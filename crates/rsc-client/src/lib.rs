//! RuneScape Classic client, revision 204.

pub mod assets;
pub mod filter;
pub mod game;
pub mod model;
pub mod net;
mod order;
pub mod panel;
pub mod pool;
pub mod random;
pub mod raster;
pub mod scene;
pub mod surface;
pub mod world;

/// Sine in the first half, cosine in the second, as 1.15 fixed point.
pub(crate) fn sine_table<const N: usize>(step: f64) -> [i32; N] {
    let half = N / 2;
    std::array::from_fn(|i| {
        let angle = (i % half) as f64 * step;
        ((if i < half { angle.sin() } else { angle.cos() }) * 32768.0) as i32
    })
}
