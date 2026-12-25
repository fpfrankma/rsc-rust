// Translated from com.openrsc.server.plugins.authentic.quests.members.watchtower.WatchTowerGorad by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WatchTowerGorad(WatchTowerGoradFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.watchtower.WatchTowerGorad" [TalkNpcTrigger, KillNpcTrigger, AttackNpcTrigger] {
    }
    methods {
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| WatchTowerGorad::of(this).block_kill_npc(player, n);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| WatchTowerGorad::of(this).on_kill_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| WatchTowerGorad::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| WatchTowerGorad::of(this).on_talk_npc(player, n);
        ATTACK_NPC_TRIGGER_BLOCK_ATTACK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| WatchTowerGorad::of(this).block_attack_npc(player, n);
        ATTACK_NPC_TRIGGER_ON_ATTACK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, affectedmob| WatchTowerGorad::of(this).on_attack_npc(player, affectedmob);
    }
}

impl WatchTowerGorad {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_kill_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::GORAD.id();
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::GORAD.id() {
                player.message(&s("Gorad has gone"));
                player.message(&s("He's dropped a tooth, I'll keep that!"));
                Functions::give(player, ItemId::OGRE_TOOTH.id(), 1);
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::GORAD.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::GORAD.id() {
                if player.get_cache().has_key(&s("ogre_grew")) {
                    Functions::say_3(player, n, &arr!([s("I've come to knock your teeth out!")])).await;
                    Functions::npcsay(player, n, &arr!([s("How dare you utter that foul language in my prescence!"), s("You shall die quickly vermin")])).await;
                    n.start_combat(player);
                } else if player.get_cache().has_key(&s("ogre_grew_p1")) || player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) > 0 {
                    Functions::say_3(player, n, &arr!([s("Hello")])).await;
                    Functions::npcsay(player, n, &arr!([s("Do you know who you are talking to ?")])).await;
                    let menu: i32 = Functions::multi_3(player, n, &arr!([s("A big ugly brown creature..."), s("I don't know who you are")])).await;
                    if menu == 0 {
                        Functions::npcsay(player, n, &arr!([s("The impudence! take that...")])).await;
                        player.damage(16);
                        Functions::say_3(player, n, &arr!([s("Ouch!")])).await;
                        player.message(&s("The ogre punched you hard in the face!"));
                    } else if menu == 1 {
                        Functions::npcsay(player, n, &arr!([s("I am Gorad - who you are dosen't matter"), s("Go now and you may live another day!")])).await;
                    }
                } else {
                    player.message(&s("Gorad is busy, try again later"));
                }
            }
        })
    }
    pub fn block_attack_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::GORAD.id();
    }
    pub fn on_attack_npc<'a>(&'a self, player: &'a Player, affectedmob: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if affectedmob.get_id() == NpcId::GORAD.id() {
                Functions::npcsay(player, affectedmob, &arr!([s("Ho Ho! why would I want to fight a worm ?"), s("Get lost!")])).await;
            }
        })
    }
}
