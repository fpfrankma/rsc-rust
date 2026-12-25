// Translated from com.openrsc.server.plugins.authentic.npcs.MonkHealer by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub MonkHealer(MonkHealerFields): Obj, "com.openrsc.server.plugins.authentic.npcs.MonkHealer" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| MonkHealer::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| MonkHealer::of(this).block_talk_npc(player, n);
    }
}

impl MonkHealer {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Greetings traveller")])).await;
            let option: i32 = Functions::multi_4(player, n, false, &arr!([s("Can you heal me? I'm injured"), s("Isn't this place built a bit out the way?")])).await;
            if option == 0 {
                Functions::say_3(player, n, &arr!([s("Can you heal me?"), s("I'm injured")])).await;
                Functions::npcsay(player, n, &arr!([s("Ok")])).await;
                Functions::mes(&arr!([s("The monk places his hands on your head")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("You feel a little better")]));
                Functions::delay_1(3).await;
                let mut new_hp: i32 = Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) + 5;
                let send_update: bool = player.get_client_limitations().f().supports_skill_update.get();
                if new_hp > Functions::get_max_level(player, Skill::HITS().get().id().unwrap()) {
                    new_hp = Functions::get_max_level(player, Skill::HITS().get().id().unwrap());
                }
                player.get_skills().set_level_3(Skill::HITS().get().id().unwrap(), new_hp, send_update);
                if !send_update {
                    player.get_skills().send_update_all();
                }
            } else if option == 1 {
                Functions::say_3(player, n, &arr!([s("Isn't this place built a bit out the way?")])).await;
                Functions::npcsay(player, n, &arr!([s("We like it that way"), s("We get disturbed less"), s("We still get rather a large amount of travellers"), s("looking for sanctuary and healing here as it is")])).await;
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::MONK.id() || n.get_id() == NpcId::ABBOT_LANGLEY.id();
    }
}
