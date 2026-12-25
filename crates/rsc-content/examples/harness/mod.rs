//! Plays the lines of a script on the port, and writes down everything it sends, as ServerOracle does.

use rsc_content::prelude::*;
use std::collections::VecDeque;
use std::fmt::Write;
use std::path::Path;

#[global_allocator]
static MEMORY: Blocks = Blocks;

class! {
    /// What the server does with a login once its packet is read, without the ciphers.
    pub Join(JoinFields): LoginRequest, "ServerOracle$1" [] {
    }
    methods {
        LOGIN_REQUEST_LOGIN_VALIDATED: fn(&Obj, i32) = |this, response| Join::of(this).login_validated(response);
        LOGIN_REQUEST_LOADING_COMPLETE: fn(&Obj, &Player) = |this, player| Join::of(this).loading_complete(player);
    }
}
impl Join {
    fn login_validated(&self, response: i32) {
        self.get_channel().write_and_flush(&PacketBuilder::new().write_byte(response).to_packet().obj());
        if response > 1 && response != 25 {
            self.get_channel().close();
        }
    }
    fn loading_complete(&self, player: &Player) {
        self.get_channel().attached().f().player.get().set(player);
        if player.get_last_login() == 0 {
            player.set_initial_location(&Point::location(216, 744));
            player.set_changing_appearance(true);
        }
        player.set_client_version(203);
        player.set_client_limitations(&ClientLimitations::new(203));
        self.get_server().get_plugin_handler().handle_plugin_3(PlayerLoginTrigger::CLASS, player, &arr!([player.obj()]));
        ActionSender::send_login(player);
    }
}

fn who(link: &Channel) -> Player {
    let attached = link.attached();
    if attached.is_null() { null() } else { attached.player() }
}

fn bytes(hex: Option<&&str>) -> Vec<u8> {
    let hex = hex.copied().unwrap_or("");
    (0..hex.len() / 2).map(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap()).collect()
}

/// Puts a player next to the scenery at a place: on the nearest free tile from where it can be used.
fn stand(world: &World, player: &Player, x: i32, y: i32) {
    for ring in 1..=3 {
        for (dy, dx) in (-1..=ring).flat_map(|dy| (-1..=ring).map(move |dx| (dy, dx))) {
            if dx.max(dy) != ring && dx != -1 && dy != -1 || !world.within_world(x + dx, y + dy) {
                continue;
            }
            if world.get_tile_2(x + dx, y + dy).f().traversal_mask.get() & 64 != 0 {
                continue;
            }
            player.teleport(x + dx, y + dy);
            let object = player.get_view_area().get_game_object(&Point::new(x, y));
            if object.is_null() || player.at_object(&object) {
                return;
            }
        }
    }
    player.teleport(x, y);
}

fn react(auto: &mut i32, picks: &mut VecDeque<usize>, then: &mut VecDeque<Packet>, opcode: i32, body: &[u8]) {
    let mut choose = |of: u8| {
        *auto = auto.wrapping_mul(1_103_515_245).wrapping_add(12345);
        (*auto as u32 >> 16) as usize % of as usize
    };
    let mut add = |opcode, body: &[u8]| then.push_back(Packet::new(opcode, body.to_vec()));
    if opcode == 245 {
        add(116, &[picks.pop_front().map_or_else(|| choose(body[0]), |pick| pick % body[0] as usize) as u8]);
    } else if opcode == 101 && (1..128).contains(&body[0]) {
        // Two of something and one of it back, then something else.
        let (a, b) = (4 + 5 * choose(body[0]), 4 + 5 * choose(body[0]));
        for (deal, at) in [(236, a), (236, a), (221, a), (236, b), (221, b)] {
            add(deal, &[body[at], body[at + 1], 0, 0, body[at + 2], body[at + 3]]);
        }
        add(166, &[]);
    } else if opcode == 42 {
        add(23, &[0, 10, 0, 7, 0, 0, 0, 0]);
        if body[0] != 0 {
            add(22, &[body[2], body[3], 0, 2, 0, 0, 0, 0]);
        }
        add(22, &[0, 10, 0, 3, 0, 0, 0, 0]);
        add(212, &[]);
    }
}

pub struct Play {
    server: Server,
    now: i64,
    links: Vec<Option<Channel>>,
    /// Slots that answer menus and use shops and banks by themselves, one packet a tick: what the next choice comes from.
    auto: [i32; 16],
    later: [VecDeque<Packet>; 16],
    /// What to answer in the next menus, before anything is left to chance.
    picks: [VecDeque<usize>; 16],
    /// What the server sent, a line for each packet.
    pub out: String,
}

impl Play {
    /// `files` is the original server's folder, and `seed` is for the dice.
    pub fn new(files: &Path, members: bool, seed: i64) -> Self {
        set_files(folder(files));
        let now = 1_767_614_400_000;
        System::set_time(Some(now));
        // All dice are one, as in the original once it is patched.
        Random::new().set_seed(1);
        let server = Server::new(|config| config.f().member_world.set(members), |server| Store::new(server).up(), rsc_content::scripts());
        Random::new().set_seed(seed);
        Self { server, now, links: vec![None; 16], auto: [0; 16], later: Default::default(), picks: Default::default(), out: String::new() }
    }

    /// Leaves one npc of each kind, which makes ticks several times as fast.
    #[cfg(explore)]
    pub fn thin_out(&self) {
        let (world, mut seen) = (self.server.get_world(), std::collections::HashSet::new());
        for npc in world.get_npcs().each().collect::<Vec<_>>() {
            if !seen.insert(npc.get_id()) {
                npc.get_stat_restoration_event().stop();
                world.unregister_npc(&npc);
            }
        }
    }

    pub fn step(&mut self, line: &str) {
        let words: Vec<&str> = line.split(' ').collect();
        if words[0] == "tick" {
            for _ in 0..words.get(1).map_or(1, |n| n.parse().unwrap()) {
                self.tick();
            }
            return;
        }
        let slot: usize = words[1].parse().unwrap();
        if words[0] == "join" {
            return self.join(slot, &Str::from(words[2]));
        }
        if words[0] == "back" {
            // Only if they have left.
            return if self.links[slot].as_ref().is_none_or(|link| who(link).is_null()) { self.join(slot, &Str::from(words[2])) };
        }
        let link = self.links[slot].clone().unwrap();
        if words[0] == "send" {
            return link.received(&Packet::new(words[2].parse().unwrap(), bytes(words.get(3))));
        }
        if words[0] == "auto" {
            self.auto[slot] = words[2].parse().unwrap();
            self.picks[slot].clear();
            return;
        }
        if words[0] == "pick" {
            return self.picks[slot].extend(words[2..].iter().map(|n| n.parse::<usize>().unwrap()));
        }
        if words[0] == "drop" {
            return link.close();
        }
        // Nobody before they are in the game and after they have left.
        let player = who(&link);
        if player.is_null() {
            return;
        }
        let n: Vec<i32> = words[2..].iter().filter_map(|w| w.parse().ok()).collect();
        // A packet about somebody, with more after their number.
        let at = |index: i32| {
            let mut body = (index as u16).to_be_bytes().to_vec();
            body.extend(bytes(words.get(4)));
            link.received(&Packet::new(n[0], body));
        };
        let world = self.server.get_world();
        let npcs = |id: i32| world.get_npcs().each().filter(move |npc| npc.get_id() == id);
        // The first of the nearest is meant by an npc's number.
        let far = |npc: &Npc| (npc.get_x() - player.get_x()).abs().max((npc.get_y() - player.get_y()).abs());
        match words[0] {
            "visit" => {
                let all: Vec<Npc> = npcs(n[0]).collect();
                if !all.is_empty() {
                    let npc = &all[n[1] as usize % all.len()];
                    player.teleport(npc.get_x(), npc.get_y());
                }
            }
            "npc" => {
                if let Some(npc) = npcs(n[1]).min_by_key(far) {
                    at(npc.get_index());
                }
            }
            "other" => {
                let other = who(self.links[n[1] as usize].as_ref().unwrap());
                if !other.is_null() {
                    at(other.get_index());
                }
            }
            "stand" => stand(&world, &player, n[0], n[1]),
            "clear" => {
                let inventory = player.get_carried_items().get_inventory();
                for item in inventory.get_items().all() {
                    inventory.remove(&item, true);
                }
            }
            "note" => {
                let (cache, key, what) = (player.get_cache(), Str::from(words[2]), words[3]);
                match (what, what.strip_suffix('L')) {
                    ("-", _) => cache.remove(&key),
                    ("true" | "false", _) => cache.store(&key, Some(what == "true")),
                    (_, Some(long)) => cache.store_string_long(&key, long.parse().unwrap()),
                    _ => what.parse().map_or_else(|_| cache.store_string_string(&key, &Str::from(what)), |n| cache.set(&key, n)),
                }
            }
            "weak" => {
                // One hit from death.
                if let Some(npc) = npcs(n[0]).min_by_key(far) {
                    npc.get_skills().set_level(3, 1);
                }
            }
            "meet" => {
                // Somebody whom only a script brings, unless they are here.
                if npcs(n[0]).map(|npc| far(&npc)).min().is_none_or(|far| far > 8) {
                    Functions::addnpc_int_int_int_int_player(n[0], player.get_x(), player.get_y(), 300_000, &player);
                }
            }
            "tired" => player.set_fatigue(n[0]),
            "points" => player.set_quest_points(n[0]),
            "thing" => {
                let place = Point::location(n[1], n[2]);
                world.register_game_object(&GameObject::new_5(&world, &place, n[0], n[3], n[4]));
            }
            "tele" => player.teleport(n[0], n[1]),
            "give" => drop(player.get_carried_items().get_inventory().add(&Item::new_int_int(n[0], n[1]))),
            "bank" => drop(player.get_bank().add_2(&Item::new_int_int(n[0], n[1]), false)),
            "level" => player.get_skills().set_level_to(n[0], n[1]),
            "current" => player.get_skills().set_level(n[0], n[1]),
            "quest" => player.update_quest_stage(n[0], n[1]),
            _ => panic!("{line}"),
        }
    }

    fn tick(&mut self) {
        // Clients say that they are still there every five seconds or so.
        if self.server.get_current_tick() % 8 == 0 {
            self.links.iter().flatten().filter(|l| !who(l).is_null()).for_each(|l| l.received(&Packet::new(67, vec![])));
        }
        for slot in 0..16 {
            if let Some(next) = self.later[slot].pop_front() {
                self.links[slot].as_ref().unwrap().received(&next);
            }
        }
        self.server.get_login_executor().run();
        self.now += 640;
        System::set_time(Some(self.now));
        self.server.tick();
        writeln!(self.out, "tick {}", self.server.get_current_tick()).unwrap();
        for (slot, link) in self.links.iter().enumerate() {
            for packet in link.iter().flat_map(|l| l.sent()) {
                write!(self.out, "{slot} {} ", packet.get_id()).unwrap();
                packet.bytes().iter().for_each(|b| write!(self.out, "{b:02x}").unwrap());
                self.out.push('\n');
                if self.auto[slot] != 0 {
                    react(&mut self.auto[slot], &mut self.picks[slot], &mut self.later[slot], packet.get_id(), &packet.bytes());
                }
            }
        }
    }

    fn join(&mut self, slot: usize, name: &Str) {
        let (server, address) = (&self.server, s("127.0.0.1"));
        let database = server.get_database();
        if !database.player_exists_string(name) {
            database.create_player(name, &s(""), &DataConversions::hash_password(&s("x"), &null()), self.now / 1000, &address);
        }
        let link = Channel::new(server, &address);
        self.links[slot] = Some(link.clone());
        let join = Join::create();
        LoginRequest::init_8(&join, server, &link, name, &s("x"), true, 203, false, &null());
        server.get_login_executor().add(&join);
    }
}
