// Translated from com.openrsc.server.plugins.authentic.quests.members.watchtower.WatchTowerGateObstacles by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WatchTowerGateObstacles(WatchTowerGateObstaclesFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.watchtower.WatchTowerGateObstacles" [OpLocTrigger, UseNpcTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| WatchTowerGateObstacles::of(this).block_op_loc(player, obj, command);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| WatchTowerGateObstacles::of(this).block_use_npc(player, npc, item);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| WatchTowerGateObstacles::of(this).on_op_loc(player, obj, command);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, npc, item| WatchTowerGateObstacles::of(this).on_use_npc(player, npc, item);
    }
}

impl WatchTowerGateObstacles {
    #[allow(non_snake_case)]
    pub fn NORTH_WEST_GATE() -> &'static Field<i32> {
        static_field!(i32 = 989)
    }
    #[allow(non_snake_case)]
    pub fn EAST_SOUTH_GATE() -> &'static Field<i32> {
        static_field!(i32 = 988)
    }
    #[allow(non_snake_case)]
    pub fn OGRE_ELCLAVE_GATE() -> &'static Field<i32> {
        static_field!(i32 = 1068)
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == WatchTowerGateObstacles::NORTH_WEST_GATE().get() || obj.get_id() == WatchTowerGateObstacles::EAST_SOUTH_GATE().get() || obj.get_id() == WatchTowerGateObstacles::OGRE_ELCLAVE_GATE().get();
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return !item.get_noted() && (npc.get_id() == NpcId::OGRE_GUARD_EASTGATE.id() && item.get_catalog_id() == ItemId::GOLD_BAR.id() || npc.get_id() == NpcId::OGRE_GUARD_WESTGATE.id() && DataConversions::in_array(&arr!([ItemId::OGRE_RELIC.id(), ItemId::OGRE_RELIC_PART_BASE.id(), ItemId::OGRE_RELIC_PART_BODY.id(), ItemId::OGRE_RELIC_PART_HEAD.id()]), item.get_catalog_id()));
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == WatchTowerGateObstacles::OGRE_ELCLAVE_GATE().get() {
                player.player_server_message(MessageType::QUEST, &s("The gate is locked tight"));
                player.message(&s("I'll have to find another way out..."));
            } else if obj.get_id() == WatchTowerGateObstacles::EAST_SOUTH_GATE().get() {
                let ogre_guard: Npc = Functions::ifnearvisnpc(player, NpcId::OGRE_GUARD_EASTGATE.id(), 5);
                if player.get_y() >= 794 {
                    player.teleport(630, 792);
                } else {
                    if !ogre_guard.is_null() {
                        if player.get_cache().has_key(&s("has_gold_ogre")) || player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == -1 {
                            if !ogre_guard.is_null() {
                                Functions::npcsay(player, &ogre_guard, &arr!([s("I know you creature, you may pass")])).await;
                                player.teleport(630, 795);
                            }
                        } else if player.get_cache().has_key(&s("get_gold_ogre")) {
                            if !ogre_guard.is_null() {
                                self.gold_check_guard(player, &ogre_guard).await;
                            }
                        } else {
                            if !ogre_guard.is_null() {
                                Functions::npcsay(player, &ogre_guard, &arr!([s("Halt!"), s("You cannot pass here")])).await;
                                Functions::say_3(player, &ogre_guard, &arr!([s("I am a friend to ogres")])).await;
                                Functions::npcsay(player, &ogre_guard, &arr!([s("You will be my friend only with gold"), s("Bring me a bar of pure gold and i will let you pass"), s("For now - begone!")])).await;
                                player.get_cache().store(&s("get_gold_ogre"), Some(true));
                                player.player_server_message(MessageType::QUEST, &s("The guard pushes you outside the city"));
                                player.teleport(635, 774);
                            }
                        }
                    } else {
                        player.message(&s("The Ogre guard is currently busy"));
                    }
                }
            } else if obj.get_id() == WatchTowerGateObstacles::NORTH_WEST_GATE().get() {
                let ogre_guard: Npc = Functions::ifnearvisnpc(player, NpcId::OGRE_GUARD_WESTGATE.id(), 5);
                if player.get_x() >= 666 {
                    player.teleport(665, 773);
                } else {
                    if !ogre_guard.is_null() {
                        if player.get_cache().has_key(&s("has_ogre_companionship")) || player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == -1 {
                            if !ogre_guard.is_null() {
                                Functions::npcsay(player, &ogre_guard, &arr!([s("It's the small creature"), s("You may pass")])).await;
                            }
                            player.teleport(667, 773);
                        } else if player.get_cache().has_key(&s("get_ogre_companionship")) {
                            if !ogre_guard.is_null() {
                                self.relic_check_guard(player, &ogre_guard).await;
                            }
                        } else {
                            if !ogre_guard.is_null() {
                                Functions::npcsay(player, &ogre_guard, &arr!([s("Stop creature!"), s("Only ogres and their friends allowed in this city"), s("Show me a sign of companionship"), s("And you may pass..."), s("Until then, back to whence you came!")])).await;
                                player.get_cache().store(&s("get_ogre_companionship"), Some(true));
                                player.player_server_message(MessageType::QUEST, &s("The guard pushes you back down the hill"));
                                player.teleport(635, 774);
                            }
                        }
                    } else {
                        player.message(&s("The ogre guard is currently busy"));
                    }
                }
            }
        })
    }
    pub fn relic_check_guard<'a>(&'a self, player: &'a Player, ogre_guard: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, ogre_guard, &arr!([s("Well, what proof of friendship did you bring ?")])).await;
            if player.get_carried_items().has_catalog_id_2(ItemId::OGRE_RELIC.id(), &Optional::of(&Some(false))) {
                Functions::say_3(player, ogre_guard, &arr!([s("I have a relic from a chieftan")])).await;
                Functions::npcsay(player, ogre_guard, &arr!([s("It's got the statue of Dalgroth"), s("Welcome to Gu'Tanoth"), s("Friend of the ogres")])).await;
                player.message(&s("The ogre guard lets you pass"));
                player.teleport(667, 773);
                player.get_cache().remove(&s("get_ogre_companionship"));
                player.get_cache().store(&s("has_ogre_companionship"), Some(true));
            } else {
                Functions::say_3(player, ogre_guard, &arr!([s("I don't have anything")])).await;
                Functions::npcsay(player, ogre_guard, &arr!([s("Why have you returned with no proof of companionship ?"), s("Back to whence you came!")])).await;
                player.player_server_message(MessageType::QUEST, &s("The guard pushes you back down the hill"));
                player.teleport(635, 774);
            }
        })
    }
    pub fn gold_check_guard<'a>(&'a self, player: &'a Player, ogre_guard: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, ogre_guard, &arr!([s("Creature, did you bring me the gold ?")])).await;
            if player.get_carried_items().has_catalog_id_2(ItemId::GOLD_BAR.id(), &Optional::of(&Some(false))) {
                Functions::say_3(player, ogre_guard, &arr!([s("Here it is")])).await;
                player.get_carried_items().remove(&Item::new(ItemId::GOLD_BAR.id()));
                Functions::npcsay(player, ogre_guard, &arr!([s("It's brought it!"), s("On your way")])).await;
                player.get_cache().remove(&s("get_gold_ogre"));
                player.get_cache().store(&s("has_gold_ogre"), Some(true));
                player.teleport(630, 795);
                player.message(&s("The ogre guard lets you pass"));
            } else {
                Functions::say_3(player, ogre_guard, &arr!([s("No I don't have it")])).await;
                Functions::npcsay(player, ogre_guard, &arr!([s("No gold, no passage"), s("get out of this city!")])).await;
                player.player_server_message(MessageType::QUEST, &s("The guard pushes you outside the city"));
                player.teleport(635, 774);
            }
        })
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let mut ogre_guard: Npc = null();
            if npc.get_id() == NpcId::OGRE_GUARD_EASTGATE.id() {
                if item.get_catalog_id() == ItemId::GOLD_BAR.id() {
                    ogre_guard = Functions::ifnearvisnpc(player, NpcId::OGRE_GUARD_WESTGATE.id(), 5);
                    if !ogre_guard.is_null() {
                        if player.get_cache().has_key(&s("has_gold_ogre")) || player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == -1 {
                            Functions::npcsay(player, &ogre_guard, &arr!([s("Yes, yes I've seen it!")])).await;
                            return;
                        }
                        self.gold_check_guard(player, &ogre_guard).await;
                    }
                }
            } else if npc.get_id() == NpcId::OGRE_GUARD_WESTGATE.id() {
                if DataConversions::in_array(&arr!([ItemId::OGRE_RELIC.id(), ItemId::OGRE_RELIC_PART_BASE.id(), ItemId::OGRE_RELIC_PART_BODY.id(), ItemId::OGRE_RELIC_PART_HEAD.id()]), item.get_catalog_id()) {
                    ogre_guard = Functions::ifnearvisnpc(player, NpcId::OGRE_GUARD_WESTGATE.id(), 5);
                    if !ogre_guard.is_null() && item.get_catalog_id() == ItemId::OGRE_RELIC.id() {
                        if player.get_cache().has_key(&s("has_ogre_companionship")) || player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == -1 {
                            Functions::npcsay(player, &ogre_guard, &arr!([s("Yes, yes I've seen it!")])).await;
                            return;
                        }
                        self.relic_check_guard(player, &ogre_guard).await;
                    } else {
                        Functions::npcsay(player, &ogre_guard, &arr!([s("What's this thing ?"), s("It looks a bit like our Dalgroth..."), s("But it's in bits... go away!")])).await;
                        player.player_server_message(MessageType::QUEST, &s("The guard pushes you back down the hill"));
                        player.teleport(635, 774);
                        player.get_cache().remove(&s("has_ogre_companionship"));
                        player.get_cache().store(&s("get_ogre_companionship"), Some(true));
                    }
                }
            }
        })
    }
}
