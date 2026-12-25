//! The game itself: what the player sees and does, on top of the renderer and the protocol.

mod bank;
mod character;
mod deal;
mod dialogs;
mod join;
mod load;
mod looks;
mod menu;
mod names;
#[cfg(test)]
mod oracle;
mod packets;
mod paint;
mod play;
mod shop;
mod social;
mod tabs;
mod view;
mod walk;

use crate::{
    filter::Filter, model::Model, net::{Connection, Transport}, panel::Panel, random::Random, scene::Scene,
    surface::Surface, world::World,
};
use bank::Bank;
use character::{Cast, Character};
use deal::Deal;
use join::{Join, Login};
use looks::Looks;
use menu::Menu;
use rsc_cache::{archive::Archive, defs::Definitions};
use rsc_proto::{opcode::ClientOp, packet::Writer, rsa::Key as RsaKey};
use shop::Shop;
use social::Friend;
use std::{collections::VecDeque, io, ops::Range, sync::Arc};
use view::{Bubble, Frames, GroundItem, Placed};

pub const WIDTH: i32 = 512;
/// The 3D view. Another 12 rows below it hold the chat tabs.
pub const HEIGHT: i32 = 334;

/// Sprite slots. Characters start at 0 and the pictures of [`crate::panel`] at 2100.
const MEDIA: usize = 2000;
const ITEMS: usize = 2150;
const LOGO: usize = 3150;
const PROJECTILES: usize = 3160;
const SCRATCH: usize = 3210;
/// How long the cross stays where the player clicked.
const CLICK_MARK: i32 = 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Backspace,
    Enter,
    Tab,
    Left,
    Right,
    /// Draws every other line only, for slow computers.
    F1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Left = 1,
    Right = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    All,
    Chat,
    Quest,
    Private,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Message {
    Chat,
    Game,
    Border,
    Quest,
    Private,
}

/// What a name or message is being typed for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ask {
    Friend,
    Ignored,
    Message(i64),
}

#[derive(Debug, Clone, Copy, Default)]
struct Slot {
    id: usize,
    worn: bool,
    count: i32,
}

/// What the player carries. Slots past the count keep what was in them, which an open menu may still refer to.
#[derive(Debug)]
struct Inventory {
    /// A few more than the 30 that are drawn.
    slots: [Slot; 35],
    count: usize,
}

impl std::ops::Deref for Inventory {
    type Target = [Slot];

    fn deref(&self) -> &[Slot] {
        &self.slots[..self.count]
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct Stack {
    id: usize,
    count: i32,
}

#[derive(Debug, Clone, Copy)]
struct Welcome {
    last_ip: i32,
    last_days: i32,
    /// 200 is never and 201 is not worth a mention.
    recovery_days: i32,
    /// One more than the number of messages, or 0 to leave them out.
    unread: i32,
}

#[derive(Default)]
struct Input {
    x: i32,
    y: i32,
    held: i32,
    /// The button that went down since the last tick.
    pressed: i32,
    idle: i32,
    left: bool,
    right: bool,
    line: String,
    line_done: String,
    message: String,
    message_done: String,
}

impl Input {
    fn clear_line(&mut self) {
        self.line.clear();
        self.line_done.clear();
    }

    fn clear_message(&mut self) {
        self.message.clear();
        self.message_done.clear();
    }
}

#[derive(Clone, Copy, Default)]
struct ClickMark {
    x: i32,
    y: i32,
    /// Counts down for a walk and up for anything else.
    time: i32,
}

struct Camera {
    x: i32,
    y: i32,
    sway: [i32; 2],
    sway_step: [i32; 2],
    sway_time: i32,
    rotation: i32,
    zoom: i32,
    /// The eighth of a turn that the automatic camera wants.
    angle: i32,
    turning: i32,
}

#[derive(Clone, Copy)]
struct Options {
    auto_camera: bool,
    one_button: bool,
    sound_off: bool,
}

struct Chat {
    tab: Tab,
    flash: [i32; 4],
    /// The newest lines, with how long each still shows.
    recent: [(String, i32); 5],
    panel: Panel,
    history: usize,
    input: usize,
    quest: usize,
    private: usize,
}

struct Stats {
    current: [i32; 18],
    base: [i32; 18],
    experience: [i32; 18],
    equipment: [i32; 5],
    quest_points: i32,
    quests_done: [bool; 50],
    fatigue: i32,
}

#[derive(Default)]
struct Choices {
    open: bool,
    list: Vec<String>,
}

#[derive(Default)]
struct Report {
    /// 1 picks the rule and 2 the player.
    step: i32,
    offence: i32,
    mute: bool,
}

/// Notices programs that read the small map: they see it far steadier than a person does.
#[derive(Default)]
struct MapCheck {
    compass: i32,
    steady: i32,
    wobbly: i32,
    time: i32,
    /// The next sleep word says whether this is so.
    natural: bool,
}

/// One 8-bit mu-law sample as 16-bit sound.
fn decode_sample(sample: u8) -> i16 {
    let sample = !sample;
    let size = (((i16::from(sample & 15) << 3) + 132) << (sample >> 4 & 7)) - 132;
    if sample & 0x80 != 0 { -size } else { size }
}

/// Opens a connection to the server.
pub type Connect = Box<dyn FnMut() -> io::Result<Box<dyn Transport>>>;

pub struct Setup {
    pub members: bool,
    pub seed: i64,
    pub key: RsaKey,
    pub connect: Connect,
}

pub struct Game {
    defs: Arc<Definitions>,
    members: bool,
    filter: Filter,
    sound_files: Option<Archive>,
    sounds: VecDeque<Vec<u8>>,
    pub surface: Surface,
    scene: Scene,
    world: World,
    models: Vec<Model>,
    random: Random,
    experience_table: [i32; 99],

    key: RsaKey,
    connect: Connect,
    connection: Option<Connection>,
    join: Option<Join>,
    login: Login,
    logged_in: bool,
    moderator: bool,
    /// Tries left to connect. After a refused reconnection these count for the next login too, as in the original.
    retries: i32,
    /// Ticks since the last send, ping and packet.
    unsent_time: i32,
    ping_time: i32,
    silence: i32,
    /// The connection failed, which counts from the next tick on.
    broken: bool,

    timer: i32,
    input: Input,
    click: i32,
    clicks: VecDeque<[i32; 2]>,
    /// Holding the button over an offer repeats the click.
    hold_time: i32,
    repeat: i32,
    interlace: bool,

    players: Cast,
    npcs: Cast,
    nobody: Character,
    my_index: usize,
    objects: Vec<Placed>,
    walls: Vec<Placed>,
    ground_items: Vec<GroundItem>,
    bubbles: Vec<Bubble>,
    /// Map position of the corner of what is loaded, and the player's tile in it.
    region: [i32; 2],
    here: [i32; 2],
    plane: [i32; 2],
    floor: i32,
    region_middle: [i32; 2],
    loaded: Option<(i32, [i32; 2])>,
    new_world: bool,
    world_ready: bool,
    indoors: bool,
    sprite_count: usize,
    frames: Frames,
    shown_frames: Frames,
    frame_time: i32,
    camera: Camera,
    click_mark: ClickMark,

    death_time: i32,
    combat_time: i32,
    combat_style: i32,
    logout_time: i32,
    system_update: i32,
    /// 0 is not shown yet, 1 is open and 2 is done.
    wilderness_warning: i32,
    choosing_looks: bool,
    looks: Looks,
    sleeping: bool,
    sleeping_fatigue: i32,
    sleep_status: Option<&'static str>,
    map_check: MapCheck,
    map_wobble: [i32; 2],

    options: Options,
    chat: Chat,
    inventory: Inventory,
    stats: Stats,
    prayers: [bool; 50],
    selected_item: Option<usize>,
    selected_item_name: String,
    selected_spell: Option<usize>,
    /// Which tab is open, counted from the right, or 0.
    tab: i32,
    magic_panel: Panel,
    magic_list: usize,
    quest_panel: Panel,
    quest_list: usize,
    friends_panel: Panel,
    friends_list: usize,
    showing_prayers: bool,
    showing_quests: bool,
    showing_ignored: bool,
    menu: Menu,

    welcomed: bool,
    welcome: Option<Welcome>,
    /// The text, and whether it needs the tall box.
    notice: Option<(String, bool)>,
    choices: Choices,
    report: Report,
    asking: Option<Ask>,
    shop: Shop,
    bank: Bank,
    trade: Deal,
    duel: Deal,
    friends: Vec<Friend>,
    ignored: Vec<i64>,
    privacy: [bool; 4],
    /// Private messages can arrive twice.
    seen_messages: [i32; 100],
    seen_at: usize,
}

/// Writes large amounts the short way, with the exact number after it.
fn amount(count: i32) -> String {
    let digits = count.to_string();
    let mut text = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    match text.len() {
        9.. => format!("@gre@{} million @whi@({text})", &text[..text.len() - 8]),
        5.. => format!("@cya@{}K @whi@({text})", &text[..text.len() - 4]),
        _ => text,
    }
}

impl Game {
    fn me(&self) -> &Character {
        self.players.get(self.my_index).unwrap_or(&self.nobody)
    }

    fn me_mut(&mut self) -> &mut Character {
        self.players.get_mut(self.my_index).unwrap_or(&mut self.nobody)
    }

    fn over(&self, across: Range<i32>, down: Range<i32>) -> bool {
        across.contains(&self.input.x) && down.contains(&self.input.y)
    }

    fn play(&mut self, name: &str) {
        if self.options.sound_off {
            return;
        }
        if let Some(sound) = self.sound_files.as_ref().and_then(|files| files.load(&format!("{name}.pcm")).ok()) {
            self.sounds.push_back(sound);
        }
    }

    /// Takes the next sound to play, at 8000 samples a second.
    pub fn take_sound(&mut self) -> Option<Vec<i16>> {
        Some(self.sounds.pop_front()?.into_iter().map(decode_sample).collect())
    }

    fn send(&mut self, op: ClientOp, body: &Writer) {
        if let Some(connection) = &mut self.connection {
            connection.write(op, body);
        }
    }

    fn send_bytes(&mut self, op: ClientOp, values: &[i32]) {
        let mut w = Writer::new();
        for &value in values {
            w.u8(value);
        }
        self.send(op, &w);
    }

    fn send_shorts(&mut self, op: ClientOp, values: &[i32]) {
        let mut w = Writer::new();
        for &value in values {
            w.u16(value);
        }
        self.send(op, &w);
    }

    /// Says goodbye to the server before the program ends.
    pub fn close(&mut self) {
        self.close_connection();
    }

    // Input from the window

    pub fn mouse_moved(&mut self, x: i32, y: i32) {
        (self.input.x, self.input.y) = (x, y);
        if self.input.held == 0 {
            self.input.idle = 0;
        }
    }

    pub fn mouse_down(&mut self, x: i32, y: i32, button: Button) {
        (self.input.x, self.input.y, self.input.idle) = (x, y, 0);
        (self.input.held, self.input.pressed) = (button as i32, button as i32);
        if self.repeats_clicks([x, y]) && self.combat_time == 0 && self.logout_time == 0 {
            self.log_out();
        }
    }

    pub fn mouse_up(&mut self, x: i32, y: i32) {
        (self.input.x, self.input.y, self.input.held) = (x, y, 0);
    }

    /// Whether the last clicks are exactly the ones before them, as a recording would make them.
    fn repeats_clicks(&mut self, at: [i32; 2]) -> bool {
        const LIMIT: usize = 8192;
        self.clicks.push_front(at);
        self.clicks.truncate(LIMIT);
        let click = |back: usize| self.clicks.get(back).copied().unwrap_or_default();
        // `click(0)` is this one.
        (9..3999).any(|gap| {
            click(gap + 1) == at
                && (0..gap).all(|back| click(back) == click(back + gap + 2))
                && (0..gap).any(|back| click(back + gap + 2) != at)
        })
    }

    pub fn key_down(&mut self, key: Key) {
        if !self.logged_in {
            self.login.key(key);
        } else if !self.choosing_looks && self.asking.is_none() && self.report.step == 0 && !self.sleeping {
            self.chat.panel.key(key);
        }
        let input = &mut self.input;
        input.idle = 0;
        match key {
            Key::Left => input.left = true,
            Key::Right => input.right = true,
            Key::F1 => self.interlace = !self.interlace,
            Key::Char(c) if crate::panel::typeable(c) => {
                for (text, limit) in [(&mut input.line, 20), (&mut input.message, 80)] {
                    if text.chars().count() < limit {
                        text.push(c);
                    }
                }
            }
            Key::Backspace => {
                input.line.pop();
                input.message.pop();
            }
            Key::Enter => {
                input.line_done.clone_from(&input.line);
                input.message_done.clone_from(&input.message);
            }
            Key::Char(_) | Key::Tab => {}
        }
    }

    pub fn key_up(&mut self, key: Key) {
        match key {
            Key::Left => self.input.left = false,
            Key::Right => self.input.right = false,
            _ => {}
        }
    }
}

#[test]
fn samples_decode() {
    // From the table in the G.711 standard.
    for (sample, sound) in [(0, -32124), (1, -31100), (0x7e, -8), (0x7f, 0), (0x80, 32124), (0xf0, 120), (0xfe, 8), (0xff, 0)] {
        assert_eq!(decode_sample(sample), sound, "{sample:#x}");
    }
}
