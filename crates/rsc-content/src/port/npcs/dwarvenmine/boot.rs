// Translated from com.openrsc.server.plugins.authentic.npcs.dwarvenmine.Boot by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Boot(BootFields): Obj, "com.openrsc.server.plugins.authentic.npcs.dwarvenmine.Boot" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Boot::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Boot::of(this).block_talk_npc(player, n);
    }
}

impl Boot {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Hello tall person")])).await;
            let options: List<Str> = List::<Str>::new();
            if player.get_quest_stage(ServerConstantsQuests::FAMILY_CREST) == 5 {
                options.add(&s("Hello I'm in search of very high quality gold"));
            }
            options.add(&s("Hello short person"));
            options.add(&s("Why are you called boot?"));
            let final_options: Array<Str> = Array::<Str>::new(options.size());
            let option: i32 = Functions::multi_3(player, n, &options.to_array_in(&final_options)).await;
            if player.get_quest_stage(ServerConstantsQuests::FAMILY_CREST) == 5 {
                if option == 0 {
                    Functions::npcsay(player, n, &arr!([s("Hmm well the best gold I know of"), s("is east of the great city of Ardougne"), s("In some certain rocks underground there"), s("Its not the easiest of rocks to get to though I've heard")])).await;
                    player.update_quest_stage(ServerConstantsQuests::FAMILY_CREST, 6);
                } else if option == 2 {
                    Functions::npcsay(player, n, &arr!([s("Because when I was a very young dwarf"), s("I used to sleep in a large boot")])).await;
                }
            } else {
                if option == 1 {
                    Functions::npcsay(player, n, &arr!([s("Because when I was a very young dwarf"), s("I used to sleep in a large boot")])).await;
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::BOOT_THE_DWARF.id();
    }
}
