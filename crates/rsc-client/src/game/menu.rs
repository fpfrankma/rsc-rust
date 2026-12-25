//! What can be done with the things under the mouse.

use super::{CLICK_MARK, Game, HEIGHT, Message, WIDTH};
use rsc_proto::opcode::ClientOp;

/// Ordered from the first line of the menu to the last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Action {
    CastOnGroundItem,
    UseOnGroundItem,
    Take,
    CastOnWall,
    UseOnWall,
    WallCommand1,
    CastOnObject,
    UseOnObject,
    ObjectCommand1,
    CastOnItem,
    UseOnItem,
    TakeOff,
    Wear,
    ItemCommand,
    Use,
    Drop,
    CastOnNpc,
    UseOnNpc,
    AttackNpc,
    Talk,
    NpcCommand,
    CastOnPlayer,
    AttackPlayer,
    UseOnPlayer,
    CastOnGround,
    Walk,
    CastOnSelf,
    WallCommand2,
    ObjectCommand2,
    AttackStrongerNpc,
    AttackOtherPlayer,
    Duel,
    Trade,
    Follow,
    ExamineGroundItem,
    ExamineWall,
    ExamineObject,
    ExamineItem,
    ExamineNpc,
    Cancel,
}

#[derive(Debug, Clone)]
pub struct Choice {
    pub action: Action,
    pub text: String,
    pub target: String,
    pub at: [i32; 2],
    /// What these are depends on the action.
    pub ids: [i32; 3],
}

#[derive(Default)]
pub struct Menu {
    pub items: Vec<Choice>,
    pub order: Vec<usize>,
    pub open: bool,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Menu {
    pub fn add(&mut self, action: Action, text: impl Into<String>, target: &str, at: [i32; 2], ids: [i32; 3]) {
        self.items.push(Choice { action, text: text.into(), target: target.to_owned(), at, ids });
    }
}

/// Green for weaker opponents and red for stronger ones.
fn level_colour(lead: i32, even: &'static str) -> &'static str {
    match lead {
        ..-9 => "@red@",
        -9..-6 => "@or3@",
        -6..-3 => "@or2@",
        -3..0 => "@or1@",
        0 => even,
        1..=3 => "@gr1@",
        4..=6 => "@gr2@",
        7..=9 => "@gr3@",
        10.. => "@gre@",
    }
}

impl Game {
    /// Lists what can be done with everything the mouse points at in the 3D view.
    pub(super) fn list_choices(&mut self) {
        let in_wilderness = self.wilderness_depth() > 0;
        let (mut objects_seen, mut walls_seen, mut ground) = (Vec::new(), Vec::new(), None);
        for pick in self.scene.picks().to_vec() {
            if self.menu.items.len() > 200 {
                break;
            }
            let model = &self.scene.models[pick.model];
            let tag = model.faces[pick.face].tag;
            if tag > 65535 && !(200_000..=300_000).contains(&tag) {
                continue;
            }
            if pick.model == self.scene.view {
                let at = (tag % 10000) as usize;
                match tag / 10000 {
                    1 => self.list_player(at, in_wilderness),
                    2 => self.list_ground_item(at),
                    3 => self.list_npc(at),
                    _ => {}
                }
            } else if model.key >= 10000 {
                let at = (model.key - 10000) as usize;
                if !walls_seen.contains(&at) {
                    walls_seen.push(at);
                    self.list_wall(at);
                }
            } else if model.key >= 0 {
                let at = model.key as usize;
                if !objects_seen.contains(&at) {
                    objects_seen.push(at);
                    self.list_object(at);
                }
            } else {
                ground = self.world.tile_of(tag).or(ground);
            }
        }
        if let Some(spell) = self.selected_spell {
            let (name, kind) = (&self.defs.spells[spell].name, self.defs.spells[spell].kind);
            if kind <= 1 {
                self.menu.add(Action::CastOnSelf, format!("Cast {name} on self"), "", [0; 2], [spell as i32, 0, 0]);
            }
            if let Some((x, y)) = ground.filter(|_| kind == 6) {
                self.menu.add(Action::CastOnGround, format!("Cast {name} on ground"), "", [x, y], [spell as i32, 0, 0]);
            }
        } else if let Some((x, y)) = ground.filter(|_| self.selected_item.is_none()) {
            self.menu.add(Action::Walk, "Walk here", "", [x, y], [0; 3]);
        }
    }

    /// With a spell or item in hand, lists only that. `kinds` are the spells that work on this target.
    /// `ids` get the spell or item in the first place that is negative. Returns whether something is in hand.
    fn list_in_hand(&mut self, [cast, use_on]: [Action; 2], kinds: &[i32], target: &str, at: [i32; 2], mut ids: [i32; 3]) -> bool {
        let held = self.selected_spell.or(self.selected_item);
        let Some(held) = held else { return false };
        if let Some(id) = ids.iter_mut().find(|id| **id < 0) {
            *id = held as i32;
        }
        if let Some(spell) = self.selected_spell {
            let spell = &self.defs.spells[spell];
            if kinds.contains(&spell.kind) {
                self.menu.add(cast, format!("Cast {} on", spell.name), target, at, ids);
            }
        } else {
            self.menu.add(use_on, format!("Use {} with", self.selected_item_name), target, at, ids);
        }
        true
    }

    fn list_player(&mut self, at: usize, in_wilderness: bool) {
        let (mine, player) = (self.me().level, self.players.at(at));
        let lead = if mine > 0 && player.level > 0 { mine - player.level } else { 0 };
        let target = format!("@whi@{} {}(level-{})", player.name, level_colour(lead, ""), player.level);
        let (place, index) = ([player.x, player.y], player.index as i32);
        if self.list_in_hand([Action::CastOnPlayer, Action::UseOnPlayer], &[1, 2], &target, place, [index, -1, 0]) {
            return;
        }
        let ids = [index, 0, 0];
        if in_wilderness && (place[1] - 64) / 128 + self.plane[1] + self.region[1] < 2203 {
            let action = if (0..5).contains(&lead) { Action::AttackPlayer } else { Action::AttackOtherPlayer };
            self.menu.add(action, "Attack", &target, place, ids);
        } else if self.members {
            self.menu.add(Action::Duel, "Duel with", &target, place, ids);
        }
        self.menu.add(Action::Trade, "Trade with", &target, place, ids);
        self.menu.add(Action::Follow, "Follow", &target, place, ids);
    }

    fn list_ground_item(&mut self, at: usize) {
        let item = &self.ground_items[at];
        let (place, id) = ([item.x, item.y], item.id as i32);
        let target = format!("@lre@{}", self.defs.items[item.id].name);
        if self.list_in_hand([Action::CastOnGroundItem, Action::UseOnGroundItem], &[3], &target, place, [id, -1, 0]) {
            return;
        }
        self.menu.add(Action::Take, "Take", &target, place, [id, 0, 0]);
        self.menu.add(Action::ExamineGroundItem, "Examine", &target, place, [id, 0, 0]);
    }

    fn list_npc(&mut self, at: usize) {
        let npc = self.npcs.at(at);
        let (place, index, id) = ([npc.x, npc.y], npc.index as i32, npc.npc);
        let def = &self.defs.npcs[id];
        let (attackable, command) = (def.attackable > 0, def.command.clone());
        let target = format!("@yel@{}", def.name);
        let level = (def.attack + def.defense + def.strength + def.hits) / 4;
        let lead = (self.stats.base[..4].iter().sum::<i32>() + 27) / 4 - level;
        if self.list_in_hand([Action::CastOnNpc, Action::UseOnNpc], &[2], &target, place, [index, -1, 0]) {
            return;
        }
        let ids = [index, 0, 0];
        if attackable {
            let action = if lead >= 0 { Action::AttackNpc } else { Action::AttackStrongerNpc };
            let target = format!("{target} {}(level-{level})", level_colour(lead, "@yel@"));
            self.menu.add(action, "Attack", &target, place, ids);
        }
        self.menu.add(Action::Talk, "Talk-to", &target, place, ids);
        if !command.is_empty() {
            self.menu.add(Action::NpcCommand, command, &target, place, ids);
        }
        self.menu.add(Action::ExamineNpc, "Examine", &target, place, [id as i32, 0, 0]);
    }

    fn list_wall(&mut self, at: usize) {
        let wall = &self.walls[at];
        let (place, id, direction) = ([wall.x, wall.y], wall.id, wall.direction);
        let def = &self.defs.wall_objects[id];
        let (command1, command2) = (def.command1.clone(), def.command2.clone());
        let target = format!("@cya@{}", def.name);
        if self.list_in_hand([Action::CastOnWall, Action::UseOnWall], &[4], &target, place, [direction, -1, 0]) {
            return;
        }
        if !command1.eq_ignore_ascii_case("WalkTo") {
            self.menu.add(Action::WallCommand1, command1, &target, place, [direction, 0, 0]);
        }
        if !command2.eq_ignore_ascii_case("Examine") {
            self.menu.add(Action::WallCommand2, command2, &target, place, [direction, 0, 0]);
        }
        self.menu.add(Action::ExamineWall, "Examine", &target, place, [id as i32, 0, 0]);
    }

    fn list_object(&mut self, at: usize) {
        let object = &self.objects[at];
        let (place, id, direction) = ([object.x, object.y], object.id, object.direction);
        let def = &self.defs.objects[id];
        let (command1, command2) = (def.command1.clone(), def.command2.clone());
        let target = format!("@cya@{}", def.name);
        let ids = [direction, id as i32, -1];
        if self.list_in_hand([Action::CastOnObject, Action::UseOnObject], &[5], &target, place, ids) {
            return;
        }
        if !command1.eq_ignore_ascii_case("WalkTo") {
            self.menu.add(Action::ObjectCommand1, command1, &target, place, ids);
        }
        if !command2.eq_ignore_ascii_case("Examine") {
            self.menu.add(Action::ObjectCommand2, command2, &target, place, ids);
        }
        self.menu.add(Action::ExamineObject, "Examine", &target, place, [id as i32, 0, 0]);
    }

    /// What can be done with whatever the mouse points at, such as "Attack Goblin". While the menu is open this is what it
    /// says, with where to click. For scripts.
    pub fn choices(&self) -> Vec<(String, Option<(i32, i32)>)> {
        let row = |at: usize| (self.menu.x + 4, self.menu.y + 22 + at as i32 * 15);
        self.menu.order.iter().filter_map(|&at| self.menu.items.get(at)).enumerate().map(|(at, choice)| {
            // Every second piece of "@yel@Goblin" is a colour.
            let target: String = choice.target.split('@').step_by(2).collect();
            (format!("{} {target}", choice.text).trim().to_owned(), self.menu.open.then(|| row(at)))
        }).collect()
    }

    /// Shows the first choice in the corner, and does it or opens the menu on a click.
    pub(super) fn offer_choices(&mut self) {
        let in_hand = self.selected_spell.or(self.selected_item).is_some();
        let menu = &mut self.menu;
        if in_hand {
            menu.add(Action::Cancel, "Cancel", "", [0; 2], [0; 3]);
        }
        menu.order = (0..menu.items.len()).collect();
        menu.order.sort_by_key(|&at| menu.items[at].action);
        menu.order.truncate(20);
        let Some(&first) = menu.order.first() else { return };
        let count = menu.order.len();
        let named = menu.order.iter().map(|&at| &menu.items[at].target).find(|target| !target.is_empty());
        let Choice { text, target, .. } = &menu.items[first];
        let hint = match named {
            _ if in_hand && count == 1 => Some("Choose a target".to_owned()),
            _ if in_hand => Some(format!("@whi@{text} {target}")),
            Some(named) => Some(format!("{named}: @whi@{text}")),
            None => None,
        };
        if let Some(mut hint) = hint {
            match count {
                1 => {}
                2 => hint += "@whi@ / 1 more option",
                _ => hint += &format!("@whi@ / {} more options", count - 1),
            }
            self.surface.draw_string(&hint, 6, 14, 1, 0xffff00);
        }
        let one_button = self.options.one_button;
        if self.click == 1 && (!one_button || count == 1) {
            self.click = 0;
            self.choose(first);
        } else if self.click == if one_button { 1 } else { 2 } {
            self.click = 0;
            let widest = self.menu.items.iter().take(count).map(|choice| {
                self.surface.text_width(&format!("{} {}", choice.text, choice.target), 1)
            }).max().unwrap_or(0);
            let menu = &mut self.menu;
            menu.open = true;
            menu.width = widest.max(self.surface.text_width("Choose option", 1)) + 5;
            menu.height = (count as i32 + 1) * 15;
            menu.x = (self.input.x - menu.width / 2).max(0);
            menu.y = (self.input.y - 7).max(0);
            if menu.x + menu.width > WIDTH - 2 {
                menu.x = WIDTH - 2 - menu.width;
            }
            if menu.y + menu.height > HEIGHT - 19 {
                menu.y = HEIGHT - 19 - menu.height;
            }
        }
    }

    pub(super) fn choose(&mut self, at: usize) {
        let Choice { action, at: [x, y], ids: [a, b, c], .. } = self.menu.items[at];
        let (map_x, map_y) = (x + self.region[0], y + self.region[1]);
        // People are placed in fine units, everything else in tiles.
        let person = ((x - 64) / 128, (y - 64) / 128);
        let index = a as usize;
        match action {
            Action::CastOnGroundItem | Action::UseOnGroundItem | Action::Take => {
                if !self.walk((x, y), (x, y), false, true) {
                    self.walk_anyway((x, y), (x, y), true, true);
                }
                let op = match action {
                    Action::CastOnGroundItem => ClientOp::CastGroundItem,
                    Action::UseOnGroundItem => ClientOp::UseWithGroundItem,
                    _ => ClientOp::GroundItemTake,
                };
                self.send_shorts(op, &[map_x, map_y, a, b]);
            }
            Action::CastOnWall | Action::UseOnWall | Action::WallCommand1 | Action::WallCommand2 => {
                self.walk_to_wall(x, y, a);
                let (op, held) = match action {
                    Action::CastOnWall => (ClientOp::CastWallObject, true),
                    Action::UseOnWall => (ClientOp::UseWithWallObject, true),
                    Action::WallCommand1 => (ClientOp::WallObjectCommand1, false),
                    _ => (ClientOp::WallObjectCommand2, false),
                };
                let mut w = rsc_proto::packet::Writer::new();
                w.u16(map_x).u16(map_y).u8(a);
                if held {
                    w.u16(b);
                }
                self.send(op, &w);
            }
            Action::CastOnObject | Action::UseOnObject => {
                self.walk_to_object(x, y, a, b as usize);
                let op = if action == Action::CastOnObject { ClientOp::CastObject } else { ClientOp::UseWithObject };
                self.send_shorts(op, &[map_x, map_y, c]);
            }
            Action::ObjectCommand1 | Action::ObjectCommand2 => {
                self.walk_to_object(x, y, a, b as usize);
                let first = action == Action::ObjectCommand1;
                let op = if first { ClientOp::ObjectCommand1 } else { ClientOp::ObjectCommand2 };
                self.send_shorts(op, &[map_x, map_y]);
            }
            Action::CastOnItem => self.send_shorts(ClientOp::CastInventoryItem, &[a, b]),
            Action::UseOnItem => self.send_shorts(ClientOp::UseWithInventoryItem, &[a, b]),
            Action::TakeOff => self.send_shorts(ClientOp::InventoryUnequip, &[a]),
            Action::Wear => self.send_shorts(ClientOp::InventoryWear, &[a]),
            Action::ItemCommand => self.send_shorts(ClientOp::InventoryCommand, &[a]),
            Action::Use => {
                self.selected_item = Some(index);
                self.tab = 0;
                self.selected_item_name.clone_from(&self.defs.items[self.inventory.slots[index].id].name);
            }
            Action::Drop => {
                self.send_shorts(ClientOp::InventoryDrop, &[a]);
                self.selected_item = None;
                self.tab = 0;
                let text = format!("Dropping {}", self.defs.items[self.inventory.slots[index].id].name);
                self.message(&text, Message::Border);
            }
            Action::CastOnNpc | Action::UseOnNpc | Action::CastOnPlayer | Action::UseOnPlayer => {
                self.walk_anyway(person, person, false, true);
                let op = match action {
                    Action::CastOnNpc => ClientOp::CastNpc,
                    Action::UseOnNpc => ClientOp::UseWithNpc,
                    Action::CastOnPlayer => ClientOp::CastPlayer,
                    _ => ClientOp::UseWithPlayer,
                };
                self.send_shorts(op, &[a, b]);
            }
            Action::AttackNpc | Action::AttackStrongerNpc | Action::Talk | Action::NpcCommand | Action::AttackPlayer
            | Action::AttackOtherPlayer => {
                self.walk_anyway(person, person, false, true);
                let op = match action {
                    Action::Talk => ClientOp::NpcTalk,
                    Action::NpcCommand => ClientOp::NpcCommand,
                    Action::AttackPlayer | Action::AttackOtherPlayer => ClientOp::PlayerAttack,
                    _ => ClientOp::NpcAttack,
                };
                self.send_shorts(op, &[a]);
            }
            Action::Duel => self.send_shorts(ClientOp::PlayerDuel, &[a]),
            Action::Trade => self.send_shorts(ClientOp::PlayerTrade, &[a]),
            Action::Follow => self.send_shorts(ClientOp::PlayerFollow, &[a]),
            Action::CastOnGround => {
                self.walk_anyway((x, y), (x, y), false, true);
                self.send_shorts(ClientOp::CastGround, &[map_x, map_y, a]);
            }
            Action::Walk => {
                self.walk_anyway((x, y), (x, y), false, false);
                if self.click_mark.time == -CLICK_MARK {
                    self.click_mark.time = CLICK_MARK;
                }
            }
            Action::CastOnSelf => self.send_shorts(ClientOp::CastSelf, &[a]),
            Action::ExamineGroundItem | Action::ExamineItem => self.examine(self.defs.items[index].description.clone()),
            Action::ExamineWall => self.examine(self.defs.wall_objects[index].description.clone()),
            Action::ExamineObject => self.examine(self.defs.objects[index].description.clone()),
            Action::ExamineNpc => self.examine(self.defs.npcs[index].description.clone()),
            Action::Cancel => (self.selected_item, self.selected_spell) = (None, None),
        }
        match action {
            Action::CastOnGroundItem | Action::CastOnWall | Action::CastOnObject | Action::CastOnItem | Action::CastOnNpc
            | Action::CastOnPlayer | Action::CastOnGround | Action::CastOnSelf => self.selected_spell = None,
            Action::UseOnGroundItem | Action::UseOnWall | Action::UseOnObject | Action::UseOnItem | Action::UseOnNpc
            | Action::UseOnPlayer => self.selected_item = None,
            _ => {}
        }
    }

    fn examine(&mut self, text: String) {
        self.message(&text, Message::Game);
    }

    fn walk_to_object(&mut self, mut x: i32, mut y: i32, direction: i32, id: usize) {
        let (mut width, mut height) = self.object_size(id, direction);
        // Doors and gates are used from the tiles on either side.
        let gate = matches!(self.defs.objects[id].kind, 2 | 3);
        if gate {
            match direction {
                0 => (x, width) = (x - 1, width + 1),
                2 => height += 1,
                4 => width += 1,
                6 => (y, height) = (y - 1, height + 1),
                _ => {}
            }
        }
        self.walk_anyway((x, y), (x + width - 1, y + height - 1), !gate, true);
    }
}
