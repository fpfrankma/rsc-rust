// Translated from com.openrsc.server.model.PlayerAppearance by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerAppearance(PlayerAppearanceFields): Obj, "com.openrsc.server.model.PlayerAppearance" [] {
        hide_trousers: bool,
        body: i32,
        hair_colour: i8,
        head: i32,
        skin_colour: i8,
        top_colour: i8,
        trouser_colour: i8,
        impersonating_npc: bool,
        npc_appearance: NPCDef,
        body_sprites: Array<i32>,
        head_sprites: Array<i32>,
        player_skin_colors: Array<i32>,
    }
    methods {
    }
}

impl PlayerAppearance {
    pub fn new(hair_colour: i32, top_colour: i32, trouser_colour: i32, skin_colour: i32, head: i32, body: i32) -> Self {
        let this = Self::create();
        this.init(hair_colour, top_colour, trouser_colour, skin_colour, head, body);
        this
    }
    pub fn init(&self, hair_colour: i32, top_colour: i32, trouser_colour: i32, skin_colour: i32, head: i32, body: i32) {
        self.f().body_sprites.set(arr!([2, 5]));
        self.f().head_sprites.set(arr!([1, 4, 6, 7, 8]));
        self.f().player_skin_colors.set(arr!([15523536, 13415270, 11766848, 10056486, 9461792, 0, 4, 26367, 36864, 3978097, 5619694, 5623807, 6307872, 6697728, 7296823, 7360528, 8404992, 10053171, 10066329, 11312784, 14467993, 14470816, 14483408, 14495808, 15392466, 15527632, 15531728, 15531984, 16576224, 16724787, 16752469, 16768722, 16776944, 16777215, 41120, 16776960, 16738740, 98466, 8808078, 6697881, 11927325, 10535104, 6324352]));
        self.f().hair_colour.set(hair_colour as i8);
        self.f().top_colour.set(top_colour as i8);
        self.f().trouser_colour.set(trouser_colour as i8);
        self.f().skin_colour.set(skin_colour as i8);
        self.set_head(head);
        self.set_body(body);
    }
    pub fn get_hair_colour(&self) -> i8 {
        if self.f().impersonating_npc.get() {
            return self.get_nearest_hair_colour(self.f().npc_appearance.get().get_hair_colour());
        }
        return self.f().hair_colour.get();
    }
    pub fn get_hair_colour_save(&self) -> i8 {
        return self.f().hair_colour.get();
    }
    pub fn get_nearest_hair_colour(&self, hair_colour: i32) -> i8 {
        let authentic_hair_colours: Array<i32> = arr!([16760880, 16752704, 8409136, 6307872, 3158064, 16736288, 16728064, 16777215, 65280, 65535]);
        return self.get_nearest_colour(hair_colour, &authentic_hair_colours);
    }
    pub fn get_skin_colour(&self, limit: i32) -> i8 {
        if self.f().impersonating_npc.get() {
            return self.get_nearest_skin_colour(self.f().npc_appearance.get().get_skin_colour(), limit);
        }
        return self.f().skin_colour.get();
    }
    pub fn get_skin_colour_save(&self) -> i8 {
        return self.f().skin_colour.get();
    }
    pub fn get_nearest_skin_colour(&self, skin_colour: i32, supported_colours: i32) -> i8 {
        return self.get_nearest_colour_3(skin_colour, &self.f().player_skin_colors.get(), supported_colours);
    }
    pub fn get_sprite(&self, pos: i32) -> i32 {
        match pos {
            0 => {
                return self.get_head();
            }
            1 => {
                return self.get_body();
            }
            2 => {
                if self.f().hide_trousers.get() {
                    return 0;
                }
                return 3;
            }
            _ => {
                return 0;
            }
        }
        unreachable!()
    }
    pub fn get_sprites(&self) -> Array<i32> {
        return arr!([self.get_head(), self.get_body(), 3, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    }
    pub fn get_top_colour(&self) -> i8 {
        if self.f().impersonating_npc.get() {
            return self.get_nearest_clothing_colour(self.f().npc_appearance.get().get_top_colour());
        }
        return self.f().top_colour.get();
    }
    pub fn get_top_colour_save(&self) -> i8 {
        return self.f().top_colour.get();
    }
    pub fn get_trouser_colour(&self) -> i8 {
        if self.f().impersonating_npc.get() {
            return self.get_nearest_clothing_colour(self.f().npc_appearance.get().get_bottom_colour());
        }
        return self.f().trouser_colour.get();
    }
    pub fn get_trouser_colour_save(&self) -> i8 {
        return self.f().trouser_colour.get();
    }
    pub fn get_nearest_clothing_colour(&self, clothing_colour: i32) -> i8 {
        let authentic_clothing_colours: Array<i32> = arr!([16711680, 16744448, 16769024, 10543104, 57344, 32768, 41088, 45311, 33023, 12528, 14680288, 3158064, 6307840, 8409088, 16777215]);
        return self.get_nearest_colour(clothing_colour, &authentic_clothing_colours);
    }
    pub fn is_valid(&self, player: &Player) -> bool {
        if !DataConversions::in_array(&self.f().head_sprites.get(), self.get_head()) || !DataConversions::in_array(&self.f().body_sprites.get(), self.get_body()) {
            return false;
        }
        if (self.f().hair_colour.get() as i32) < 0 || (self.f().top_colour.get() as i32) < 0 || (self.f().trouser_colour.get() as i32) < 0 || (self.f().skin_colour.get() as i32) < 0 {
            return false;
        }
        if (self.f().skin_colour.get() as i32) > 4 {
            if (self.f().skin_colour.get() as i32) >= self.f().player_skin_colors.get().len() {
                return false;
            }
            if !player.is_logged_in() {
                return player.supports_player_unlocked_appearances_packet();
            }
            return player.get_unlocked_skin_colours().at(self.f().skin_colour.get() as i32);
        }
        return (self.f().hair_colour.get() as i32) <= 9 && (self.f().top_colour.get() as i32) <= 14 && (self.f().trouser_colour.get() as i32) <= 14;
    }
    pub fn get_head(&self) -> i32 {
        return self.f().head.get();
    }
    pub fn set_head(&self, head: i32) {
        self.f().head.set(head);
    }
    pub fn get_body(&self) -> i32 {
        return self.f().body.get();
    }
    pub fn set_body(&self, body: i32) {
        self.f().body.set(body);
    }
    pub fn restore_player_appearance(&self) {
        self.f().impersonating_npc.set(false);
    }
    pub fn distance_between_colours(&self, color1: i32, color2: i32) -> i32 {
        let red1: i32 = (color1 & 16711680) >> 16;
        let red2: i32 = (color2 & 16711680) >> 16;
        let green1: i32 = (color1 & 65280) >> 8;
        let green2: i32 = (color2 & 65280) >> 8;
        let blue1: i32 = color1 & 255;
        let blue2: i32 = color2 & 255;
        let red_diff: i32 = if red1 > red2 { red1 - red2 } else { red2 - red1 };
        let green_diff: i32 = if green1 > green2 { green1 - green2 } else { green2 - green1 };
        let blue_diff: i32 = if blue1 > blue2 { blue1 - blue2 } else { blue2 - blue1 };
        return red_diff + green_diff + blue_diff;
    }
    pub fn get_nearest_colour(&self, colour: i32, available_colours: &Array<i32>) -> i8 {
        return self.get_nearest_colour_3(colour, available_colours, i32::MAX);
    }
    pub fn get_nearest_colour_3(&self, colour: i32, available_colours: &Array<i32>, limit: i32) -> i8 {
        if colour <= 5 {
            {
                let mut i: i32 = 0;
                while i < available_colours.len() && i <= limit {
                    if available_colours.at(i) == 3158064 {
                        return (i & 255) as i8;
                    }
                    i += 1;
                }
            }
        }
        let distances: Array<i32> = Array::<i32>::new(available_colours.len());
        {
            let mut i: i32 = 0;
            while i < available_colours.len() && i <= limit {
                distances.set(i, self.distance_between_colours(colour, available_colours.at(i)));
                i += 1;
            }
        }
        let mut smallest_index: i32 = 0;
        {
            let mut i: i32 = 1;
            while i < distances.len() && i <= limit {
                if distances.at(i) < distances.at(smallest_index) {
                    smallest_index = i;
                }
                i += 1;
            }
        }
        return (smallest_index & 255) as i8;
    }
}
