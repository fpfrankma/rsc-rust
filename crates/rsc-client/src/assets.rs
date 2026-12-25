//! Prepares textures and models from the cache.

use crate::{model::Model, raster::Texture, surface::Surface};
use rsc_cache::{CacheError, Result, archive::Archive, defs::Definitions, model::ModelData, sprite::{self, Pixels}};

/// Models the game swaps in for animation, which no definition mentions.
const ANIMATED: [&str; 20] = [
    "torcha2", "torcha3", "torcha4", "skulltorcha2", "skulltorcha3", "skulltorcha4", "firea2", "firea3", "fireplacea2",
    "fireplacea3", "firespell2", "firespell3", "lightning2", "lightning3", "clawspell2", "clawspell3", "clawspell4",
    "clawspell5", "spellcharge2", "spellcharge3",
];

/// Builds every texture by drawing it on `surface`, which must be at least 128 pixels each way.
/// `scratch` is the first of two sprite slots to use.
pub fn textures(archive: &Archive, defs: &Definitions, surface: &mut Surface, scratch: usize) -> Result<Vec<Texture>> {
    let index = archive.load("index.dat")?;
    let mut textures = Vec::with_capacity(defs.textures.len());
    for texture in &defs.textures {
        surface.store(scratch, sprite::parse(&archive.load(&format!("{}.dat", texture.name))?, &index, 1)?);
        surface.draw_box(0, 0, 128, 128, 0xff00ff);
        surface.draw_sprite(0, 0, scratch);
        let size = surface.sprites[scratch].full_width;
        if !texture.subtype.is_empty() {
            surface.store(scratch, sprite::parse(&archive.load(&format!("{}.dat", texture.subtype))?, &index, 1)?);
            surface.draw_sprite(0, 0, scratch);
        }
        surface.capture(scratch + 1, 0, 0, size, size);
        if let Pixels::Rgb(pixels) = &mut surface.sprites[scratch + 1].pixels {
            for pixel in pixels.iter_mut().filter(|pixel| **pixel == 0xff00) {
                *pixel = 0xff00ff;
            }
        }
        surface.quantise(scratch + 1);
        let Pixels::Indexed { indices, palette } = &surface.sprites[scratch + 1].pixels else {
            return Err(CacheError::Corrupt("texture"));
        };
        if size != 64 && size != 128 {
            return Err(CacheError::Corrupt("texture size"));
        }
        textures.push(Texture::new(indices, palette, size == 128));
    }
    Ok(textures)
}

/// Loads every model that a definition or animation uses. Missing ones come out empty.
pub fn models(archive: &Archive, defs: &mut Definitions) -> Result<Vec<Model>> {
    for name in ANIMATED {
        defs.model_index(name);
    }
    defs.models.iter().map(|name| {
        let data = match archive.load(&format!("{name}.ob3")) {
            Err(CacheError::Missing(_)) => ModelData { vertices: Vec::new(), faces: Vec::new() },
            data => ModelData::parse(&data?)?,
        };
        let mut model = Model::from_data(&data);
        model.transparent = name == "giantcrystal";
        Ok(model)
    }).collect()
}
