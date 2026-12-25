//! Reading the original's data files: definitions (JSON and XML) and maps.

use crate::prelude::*;
pub use crate::from_xml;
use rsc_cache::archive::Archive;
use std::{io, rc::Rc};

thread_local! {
    static FILES: Field<Option<Rc<Source>>> = Field::default();
}

/// Hands out the original server's files. Their names are as seen from its folder.
type Source = dyn Fn(&str) -> io::Result<Vec<u8>>;

/// Says where the original server's files come from.
pub fn set_files(files: impl Fn(&str) -> io::Result<Vec<u8>> + 'static) {
    FILES.with(|f| f.set(Some(Rc::new(files))));
}

/// The original server's files as they are in its folder.
pub fn folder(path: &std::path::Path) -> impl Fn(&str) -> io::Result<Vec<u8>> + 'static {
    let path = path.to_path_buf();
    move |name| std::fs::read(path.join(name))
}

fn find(name: &Str) -> io::Result<Vec<u8>> {
    let name = name.str().replace('\\', "/");
    FILES.with(|f| f.get()).ok_or(io::ErrorKind::NotFound)?(name.trim_start_matches("./"))
}

fn read(name: &Str) -> Array<i8> {
    match find(name) {
        Ok(bytes) => Array::from_vec(bytes.into_iter().map(|b| b as i8).collect()),
        Err(e) => throw_new("IOException", &format!("{}: {e}", name.str())),
    }
}

pub struct Paths;
impl Paths {
    pub fn get(name: &Str, _more: &Array<Str>) -> Str {
        name.clone()
    }
}

pub struct Files;
impl Files {
    pub fn read_all_bytes(name: &Str) -> Array<i8> {
        read(name)
    }
    pub fn read_all_lines(name: &Str) -> List<Str> {
        let bytes: Vec<u8> = read(name).each().map(|b| b as u8).collect();
        List::from_vec(String::from_utf8_lossy(&bytes).lines().map(Str::from).collect())
    }
}

class! {
    pub File(FileFields): Obj, "java.io.File" [] {
        name: Str,
    }
    methods {
    }
}
#[allow(non_upper_case_globals)]
impl File {
    pub const separator: &'static str = "/";
    pub fn new_string(name: &Str) -> Self {
        let this = Self::create();
        this.f().name.set(name.clone());
        this
    }
    pub fn exists(&self) -> bool {
        find(&self.f().name.get()).is_ok()
    }
    pub fn get_absolute_path(&self) -> Str {
        self.f().name.get()
    }
}

/// The original can also read maps from a zip file. This port reads them from the archives of the client.
#[derive(Clone, Default)]
pub struct ZipFile;
/// An entry, which is never there.
pub struct ZipEntry;
impl ZipEntry {
    pub fn is_null(&self) -> bool {
        true
    }
}
pub struct BufferedInputStream;
impl BufferedInputStream {
    pub fn new_inputstream(_: &BufferedInputStream) -> Self {
        BufferedInputStream
    }
    pub fn available(&self) -> i32 {
        0
    }
    pub fn read(&self, _: &Array<i8>, _: i32, _: i32) -> i32 {
        -1
    }
}
impl ZipFile {
    pub fn new_file(file: &File) -> Self {
        throw_new("IOException", file.f().name.get().str())
    }
    pub fn get_entry(&self, _: &Str) -> ZipEntry {
        ZipEntry
    }
    pub fn get_input_stream(&self, _: &ZipEntry) -> BufferedInputStream {
        BufferedInputStream
    }
}

// ---- JSON

#[derive(Clone, Default)]
pub enum Json {
    #[default]
    Null,
    Bool(bool),
    Number(Rc<str>),
    Text(Str),
    List(Rc<Vec<Json>>),
    Object(Rc<Vec<(String, Json)>>),
}

struct JsonReader<'a> {
    text: &'a [u8],
    at: usize,
}

fn bad(what: &str) -> ! {
    throw_new("JSONException", what)
}

impl JsonReader<'_> {
    fn space(&mut self) {
        while self.text.get(self.at).is_some_and(|c| c.is_ascii_whitespace()) {
            self.at += 1;
        }
    }
    fn next(&mut self) -> u8 {
        self.space();
        *self.text.get(self.at).unwrap_or_else(|| bad("the end came too early"))
    }
    fn take(&mut self, c: u8) -> bool {
        let is = self.next() == c;
        self.at += usize::from(is);
        is
    }
    fn value(&mut self) -> Json {
        match self.next() {
            b'{' => {
                self.at += 1;
                let mut all = Vec::new();
                while !self.take(b'}') {
                    let name = self.string();
                    if !self.take(b':') {
                        bad("no colon");
                    }
                    all.push((name, self.value()));
                    self.take(b',');
                }
                Json::Object(Rc::new(all))
            }
            b'[' => {
                self.at += 1;
                let mut all = Vec::new();
                while !self.take(b']') {
                    all.push(self.value());
                    self.take(b',');
                }
                Json::List(Rc::new(all))
            }
            b'"' => Json::Text(Str::from(self.string())),
            _ => {
                let from = self.at;
                while self.text.get(self.at).is_some_and(|c| !b",]}".contains(c) && !c.is_ascii_whitespace()) {
                    self.at += 1;
                }
                match std::str::from_utf8(&self.text[from..self.at]).unwrap_or("") {
                    "null" => Json::Null,
                    "true" => Json::Bool(true),
                    "false" => Json::Bool(false),
                    number => Json::Number(number.into()),
                }
            }
        }
    }
    fn string(&mut self) -> String {
        if !self.take(b'"') {
            bad("no text");
        }
        let mut out = Vec::new();
        loop {
            let c = *self.text.get(self.at).unwrap_or_else(|| bad("text without an end"));
            self.at += 1;
            match c {
                b'"' => return String::from_utf8(out).unwrap_or_else(|_| bad("not text")),
                b'\\' => {
                    let c = self.text.get(self.at).copied().unwrap_or(0);
                    self.at += 1;
                    let c = match c {
                        b'n' => '\n',
                        b't' => '\t',
                        b'r' => '\r',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'u' => {
                            let hex = self.text.get(self.at..self.at + 4).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u32::from_str_radix(h, 16).ok());
                            self.at += 4;
                            hex.and_then(char::from_u32).unwrap_or_else(|| bad("a character"))
                        }
                        c => c as char,
                    };
                    out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
                }
                c => out.push(c),
            }
        }
    }
}

class! {
    pub JSONObject(JSONObjectFields): Obj, "org.json.JSONObject" [] {
        all: Rc<Vec<(String, Json)>>,
    }
    methods {
    }
}
impl JSONObject {
    fn of_value(value: Json) -> Self {
        let Json::Object(all) = value else { bad("not an object") };
        let this = Self::create();
        this.f().all.set(all);
        this
    }
    pub fn new_string(text: &Str) -> Self {
        Self::of_value(JsonReader { text: text.str().as_bytes(), at: 0 }.value())
    }
    pub fn get_names(of: &JSONObject) -> Array<Str> {
        Array::from_vec(of.f().all.get().iter().map(|e| Str::from(e.0.as_str())).collect())
    }
    pub fn has(&self, name: &Str) -> bool {
        self.f().all.get().iter().any(|e| e.0 == name.str())
    }
    #[track_caller]
    fn get(&self, name: &Str) -> Json {
        self.f().all.get().iter().find(|e| e.0 == name.str()).map_or_else(|| bad(name.str()), |e| e.1.clone())
    }
    pub fn get_json_array(&self, name: &Str) -> JSONArray {
        let Json::List(all) = self.get(name) else { bad(name.str()) };
        let list = JSONArray::create();
        list.f().all.set(all);
        list
    }
    pub fn get_json_object(&self, name: &Str) -> JSONObject {
        Self::of_value(self.get(name))
    }
    pub fn get_long(&self, name: &Str) -> i64 {
        match self.get(name) {
            Json::Number(n) => n.parse().ok().or_else(|| n.parse::<f64>().ok().map(|n| n as i64)),
            Json::Text(t) => t.str().parse().ok(),
            _ => None,
        }
        .unwrap_or_else(|| bad(name.str()))
    }
    pub fn get_int(&self, name: &Str) -> i32 {
        self.get_long(name) as i32
    }
    pub fn get_string(&self, name: &Str) -> Str {
        let Json::Text(t) = self.get(name) else { bad(name.str()) };
        t
    }
    pub fn get_boolean(&self, name: &Str) -> bool {
        match self.get(name) {
            Json::Bool(b) => b,
            Json::Text(t) if t.str().eq_ignore_ascii_case("true") => true,
            Json::Text(t) if t.str().eq_ignore_ascii_case("false") => false,
            _ => bad(name.str()),
        }
    }
}

class! {
    pub JSONArray(JSONArrayFields): Obj, "org.json.JSONArray" [] {
        all: Rc<Vec<Json>>,
    }
    methods {
    }
}
impl JSONArray {
    pub fn length(&self) -> i32 {
        self.f().all.get().len() as i32
    }
    pub fn get_json_object(&self, at: i32) -> JSONObject {
        JSONObject::of_value(self.f().all.get()[at as usize].clone())
    }
}

// ---- XML

/// An element. The text only counts if there are no others inside.
#[derive(Default)]
pub struct Xml {
    name: String,
    text: String,
    inside: Vec<Xml>,
}

impl Xml {
    pub fn read(text: &str) -> Xml {
        let mut open = vec![Xml::default()];
        let mut rest = text;
        while let Some(at) = rest.find('<') {
            if let Some(it) = open.last_mut() {
                it.text.push_str(&unescape(&rest[..at]));
            }
            rest = &rest[at..];
            if rest.starts_with("<!--") {
                rest = rest.split_once("-->").map_or("", |r| r.1);
                continue;
            }
            let (tag, after) = rest[1..].split_once('>').unwrap_or_else(|| throw_new("StreamException", "a tag without an end"));
            rest = after;
            let mut done = None;
            if tag.starts_with('/') {
                done = open.pop();
            } else if !tag.starts_with(['?', '!']) {
                let name = tag.trim_end_matches('/').split_whitespace().next().unwrap_or("").to_string();
                let it = Xml { name, ..Xml::default() };
                if tag.ends_with('/') { done = Some(it) } else { open.push(it) }
            }
            if let Some(done) = done {
                open.last_mut().unwrap_or_else(|| throw_new("StreamException", "one end too many")).inside.push(done);
            }
        }
        open.pop().and_then(|all| all.inside.into_iter().next()).unwrap_or_else(|| throw_new("StreamException", "nothing in it"))
    }
    pub fn get<T: FromXml>(&self) -> T {
        T::from_xml(self)
    }
}

fn unescape(text: &str) -> String {
    text.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&")
}

pub trait FromXml {
    fn from_xml(x: &Xml) -> Self;
}

/// Puts the content of an element into the field with its name.
pub trait Fill {
    fn fill(&self, name: &str, value: &Xml);
}
impl Fill for Obj {
    fn fill(&self, _: &str, _: &Xml) {}
}

#[macro_export]
macro_rules! from_xml {
    ($name:ident) => {
        impl FromXml for $name {
            fn from_xml(x: &Xml) -> Self {
                let it = $name::create();
                x.each(|name, value| it.fill(name, value));
                it
            }
        }
    };
}

impl Xml {
    pub fn each(&self, mut run: impl FnMut(&str, &Xml)) {
        self.inside.iter().for_each(|x| run(&x.name, x));
    }
}

macro_rules! plain {
    ($($type:ty)*) => {$(
        impl FromXml for $type {
            fn from_xml(x: &Xml) -> Self {
                x.text.trim().parse().unwrap_or_else(|_| throw_new("ConversionException", &x.text))
            }
        }
        impl FromXml for Option<$type> {
            fn from_xml(x: &Xml) -> Self {
                Some(x.get())
            }
        }
    )*};
}
plain!(i32 i64 i16 i8 f64 bool);

impl FromXml for Str {
    fn from_xml(x: &Xml) -> Self {
        Str::from(x.text.as_str())
    }
}
impl<T: FromXml + Clone> FromXml for Array<T> {
    fn from_xml(x: &Xml) -> Self {
        Array::from_vec(x.inside.iter().map(|x| x.get()).collect())
    }
}
impl<T: FromXml + Java> FromXml for List<T> {
    fn from_xml(x: &Xml) -> Self {
        List::from_vec(x.inside.iter().map(|x| x.get()).collect())
    }
}
impl<K: FromXml + Java, V: FromXml + Java> FromXml for Map<K, V> {
    fn from_xml(x: &Xml) -> Self {
        // In the order of a Java HashMap, since spells take their runes in it.
        let mut entries: Vec<(K, V)> = x.inside.iter().map(|e| (e.inside[0].get(), e.inside[1].get())).collect();
        let mut places = 16;
        while entries.len() * 4 > places * 3 {
            places *= 2;
        }
        entries.sort_by_key(|(key, _)| {
            let hash = key.hash_code() as u32;
            (hash ^ hash >> 16) as usize & (places - 1)
        });
        let map = Map::new();
        for (key, value) in &entries {
            map.put(key, value);
        }
        map
    }
}

class! {
    pub PersistenceManager(PersistenceManagerFields): Obj, "com.openrsc.server.util.PersistenceManager" [] {
        server: Server,
    }
    methods {
    }
}
impl PersistenceManager {
    pub fn new(server: &Server) -> Self {
        let this = Self::create();
        this.f().server.set(server.clone());
        this
    }
    pub fn load(&self, name: &Str) -> Object {
        let folder = self.f().server.get().get_config().f().config_dir.get();
        let text = Str::new_bytes(&read(&cat!(folder, "/", name)));
        let xml = Xml::read(text.str());
        fn table<T: FromXml + Java>(x: &Xml) -> Object {
            x.get::<Map<Option<i32>, T>>().obj()
        }
        fn list<T: FromXml + Java>(x: &Xml) -> Object {
            x.get::<Array<T>>().obj()
        }
        let load = match name.str().rsplit('/').next().unwrap_or("") {
            "DoorDef.xml" => list::<DoorDef>,
            "GameObjectDef.xml" => list::<GameObjectDef>,
            "PrayerDef.xml" => list::<PrayerDef>,
            "SpellDef.xml" => list::<SpellDef>,
            "TileDef.xml" => list::<TileDef>,
            "ItemHerbSecond.xml" => list::<ItemHerbSecond>,
            "ItemSmithingDef.xml" => list::<ItemSmithingDef>,
            "ItemDartTipDef.xml" => table::<ItemDartTipDef>,
            "ItemGemDef.xml" => table::<ItemGemDef>,
            "ItemLogCutDef.xml" => table::<ItemLogCutDef>,
            "ItemBowStringDef.xml" => table::<ItemBowStringDef>,
            "ItemArrowHeadDef.xml" => table::<ItemArrowHeadDef>,
            "FiremakingDef.xml" => table::<FiremakingDef>,
            "ItemAffectedTypes.xml" => table::<Array<i32>>,
            "ItemUnIdentHerbDef.xml" => table::<ItemUnIdentHerbDef>,
            "ItemHerbDef.xml" => table::<ItemHerbDef>,
            "ItemEdibleHeals.xml" => table::<Option<i32>>,
            "ItemCookingDef.xml" => table::<ItemCookingDef>,
            "ItemPerfectCookingDef.xml" => table::<ItemPerfectCookingDef>,
            "ItemSmeltingDef.xml" => table::<ItemSmeltingDef>,
            "ItemCraftingDef.xml" => table::<ItemCraftingDef>,
            "ObjectMining.xml" => table::<ObjectMiningDef>,
            "ObjectWoodcutting.xml" => table::<ObjectWoodcuttingDef>,
            "ObjectRunecraft.xml" => table::<ObjectRunecraftDef>,
            "ObjectFishing.xml" => table::<Array<ObjectFishingDef>>,
            "ObjectHarvesting.xml" => table::<ObjectHarvestingDef>,
            "NpcCerters.xml" => table::<CerterDef>,
            "ObjectTelePoints.xml" => |x: &Xml| x.get::<Map<Point, TelePoint>>().obj(),
            other => throw_new("IllegalArgumentException", other),
        };
        load(&xml)
    }
}

// ---- maps

class! {
    pub JContent(JContentFields): Obj, "com.openrsc.server.io.JContent" [] {
        archive: Option<Rc<Archive>>,
    }
    methods {
    }
}
impl JContent {
    pub fn new() -> Self {
        Self::create()
    }
    pub fn open(&self, name: &Str, _bzip2: bool) -> bool {
        let bytes: Vec<u8> = read(name).each().map(|b| b as u8).collect();
        self.f().archive.set(Archive::from_file(&bytes).ok().map(Rc::new));
        self.f().archive.get().is_some()
    }
    pub fn unpack(&self, name: &Str) -> JContentFile {
        let Some(archive) = self.f().archive.get() else { return null() };
        let Some(bytes) = archive.find(name.str()).and_then(|e| archive.unpack(e).ok()) else { return null() };
        let file = JContentFile::create();
        file.set_bytes(bytes);
        file
    }
}

class! {
    pub JContentFile(JContentFileFields): Obj, "com.openrsc.server.io.JContentFile" [] {
        bytes: Option<Rc<[u8]>>,
        at: i32,
    }
    methods {
    }
}
impl JContentFile {
    fn set_bytes(&self, bytes: Vec<u8>) {
        self.f().bytes.set(Some(bytes.into()));
    }
    pub fn read_unsigned_byte(&self) -> i32 {
        let at = self.f().at.get();
        self.f().at.set(at + 1);
        match self.f().bytes.get().as_ref().and_then(|b| b.get(at as usize)) {
            Some(b) => i32::from(*b),
            None => throw_new("ArrayIndexOutOfBoundsException", &at.to_string()),
        }
    }
    pub fn read_byte(&self) -> i8 {
        self.read_unsigned_byte() as i8
    }
}

class! {
    pub Tile(TileFields): Obj, "com.openrsc.server.io.Tile" [] {
        diagonal_walls: i16,
        ground_elevation: i8,
        ground_overlay: i8,
        ground_texture: i8,
        horizontal_wall: i8,
        roof_texture: i8,
        vertical_wall: i8,
    }
    methods {
    }
}
impl Tile {
    pub fn new() -> Self {
        Self::create()
    }
}

class! {
    pub Sector(SectorFields): Obj, "com.openrsc.server.io.Sector" [] {
        tiles: List<Tile>,
    }
    methods {
    }
}
impl Sector {
    pub fn new() -> Self {
        let this = Self::create();
        this.f().tiles.set(List::from_vec(vec![null(); 48 * 48]));
        this
    }
    pub fn unpack(_: &ByteBuffer) -> Self {
        null()
    }
    pub fn set_tile(&self, at: i32, tile: &Tile) {
        self.f().tiles.get().set(at, tile);
    }
    pub fn get_tile_2(&self, x: i32, y: i32) -> Tile {
        self.f().tiles.get().get(x * 48 + y)
    }
}
