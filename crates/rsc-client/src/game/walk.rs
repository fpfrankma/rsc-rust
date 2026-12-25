//! Asking the server to walk somewhere.

use super::{CLICK_MARK, ClickMark, Game};
use rsc_proto::{opcode::ClientOp, packet::Writer};

type Tile = (i32, i32);

impl Game {
    /// Walks to any tile from `low` to `high`, or next to them with `beside`. Returns whether there is a way.
    /// `action` says that the player wants to do something there.
    pub(super) fn walk(&mut self, low: Tile, high: Tile, beside: bool, action: bool) -> bool {
        let path = self.world.route((self.here[0], self.here[1]), low, high, beside);
        let found = path.is_some();
        if let Some(path) = path {
            self.send_path(path, action);
        }
        found
    }

    /// As [`Game::walk`], but with no way there it lets the server work something out.
    pub(super) fn walk_anyway(&mut self, low: Tile, high: Tile, beside: bool, action: bool) {
        let path = self.world.route((self.here[0], self.here[1]), low, high, beside);
        if path.is_some() || action {
            self.send_path(path.unwrap_or_else(|| vec![low]), action);
        }
    }

    pub(super) fn walk_to_wall(&mut self, x: i32, y: i32, direction: i32) {
        match direction {
            0 => self.walk_anyway((x, y - 1), (x, y), false, true),
            1 => self.walk_anyway((x - 1, y), (x, y), false, true),
            _ => self.walk_anyway((x, y), (x, y), true, true),
        }
    }

    /// Sends the first tile in full and up to 25 turns after it relative to that.
    fn send_path(&mut self, mut path: Vec<Tile>, action: bool) {
        let Some((x, y)) = path.pop() else { return };
        let (map_x, map_y) = (x + self.region[0], y + self.region[1]);
        if action && path.is_empty() && map_x % 5 == 0 {
            path.push((x, y));
        }
        let mut w = Writer::new();
        w.u16(map_x).u16(map_y);
        for (turn_x, turn_y) in path.into_iter().rev().take(25) {
            w.u8(turn_x - x).u8(turn_y - y);
        }
        self.send(if action { ClientOp::WalkAction } else { ClientOp::Walk }, &w);
        self.click_mark = ClickMark { x: self.input.x, y: self.input.y, time: -CLICK_MARK };
    }
}
