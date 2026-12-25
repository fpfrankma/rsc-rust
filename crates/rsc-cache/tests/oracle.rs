//! Compares this crate with the original Java client. Run `oracle/run.sh` to create the dumps.

use rsc_cache::{archive::{Archive, name_hash}, defs::Definitions};
use std::{fmt::Write, fs, path::PathBuf};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> Vec<u8> {
    fs::read(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}. Run oracle/run.sh first"))
}

fn cache(name: &str) -> Archive {
    Archive::from_file(&read(&format!("reference/mudclient204/data204/{name}"))).unwrap()
}

#[test]
fn every_archive_entry_matches() {
    let mut archives = 0;
    let mut files = 0;
    for file in fs::read_dir(root().join("reference/mudclient204/data204")).unwrap() {
        let name = file.unwrap().file_name().into_string().unwrap();
        let archive = cache(&name);
        let mut table = String::new();
        let mut bytes = Vec::new();
        for entry in archive.entries() {
            writeln!(table, "{} {} {}", entry.hash, entry.size, entry.offset).unwrap();
            bytes.extend(archive.unpack(entry).unwrap());
            files += 1;
        }
        assert_eq!(table.into_bytes(), read(&format!("target/oracle/{name}.txt")), "{name} table");
        assert!(bytes == read(&format!("target/oracle/{name}.bin")), "{name} contents differ");
        archives += 1;
    }
    println!("{archives} archives, {files} files identical");
    assert_eq!(archives, 14);
}

#[test]
fn names_are_case_insensitive() {
    assert_eq!(name_hash("index.dat"), name_hash("INDEX.DAT"));
    assert!(cache("media58.jag").find("index.dat").is_some());
}

#[test]
fn damaged_archives_are_errors_not_panics() {
    let file = read("reference/mudclient204/data204/config85.jag");
    for len in (0..file.len()).step_by(997) {
        assert!(Archive::from_file(&file[..len]).is_err(), "cut at {len}");
    }
    for at in (6..file.len()).step_by(101) {
        let mut bad = file.clone();
        bad[at] ^= 0x55;
        if let Ok(archive) = Archive::from_file(&bad) {
            for entry in archive.entries() {
                let _ = archive.unpack(entry);
            }
        }
    }
}

fn dump(d: &Definitions) -> String {
    let mut out = String::new();
    macro_rules! table {
        ($rows:expr, $($java:literal => $field:ident),* $(,)?) => {
            $(for (i, row) in $rows.iter().enumerate() {
                writeln!(out, "{}[{i}]={}", $java, row.$field.show()).unwrap();
            })*
        };
    }
    table!(d.items, "itemName" => name, "itemDescription" => description, "itemCommand" => command,
        "itemPicture" => sprite, "itemBasePrice" => base_price, "itemStackable" => stackable,
        "itemUnused" => unused, "itemWearable" => wearable, "itemMask" => mask, "itemSpecial" => special,
        "itemMembers" => members);
    table!(d.npcs, "npcName" => name, "npcDescription" => description, "npcCommand" => command,
        "npcAttack" => attack, "npcStrength" => strength, "npcHits" => hits, "npcDefense" => defense,
        "npcAttackable" => attackable, "npcSprite" => sprites, "npcColourHair" => hair_colour,
        "npcColourTop" => top_colour, "npcColorBottom" => bottom_colour, "npcColourSkin" => skin_colour,
        "npcWidth" => width, "npcHeight" => height, "npcWalkModel" => walk_model,
        "npcCombatModel" => combat_model, "npcCombatAnimation" => combat_animation);
    table!(d.textures, "textureName" => name, "textureSubtypeName" => subtype);
    table!(d.animations, "animationName" => name, "animationCharacterColour" => colour,
        "animationSomething" => something, "animationHasA" => has_a, "animationHasF" => has_f,
        "animationNumber" => number);
    table!(d.objects, "objectName" => name, "objectDescription" => description, "objectCommand1" => command1,
        "objectCommand2" => command2, "objectModelIndex" => model, "objectWidth" => width,
        "objectHeight" => height, "objectType" => kind, "objectElevation" => elevation);
    table!(d.wall_objects, "wallObjectName" => name, "wallObjectDescription" => description,
        "wallObjectCommand1" => command1, "wallObjectCommand2" => command2, "wallObjectHeight" => height,
        "wallObjectTextureFront" => texture_front, "wallObjectTextureBack" => texture_back,
        "wallObjectAdjacent" => adjacent, "wallObjectInvisible" => invisible);
    table!(d.roofs, "roofHeight" => height, "roofNumVertices" => fill);
    table!(d.tiles, "tileDecoration" => decoration, "tileType" => kind, "tileAdjacent" => adjacent);
    table!(d.spells, "spellName" => name, "spellDescription" => description, "spellLevel" => level,
        "spellRunesRequired" => runes_required, "spellType" => kind, "spellRunesId" => rune_ids,
        "spellRunesCount" => rune_counts);
    table!(d.prayers, "prayerName" => name, "prayerDescription" => description, "prayerLevel" => level,
        "prayerDrain" => drain);
    for (i, model) in d.models.iter().enumerate() {
        writeln!(out, "modelName[{i}]={model}").unwrap();
    }
    writeln!(out, "itemSpriteCount={}\nprojectileSprite={}", d.item_sprites, d.projectile_sprites).unwrap();
    out
}

trait Show {
    fn show(&self) -> String;
}
impl Show for String {
    fn show(&self) -> String { self.clone() }
}
impl Show for i32 {
    fn show(&self) -> String { self.to_string() }
}
impl Show for usize {
    fn show(&self) -> String { self.to_string() }
}
impl Show for Vec<i32> {
    fn show(&self) -> String { format!("{self:?}") }
}
impl Show for [i32; 12] {
    fn show(&self) -> String { format!("{self:?}") }
}

#[test]
fn definitions_match() {
    for (world, members) in [("members", true), ("free", false)] {
        let ours = dump(&Definitions::load(&cache("config85.jag"), members).unwrap());
        let theirs = String::from_utf8(read(&format!("target/oracle/defs-{world}.txt"))).unwrap();
        for (line, (a, b)) in ours.lines().zip(theirs.lines()).enumerate() {
            assert_eq!(a, b, "{world} line {}", line + 1);
        }
        assert_eq!(ours.lines().count(), theirs.lines().count(), "{world} length");
        println!("{world}: {} values identical", ours.lines().count());
    }
}
