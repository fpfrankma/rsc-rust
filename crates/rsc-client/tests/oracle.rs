//! Replays `oracle/RenderOracle.java`'s random calls. Run `oracle/run.sh` to create the dumps.

use rsc_cache::archive::{Archive, name_hash};
use rsc_cache::{defs::Definitions, landscape::Landscape, model::ModelData, sprite::{self, Pixels}};
use rsc_client::{assets, filter::Filter, model::{Camera, Frustum, Model, Options}, random, raster::{Span, fill_textured}, scene::Scene, surface::Surface, world::World};
use std::{collections::HashSet, fmt::Write, fs, path::PathBuf, sync::Arc};

const W: i32 = 200;
const H: i32 = 150;
const CAPTURES: usize = 200;
const MEDIA: [(&str, usize); 15] = [
    ("inv1", 1), ("inv2", 6), ("bubble", 1), ("runescape", 1), ("splat", 3), ("icon", 8), ("hbar", 1), ("hbar2", 1),
    ("compass", 1), ("buttons", 2), ("scrollbar", 2), ("corners", 4), ("arrows", 2), ("projectile", 7), ("objects1", 30),
];
const FONTS: [&str; 8] = ["h11p", "h12b", "h12p", "h13b", "h14b", "h16b", "h20b", "h24b"];
const WORDS: [&str; 17] = [
    "Hello", " ", "@red@", "@Yel@", "~050~", "Attack (level-3)", "%", "@", "\u{a3}5", "~", "wait...", "@zzz@",
    "Welcome to RuneScape Classic", "\\|?", "~9x9~", " to the ", "@bla@",
];

fn read(path: &str) -> Vec<u8> {
    let full = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").join(path);
    fs::read(full).unwrap_or_else(|e| panic!("{path}: {e}. Run oracle/run.sh first"))
}

fn dump(name: &str) -> String {
    String::from_utf8(read(&format!("target/oracle/{name}.txt"))).unwrap()
}

fn cache(name: &str) -> Archive {
    Archive::from_file(&read(&format!("reference/mudclient204/data204/{name}"))).unwrap()
}

struct Hash(u64);

impl Hash {
    fn of(values: impl IntoIterator<Item = i32>) -> u64 {
        let mut hash = Self(0xcbf29ce484222325);
        hash.add(values);
        hash.0
    }

    fn add(&mut self, values: impl IntoIterator<Item = i32>) {
        for value in values {
            self.0 = (self.0 ^ u64::from(value as u32)).wrapping_mul(0x100000001b3);
        }
    }
}

struct Random(u64);

impl Random {
    fn r(&mut self, lo: i32, hi: i32) -> i32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        lo + ((self.0 >> 33) % (hi - lo) as u64) as i32
    }
    fn flag(&mut self) -> bool { self.r(0, 2) == 0 }
    fn x(&mut self) -> i32 { self.r(-40, W + 20) }
    fn y(&mut self) -> i32 { self.r(-40, H + 20) }
    fn size(&mut self) -> i32 { self.r(0, 90) }
    fn colour(&mut self) -> i32 { self.r(0, 0x1000000) }
    fn alpha(&mut self) -> i32 { self.r(0, 257) }
    fn font(&mut self) -> usize { self.r(0, 8) as usize }
    fn capture(&mut self) -> usize { CAPTURES + self.r(0, 8) as usize }
    fn text(&mut self) -> String { (0..self.r(1, 9)).map(|_| WORDS[self.r(0, 17) as usize]).collect() }
    fn point(&mut self, lo: i32, hi: i32) -> [i32; 3] { [self.r(lo, hi), self.r(lo, hi), self.r(lo, hi)] }
}

fn compare(name: &str, ours: &str) {
    let theirs = dump(name);
    for (line, (a, b)) in ours.lines().zip(theirs.lines()).enumerate() {
        assert_eq!(a, b, "{name} line {}", line + 1);
    }
    assert_eq!(ours.lines().count(), theirs.lines().count(), "{name} length");
    println!("{name}: {} results identical", ours.lines().count());
}

#[test]
fn sprites_match() {
    let defs = Definitions::load(&cache("config85.jag"), true).unwrap();
    let mut out = String::new();
    let mut show = |archive: &Archive, index: &[u8], name: &str, frames: usize| {
        let Ok(data) = archive.load(&format!("{name}.dat")) else {
            return writeln!(out, "{name} missing").unwrap();
        };
        for (i, s) in sprite::parse(&data, index, frames).unwrap().iter().enumerate() {
            let Pixels::Indexed { indices, palette } = &s.pixels else { panic!("{name} has no palette") };
            let pixels = Hash::of(indices.iter().map(|&p| p.into()));
            let palette = Hash::of(palette.iter().copied());
            writeln!(out, "{name} {i} {} {} {} {} {} {} {} {pixels:x} {palette:x}", s.width, s.height, s.offset_x,
                s.offset_y, s.full_width, s.full_height, s.has_gaps).unwrap();
        }
    };
    let media = cache("media58.jag");
    let index = media.load("index.dat").unwrap();
    for (name, frames) in &MEDIA[..14] {
        show(&media, &index, name, *frames);
    }
    for (sheet, first) in (0..defs.item_sprites).step_by(30).enumerate() {
        show(&media, &index, &format!("objects{}", sheet + 1), (defs.item_sprites - first).min(30) as usize);
    }
    let textures = cache("textures17.jag");
    let index = textures.load("index.dat").unwrap();
    for name in defs.textures.iter().flat_map(|t| [&t.name, &t.subtype]).filter(|name| !name.is_empty()) {
        show(&textures, &index, name, 1);
    }
    for file in ["entity24.jag", "entity24.mem"] {
        let entity = cache(file);
        let index = entity.load("index.dat").unwrap();
        for animation in &defs.animations {
            show(&entity, &index, &animation.name, 15);
            if animation.has_a == 1 {
                show(&entity, &index, &format!("{}a", animation.name), 3);
            }
            if animation.has_f == 1 {
                show(&entity, &index, &format!("{}f", animation.name), 9);
            }
        }
    }
    compare("sprites", &out);
}

fn draw(s: &mut Surface, r: &mut Random, op: i32, id: usize) {
    match op {
        0 => s.set_bounds(r.r(-20, W / 2), r.r(-20, H / 2), r.r(W / 2, W + 20), r.r(H / 2, H + 20)),
        1 => s.reset_bounds(),
        2 => s.draw_circle(r.x(), r.y(), r.size(), r.colour(), r.alpha()),
        3 => s.draw_box_alpha(r.x(), r.y(), r.size(), r.size(), r.colour(), r.alpha()),
        4 => s.draw_gradient(r.x(), r.y(), r.size(), r.size(), r.colour(), r.colour()),
        5 => s.draw_box(r.x(), r.y(), r.size(), r.size(), r.colour()),
        6 => s.draw_box_edge(r.x(), r.y(), r.size(), r.size(), r.colour()),
        7 => s.draw_line_horizontal(r.x(), r.y(), r.size(), r.colour()),
        8 => s.draw_line_vertical(r.x(), r.y(), r.size(), r.colour()),
        9 => s.set_pixel(r.x(), r.y(), r.colour()),
        10 => s.fade_to_black(),
        11 => s.blur(r.r(0, 4), r.r(0, 4), r.r(0, W - 30), r.r(0, H - 30), r.r(0, 30), r.r(0, 30)),
        12 => s.draw_sprite(r.x(), r.y(), id),
        13 => s.draw_sprite_alpha(r.x(), r.y(), id, r.alpha()),
        14 => s.draw_sprite_scaled(r.x(), r.y(), r.size(), r.size(), id),
        15 => s.draw_sprite_scaled_alpha(r.x(), r.y(), r.size(), r.size(), id, r.alpha()),
        16 => s.draw_sprite_scaled_tinted(r.x(), r.y(), r.size(), r.size(), id, r.colour()),
        17 | 18 => {
            let (x, y, width, height) = (r.x(), r.y(), r.size(), r.size());
            let tint = (r.r(0, 3) * r.colour()) & 0xffffff;
            let skin = if op == 17 { 0 } else { r.colour() };
            s.draw_sprite_skewed(x, y, width, height, id, tint, skin, r.r(-40, 40), r.flag());
        }
        19 | 20 => s.draw_sprite_rotated(r.x(), r.y(), id, r.r(0, 256), r.r(64, 300)),
        21 => s.draw_string(&r.text(), r.x(), r.y(), r.font(), r.colour()),
        22 => s.draw_string_centre(&r.text(), r.x(), r.y(), r.font(), r.colour()),
        23 => s.draw_paragraph(&r.text(), r.x(), r.y(), r.font(), r.colour(), r.r(20, 200)),
        24 => {
            s.interlace = r.r(0, 3) == 0;
            s.logged_in = r.flag();
        }
        25 => s.capture(r.capture(), r.r(0, 100), r.r(0, 80), r.r(1, 100), r.r(1, 70)),
        26 => s.capture_columns(r.capture(), r.r(0, 100), r.r(0, 80), r.r(1, 100), r.r(1, 70)),
        _ => {
            if r.r(0, 4) == 0 {
                s.black_screen();
            } else if r.flag() {
                s.quantise(r.capture());
            } else {
                s.sprites[r.capture()].pixels.expand();
            }
        }
    }
}

#[test]
fn drawing_matches_after_every_call() {
    let mut s = Surface::new(W, H, 300);
    let (media, fonts) = (cache("media58.jag"), cache("fonts1.jag"));
    let index = media.load("index.dat").unwrap();
    s.fonts = FONTS.iter().map(|font| fonts.load(&format!("{font}.jf")).unwrap()).collect();
    let mut count = 0;
    for (name, frames) in MEDIA {
        s.store(count, sprite::parse(&media.load(&format!("{name}.dat")).unwrap(), &index, frames).unwrap());
        count += frames;
    }
    for id in (0..count).step_by(2) {
        s.sprites[id].pixels.expand();
    }
    for i in 0..8 {
        s.capture(CAPTURES + i, i as i32, i as i32, 40, 30);
    }
    let mut r = Random(204);
    let mut threw = 0;
    let expected = dump("surface");
    let mut calls = [0; 28];
    for (step, line) in expected.lines().enumerate() {
        let before = s.pixels.clone();
        let op = r.r(0, 28);
        let id = if r.r(0, 5) == 0 { r.capture() } else { r.r(0, count as i32) as usize };
        draw(&mut s, &mut r, op, id);
        if line.ends_with("threw") {
            // The original crashed here, so there is no right answer. Ours only has to survive.
            s.pixels = before;
            threw += 1;
        } else {
            assert_eq!(line, format!("{op} {:x}", Hash::of(s.pixels.iter().copied())), "step {step}, sprite {id}");
        }
        calls[op as usize] += 1;
    }
    println!("surface: {} calls identical, {threw} crashed the original", 40000 - threw);
    assert!(expected.lines().count() == 40000 && calls.iter().all(|&n| n > 1000), "{calls:?}");
}

fn change(m: &mut Model, r: &mut Random, op: i32) {
    match op {
        0 => m.rotate(r.r(0, 256), r.r(0, 256), r.r(0, 256)),
        1 => m.orient(r.r(0, 256), r.r(0, 256), r.r(0, 256)),
        2 => m.translate(r.point(-500, 500)),
        3 => m.place(r.point(-500, 500)),
        4 => m.set_light(r.flag(), r.r(0, 64), r.r(0, 64), [r.r(10, 60), r.r(-60, 60), r.r(-60, 60)]),
        5 => m.set_light_levels(r.r(0, 64), r.r(0, 64), [r.r(10, 60), r.r(-60, 60), r.r(-60, 60)]),
        6 => *m = m.copy(),
        7 => {
            let (autocommit, isolated, unlit, unpickable) = (r.flag(), r.flag(), r.flag(), r.flag());
            *m = m.copy_with(Options { autocommit, isolated, unlit, unpickable });
        }
        _ => m.commit(),
    }
}

fn hash_model(m: &Model) -> u64 {
    let mut h = Hash(0xcbf29ce484222325);
    h.add([m.num_vertices as i32, m.num_faces as i32]);
    h.add(m.min);
    h.add(m.max);
    h.add([m.light_diffuse, m.light_ambience]);
    for v in 0..m.num_vertices {
        h.add(m.vertices[v]);
        // The original keeps one array for both when transforms are permanent.
        h.add(if m.options.autocommit { m.vertices[v] } else { m.transformed[v] });
        h.add(m.projected[v]);
        h.add(m.view[v]);
        h.add([m.vertex_intensity[v]]);
    }
    for f in &m.faces[..m.num_faces] {
        h.add(f.vertices.iter().map(|&v| v as i32));
        h.add([f.front, f.back, f.intensity, f.normal_scale, f.normal_magnitude]);
        h.add(f.normal);
    }
    h.0
}

#[test]
fn models_match() {
    let defs = Definitions::load(&cache("config85.jag"), true).unwrap();
    let archive = cache("models36.jag");
    let mut r = Random(177);
    let mut out = String::new();
    for name in &defs.models {
        let Ok(data) = archive.load(&format!("{name}.ob3")) else {
            writeln!(out, "{name} missing").unwrap();
            continue;
        };
        let mut m = Model::from_data(&ModelData::parse(&data).unwrap());
        let mut plain = true; // the original cannot plain-copy a model made with options
        for _ in 0..8 {
            let mut op = r.r(0, 9);
            if op == 6 && !plain {
                op = 8;
            }
            plain &= op != 7;
            change(&mut m, &mut r, op);
            let near = if r.r(0, 4) != 0 { 1_000_000 } else { r.r(-300, 300) };
            let far = if near == 1_000_000 { -1_000_000 } else { near - 200 };
            let position = r.point(-2000, 2000);
            let [pitch, yaw, roll] = r.point(0, 1024).map(|angle| angle as usize);
            let camera = Camera { position, pitch, yaw, roll, view_distance: r.r(8, 10), clip_near: 5 };
            m.project(&camera, &Frustum { min: [far; 3], max: [near; 3] });
            writeln!(out, "{name} {op} {} {:x}", m.visible, hash_model(&m)).unwrap();
        }
    }
    compare("models", &out);
}

fn hash_world(world: &World, scene: &Scene, surface: &Surface) -> String {
    let mut h = Hash(0xcbf29ce484222325);
    for x in 0..96 {
        for y in 0..96 {
            h.add([world.blocked[x][y], world.heights()[x][y]]);
        }
    }
    let Pixels::Rgb(pixels) = &surface.sprites[MINIMAP].pixels else { panic!("no minimap") };
    h.add(pixels.iter().copied());
    let mut m = Hash(0xcbf29ce484222325);
    for &id in scene.shown() {
        let model = &scene.models[id];
        m.add([hash_model(model) as i32]);
        m.add(model.vertex_ambience[..model.num_vertices].iter().map(|&shade| shade.into()));
        m.add(model.faces[..model.num_faces].iter().map(|face| face.tag));
    }
    format!("{} {:x} {:x}", scene.shown().len(), h.0, m.0)
}

const SCRATCH: usize = 1000;
const MINIMAP: usize = 1099;

#[test]
fn world_and_scene_match() {
    const W: i32 = 512;
    const H: i32 = 334;
    let theirs = dump("world");
    let mut theirs = theirs.lines();
    let mut check = |ours: String| {
        let line = theirs.next().expect("more results than the original");
        if let Some((start, _)) = line.split_once(" threw ") {
            assert!(ours.starts_with(start));
            return false;
        }
        assert_eq!(ours, line);
        true
    };

    let mut defs = Definitions::load(&cache("config85.jag"), true).unwrap();
    let mut s = Surface::new(W, H + 12, 1100);
    let media = cache("media58.jag");
    let index = media.load("index.dat").unwrap();
    s.store(0, sprite::parse(&media.load("objects1.dat").unwrap(), &index, 30).unwrap());
    let mut scene = Scene::new();
    scene.set_bounds([W / 2, H / 2], [W / 2, H / 2], W, 9);
    scene.textures = assets::textures(&cache("textures17.jag"), &defs, &mut s, SCRATCH).unwrap();
    let mut h = Hash(0xcbf29ce484222325);
    for texture in &scene.textures {
        h.add([texture.wide.into(), texture.has_gaps.into()]);
        h.add(texture.pixels().iter().copied());
    }
    check(format!("textures {:x}", h.0));

    let mut r = Random(99);
    let mut raster: Vec<i32> = (0..600).map(|_| r.colour()).collect();
    for step in 0..20000 {
        let texture = &scene.textures[r.r(0, scene.textures.len() as i32) as usize];
        let range = if r.flag() { 4 } else { 4000 };
        let (u, v, z) = (r.r(-100000, 1000000), r.r(-100000, 1000000), r.r(-range, range));
        let (du, dv) = (r.r(-90000, 90000), r.r(-90000, 90000));
        let dz = if r.r(0, 3) == 0 { -z / r.r(1, 4) } else { r.r(-range, range) };
        let (len, at) = (r.r(-2, 90), r.r(0, 500) as usize);
        let (shade, shade_step) = (r.r(-5000, 256 << if texture.wide { 17 } else { 14 }), r.r(-9000, 9000) << 2);
        let span = Span { at, len, position: [u, v, z], step: [du, dv, dz], shade, shade_step };
        fill_textured(&mut raster, texture, &span, r.r(0, 3) == 0);
        if step % 10 == 9 {
            check(format!("spans {:x}", Hash::of(raster.iter().copied())));
        }
    }

    let mut models = assets::models(&cache("models36.jag"), &mut defs).unwrap();
    let defs = Arc::new(defs);
    let landscape = Landscape {
        land: cache("land63.jag"),
        maps: cache("maps63.jag"),
        member_land: Some(cache("land63.mem")),
        member_maps: Some(cache("maps63.mem")),
    };
    let known: HashSet<u32> = ["maps63.jag", "maps63.mem"].map(cache).iter().flat_map(|a| a.entries()).map(|e| e.hash).collect();
    let mut world = World::new(landscape, defs.clone(), MINIMAP);
    let mut r = Random(63);
    let (mut regions, mut views, mut threw) = (0, 0, 0);
    for (floor, x, y) in (0..4).flat_map(|f| (44..72).flat_map(move |x| (34..60).map(move |y| (f, x, y)))) {
        let name = format!("m{floor}{x}{y}.dat");
        if !known.contains(&name_hash(&name)) {
            continue;
        }
        regions += 1;
        let mut noise = random::Random::new(i64::from(x * 1000 + y * 10 + floor));
        let (at_x, at_y) = (x * 48 + r.r(-24, 24), y * 48 + r.r(-24, 24));
        world.load(at_x, at_y, floor, &mut scene, &mut s, &mut noise).unwrap();
        check(format!("{name} load {}", hash_world(&world, &scene, &s)));

        let mut h = Hash(0xcbf29ce484222325);
        for _ in 0..40 {
            h.add([world.elevation(r.r(-200, 96 * 128 + 200), r.r(-200, 96 * 128 + 200))]);
        }
        if r.r(0, 3) == 0 {
            world.add_scenery(&mut scene, &mut models);
        }
        for _ in 0..30 {
            let (x, y) = (r.r(-2, 90), r.r(-2, 90));
            let (id, wall) = (r.r(0, defs.objects.len() as i32) as usize, r.r(0, defs.wall_objects.len() as i32) as usize);
            let side = r.r(0, 4);
            match r.r(0, 4) {
                0 => world.add_object(&mut scene, x, y, id),
                1 => world.remove_object(&mut scene, x, y, id),
                2 => world.add_wall_object(&mut scene, x, y, side, wall),
                _ => world.remove_wall_object(&mut scene, x, y, side, wall),
            }
        }
        for _ in 0..6 {
            let low = (r.r(0, 95), r.r(0, 95));
            let start = (r.r(0, 96), r.r(0, 96));
            let high = (low.0 + r.r(0, 2), low.1 + r.r(0, 2));
            match world.route(start, low, high, r.flag()) {
                None => h.add([-1]),
                Some(path) => {
                    h.add([path.len() as i32]);
                    h.add(path.iter().flat_map(|&(x, y)| [x, y]));
                }
            }
        }
        check(format!("{name} use {:x} {}", h.0, hash_world(&world, &scene, &s)));

        for _ in 0..4 {
            let sprites = r.r(0, 60);
            let (x, y) = (r.r(20, 76) * 128 + 64, r.r(20, 76) * 128 + 64);
            for i in 0..sprites {
                let (sx, sy) = (x + r.r(-1500, 1500), y + r.r(-1500, 1500));
                let id = r.r(0, 30);
                let at = [sx, -world.elevation(sx, sy), sy];
                let id = scene.add_sprite(id, at, r.r(30, 200), r.r(30, 250), i).unwrap();
                if r.r(0, 5) == 0 {
                    scene.set_local_player(id);
                }
                if r.r(0, 5) == 0 {
                    scene.set_pick_offset(id, r.r(-30, 31));
                }
            }
            let far = r.r(0, 3) == 0;
            scene.clip_far = if far { 4100 } else { 2400 };
            scene.clip_far_sprites = scene.clip_far;
            scene.fog_falloff = if r.r(0, 4) == 0 { r.r(1, 20) } else { 1 };
            scene.fog_distance = scene.clip_far - r.r(100, 1000);
            scene.fine_shading = r.r(0, 3) == 0;
            s.interlace = r.r(0, 4) == 0;
            for _ in 0..20 {
                let id = scene.shown()[r.r(0, scene.shown().len() as i32) as usize];
                scene.models[id].transparent = r.r(0, 3) == 0;
                scene.models[id].texture_translucent = r.r(0, 3) == 0;
            }
            if r.r(0, 4) == 0 {
                scene.set_light(r.r(30, 60), r.r(30, 60), r.point(-60, 60));
            }
            if r.r(0, 4) == 0 {
                scene.set_light_direction(r.point(-60, 60));
            }
            if r.r(0, 2) == 0 {
                scene.textures[17].scroll();
            }
            let wild = r.r(0, 3) == 0;
            let pitch = if wild { r.r(0, 1024) } else { 912 };
            let roll = if wild { r.r(0, 1024) } else { 0 };
            let yaw = r.r(0, 1024);
            let distance = if wild { r.r(0, 1500) } else { r.r(1000, 4000) };
            scene.set_camera([x, -world.elevation(x, y), y], pitch, yaw, roll, distance);
            scene.set_mouse(r.r(0, W), r.r(0, H));
            s.black_screen();
            let mut calls = Hash(0xcbf29ce484222325);
            scene.render(&mut s, &mut |s, c| {
                calls.add([c.x, c.y, c.width, c.height, c.id, c.lean, c.scale]);
                s.draw_sprite_scaled(c.x, c.y, c.width, c.height, c.id as usize);
            });
            let mut picks = Hash(0xcbf29ce484222325);
            for pick in scene.picks() {
                let at = scene.shown().iter().position(|&id| id == pick.model).unwrap_or(scene.shown().len());
                picks.add([at as i32, pick.face as i32]);
            }
            let pixels = Hash::of(s.pixels.iter().copied());
            views += 1;
            if !check(format!("{name} view {} {:x} {:x} {pixels:x}", scene.picks().len(), picks.0, calls.0)) {
                threw += 1;
            }
            scene.drop_sprites(sprites as usize);
        }
    }
    assert!(theirs.next().is_none(), "the original has more results");
    println!("world: {regions} regions and {} views identical, {threw} crashed the original", views - threw);
}

#[test]
fn chat_filter_matches() {
    let filter = Filter::load(&cache("filter2.jag")).unwrap();
    let text = dump("filter");
    let lines: Vec<_> = text.lines().map(|line| line.split_once('\t').unwrap()).collect();
    let check = |part: &[(&str, &str)]| {
        let differs = |&(said, theirs): &(&str, &str)| {
            let ours = filter.filter(said);
            // On some lines the original crashes. All that matters there is that this does not.
            let wrong = !theirs.is_empty() && ours != theirs;
            wrong.then(|| format!("{said:?}\n  theirs {theirs:?}\n  ours   {ours:?}"))
        };
        part.iter().filter_map(differs).collect::<Vec<_>>()
    };
    let wrong: Vec<_> = std::thread::scope(|scope| {
        let parts: Vec<_> = lines.chunks(lines.len().div_ceil(8)).map(|part| scope.spawn(move || check(part))).collect();
        parts.into_iter().flat_map(|part| part.join().unwrap()).collect()
    });
    let lines = lines.len();
    assert!(wrong.is_empty(), "{} of {lines} wrong, such as\n{}", wrong.len(), wrong[..wrong.len().min(8)].join("\n"));
}
