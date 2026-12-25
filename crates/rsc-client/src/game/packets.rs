//! What each packet from the server changes.

use super::{Game, Message, SCRATCH, Slot, Stack, Welcome, character::{Cast, Target}, view::{Bubble, FLIGHT, GroundItem}};
use rsc_proto::{bits::BitReader, chat, name, opcode::{ClientOp, ServerOp}, packet::{Reader, Writer}};
use std::error::Error;

type Outcome<T = ()> = Result<T, Box<dyn Error>>;

/// Stands for "nothing here any more" in the object list.
const NO_OBJECT: i32 = 60000;
const NO_WALL: i32 = 65535;
const REGION_REMOVED: i32 = 255;

fn stacks(r: &mut Reader) -> Outcome<Vec<Stack>> {
    let count = r.u8()?;
    (0..count).map(|_| Ok(Stack { id: r.u16()? as usize, count: r.i32()? })).collect()
}

/// Reads who of the `known` characters moved, turned or left.
fn moves(bits: &mut BitReader, cast: &mut Cast, known: &[usize]) -> Outcome {
    for position in 0..bits.take(8)? as usize {
        let index = *known.get(position).ok_or("more characters than are in view")?;
        let character = cast.get_mut(index).ok_or("moved a stranger")?;
        if bits.flag()? {
            if !bits.flag()? {
                character.step(bits.take(3)?);
            } else if bits.peek(2)? == 3 {
                bits.take(2)?;
                continue;
            } else {
                character.next_facing = bits.take(4)?;
            }
        }
        cast.here.push(index);
    }
    Ok(())
}

impl Game {
    /// Handles one packet. An error means the packet made no sense.
    pub(super) fn handle(&mut self, op: ServerOp, body: &[u8]) -> Outcome {
        let mut r = Reader::new(body);
        match op {
            ServerOp::Message => self.server_message(&r.rest_text()),
            ServerOp::CloseConnection => self.close_connection(),
            ServerOp::LogoutDeny => {
                self.logout_time = 0;
                self.message("@cya@Sorry, you can't logout at the moment", Message::Game);
            }
            ServerOp::FriendList | ServerOp::FriendStatusChange | ServerOp::IgnoreList | ServerOp::PrivacySettings
            | ServerOp::FriendMessage => self.handle_social(op, &mut r)?,
            ServerOp::RegionPlayers => self.players_moved(body)?,
            ServerOp::RegionNpcs => self.npcs_moved(body)?,
            ServerOp::RegionPlayerUpdate => self.players_changed(&mut r)?,
            ServerOp::RegionNpcUpdate => self.npcs_changed(&mut r)?,
            ServerOp::RegionGroundItems => self.ground_items_changed(&mut r)?,
            ServerOp::RegionObjects => self.objects_changed(&mut r)?,
            ServerOp::RegionWallObjects => self.walls_changed(&mut r)?,
            ServerOp::RegionEntityUpdate => {
                while r.left() >= 4 {
                    let (x, y) = ((self.here[0] + r.i16()?) >> 3, (self.here[1] + r.i16()?) >> 3);
                    self.ground_items.retain(|item| (item.x >> 3, item.y >> 3) != (x, y));
                    self.drop_objects(|placed| (placed.x >> 3, placed.y >> 3) == (x, y));
                    self.drop_walls(|placed| (placed.x >> 3, placed.y >> 3) == (x, y));
                }
            }
            ServerOp::WorldInfo => {
                self.new_world = true;
                self.my_index = r.u16()? as usize;
                self.plane = [r.u16()?, r.u16()?];
                self.floor = r.u16()?;
                self.plane[1] -= self.floor * r.u16()?;
            }

            ServerOp::InventoryItems => {
                let count = r.u8()? as usize;
                for at in 0..count {
                    let slot = self.read_slot(&mut r)?;
                    *self.inventory.slots.get_mut(at).ok_or("no such slot")? = slot;
                }
                self.inventory.count = count;
            }
            ServerOp::InventoryItemUpdate => {
                let index = r.u8()? as usize;
                let slot = self.read_slot(&mut r)?;
                *self.inventory.slots.get_mut(index).ok_or("no such slot")? = slot;
                self.inventory.count = self.inventory.count.max(index + 1);
            }
            ServerOp::InventoryItemRemove => {
                let index = r.u8()? as usize;
                let count = self.inventory.count.saturating_sub(1);
                self.inventory.count = count;
                if index < count {
                    self.inventory.slots.copy_within(index + 1..=count, index);
                }
            }

            ServerOp::PlayerStatList => {
                for level in self.stats.current.iter_mut().chain(&mut self.stats.base) {
                    *level = r.u8()?;
                }
                for experience in &mut self.stats.experience {
                    *experience = r.i32()?;
                }
                self.stats.quest_points = r.u8()?;
            }
            ServerOp::PlayerStatUpdate => {
                let skill = r.u8()? as usize;
                *self.stats.current.get_mut(skill).ok_or("no such skill")? = r.u8()?;
                self.stats.base[skill] = r.u8()?;
                self.stats.experience[skill] = r.i32()?;
            }
            ServerOp::PlayerStatExperienceUpdate => {
                let skill = r.u8()? as usize;
                *self.stats.experience.get_mut(skill).ok_or("no such skill")? = r.i32()?;
            }
            ServerOp::PlayerStatEquipmentBonus => {
                for bonus in &mut self.stats.equipment {
                    *bonus = r.u8()?;
                }
            }
            ServerOp::PlayerStatFatigue => self.stats.fatigue = r.u16()?,
            ServerOp::PlayerStatFatigueAsleep => self.sleeping_fatigue = r.u16()?,
            ServerOp::PlayerQuestList => {
                for done in &mut self.stats.quests_done {
                    *done = r.u8()? == 1;
                }
            }
            ServerOp::PrayerStatus => {
                for i in 0..r.left() {
                    let on = r.u8()? == 1;
                    let was = std::mem::replace(self.prayers.get_mut(i).ok_or("no such prayer")?, on);
                    if on != was {
                        self.play(if on { "prayeron" } else { "prayeroff" });
                    }
                }
            }
            ServerOp::GameSettings => {
                self.options.auto_camera = r.u8()? == 1;
                self.options.one_button = r.u8()? == 1;
                self.options.sound_off = r.u8()? == 1;
            }

            ServerOp::PlayerDied => self.death_time = 250,
            ServerOp::Appearance => self.choosing_looks = true,
            ServerOp::Sound => self.play(&r.rest_text()),
            ServerOp::TeleportBubble => {
                if self.bubbles.len() < 50 {
                    let kind = r.u8()?;
                    let (x, y) = (self.here[0] + r.i8()?, self.here[1] + r.i8()?);
                    self.bubbles.push(Bubble { kind, time: 0, x, y });
                }
            }
            ServerOp::SystemUpdate => self.system_update = r.u16()? * 32,

            ServerOp::Welcome => {
                if !self.welcomed {
                    self.welcome = Some(Welcome {
                        last_ip: r.i32()?,
                        last_days: r.u16()?,
                        recovery_days: r.u8()?,
                        unread: r.u16()?,
                    });
                    self.welcomed = true;
                }
            }
            ServerOp::ServerMessage | ServerOp::ServerMessageOnTop => {
                self.notice = Some((r.rest_text(), op == ServerOp::ServerMessageOnTop));
            }
            ServerOp::OptionList => {
                let count = r.u8()?;
                self.choices.list = (0..count).map(|_| {
                    let len = r.u8()? as usize;
                    r.text(len)
                }).collect::<Result<_, _>>()?;
                self.choices.open = true;
            }
            ServerOp::OptionListClose => self.choices.open = false,

            ServerOp::SleepOpen => {
                if !self.sleeping {
                    self.sleeping_fatigue = self.stats.fatigue;
                }
                self.sleeping = true;
                self.input.clear_line();
                self.surface.read_sleep_word(SCRATCH + 1, body);
                self.sleep_status = None;
            }
            ServerOp::SleepClose => self.sleeping = false,
            ServerOp::SleepIncorrect => self.sleep_status = Some("Incorrect - Please wait..."),

            ServerOp::ShopOpen => self.open_shop(&mut r)?,
            ServerOp::ShopClose => self.shop.open = false,
            ServerOp::BankOpen => {
                self.bank.open = true;
                let count = r.u8()?;
                self.bank.limit = r.u8()? as usize;
                self.bank.stored = (0..count).map(|_| {
                    Ok(Stack { id: r.u16()? as usize, count: r.count()? })
                }).collect::<Outcome<_>>()?;
                self.merge_bank();
            }
            ServerOp::BankUpdate => {
                let slot = r.u8()? as usize;
                let stack = Stack { id: r.u16()? as usize, count: r.count()? };
                let stored = &mut self.bank.stored;
                if stack.count == 0 {
                    if slot < stored.len() {
                        stored.remove(slot);
                    }
                } else {
                    if slot >= stored.len() {
                        stored.resize(slot + 1, Stack::default());
                    }
                    stored[slot] = stack;
                }
                self.merge_bank();
            }
            ServerOp::BankClose => self.bank.open = false,

            ServerOp::TradeOpen | ServerOp::DuelOpen => {
                let index = r.u16()? as usize;
                let partner = self.players.get(index).map(|player| player.name.clone());
                let deal = if op == ServerOp::DuelOpen { &mut self.duel } else { &mut self.trade };
                if let Some(partner) = partner {
                    deal.partner = partner;
                }
                deal.open = true;
                deal.unaccept();
                deal.mine.clear();
                deal.theirs.clear();
                deal.rules = [false; 4];
            }
            ServerOp::TradeClose => (self.trade.open, self.trade.confirming) = (false, false),
            ServerOp::DuelClose => (self.duel.open, self.duel.confirming) = (false, false),
            ServerOp::TradeItems | ServerOp::DuelUpdate => {
                let deal = if op == ServerOp::DuelUpdate { &mut self.duel } else { &mut self.trade };
                deal.theirs = stacks(&mut r)?;
                deal.unaccept();
            }
            ServerOp::DuelSettings => {
                for rule in &mut self.duel.rules {
                    *rule = r.u8()? == 1;
                }
                self.duel.unaccept();
            }
            ServerOp::TradeRecipientStatus => self.trade.partner_accepted = r.u8()? == 1,
            ServerOp::TradeStatus => self.trade.accepted = r.u8()? == 1,
            ServerOp::DuelOpponentAccepted => self.duel.partner_accepted = r.u8()? == 1,
            ServerOp::DuelAccepted => self.duel.accepted = r.u8()? == 1,
            ServerOp::TradeConfirmOpen | ServerOp::DuelConfirmOpen => {
                let duel = op == ServerOp::DuelConfirmOpen;
                let deal = if duel { &mut self.duel } else { &mut self.trade };
                (deal.confirming, deal.confirmed, deal.open) = (true, false, false);
                deal.confirm_partner = name::decode(r.i64()?);
                deal.confirm_theirs = stacks(&mut r)?;
                deal.confirm_mine = stacks(&mut r)?;
                if duel {
                    for rule in &mut deal.confirm_rules {
                        *rule = r.u8()? != 0;
                    }
                }
            }
        }
        Ok(())
    }

    /// The top bit of the id says that the item is worn.
    fn read_slot(&self, r: &mut Reader) -> Outcome<Slot> {
        let id = r.u16()?;
        let (id, worn) = ((id & 0x7fff) as usize, id & 0x8000 != 0);
        let item = self.defs.items.get(id).ok_or("no such item")?;
        Ok(Slot { id, worn, count: if item.stackable == 0 { r.count()? } else { 1 } })
    }

    // People

    fn players_moved(&mut self, body: &[u8]) -> Outcome {
        let known = std::mem::take(&mut self.players.here);
        let mut bits = BitReader::new(body);
        let (x, y, facing) = (bits.take(11)?, bits.take(13)?, bits.take(4)?);
        // The map moves everyone who was in view, so they have to be there for it.
        self.players.here.clone_from(&known);
        let moved = self.load_region(x, y);
        self.players.here.clear();
        self.here = [x - self.region[0], y - self.region[1]];
        let at = self.here.map(|tile| tile * 128 + 64);
        if moved? {
            let me = self.me_mut();
            (me.path_end, me.walked, me.path[0]) = (0, 0, at);
            [me.x, me.y] = at;
        }
        if !self.players.holds(self.my_index) {
            return Err("no such player".into());
        }
        self.players.arrive(&known, self.my_index, at, facing);
        moves(&mut bits, &mut self.players, known.get(1..).unwrap_or_default())?;
        let mut unknown = Vec::new();
        while bits.left() > 24 {
            let index = bits.take(11)? as usize;
            let (dx, dy) = (bits.signed(5)?, bits.signed(5)?);
            let (facing, seen) = (bits.take(4)?, bits.flag()?);
            let at = [(self.here[0] + dx) * 128 + 64, (self.here[1] + dy) * 128 + 64];
            self.players.arrive(&known, index, at, facing);
            if !seen {
                unknown.push(index);
            }
        }
        if !unknown.is_empty() {
            let mut w = Writer::new();
            w.u16(unknown.len() as i32);
            for player in unknown.iter().filter_map(|&index| self.players.get(index)) {
                w.u16(player.index as i32).u16(player.version);
            }
            self.send(ClientOp::KnownPlayers, &w);
        }
        Ok(())
    }

    fn npcs_moved(&mut self, body: &[u8]) -> Outcome {
        let known = std::mem::take(&mut self.npcs.here);
        let mut bits = BitReader::new(body);
        moves(&mut bits, &mut self.npcs, &known)?;
        while bits.left() > 34 {
            let index = bits.take(12)? as usize;
            let (dx, dy, facing) = (bits.signed(5)?, bits.signed(5)?, bits.take(4)?);
            let mut kind = bits.take(10)? as usize;
            if kind >= self.defs.npcs.len() {
                kind = 24;
            }
            let at = [(self.here[0] + dx) * 128 + 64, (self.here[1] + dy) * 128 + 64];
            self.npcs.arrive(&known, index, at, facing).npc = kind;
        }
        Ok(())
    }

    fn players_changed(&mut self, r: &mut Reader) -> Outcome {
        for _ in 0..r.u16()? {
            let index = r.u16()? as usize;
            if !self.players.holds(index) {
                return Err("no such player".into());
            }
            let me = index == self.my_index;
            let kind = r.u8()?;
            let player = self.players.get_mut(index);
            match kind {
                0 => {
                    let item = r.u16()? as usize;
                    if item >= self.defs.items.len() {
                        return Err("no such item".into());
                    }
                    if let Some(player) = player {
                        (player.bubble_item, player.bubble_time) = (item, 150);
                    }
                }
                1 | 6 => {
                    let len = r.u8()? as usize;
                    let text = chat::decode(r.bytes(len)?);
                    let Some(player) = player else { continue };
                    let chat = kind == 1;
                    if chat && self.ignored.contains(&player.hash) {
                        continue;
                    }
                    let text = if chat { self.filter.filter(&text) } else { text };
                    let line = format!("{}: {text}", player.name);
                    player.say(text);
                    if chat {
                        self.message(&line, Message::Chat);
                    } else if me {
                        self.message(&line, Message::Quest);
                    }
                }
                2 => {
                    let (damage, health, max) = (r.u8()?, r.u8()?, r.u8()?);
                    let Some(player) = player else { continue };
                    player.hurt(damage, health, max);
                    if me {
                        (self.stats.current[3], self.stats.base[3]) = (health, max);
                        (self.welcome, self.notice) = (None, None);
                    }
                }
                3 | 4 => {
                    let (projectile, target) = (r.u16()?, r.u16()? as usize);
                    let target = if kind == 3 { Target::Npc(target) } else { Target::Player(target) };
                    if let Some(player) = player {
                        player.projectile = projectile;
                        (player.projectile_target, player.projectile_time) = (Some(target), FLIGHT);
                    }
                }
                5 => {
                    let Some(player) = player else {
                        // Not the size of what is there, but it is what the original skips.
                        r.bytes(14)?;
                        let len = r.u8()? as usize;
                        r.bytes(len)?;
                        continue;
                    };
                    player.version = r.u16()?;
                    player.hash = r.i64()?;
                    player.name = name::decode(player.hash);
                    player.worn = [0; 12];
                    for slot in 0..r.u8()? as usize {
                        *player.worn.get_mut(slot).ok_or("wears too much")? = r.u8()?;
                    }
                    (player.hair, player.top, player.bottom, player.skin) = (r.u8()?, r.u8()?, r.u8()?, r.u8()?);
                    (player.level, player.skull) = (r.u8()?, r.u8()? == 1);
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn npcs_changed(&mut self, r: &mut Reader) -> Outcome {
        for _ in 0..r.u16()? {
            let index = r.u16()? as usize;
            if !self.npcs.holds(index) {
                return Err("no such character".into());
            }
            match r.u8()? {
                1 => {
                    let (target, len) = (r.u16()? as usize, r.u8()? as usize);
                    let text = chat::decode(r.bytes(len)?);
                    let Some(npc) = self.npcs.get_mut(index) else { continue };
                    let line = format!("@yel@{}: {text}", self.defs.npcs[npc.npc].name);
                    npc.say(text);
                    if target == self.my_index {
                        self.message(&line, Message::Quest);
                    }
                }
                2 => {
                    let (damage, health, max) = (r.u8()?, r.u8()?, r.u8()?);
                    if let Some(npc) = self.npcs.get_mut(index) {
                        npc.hurt(damage, health, max);
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    // Things on the map

    /// Reads the tile that a change is about, relative to the player.
    fn near_tile(&self, r: &mut Reader) -> Outcome<(i32, i32)> {
        Ok((self.here[0] + r.i8()?, self.here[1] + r.i8()?))
    }

    fn ground_items_changed(&mut self, r: &mut Reader) -> Outcome {
        while !r.is_empty() {
            if r.clone().u8()? == REGION_REMOVED {
                r.u8()?;
                let (x, y) = self.near_tile(r)?;
                self.ground_items.retain(|item| (item.x >> 3, item.y >> 3) != (x >> 3, y >> 3));
                continue;
            }
            let id = r.u16()?;
            let (x, y) = self.near_tile(r)?;
            let (id, gone) = ((id & 0x7fff) as usize, id & 0x8000 != 0);
            if gone {
                if let Some(at) = self.ground_items.iter().position(|item| (item.x, item.y, item.id) == (x, y, id)) {
                    self.ground_items.remove(at);
                }
                continue;
            }
            if id >= self.defs.items.len() {
                return Err("no such item".into());
            }
            let table = self.objects.iter().find(|placed| (placed.x, placed.y) == (x, y));
            let height = table.map_or(0, |placed| self.defs.objects[placed.id].elevation);
            self.ground_items.push(GroundItem { x, y, id, height });
        }
        Ok(())
    }

    fn objects_changed(&mut self, r: &mut Reader) -> Outcome {
        while !r.is_empty() {
            if r.clone().u8()? == REGION_REMOVED {
                r.u8()?;
                let (x, y) = self.near_tile(r)?;
                self.drop_objects(|placed| (placed.x >> 3, placed.y >> 3) == (x >> 3, y >> 3));
                continue;
            }
            let id = r.u16()?;
            let (x, y) = self.near_tile(r)?;
            self.drop_objects(|placed| (placed.x, placed.y) == (x, y));
            if id != NO_OBJECT {
                if id as usize >= self.defs.objects.len() {
                    return Err("no such object".into());
                }
                self.add_object(x, y, id as usize);
            }
        }
        Ok(())
    }

    fn walls_changed(&mut self, r: &mut Reader) -> Outcome {
        while !r.is_empty() {
            if r.clone().u8()? == REGION_REMOVED {
                r.u8()?;
                let (x, y) = self.near_tile(r)?;
                self.drop_walls(|placed| (placed.x >> 3, placed.y >> 3) == (x >> 3, y >> 3));
                continue;
            }
            let id = r.u16()?;
            let (x, y) = self.near_tile(r)?;
            let direction = r.i8()?;
            self.drop_walls(|placed| (placed.x, placed.y, placed.direction) == (x, y, direction));
            if id != NO_WALL {
                if id as usize >= self.defs.wall_objects.len() {
                    return Err("no such wall object".into());
                }
                self.add_wall(x, y, id as usize, direction);
            }
        }
        Ok(())
    }
}
