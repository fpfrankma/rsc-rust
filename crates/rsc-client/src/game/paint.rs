//! Draws characters and other flat things that stand in the 3D view.

use super::{Bubble, ITEMS, MEDIA, character::{Cast, Character}, names::{CLOTHES, HAIR, LAYERS, SKIN}};
use crate::{scene::SpriteCall, surface::Surface};
use rsc_cache::defs::Definitions;

const WALK: [i32; 4] = [0, 1, 2, 1];
const FIGHT_LEFT: [i32; 8] = [0, 1, 2, 1, 0, 0, 0, 0];
const FIGHT_RIGHT: [i32; 8] = [0, 0, 0, 0, 0, 1, 2, 1];
const SHIELD: usize = 3;
const WEAPON: usize = 4;

pub struct Speech {
    pub text: String,
    pub x: i32,
    pub y: i32,
    pub half_width: i32,
    pub height: i32,
}

/// What goes on top of the 3D view once it is drawn.
#[derive(Default)]
pub struct Overhead {
    pub speech: Vec<Speech>,
    /// Where, how big, and which item.
    pub items: Vec<(i32, i32, i32, usize)>,
    /// Where, and how much of the 30 pixels is health.
    pub health: Vec<(i32, i32, i32)>,
}

pub struct Painter<'a> {
    defs: &'a Definitions,
    players: &'a Cast,
    npcs: &'a Cast,
    bubbles: &'a [Bubble],
    camera: i32,
    timer: i32,
    pub overhead: Overhead,
}

/// How one kind of character moves.
struct Gait {
    walk: i32,
    fight_left: i32,
    fight_right: i32,
    lunge: i32,
}

/// Percent of the character's size on screen.
fn percent(of: i32, scale: i32) -> i32 {
    of * scale / 100
}

/// Fighters lean towards each other.
fn lean(facing: i32, by: i32) -> i32 {
    match facing {
        8 => -by,
        9 => by,
        _ => 0,
    }
}

impl<'a> Painter<'a> {
    pub fn new(
        defs: &'a Definitions, players: &'a Cast, npcs: &'a Cast, bubbles: &'a [Bubble], camera: i32, timer: i32,
    ) -> Self {
        Self { defs, players, npcs, bubbles, camera, timer, overhead: Overhead::default() }
    }

    pub fn draw(&mut self, surface: &mut Surface, call: SpriteCall) {
        let SpriteCall { x, y, width, height, id, .. } = call;
        match id {
            50000.. => {
                let bubble = &self.bubbles[id as usize - 50000];
                let (colour, start, growth) = if bubble.kind == 0 { (0xff, 20, 2) } else { (0xff0000, 10, 1) };
                let (x, y) = (x + width / 2, y + height / 2);
                let radius = start + bubble.time * growth;
                surface.draw_circle(x, y, radius, colour + bubble.time * 5 * 256, 255 - bubble.time * 5);
            }
            40000.. => {
                let item = &self.defs.items[id as usize - 40000];
                surface.draw_sprite_skewed(x, y, width, height, ITEMS + item.sprite as usize, item.mask, 0, 0, false);
            }
            20000.. => self.draw_npc(surface, call, self.npcs.at(id as usize - 20000)),
            5000.. => self.draw_player(surface, call, self.players.at(id as usize - 5000)),
            _ => surface.draw_sprite_scaled(x, y, width, height, id as usize),
        }
    }

    fn draw_player(&mut self, surface: &mut Surface, mut call: SpriteCall, player: &Character) {
        if player.bottom == 255 {
            return;
        }
        let pick = |colours: &[i32], at: i32| colours.get(at as usize).copied().unwrap_or(0);
        let colours = [pick(&HAIR, player.hair), pick(&CLOTHES, player.top), pick(&CLOTHES, player.bottom)];
        let skin = pick(&SKIN, player.skin);
        let parts = player.worn.map(|worn| worn - 1);
        let gait = Gait { walk: 6, fight_left: 5, fight_right: 6, lunge: 5 };
        self.draw_body(surface, &mut call, player, &gait, parts, colours, skin, true);
        self.draw_state(surface, &call, player, MEDIA + 11);
        if player.skull && player.bubble_time == 0 {
            let x = call.lean + call.x + call.width / 2 + lean(player.facing, percent(20, call.scale));
            let size = percent(16, call.scale);
            let y = call.y - size / 2 - percent(10, call.scale);
            surface.draw_sprite_scaled(x - size / 2, y, size, size, MEDIA + 13);
        }
    }

    fn draw_npc(&mut self, surface: &mut Surface, mut call: SpriteCall, npc: &Character) {
        let def = &self.defs.npcs[npc.npc];
        let gait = Gait {
            walk: def.walk_model,
            fight_left: def.combat_model - 1,
            fight_right: def.combat_model,
            lunge: def.combat_animation,
        };
        let colours = [def.hair_colour, def.top_colour, def.bottom_colour];
        self.draw_body(surface, &mut call, npc, &gait, def.sprites, colours, def.skin_colour, false);
        self.draw_state(surface, &call, npc, MEDIA + 12);
    }

    /// Draws the parts of a body from back to front. A player's hands trade places when mirrored.
    #[expect(clippy::too_many_arguments)]
    fn draw_body(
        &self, surface: &mut Surface, call: &mut SpriteCall, who: &Character, gait: &Gait, parts: [i32; 12],
        colours: [i32; 3], skin: i32, is_player: bool,
    ) {
        let mut direction = (who.facing + (self.camera + 16) / 32) & 7;
        let (mut view, mut mirrored) = if direction > 4 { (8 - direction, true) } else { (direction, false) };
        let step = |ahead: i32| WALK[((ahead + who.steps / gait.walk.max(1)) % 4) as usize];
        let mut frame = view * 3 + step(0);
        if let 8 | 9 = who.facing {
            (view, direction, mirrored) = (5, 2, who.facing == 9);
            call.x += lean(who.facing, percent(gait.lunge, call.scale));
            let (frames, pace) =
                if mirrored { (FIGHT_RIGHT, gait.fight_right) } else { (FIGHT_LEFT, gait.fight_left) };
            frame = 15 + frames[(self.timer / pace.max(1) % 8) as usize];
        }
        for part in LAYERS[direction as usize] {
            let Some(animation) = usize::try_from(parts[part]).ok().and_then(|at| self.defs.animations.get(at)) else {
                continue;
            };
            if view == 5 && animation.has_a != 1 {
                continue;
            }
            let (mut shift, mut frame) = ([0, 0], frame);
            if mirrored && (1..=3).contains(&view) {
                if animation.has_f == 1 {
                    frame += 15;
                } else if is_player && (part == SHIELD || part == WEAPON) {
                    let [x, y] = [[-22, -3], [0, -8], [26, -5]][view as usize - 1];
                    shift = if part == WEAPON { [x, y] } else { [-x, -y] };
                    frame = view * 3 + step(2);
                }
            }
            let sprite = (animation.number + frame) as usize;
            let (full_width, full_height) = (surface.sprites[sprite].full_width, surface.sprites[sprite].full_height);
            let standing_width = surface.sprites[animation.number as usize].full_width;
            if full_width == 0 || full_height == 0 || standing_width == 0 {
                continue;
            }
            let width = call.width * full_width / standing_width;
            let x = call.x + shift[0] * call.width / full_width - (width - call.width) / 2;
            let y = call.y + shift[1] * call.height / full_height;
            let (tint, skin) = match animation.colour {
                kind @ 1..=3 => (colours[kind as usize - 1], skin),
                colour => (colour, if is_player { skin } else { 0 }),
            };
            surface.draw_sprite_skewed(x, y, width, call.height, sprite, tint, skin, call.lean, mirrored);
        }
    }

    /// Speech, a used item, health and damage.
    fn draw_state(&mut self, surface: &mut Surface, call: &SpriteCall, who: &Character, splat: usize) {
        let SpriteCall { y, width, height, scale, .. } = *call;
        let middle = call.x + width / 2;
        if who.message_time > 0 {
            let text_width = surface.text_width(&who.message, 1);
            self.overhead.speech.push(Speech {
                text: who.message.clone(),
                x: middle,
                y,
                half_width: (text_width / 2).min(150),
                height: text_width / 300 * surface.text_height(1),
            });
        }
        if who.bubble_time > 0 {
            self.overhead.items.push((middle, y, scale, who.bubble_item));
        }
        if who.fight_time > 0 {
            let x = middle + lean(who.facing, percent(20, scale));
            self.overhead.health.push((x, y, who.health * 30 / who.max_health.max(1)));
        }
        if who.fight_time > 150 {
            let x = middle + lean(who.facing, percent(10, scale));
            surface.draw_sprite(x - 12, y + height / 2 - 12, splat);
            surface.draw_string_centre(&who.damage.to_string(), x - 1, y + height / 2 + 5, 3, 0xffffff);
        }
    }
}
