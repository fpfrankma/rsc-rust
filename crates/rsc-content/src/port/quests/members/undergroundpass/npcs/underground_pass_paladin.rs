// Translated from com.openrsc.server.plugins.authentic.quests.members.undergroundpass.npcs.UndergroundPassPaladin by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub UndergroundPassPaladin(UndergroundPassPaladinFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.undergroundpass.npcs.UndergroundPassPaladin" [TalkNpcTrigger, KillNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| UndergroundPassPaladin::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| UndergroundPassPaladin::of(this).on_talk_npc(player, n);
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| UndergroundPassPaladin::of(this).block_kill_npc(player, n);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| UndergroundPassPaladin::of(this).on_kill_npc(player, n);
    }
}

impl UndergroundPassPaladin {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::PALADIN_UNDERGROUND_BEARD.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            match player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) {
                4 => {
                    Functions::say_3(player, n, &arr!([s("hello paladin")])).await;
                    let rand: i32 = DataConversions::get_random().below(2);
                    if rand == 0 {
                        if !player.get_cache().has_key(&s("paladin_food")) {
                            Functions::npcsay(player, n, &arr!([s("you've done well to get this far traveller, here eat")])).await;
                            self.give_food(player, n);
                            Functions::say_3(player, n, &arr!([s("thanks")])).await;
                        }
                        Functions::npcsay(player, n, &arr!([s("you should leave this place now traveller"), s("i heard the crashing of rocks further down the cavern"), s("iban must be restless"), s("i have no doubt that zamorak still controls these caverns"), s("a little further on lies the great door of iban"), s("we've tried everything, but it will not let us enter"), s("leave now before iban awakes and it's too late")])).await;
                    } else {
                        Functions::npcsay(player, n, &arr!([s("traveller, what are you doing in this most unholy place?")])).await;
                        Functions::say_3(player, n, &arr!([s("i'm looking for safe route through the caverns"), s("under order of king lathas")])).await;
                        if !player.get_cache().has_key(&s("paladin_food")) {
                            Functions::npcsay(player, n, &arr!([s("you've done well to come this far, here eat")])).await;
                            self.give_food(player, n);
                        }
                        Functions::npcsay(player, n, &arr!([s("There's no doubt Iban still controls these caverns.."), s("we've also been looking for a passage through.."), s("a little further on lies the great door of iban.."), s("we've tried everything, but it will not let us enter.."), s("leave now before iban awakes and it's too late")])).await;
                    }
                }
                5 | 6 | 7 | 8 | -1 => {
                    Functions::say_3(player, n, &arr!([s("hello")])).await;
                    Functions::npcsay(player, n, &arr!([s("you again, die zamorakian scum")])).await;
                    n.start_combat(player);
                }
                _ => {}
            }
        })
    }
    pub fn give_food(&self, player: &Player, n: &Npc) {
        player.message(&s("the paladin gives you some food"));
        Functions::give(player, ItemId::MEAT_PIE.id(), 2);
        Functions::give(player, ItemId::STEW.id(), 1);
        Functions::give(player, ItemId::BREAD.id(), 2);
        Functions::give(player, ItemId::TWO_ATTACK_POTION.id(), 1);
        Functions::give(player, ItemId::TWO_RESTORE_PRAYER_POTION.id(), 1);
        player.get_cache().store(&s("paladin_food"), Some(true));
    }
    pub fn block_kill_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::PALADIN_UNDERGROUND_BEARD.id() || n.get_id() == NpcId::PALADIN_UNDERGROUND.id();
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::PALADIN_UNDERGROUND_BEARD.id() {
                Functions::mes(&arr!([s("the paladin slumps to the floor")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("you search his body")]));
                Functions::delay_1(3).await;
                if !player.get_carried_items().has_catalog_id_2(ItemId::COAT_OF_ARMS_RED.id(), &Optional::<Option<bool>>::empty()) {
                    Functions::give(player, ItemId::COAT_OF_ARMS_RED.id(), 1);
                    player.message(&s("and find a paladin coat of arms"));
                } else {
                    player.message(&s("but find nothing"));
                }
            } else if n.get_id() == NpcId::PALADIN_UNDERGROUND.id() {
                Functions::mes(&arr!([s("the paladin slumps to the floor")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("you search his body")]));
                Functions::delay_1(3).await;
                if !Functions::ifheld_3(player, ItemId::COAT_OF_ARMS_BLUE.id(), 2) {
                    Functions::give(player, ItemId::COAT_OF_ARMS_BLUE.id(), 1);
                    player.message(&s("and find a paladin coat of arms"));
                } else {
                    player.message(&s("but find nothing"));
                }
            }
        })
    }
}
