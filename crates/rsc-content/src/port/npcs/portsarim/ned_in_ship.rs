// Translated from com.openrsc.server.plugins.authentic.npcs.portsarim.NedInShip by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub NedInShip(NedInShipFields): Obj, "com.openrsc.server.plugins.authentic.npcs.portsarim.NedInShip" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| NedInShip::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| NedInShip::of(this).block_talk_npc(player, n);
    }
}

impl NedInShip {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_cache().has_key(&s("lumb_lady")) && player.get_cache().get_int(&s("lumb_lady")) == DragonSlayer::CRANDOR {
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("Is the ship ready to sail back?"), s("So are you enjoying this exotic island vacation?")])).await;
                if menu == 0 {
                    Functions::npcsay(player, n, &arr!([s("Well when we arrived the ship took a nasty jar from those rocks"), s("We may be stranded")])).await;
                } else if menu == 1 {
                    Functions::npcsay(player, n, &arr!([s("Well it would have been better if I'd bought my sun lotion"), s("Oh and the skeletons which won't let me leave the ship"), s("Probably aren't helping either")])).await;
                }
                return;
            } else {
                if player.get_quest_stage(ServerConstantsQuests::DRAGON_SLAYER) == 3 || player.get_quest_stage(ServerConstantsQuests::DRAGON_SLAYER) == -1 {
                    Functions::npcsay(player, n, &arr!([player.get_text(&s("NedInShipHelloAgain"))])).await;
                    let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Can you take me back to Crandor again"), s("How did you get back?")])).await;
                    if menu == 0 {
                        Functions::say_3(player, n, &arr!([s("Can you take me back to Crandor again?")])).await;
                        if player.get_cache().has_key(&s("ship_fixed")) {
                            Functions::npcsay(player, n, &arr!([s("Okie Dokie")])).await;
                            Functions::mes(&arr!([s("You feel the ship begin to move")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("You are out at sea")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("The ship is sailing")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("The ship is sailing")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("You feel a crunch")]));
                            Functions::delay_1(3).await;
                            player.teleport_3(281, 3472, false);
                            player.get_cache().remove(&s("ship_fixed"));
                            Functions::npcsay(player, n, &arr!([s("Aha we've arrived")])).await;
                            player.get_cache().set(&s("lumb_lady"), DragonSlayer::CRANDOR);
                        } else {
                            Functions::npcsay(player, n, &arr!([s("Well I would, but the last adventure"), s("Hasn't left this tub in the best of shapes"), s("You'll have to fix it again")])).await;
                        }
                    } else if menu == 1 {
                        Functions::say_3(player, n, &arr!([s("How did you get back?")])).await;
                        Functions::npcsay(player, n, &arr!([s("I got towed back by a passing friendly whale")])).await;
                    }
                    return;
                } else {
                    Functions::npcsay(player, n, &arr!([player.get_text(&s("NedInShipHelloThere"))])).await;
                    let opt: i32 = Functions::multi_3(player, n, &arr!([s("So are you going to take me to Crandor Island now then?"), s("So are you still up to sailing this ship?")])).await;
                    if opt == 0 {
                        Functions::npcsay(player, n, &arr!([s("Ok show me the map and we'll set sail now")])).await;
                        let mut gave_map: bool = false;
                        if player.get_carried_items().has_catalog_id_2(ItemId::MAP.id(), &Optional::of(&Some(false))) {
                            Functions::mes(&arr!([s("You give the map to ned")]));
                            Functions::delay_1(3).await;
                            Functions::say_3(player, n, &arr!([s("Here it is")])).await;
                            player.get_carried_items().remove(&Item::new(ItemId::MAP.id()));
                            gave_map = true;
                        } else if player.get_carried_items().has_catalog_id_2(ItemId::MAP_PIECE_1.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::MAP_PIECE_2.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::MAP_PIECE_3.id(), &Optional::of(&Some(false))) {
                            Functions::mes(&arr!([s("You give the parts of the map to ned")]));
                            Functions::delay_1(3).await;
                            Functions::say_3(player, n, &arr!([s("Here it is")])).await;
                            player.get_carried_items().remove(&Item::new(ItemId::MAP_PIECE_1.id()));
                            player.get_carried_items().remove(&Item::new(ItemId::MAP_PIECE_2.id()));
                            player.get_carried_items().remove(&Item::new(ItemId::MAP_PIECE_3.id()));
                            gave_map = true;
                        }
                        if gave_map {
                            player.message(&s("You feel the ship begin to move"));
                            Functions::delay_1(3).await;
                            player.message(&s("You are out at sea"));
                            Functions::delay_1(3).await;
                            player.message(&s("The ship is sailing"));
                            Functions::delay_1(3).await;
                            player.message(&s("The ship is sailing"));
                            Functions::delay_1(3).await;
                            player.message(&s("You feel a crunch"));
                            Functions::delay_1(3).await;
                            player.teleport_3(281, 3472, false);
                            player.get_cache().remove(&s("ship_fixed"));
                            Functions::npcsay(player, n, &arr!([s("Aha we've arrived")])).await;
                            player.get_cache().set(&s("lumb_lady"), DragonSlayer::CRANDOR);
                            player.update_quest_stage(ServerConstantsQuests::DRAGON_SLAYER, 3);
                            if player.get_cache().has_key(&s("dwarven_unlocked")) {
                                player.get_cache().remove(&s("dwarven_unlocked"));
                            }
                            if player.get_cache().has_key(&s("melzar_unlocked")) {
                                player.get_cache().remove(&s("melzar_unlocked"));
                            }
                        }
                    } else if opt == 1 {
                        Functions::npcsay(player, n, &arr!([s("Well I am a tad rusty"), s("I'm sure it'll all come back to me, once I get into action"), s("I hope...")])).await;
                    }
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::NED_BOAT.id();
    }
}
