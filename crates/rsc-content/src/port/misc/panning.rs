// Translated from com.openrsc.server.plugins.authentic.misc.Panning by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Panning(PanningFields): Obj, "com.openrsc.server.plugins.authentic.misc.Panning" [OpLocTrigger, UseLocTrigger, UseNpcTrigger, OpInvTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| Panning::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| Panning::of(this).on_op_loc(player, obj, command);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| Panning::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| Panning::of(this).on_use_loc(player, obj, item);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| Panning::of(this).block_use_npc(player, npc, item);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, npc, item| Panning::of(this).on_use_npc(player, npc, item);
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| Panning::of(this).block_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| Panning::of(this).on_op_inv(player, inv_index, item, command);
    }
}

impl Panning {
    #[allow(non_snake_case)]
    pub fn PANNING_POINT() -> &'static Field<i32> {
        static_field!(i32 = 1058)
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == Panning::PANNING_POINT().get();
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == Panning::PANNING_POINT().get() {
                player.message(&s("If I had a panning tray I could pan here"));
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == Panning::PANNING_POINT().get();
    }
    pub fn handle_panning<'a>(&'a self, obj: &'a GameObject, item: &'a Item, player: &'a Player) -> Later<'a, bool> {
        Box::pin(async move {
            if !player.get_cache().has_key(&s("unlocked_panning")) {
                return false;
            }
            Functions::thinkbubble(&Item::new(ItemId::PANNING_TRAY.id()));
            player.play_sound(&s("mix"));
            player.player_server_message(MessageType::QUEST, &s("You scrape the tray along the bottom"));
            Functions::mes(&arr!([s("You swirl away the excess water")]));
            Functions::delay_1(3).await;
            Functions::thinkbubble(&Item::new(ItemId::PANNING_TRAY_FULL.id()));
            player.player_server_message(MessageType::QUEST, &s("You lift the full tray from the water"));
            player.get_carried_items().remove(&Item::new(ItemId::PANNING_TRAY.id()));
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::PANNING_TRAY_FULL.id()));
            player.inc_exp(Skill::MINING().get().id().unwrap(), 20, true);
            return false;
        })
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == Panning::PANNING_POINT().get() {
                if item.get_catalog_id() == ItemId::PANNING_TRAY.id() {
                    let guide: Npc = Functions::ifnearvisnpc(player, NpcId::DIGSITE_GUIDE.id(), 15);
                    if !guide.is_null() {
                        if !player.get_cache().has_key(&s("unlocked_panning")) {
                            Functions::npcsay(player, &guide, &arr!([s("Hey! you can't pan yet!")])).await;
                            Functions::say_3(player, &guide, &arr!([s("Why not ?")])).await;
                            Functions::npcsay(player, &guide, &arr!([s("We do not allow the uninvited to pan here")])).await;
                            let menu: i32 = Functions::multi_3(player, &guide, &arr!([s("Okay, forget it"), s("So how do I become invited then ?")])).await;
                            if menu == 0 {
                                Functions::npcsay(player, &guide, &arr!([s("You can of course use this place when you know what you are doing")])).await;
                            } else if menu == 1 {
                                Functions::npcsay(player, &guide, &arr!([s("I'm not supposed to let people pan here"), s("Unless they have permission from the authorities first"), s("Mind you I could let you have a go..."), s("If you're willing to do me a favour")])).await;
                                Functions::say_3(player, &guide, &arr!([s("What's that ?")])).await;
                                Functions::npcsay(player, &guide, &arr!([s("Well...to be honest..."), s("What I would really like..."), s("Is a nice cup of tea !")])).await;
                                Functions::say_3(player, &guide, &arr!([s("Tea !?")])).await;
                                Functions::npcsay(player, &guide, &arr!([s("Absolutely, I'm parched !"), s("If you could bring me one of those..."), s("I would be more than willing to let you pan here")])).await;
                            }
                        } else {
                            self.handle_panning(obj, item, player).await;
                        }
                    }
                } else if item.get_catalog_id() == ItemId::PANNING_TRAY_FULL.id() {
                    player.player_server_message(MessageType::QUEST, &s("This panning tray already contains something"));
                } else if item.get_catalog_id() == ItemId::PANNING_TRAY_GOLD_NUGGET.id() {
                    player.player_server_message(MessageType::QUEST, &s("This panning tray already contains gold"));
                }
            }
        })
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return npc.get_id() == NpcId::DIGSITE_GUIDE.id();
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::DIGSITE_GUIDE.id() {
                if item.get_catalog_id() == ItemId::PANNING_TRAY.id() {
                    player.message(&s("You give the panning tray to the guide"));
                    Functions::npcsay(player, npc, &arr!([s("Yes, this is a panning tray...")])).await;
                }
                if item.get_catalog_id() == ItemId::PANNING_TRAY_FULL.id() {
                    player.message(&s("You give the full panning tray to the guide"));
                    Functions::npcsay(player, npc, &arr!([s("This is no good to me"), s("I don't deal with finds")])).await;
                }
                if item.get_catalog_id() == ItemId::PANNING_TRAY_GOLD_NUGGET.id() {
                    player.message(&s("You give the full panning tray to the guide"));
                    Functions::npcsay(player, npc, &arr!([s("I am afraid I don't deal with finds"), s("That's not my job")])).await;
                }
                if item.get_catalog_id() == ItemId::CUP_OF_TEA.id() {
                    if player.get_cache().has_key(&s("unlocked_panning")) {
                        Functions::npcsay(player, npc, &arr!([s("No thanks, I've had enough!")])).await;
                    } else {
                        Functions::npcsay(player, npc, &arr!([s("Ah! Lovely!"), s("You can't beat a good cuppa..."), s("You're free to pan all you want")])).await;
                        Functions::say_3(player, npc, &arr!([s("Thanks")])).await;
                        player.get_carried_items().remove(&Item::new(ItemId::CUP_OF_TEA.id()));
                        player.get_cache().store(&s("unlocked_panning"), Some(true));
                    }
                }
            }
        })
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return item.get_catalog_id() == ItemId::PANNING_TRAY.id() || item.get_catalog_id() == ItemId::PANNING_TRAY_FULL.id() || item.get_catalog_id() == ItemId::PANNING_TRAY_GOLD_NUGGET.id();
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::PANNING_TRAY.id() {
                player.player_server_message(MessageType::QUEST, &s("You search the contents of the tray"));
                Functions::say_3(player, &null(), &arr!([s("Err, why am I searching an empty tray ?")])).await;
            } else if item.get_catalog_id() == ItemId::PANNING_TRAY_FULL.id() {
                Functions::mes(&arr!([s("You search the contents of the tray...")]));
                Functions::delay_1(3).await;
                let random_number: i32 = DataConversions::random(0, 100);
                let mut add_item: i32 = -1;
                let mut add_amount: i32 = 1;
                if random_number < 40 {
                    add_item = -1;
                } else if random_number < 50 {
                    add_item = ItemId::UNCUT_OPAL.id();
                } else if random_number < 60 {
                    add_item = ItemId::UNCUT_JADE.id();
                } else if random_number < 70 {
                    add_item = ItemId::COINS.id();
                    let random_coins: Array<i32> = arr!([1, 2, 5, 10]);
                    add_amount = random_coins.at(DataConversions::random(0, random_coins.len() - 1));
                } else if random_number < 80 {
                    add_item = ItemId::ROCK_SAMPLE_ORANGE.id();
                } else if random_number < 90 {
                    add_item = ItemId::GOLD_NUGGETS.id();
                } else if random_number < 100 {
                    add_item = ItemId::UNCUT_SAPPHIRE.id();
                }
                player.get_carried_items().remove(&Item::new(ItemId::PANNING_TRAY_FULL.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::PANNING_TRAY.id()));
                if add_item != -1 {
                    if add_item == ItemId::COINS.id() {
                        player.player_server_message(MessageType::QUEST, &s("You find some coins within the mud"));
                    } else if add_item == ItemId::ROCK_SAMPLE_ORANGE.id() {
                        player.player_server_message(MessageType::QUEST, &s("You find a rock sample covered in mud"));
                    } else if add_item == ItemId::UNCUT_OPAL.id() || add_item == ItemId::UNCUT_JADE.id() || add_item == ItemId::UNCUT_SAPPHIRE.id() {
                        player.player_server_message(MessageType::QUEST, &s("You find a gem within the mud!"));
                    } else if add_item == ItemId::PANNING_TRAY_GOLD_NUGGET.id() {
                        player.player_server_message(MessageType::QUEST, &s("You find some gold nuggets within the mud!"));
                    }
                    Functions::give(player, add_item, add_amount);
                } else {
                    player.player_server_message(MessageType::QUEST, &s("The tray contains only plain mud"));
                }
            } else if item.get_catalog_id() == ItemId::PANNING_TRAY_GOLD_NUGGET.id() {
                player.get_carried_items().remove(&Item::new(ItemId::PANNING_TRAY_GOLD_NUGGET.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::PANNING_TRAY.id()));
                Functions::give(player, ItemId::GOLD_NUGGETS.id(), 1);
                player.message(&s("You take the gold form the panning tray"));
                player.message(&s("You have a handful of gold nuggets"));
            }
        })
    }
}
