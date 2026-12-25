//! Game definitions from the config archive. Numbers keep the client's raw values.

use crate::{CacheError, Result, archive::Archive};

macro_rules! records {
    ($($name:ident { $($field:ident: $kind:ty),* $(,)? })*) => {
        $(#[derive(Debug, Clone, Default, PartialEq, Eq)]
        pub struct $name { $(pub $field: $kind),* })*
    };
}

records! {
    // `stackable` is 0 for items that stack.
    Item {
        name: String, description: String, command: String, sprite: i32, base_price: i32, stackable: i32,
        unused: i32, wearable: i32, mask: i32, special: i32, members: i32,
    }
    Npc {
        name: String, description: String, command: String, attack: i32, strength: i32, hits: i32, defense: i32,
        attackable: i32, sprites: [i32; 12], hair_colour: i32, top_colour: i32, bottom_colour: i32,
        skin_colour: i32, width: i32, height: i32, walk_model: i32, combat_model: i32, combat_animation: i32,
    }
    Texture { name: String, subtype: String }
    Animation { name: String, colour: i32, something: i32, has_a: i32, has_f: i32, number: i32 }
    Object {
        name: String, description: String, command1: String, command2: String, model: usize, width: i32,
        height: i32, kind: i32, elevation: i32,
    }
    WallObject {
        name: String, description: String, command1: String, command2: String, height: i32, texture_front: i32,
        texture_back: i32, adjacent: i32, invisible: i32,
    }
    Roof { height: i32, fill: i32 }
    Tile { decoration: i32, kind: i32, adjacent: i32 }
    Spell {
        name: String, description: String, level: i32, runes_required: i32, kind: i32, rune_ids: Vec<i32>,
        rune_counts: Vec<i32>,
    }
    Prayer { name: String, description: String, level: i32, drain: i32 }
    Definitions {
        items: Vec<Item>, npcs: Vec<Npc>, textures: Vec<Texture>, animations: Vec<Animation>,
        objects: Vec<Object>, wall_objects: Vec<WallObject>, roofs: Vec<Roof>, tiles: Vec<Tile>,
        spells: Vec<Spell>, prayers: Vec<Prayer>, models: Vec<String>, item_sprites: i32,
        projectile_sprites: i32,
    }
}

struct Reader {
    numbers: std::vec::IntoIter<u8>,
    strings: std::vec::IntoIter<u8>,
}

impl Reader {
    fn u8(&mut self) -> Result<i32> {
        self.numbers.next().map(i32::from).ok_or(CacheError::Truncated("integer.dat"))
    }

    fn u16(&mut self) -> Result<i32> {
        Ok(self.u8()? << 8 | self.u8()?)
    }

    /// Values above 99999999 stand for negative numbers.
    fn i32(&mut self) -> Result<i32> {
        let value = self.u16()? << 16 | self.u16()?;
        Ok(if value > 99_999_999 { 99_999_999 - value } else { value })
    }

    fn string(&mut self) -> Result<String> {
        let mut text = String::new();
        loop {
            match self.strings.next().ok_or(CacheError::Truncated("string.dat"))? {
                0 => return Ok(text),
                byte => text.push(char::from(byte)),
            }
        }
    }

    fn records<T: Clone + Default>(&mut self) -> Result<Vec<T>> {
        Ok(vec![T::default(); self.u16()? as usize])
    }
}

/// The files store one whole column at a time, so each step fills one field of every record.
macro_rules! columns {
    ($reader:ident, $rows:expr, $($field:ident: $read:ident),* $(,)?) => {
        $(for row in $rows.iter_mut() { row.$field = $reader.$read()?; })*
    };
}

impl Definitions {
    pub fn load(config: &Archive, members: bool) -> Result<Self> {
        let r = &mut Reader {
            numbers: config.load("integer.dat")?.into_iter(),
            strings: config.load("string.dat")?.into_iter(),
        };
        let mut d = Self { items: r.records()?, ..Self::default() };

        columns!(r, d.items, name: string, description: string, command: string, sprite: u16, base_price: i32,
            stackable: u8, unused: u8, wearable: u16, mask: i32, special: u8, members: u8);
        d.item_sprites = d.items.iter().map(|item| item.sprite + 1).max().unwrap_or(0);
        if !members {
            d.hide_members_items();
        }

        d.npcs = r.records()?;
        columns!(r, d.npcs, name: string, description: string, attack: u8, strength: u8, hits: u8, defense: u8,
            attackable: u8);
        for npc in &mut d.npcs {
            for sprite in &mut npc.sprites {
                *sprite = match r.u8()? {
                    255 => -1,
                    id => id,
                };
            }
        }
        columns!(r, d.npcs, hair_colour: i32, top_colour: i32, bottom_colour: i32, skin_colour: i32, width: u16,
            height: u16, walk_model: u8, combat_model: u8, combat_animation: u8, command: string);

        d.textures = r.records()?;
        columns!(r, d.textures, name: string, subtype: string);

        d.animations = r.records()?;
        columns!(r, d.animations, name: string, colour: i32, something: u8, has_a: u8, has_f: u8, number: u8);

        d.objects = r.records()?;
        columns!(r, d.objects, name: string, description: string, command1: string, command2: string);
        for index in 0..d.objects.len() {
            let model = r.string()?;
            d.objects[index].model = d.model_index(&model);
        }
        columns!(r, d.objects, width: u8, height: u8, kind: u8, elevation: u8);

        d.wall_objects = r.records()?;
        columns!(r, d.wall_objects, name: string, description: string, command1: string, command2: string,
            height: u16, texture_front: i32, texture_back: i32, adjacent: u8, invisible: u8);

        d.roofs = r.records()?;
        columns!(r, d.roofs, height: u8, fill: u8);

        d.tiles = r.records()?;
        columns!(r, d.tiles, decoration: i32, kind: u8, adjacent: u8);

        d.projectile_sprites = r.u16()?;
        d.spells = r.records()?;
        columns!(r, d.spells, name: string, description: string, level: u8, runes_required: u8, kind: u8);
        for spell in &mut d.spells {
            spell.rune_ids = (0..r.u8()?).map(|_| r.u16()).collect::<Result<_>>()?;
        }
        for spell in &mut d.spells {
            spell.rune_counts = (0..r.u8()?).map(|_| r.u8()).collect::<Result<_>>()?;
        }

        d.prayers = r.records()?;
        columns!(r, d.prayers, name: string, description: string, level: u8, drain: u8);
        Ok(d)
    }

    /// Finds a model by name, adding it if it is new. "na" means no model and maps to 0.
    pub fn model_index(&mut self, name: &str) -> usize {
        if name.eq_ignore_ascii_case("na") {
            return 0;
        }
        self.models.iter().position(|model| model.eq_ignore_ascii_case(name)).unwrap_or_else(|| {
            self.models.push(name.to_owned());
            self.models.len() - 1
        })
    }

    fn hide_members_items(&mut self) {
        let mut hidden = false;
        for item in self.items.iter_mut().filter(|item| item.members == 1) {
            item.name = "Members object".to_owned();
            item.description = "You need to be a member to use this object".to_owned();
            item.base_price = 0;
            item.command.clear();
            item.wearable = 0;
            item.special = 1;
            hidden = true;
        }
        // The original clears `unused` on item 0 rather than on the hidden item.
        if hidden && let Some(first) = self.items.first_mut() {
            first.unused = 0;
        }
    }
}
