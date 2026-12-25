// Translated from com.openrsc.server.event.custom.UndergroundPassMessages by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub UndergroundPassMessages(UndergroundPassMessagesFields): DelayedEvent, "com.openrsc.server.event.custom.UndergroundPassMessages" [] {
        player: Player,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| UndergroundPassMessages::of(this).run();
    }
}

impl UndergroundPassMessages {
    pub fn new(world: &World, player: &Player, delay: i32) -> Self {
        let this = Self::create();
        this.init(world, player, delay);
        this
    }
    pub fn init(&self, world: &World, player: &Player, delay: i32) {
        DelayedEvent::init(self, world, &null(), delay as i64, &s("Underground Pass Messages"));
        self.f().player.set(player.clone());
    }
    pub fn run(&self) {
        let random: i32 = DataConversions::get_random().below(6);
        if random == 0 {
            self.f().player.get().message(&s("@red@iban will save you....he'll save us all"));
        } else if random == 1 {
            self.f().player.get().message(&s("@red@join us...join us...embrace the mysery"));
        } else if random == 2 && self.f().player.get().get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) >= 4 {
            self.f().player.get().message(&s("@red@I see you adventurer...you can't hide"));
        } else if random == 3 && self.f().player.get().get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) >= 4 {
            self.f().player.get().message(&s("@red@Come taste the pleasure of evil"));
        } else if random == 4 && self.f().player.get().get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) >= 4 {
            self.f().player.get().message(&s("@red@Death is only the beginning"));
        } else if random == 5 {
            self.stop();
        }
        self.stop();
    }
}
