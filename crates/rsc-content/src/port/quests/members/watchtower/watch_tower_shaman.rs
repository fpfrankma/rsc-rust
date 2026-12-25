// Translated from com.openrsc.server.plugins.authentic.quests.members.watchtower.WatchTowerShaman by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WatchTowerShaman(WatchTowerShamanFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.watchtower.WatchTowerShaman" [TalkNpcTrigger, UseNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| WatchTowerShaman::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| WatchTowerShaman::of(this).on_talk_npc(player, n);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| WatchTowerShaman::of(this).block_use_npc(player, npc, item);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, n, item| WatchTowerShaman::of(this).on_use_npc(player, n, item);
    }
}

impl WatchTowerShaman {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::OGRE_SHAMAN.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::OGRE_SHAMAN.id() {
                Functions::npcsay(player, n, &arr!([s("Grr! how dare you talk to us"), s("We will destroy you!")])).await;
                player.message(&s("A magic blast comes from the shaman"));
                n.display_npc_teleport_bubble(n.get_x(), n.get_y());
                player.damage(((Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) as f64) * 0.2 + 10.0) as i32);
                player.message(&s("You are badly injured by the blast"));
            }
        })
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return npc.get_id() == NpcId::OGRE_SHAMAN.id() && (item.get_catalog_id() == ItemId::MAGIC_OGRE_POTION.id() || item.get_catalog_id() == ItemId::OGRE_POTION.id());
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, n: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::OGRE_SHAMAN.id() && item.get_catalog_id() == ItemId::MAGIC_OGRE_POTION.id() {
                if Functions::get_current_level(player, Skill::MAGIC().get().id().unwrap()) < 14 {
                    player.message(&s("You need a level of 14 magic first"));
                    return;
                }
                player.message(&s("There is a bright flash"));
                player.message(&s("The ogre dissolves into spirit form"));
                Functions::display_teleport_bubble(player, n.get_x(), n.get_y(), true);
                Functions::delnpc(n, true);
                if player.get_cache().has_key(&s("shaman_count")) {
                    let shaman_done: i32 = player.get_cache().get_int(&s("shaman_count"));
                    if player.get_cache().get_int(&s("shaman_count")) < 6 {
                        player.get_cache().set(&s("shaman_count"), shaman_done + 1);
                    }
                    if shaman_done == 1 {
                        Functions::say_3(player, &null(), &arr!([s("Thats the second one gone...")])).await;
                    } else if shaman_done == 2 {
                        Functions::say_3(player, &null(), &arr!([s("Thats the next one dealt with...")])).await;
                    } else if shaman_done == 3 {
                        Functions::say_3(player, &null(), &arr!([s("There goes another one...")])).await;
                    } else if shaman_done == 4 {
                        Functions::say_3(player, &null(), &arr!([s("Thats five, only one more left now...")])).await;
                    } else if shaman_done == 5 || player.get_cache().get_int(&s("shaman_count")) == 6 {
                        player.message(&s("You hear a scream..."));
                        player.message(&s("The shaman dissolves before your eyes!"));
                        player.message(&s("A crystal drops from the hand of the dissappearing ogre!"));
                        player.message(&s("You snatch it up quickly"));
                        player.get_carried_items().remove(&Item::new(ItemId::MAGIC_OGRE_POTION.id()));
                        Functions::give(player, ItemId::EMPTY_VIAL.id(), 1);
                        Functions::give(player, ItemId::POWERING_CRYSTAL3.id(), 1);
                        if player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == 8 {
                            player.update_quest_stage(ServerConstantsQuests::WATCHTOWER, 9);
                        }
                    }
                } else {
                    player.get_cache().set(&s("shaman_count"), 1);
                    Functions::say_3(player, &null(), &arr!([s("Thats one destroyed...")])).await;
                }
            } else if n.get_id() == NpcId::OGRE_SHAMAN.id() && item.get_catalog_id() == ItemId::OGRE_POTION.id() {
                player.message(&s("There is a small flash"));
                player.message(&s("But the potion was ineffective"));
                Functions::say_3(player, &null(), &arr!([s("Oh no! I better go back to the wizards about this")])).await;
            }
        })
    }
}
