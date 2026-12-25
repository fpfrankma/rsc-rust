// Translated from com.openrsc.server.plugins.authentic.npcs.barbarian.Oracle by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Oracle(OracleFields): Obj, "com.openrsc.server.plugins.authentic.npcs.barbarian.Oracle" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Oracle::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Oracle::of(this).block_talk_npc(player, n);
    }
}

impl Oracle {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let options: List<Str> = List::<Str>::new();
            if player.get_quest_stage(ServerConstantsQuests::DRAGON_SLAYER) == 2 {
                options.add(&s("I seek a piece of the map of the isle of Crondor"));
            } else {
                Functions::say_3(player, n, &arr!([s("Can you impart your wise knowledge to me oh oracle?")])).await;
                self.random_response(player, n).await;
                return;
            }
            options.add(&s("Can you impart your wise knowledge to me oh oracle"));
            let final_options: Array<Str> = Array::<Str>::new(options.size());
            let option: i32 = Functions::multi_4(player, n, false, &options.to_array_in(&final_options)).await;
            if option == 0 {
                if player.get_quest_stage(ServerConstantsQuests::DRAGON_SLAYER) == 2 {
                    Functions::say_3(player, n, &arr!([s("I seek a piece of the map of the isle of Crandor")])).await;
                    Functions::npcsay(player, n, &arr!([s("The map's behind a door below"), s("But entering is rather tough"), s("And this is what you need to know"), s("You must hold the following stuff"), s("First a drink used by the mage"), s("Next some worm string, changed to sheet"), s("Then a small crustacean cage"), s("Last a bowl that's not seen heat")])).await;
                } else {
                    Functions::say_3(player, n, &arr!([s("Can you impart your wise knowledge to me oh oracle?")])).await;
                    self.random_response(player, n).await;
                }
            } else if option == 1 {
                if player.get_quest_stage(ServerConstantsQuests::DRAGON_SLAYER) == 2 {
                    Functions::say_3(player, n, &arr!([s("Can you impart your wise knowledge to me oh oracle?")])).await;
                    Functions::npcsay(player, n, &arr!([s("You must search from within to find your true destiny")])).await;
                }
            }
        })
    }
    pub fn random_response<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let rand: i32 = DataConversions::random(0, 7);
            match rand {
                0 => {
                    Functions::npcsay(player, n, &arr!([s("You must search from within to find your true destiny")])).await;
                }
                1 => {
                    Functions::npcsay(player, n, &arr!([s("No crisps at the party")])).await;
                }
                2 => {
                    Functions::npcsay(player, n, &arr!([s("It is cunning, almost foxlike")])).await;
                }
                3 => {
                    Functions::npcsay(player, n, &arr!([s("Is it waking up time, I'm not quite sure")])).await;
                }
                4 => {
                    Functions::npcsay(player, n, &arr!([s("When in Asgarnia do as the Asgarnians do")])).await;
                }
                5 => {
                    Functions::npcsay(player, n, &arr!([s("The light at the end of the tunnel is the demon infested lava pit")])).await;
                }
                6 => {
                    Functions::npcsay(player, n, &arr!([s("Watch out for cabbages they are green and leafy")])).await;
                }
                7 => {
                    Functions::npcsay(player, n, &arr!([s("Too many cooks spoil the anchovie pizza")])).await;
                }
                _ => {}
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::ORACLE.id();
    }
}
