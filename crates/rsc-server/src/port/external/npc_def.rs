// Translated from com.openrsc.server.external.NPCDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub NPCDef(NPCDefFields): EntityDef, "com.openrsc.server.external.NPCDef" [] {
        aggressive: Option<bool>,
        attack: i32,
        attackable: Option<bool>,
        members: Option<bool>,
        bottom_colour: i32,
        camera1: i32,
        camera2: i32,
        command1: Str,
        command2: Str,
        defense: i32,
        ranged: i32,
        hair_colour: i32,
        hits: i32,
        respawn_time: i32,
        skin_colour: i32,
        sprites: Array<i32>,
        strength: i32,
        combat_level: i32,
        top_colour: i32,
        walk_model: i32,
        combat_model: i32,
        combat_sprite: i32,
        round_mode: i32,
    }
    methods {
    }
}

impl NPCDef {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        EntityDef::init(self);
        self.f().sprites.set(Array::<i32>::new(12));
    }
    pub fn get_att(&self) -> i32 {
        return self.f().attack.get();
    }
    pub fn get_bottom_colour(&self) -> i32 {
        return self.f().bottom_colour.get();
    }
    pub fn get_command1(&self) -> Str {
        return self.f().command1.get();
    }
    pub fn set_command1(&self, command: &Str) {
        self.f().command1.set(command.clone());
    }
    pub fn get_command2(&self) -> Str {
        return self.f().command2.get();
    }
    pub fn get_def(&self) -> i32 {
        return self.f().defense.get();
    }
    pub fn get_ranged(&self) -> i32 {
        return self.f().ranged.get();
    }
    pub fn get_hair_colour(&self) -> i32 {
        return self.f().hair_colour.get();
    }
    pub fn get_hits(&self) -> i32 {
        return self.f().hits.get();
    }
    pub fn get_skin_colour(&self) -> i32 {
        return self.f().skin_colour.get();
    }
    pub fn get_str(&self) -> i32 {
        return self.f().strength.get();
    }
    pub fn get_top_colour(&self) -> i32 {
        return self.f().top_colour.get();
    }
    pub fn is_aggressive(&self) -> bool {
        return self.f().attackable.get().unwrap() && self.f().aggressive.get().unwrap();
    }
    pub fn is_attackable(&self) -> bool {
        return self.f().attackable.get().unwrap();
    }
    pub fn respawn_time(&self) -> i32 {
        return self.f().respawn_time.get();
    }
    pub fn is_members(&self) -> bool {
        return self.f().members.get().unwrap();
    }
}
