//! Reads everything from the cache and draws the pictures of the login screen.

use super::{Inventory, Slot, 
    Camera, Chat, ClickMark, Game, HEIGHT, Input, ITEMS, LOGO, MapCheck, MEDIA, Options, PROJECTILES, SCRATCH, Setup, Stats,
    Tab, WIDTH, bank::Bank, character::{Cast, Character}, deal::Deal, join::Login, looks::Looks, menu::Menu, shop::Shop,
    view::Frames,
};
use crate::{
    assets, filter::Filter, panel::{PICTURES, Panel}, random::Random, scene::Scene, surface::Surface, world::World,
};
use rsc_cache::{archive::Archive, defs::Definitions, landscape::Landscape, sprite};
use std::{collections::VecDeque, error::Error, sync::Arc};

const FONTS: [&str; 8] = ["h11p", "h12b", "h12p", "h13b", "h14b", "h16b", "h20b", "h24b"];
/// Sprites that each character part has room for.
const PART: usize = 27;

/// Total experience needed for each level from 2 up.
fn experience_table() -> [i32; 99] {
    let mut total = 0;
    std::array::from_fn(|i| {
        let level = (i + 1) as f64;
        total += (level + 300.0 * 2_f64.powf(level / 7.0)) as i32;
        total & 0xfff_fffc
    })
}

fn load_media(surface: &mut Surface, media: &Archive, defs: &Definitions) -> Result<(), Box<dyn Error>> {
    let index = media.load("index.dat")?;
    let projectiles = defs.projectile_sprites as usize;
    let mut files = vec![
        (MEDIA, "inv1".to_owned(), 1), (MEDIA + 1, "inv2".to_owned(), 6), (MEDIA + 9, "bubble".to_owned(), 1),
        (MEDIA + 10, "runescape".to_owned(), 1), (MEDIA + 11, "splat".to_owned(), 3), (MEDIA + 14, "icon".to_owned(), 8),
        (MEDIA + 22, "hbar".to_owned(), 1), (MEDIA + 23, "hbar2".to_owned(), 1), (MEDIA + 24, "compass".to_owned(), 1),
        (MEDIA + 25, "buttons".to_owned(), 2), (PICTURES, "scrollbar".to_owned(), 2), (PICTURES + 2, "corners".to_owned(), 4),
        (PICTURES + 6, "arrows".to_owned(), 2), (PROJECTILES, "projectile".to_owned(), projectiles),
    ];
    let items = defs.item_sprites as usize;
    files.extend((0..items).step_by(30).map(|i| (ITEMS + i, format!("objects{}", i / 30 + 1), (items - i).min(30))));
    for (slot, name, count) in files {
        surface.store(slot, sprite::parse(&media.load(&format!("{name}.dat"))?, &index, count)?);
    }
    // The rest keep their palettes. Only the picture above the login screen shows the difference.
    let expanded = [MEDIA, MEDIA + 9].into_iter().chain(MEDIA + 11..=MEDIA + 26);
    for slot in expanded.chain(PROJECTILES..PROJECTILES + projectiles).chain(ITEMS..ITEMS + items) {
        surface.sprites[slot].pixels.expand();
    }
    Ok(())
}

/// Loads the parts that characters are drawn from. Parts with the same name share sprites.
fn load_characters(surface: &mut Surface, archives: &[Archive], defs: &mut Definitions) -> Result<(), Box<dyn Error>> {
    let mut first = 0;
    for at in 0..defs.animations.len() {
        let (before, rest) = defs.animations.split_at_mut(at);
        let part = &mut rest[0];
        if let Some(same) = before.iter().find(|other| other.name.eq_ignore_ascii_case(&part.name)) {
            part.number = same.number;
            continue;
        }
        let files = [("", 0, 15, true), ("a", 15, 3, part.has_a == 1), ("f", 18, 9, part.has_f == 1)];
        for (suffix, offset, count, _) in files.into_iter().filter(|(.., wanted)| *wanted) {
            let name = format!("{}{suffix}.dat", part.name);
            let Some((archive, data)) = archives.iter().find_map(|archive| Some((archive, archive.load(&name).ok()?)))
            else {
                break;
            };
            surface.store(first + offset, sprite::parse(&data, &archive.load("index.dat")?, count)?);
        }
        if part.something != 0 {
            surface.sprites[first..first + PART].iter_mut().for_each(|sprite| sprite.pixels.expand());
        }
        part.number = first as i32;
        first += PART;
    }
    Ok(())
}

impl Game {
    /// `open` finds a cache file by name.
    pub fn load(setup: Setup, open: impl Fn(&str) -> Result<Archive, Box<dyn Error>>) -> Result<Self, Box<dyn Error>> {
        let members = setup.members;
        let extra = |name: &str| if members { open(name).map(Some) } else { Ok(None) };
        let mut defs = Definitions::load(&open("config85.jag")?, members)?;
        let mut surface = Surface::new(WIDTH, HEIGHT + 12, 4000);
        let fonts = open("fonts1.jag")?;
        surface.fonts = FONTS.iter().map(|font| fonts.load(&format!("{font}.jf"))).collect::<Result<_, _>>()?;
        load_media(&mut surface, &open("media58.jag")?, &defs)?;
        let mut people = vec![open("entity24.jag")?];
        people.extend(extra("entity24.mem")?);
        load_characters(&mut surface, &people, &mut defs)?;

        let mut scene = Scene::new();
        scene.set_bounds([WIDTH / 2, HEIGHT / 2], [WIDTH / 2, HEIGHT / 2], WIDTH, 9);
        scene.set_light_direction([-50, -10, -50]);
        scene.textures = assets::textures(&open("textures17.jag")?, &defs, &mut surface, SCRATCH)?;
        let models = assets::models(&open("models36.jag")?, &mut defs)?;
        let landscape = Landscape {
            land: open("land63.jag")?,
            maps: open("maps63.jag")?,
            member_land: extra("land63.mem")?,
            member_maps: extra("maps63.mem")?,
        };
        let defs = Arc::new(defs);
        let world = World::new(landscape, defs.clone(), MEDIA - 1);

        let list = |top: i32, height: i32| {
            let mut panel = Panel::new();
            let list = panel.add_list([WIDTH - 199, top, 196, height], 1);
            (panel, list)
        };
        let ((magic_panel, magic_list), (friends_panel, friends_list)) = (list(60, 90), list(76, 126));
        let (quest_panel, quest_list) = list(60, 251);
        let mut panel = Panel::new();
        let history = panel.add_log([5, 269, 502, 56], 1, 20);
        let input = panel.add_left_input([7, 324, 498, 14], 1, 80);
        let quest = panel.add_log([5, 269, 502, 56], 1, 20);
        let private = panel.add_log([5, 269, 502, 56], 1, 20);
        panel.focus(input);
        let recent = Default::default();
        let chat = Chat { tab: Tab::All, flash: [0; 4], recent, panel, history, input, quest, private };

        let looks = Looks::new(&surface);
        let random = Random::new(setup.seed);
        surface.random = random.clone();
        let mut game = Self {
            defs, members, filter: Filter::load(&open("filter2.jag")?)?, sound_files: extra("sounds1.mem")?,
            sounds: VecDeque::new(), surface, scene, world, models, random,
            experience_table: experience_table(), key: setup.key, connect: setup.connect, connection: None, join: None,
            login: Login::new(members), logged_in: false, moderator: false, retries: 0, unsent_time: 0,
            ping_time: 0, silence: 0, broken: false, timer: 0, input: Input::default(), click: 0, clicks: VecDeque::new(),
            hold_time: 0, repeat: 0, interlace: false, players: Cast::new(4000), npcs: Cast::new(5000),
            nobody: Character::default(), my_index: usize::MAX, objects: Vec::new(), walls: Vec::new(),
            ground_items: Vec::new(), bubbles: Vec::new(), region: [0; 2], here: [0; 2], plane: [0; 2], floor: 0,
            region_middle: [0; 2], loaded: None, new_world: false, world_ready: false, indoors: false,
            sprite_count: 0, frames: Frames::default(), shown_frames: Frames { fire: -1, torch: -1, claw: -1 },
            frame_time: 0,
            camera: Camera {
                x: 0, y: 0, sway: [0; 2], sway_step: [2; 2], sway_time: 0, rotation: 128, zoom: 550, angle: 1, turning: 0,
            },
            click_mark: ClickMark::default(), death_time: 0, combat_time: 0, combat_style: 0, logout_time: 0,
            system_update: 0, wilderness_warning: 0, choosing_looks: false, looks, sleeping: false,
            sleeping_fatigue: 0, sleep_status: None, map_check: MapCheck { natural: true, ..MapCheck::default() },
            map_wobble: [0; 2], options: Options { auto_camera: true, one_button: false, sound_off: false }, chat,
            inventory: Inventory { slots: [Slot::default(); 35], count: 0 },
            stats: Stats {
                current: [0; 18], base: [0; 18], experience: [0; 18], equipment: [0; 5], quest_points: 0,
                quests_done: [false; 50], fatigue: 0,
            },
            prayers: [false; 50], selected_item: None, selected_item_name: String::new(), selected_spell: None, tab: 0,
            magic_panel, magic_list, quest_panel, quest_list, friends_panel, friends_list, showing_prayers: false,
            showing_quests: false, showing_ignored: false, menu: Menu::default(), welcomed: false, welcome: None,
            notice: None, choices: Default::default(), report: Default::default(), asking: None, shop: Shop::default(),
            bank: Bank::default(), trade: Deal::default(), duel: Deal::default(), friends: Vec::new(),
            ignored: Vec::new(), privacy: [false; 4], seen_messages: [0; 100], seen_at: 0,
        };
        game.draw_login_pictures()?;
        Ok(game)
    }

    /// Three views of the world that the login screen fades between.
    fn draw_login_pictures(&mut self) -> Result<(), Box<dyn Error>> {
        let middle = 50 * 48 + 23;
        self.world.load(middle, middle, 0, &mut self.scene, &mut self.surface, &mut self.random)?;
        self.world.add_scenery(&mut self.scene, &mut self.models);
        (self.scene.clip_far, self.scene.clip_far_sprites) = (4100, 4100);
        (self.scene.fog_falloff, self.scene.fog_distance) = (1, 4000);
        let views = [(LOGO, 9728, 6400, 1100, 888), (LOGO + 1, 9216, 9216, 1100, 888), (MEDIA + 10, 11136, 10368, 500, 376)];
        for (picture, x, y, zoom, yaw) in views {
            let last = picture == MEDIA + 10;
            if last {
                // Looks into a building, so its upper floors and all roofs have to go.
                let (walls, roofs) = (&self.world.walls, &self.world.roofs);
                for model in [&roofs[0], &walls[1], &roofs[1], &walls[2], &roofs[2]].into_iter().flatten() {
                    self.scene.hide(*model);
                }
            }
            let s = &mut self.surface;
            s.black_screen();
            self.scene.set_camera([x, -self.world.elevation(x, y), y], 912, yaw, 0, zoom * 2);
            self.scene.render(s, &mut |_, _| {});
            s.fade_to_black();
            s.fade_to_black();
            s.draw_box(0, 0, WIDTH, 6, 0);
            for i in (1..=6).rev() {
                s.blur(0, i, 0, i, WIDTH, 8);
            }
            s.draw_box(0, 194, WIDTH, 20, 0);
            for i in (1..=6).rev() {
                s.blur(0, i, 0, if last { 194 } else { 194 - i }, WIDTH, 8);
            }
            s.draw_sprite(WIDTH / 2 - s.sprites[MEDIA + 10].width / 2, 15, MEDIA + 10);
            s.capture(picture, 0, 0, WIDTH, 200);
            s.quantise(picture);
        }
        Ok(())
    }
}
