// Translated from com.openrsc.server.plugins.authentic.npcs.varrock.Guildmaster by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Guildmaster(GuildmasterFields): Obj, "com.openrsc.server.plugins.authentic.npcs.varrock.Guildmaster" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Guildmaster::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Guildmaster::of(this).on_talk_npc(player, n);
    }
}

impl Guildmaster {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::GUILDMASTER.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let master_options: List<Str> = List::<Str>::new();
            master_options.add(&s("What is this place?"));
            let can_start_quest: bool = true;
            if can_start_quest {
                master_options.add(&s("Do you know know where I could get a rune plate mail body?"));
            }
            let final_master_options: Array<Str> = Array::<Str>::new(master_options.size());
            let mut option: i32 = 0;
            if final_master_options.len() > 1 {
                option = Functions::multi_4(player, n, false, &master_options.to_array_in(&final_master_options)).await;
            }
            if option == 0 {
                Functions::say_3(player, n, &arr!([s("What is this place?")])).await;
                Functions::npcsay(player, n, &arr!([s("This is the champions' guild"), s("Only Adventurers who have proved themselves worthy"), s("by  gaining influence from quests are allowed in here"), s("As the number of quests in the world rises"), s("So will the requirements to get in here"), s("But so will the rewards")])).await;
            } else if option == 1 && can_start_quest {
                Functions::say_3(player, n, &arr!([s("Do you know where I could get a rune plate mail body?")])).await;
                Functions::npcsay(player, n, &arr!([s("I have a friend called Oziach who lives by the cliffs"), s("He has a supply of rune plate mail"), s("He may sell you some if you're lucky, he can be a little strange sometimes though")])).await;
                if player.get_quest_stage(ServerConstantsQuests::DRAGON_SLAYER) == 0 {
                    player.update_quest_stage(ServerConstantsQuests::DRAGON_SLAYER, 1);
                }
            }
        })
    }
}
