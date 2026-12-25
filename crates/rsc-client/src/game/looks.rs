//! Choosing what a new character looks like.

use super::{Game, HEIGHT, MEDIA, names::{CLOTHES, HAIR, SKIN}};
use crate::{panel::{PICTURES, Panel}, surface::Surface};
use rsc_proto::opcode::ClientOp;

/// Pairs of arrows, in the order of the buttons.
const HEAD: usize = 0;
const HAIR_COLOUR: usize = 1;
const GENDER: usize = 2;
const TOP_COLOUR: usize = 3;
const SKIN_COLOUR: usize = 4;

pub struct Looks {
    panel: Panel,
    arrows: Vec<[usize; 2]>,
    accept: usize,
    gender: i32,
    head: usize,
    body: usize,
    legs: usize,
    hair: usize,
    top: usize,
    bottom: usize,
    skin: usize,
}

impl Looks {
    pub fn new(surface: &Surface) -> Self {
        let mut panel = Panel::new();
        panel.add_text(256, 10, "Please design Your Character", 4, true);
        for (x, name) in [(201, "Front"), (256, "Side"), (311, "Back")] {
            panel.add_text(x, 134, name, 3, true);
        }
        let mut arrows = Vec::new();
        let boxes = [
            ("Head", "Type"), ("Hair", "Color"), ("Gender", ""), ("Top", "Color"), ("Skin", "Color"), ("Bottom", "Color"),
        ];
        for (i, (first, second)) in (0..).zip(boxes) {
            let (x, y) = (202 + i % 2 * 108, 169 + i / 2 * 50);
            panel.add_rounded_box(x, y, 53, 41);
            if second.is_empty() {
                panel.add_text(x, y, first, 1, true);
            } else {
                panel.add_text(x, y - 8, first, 1, true);
                panel.add_text(x, y + 8, second, 1, true);
            }
            arrows.push([(x - 40, 7), (x + 40, 6)].map(|(x, picture)| {
                panel.add_picture(surface, x, y, PICTURES + picture);
                panel.add_button(x, y, 20, 20)
            }));
        }
        panel.add_background(256, 316, 200, 30);
        panel.add_text(256, 316, "Accept", 4, false);
        let accept = panel.add_button(256, 316, 200, 30);
        Self { panel, arrows, accept, gender: 1, head: 0, body: 1, legs: 2, hair: 2, top: 8, bottom: 14, skin: 0 }
    }
}

impl Game {
    pub(super) fn choose_looks(&mut self) {
        let looks = &mut self.looks;
        let defs = &self.defs.animations;
        let suits = |at: usize, part: i32, gender: i32| {
            defs[at].something & 3 == part && defs[at].something & (4 * gender) != 0
        };
        looks.panel.mouse(self.input.x, self.input.y, self.input.pressed, self.input.held);
        for (i, buttons) in looks.arrows.clone().into_iter().enumerate() {
            let [back, forward] = buttons.map(|button| looks.panel.take_click(button));
            let turn = |at: usize, count: usize| {
                let at = if back { (at + count - 1) % count } else { at };
                if forward { (at + 1) % count } else { at }
            };
            match i {
                HEAD => {
                    for (clicked, step) in [(back, defs.len() - 1), (forward, 1)] {
                        if !clicked {
                            continue;
                        }
                        loop {
                            looks.head = (looks.head + step) % defs.len();
                            if suits(looks.head, 1, looks.gender) {
                                break;
                            }
                        }
                    }
                }
                HAIR_COLOUR => looks.hair = turn(looks.hair, HAIR.len()),
                GENDER => {
                    if back || forward {
                        looks.gender = 3 - looks.gender;
                        while !suits(looks.head, 1, looks.gender) {
                            looks.head = (looks.head + 1) % defs.len();
                        }
                        while !suits(looks.body, 2, looks.gender) {
                            looks.body = (looks.body + 1) % defs.len();
                        }
                    }
                }
                TOP_COLOUR => looks.top = turn(looks.top, CLOTHES.len()),
                SKIN_COLOUR => looks.skin = turn(looks.skin, SKIN.len()),
                _ => looks.bottom = turn(looks.bottom, CLOTHES.len()),
            }
        }
        if looks.panel.take_click(looks.accept) {
            let choice = [looks.head, looks.body, looks.legs, looks.hair, looks.top, looks.bottom, looks.skin];
            let mut bytes = vec![looks.gender];
            bytes.extend(choice.map(|at| at as i32));
            self.send_bytes(ClientOp::Appearance, &bytes);
            self.surface.black_screen();
            self.choosing_looks = false;
        }
    }

    pub(super) fn draw_appearance(&mut self) {
        let (s, looks) = (&mut self.surface, &mut self.looks);
        s.interlace = false;
        s.black_screen();
        looks.panel.draw(s, 0);
        let sprite = |at: usize| self.defs.animations[at].number as usize;
        let (skin, top) = (SKIN[looks.skin], CLOTHES[looks.top]);
        for (x, frame) in [(169, 0), (224, 6), (279, 12)] {
            s.draw_sprite_scaled_tinted(x, 25, 64, 102, sprite(looks.legs) + frame, CLOTHES[looks.bottom]);
            s.draw_sprite_skewed(x, 25, 64, 102, sprite(looks.body) + frame, top, skin, 0, false);
            s.draw_sprite_skewed(x, 25, 64, 102, sprite(looks.head) + frame, HAIR[looks.hair], skin, 0, false);
        }
        s.draw_sprite(0, HEIGHT, MEDIA + 22);
    }
}
