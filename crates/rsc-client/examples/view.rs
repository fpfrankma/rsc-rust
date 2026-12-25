//! Draws a place on the map to a PPM picture: `view <x> <y> <floor> <yaw> <out.ppm>`, in map tiles.

use rsc_cache::{archive::Archive, defs::Definitions, landscape::Landscape};
use rsc_client::{assets, random::Random, scene::Scene, surface::Surface, world::World};
use std::{error::Error, fs, sync::Arc};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [x, y, floor, yaw, out] = &args[..] else { return Err("usage: view <x> <y> <floor> <yaw> <out.ppm>".into()) };
    let (x, y, floor, yaw): (i32, i32, i32, i32) = (x.parse()?, y.parse()?, floor.parse()?, yaw.parse()?);
    let open = |name: &str| -> Result<Archive, Box<dyn Error>> {
        Ok(Archive::from_file(&fs::read(format!("reference/mudclient204/data204/{name}"))?)?)
    };
    let mut defs = Definitions::load(&open("config85.jag")?, true)?;
    let mut surface = Surface::new(512, 346, 100);
    let mut scene = Scene::new();
    scene.set_bounds([256, 167], [256, 167], 512, 9);
    scene.textures = assets::textures(&open("textures17.jag")?, &defs, &mut surface, 0)?;
    let mut models = assets::models(&open("models36.jag")?, &mut defs)?;
    let landscape = Landscape {
        land: open("land63.jag")?,
        maps: open("maps63.jag")?,
        member_land: Some(open("land63.mem")?),
        member_maps: Some(open("maps63.mem")?),
    };
    let mut world = World::new(landscape, Arc::new(defs), 10);
    // The map starts at section 48, 37.
    let (map_x, map_y) = (x + 48 * 48, y + 37 * 48);
    world.load(map_x, map_y, floor, &mut scene, &mut surface, &mut Random::new(1))?;
    world.add_scenery(&mut scene, &mut models);
    let local = |at: i32| (at - ((at + 24) / 48 * 48 - 48)) * 128 + 64;
    let (at_x, at_y) = (local(map_x), local(map_y));
    (scene.clip_far, scene.clip_far_sprites, scene.fog_falloff, scene.fog_distance) = (2400, 2400, 1, 2300);
    scene.set_camera([at_x, -world.elevation(at_x, at_y), at_y], 912, yaw, 0, 1500);
    surface.black_screen();
    scene.render(&mut surface, &mut |_, _| {});
    let mut picture = format!("P6 {} {} 255\n", surface.width, surface.height).into_bytes();
    picture.extend(surface.pixels.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]));
    fs::write(out, picture)?;
    Ok(())
}
