// Translated from com.openrsc.server.plugins.authentic.npcs.taverly.Lady by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Lady(LadyFields): Obj, "com.openrsc.server.plugins.authentic.npcs.taverly.Lady" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Lady::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Lady::of(this).block_talk_npc(player, n);
    }
}

impl Lady {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([player.get_text(&s("LadyGoodDayToYou"))])).await;
            let options: List<Str> = List::<Str>::new();
            options.add(&s("Who are you?"));
            options.add(&s("Good day"));
            if (player.get_quest_stage(ServerConstantsQuests::MERLINS_CRYSTAL) >= 3 || player.get_quest_stage(ServerConstantsQuests::MERLINS_CRYSTAL) == -1) && !player.get_carried_items().has_catalog_id_2(ItemId::EXCALIBUR.id(), &Optional::<Option<bool>>::empty()) {
                options.add(&s("I seek the sword Excalibur"));
            }
            let final_options: Array<Str> = Array::<Str>::new(options.size());
            let option: i32 = Functions::multi_3(player, n, &options.to_array_in(&final_options)).await;
            if option == 0 {
                Functions::npcsay(player, n, &arr!([s("I am the lady of the lake")])).await;
            } else if option == 2 {
                Functions::npcsay(player, n, &arr!([s("Aye, I have that artifact in my possesion"), s("Tis very valuable and not an artifact to be given away lightly"), s("I would want to give it away only to one who is worthy and good")])).await;
                Functions::say_3(player, n, &arr!([s("And how am I meant to prove that")])).await;
                Functions::npcsay(player, n, &arr!([s("I will set a test for you"), s("First I need you to travel to Port Sarim"), s("Then go to the upstairs room of the jeweller's shop there")])).await;
                Functions::say_3(player, n, &arr!([s("Ok that seems easy enough")])).await;
                player.get_cache().store(&s("lady_test"), Some(true));
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::LADY_LAKE.id();
    }
}
