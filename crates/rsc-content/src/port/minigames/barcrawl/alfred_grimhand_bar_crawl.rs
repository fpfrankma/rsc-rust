// Translated from com.openrsc.server.plugins.authentic.minigames.barcrawl.AlfredGrimhandBarCrawl by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub AlfredGrimhandBarCrawl(AlfredGrimhandBarCrawlFields): Obj, "com.openrsc.server.plugins.authentic.minigames.barcrawl.AlfredGrimhandBarCrawl" [MiniGameInterface, TalkNpcTrigger, OpLocTrigger] {
    }
    methods {
        MINI_GAME_INTERFACE_GET_MINI_GAME_ID: fn(&Obj) -> i32 = |this| AlfredGrimhandBarCrawl::of(this).get_mini_game_id();
        MINI_GAME_INTERFACE_GET_MINI_GAME_NAME: fn(&Obj) -> Str = |this| AlfredGrimhandBarCrawl::of(this).get_mini_game_name();
        MINI_GAME_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| AlfredGrimhandBarCrawl::of(this).is_members();
        MINI_GAME_INTERFACE_HANDLE_REWARD: fn(&Obj, &Player) = |this, player| AlfredGrimhandBarCrawl::of(this).handle_reward(player);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| AlfredGrimhandBarCrawl::of(this).block_op_loc(player, obj, command);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| AlfredGrimhandBarCrawl::of(this).block_talk_npc(player, n);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| AlfredGrimhandBarCrawl::of(this).on_op_loc(player, obj, command);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| AlfredGrimhandBarCrawl::of(this).on_talk_npc(player, n);
    }
}

impl AlfredGrimhandBarCrawl {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_mini_game_id(&self) -> i32 {
        return Minigames::ALFRED_GRIMHANDS_BARCRAWL;
    }
    pub fn get_mini_game_name(&self) -> Str {
        return s("Alfred Grimhand's Barcrawl (members)");
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward(&self, player: &Player) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 311 && obj.get_x() == 494;
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::BARBARIAN_GUARD.id();
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 311 && obj.get_x() == 494 {
                if player.get_cache().has_key(&s("barcrawl_completed")) {
                    Functions::do_gate(player, obj).await;
                    return;
                }
                let barbarian: Npc = player.get_world().get_npc_5(NpcId::BARBARIAN_GUARD.id(), 494, 500, 538, 550);
                if !barbarian.is_null() {
                    barbarian.initialize_talk_script(player);
                }
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::BARBARIAN_GUARD.id() {
                if player.get_cache().has_key(&s("barcrawl_completed")) {
                    Functions::npcsay(player, n, &arr!([s("Ello friend")])).await;
                    return;
                }
                if player.get_cache().has_key(&s("barcrawl")) {
                    Functions::npcsay(player, n, &arr!([s("So hows the barcrawl coming along?")])).await;
                    if !player.get_carried_items().has_catalog_id_2(ItemId::BARCRAWL_CARD.id(), &Optional::of(&Some(false))) {
                        let third: i32 = Functions::multi_4(player, n, false, &arr!([s("I've lost my  barcrawl card"), s("Not to bad, my barcrawl card is in my bank now")])).await;
                        if third == 0 {
                            Functions::npcsay(player, n, &arr!([s("What are you like?"), s("You're gonna have to start all over now"), s("Here you go, have another barcrawl card")])).await;
                            Functions::give(player, ItemId::BARCRAWL_CARD.id(), 1);
                            player.get_cache().remove(&s("barone"));
                            player.get_cache().remove(&s("bartwo"));
                            player.get_cache().remove(&s("barthree"));
                            player.get_cache().remove(&s("barfour"));
                            player.get_cache().remove(&s("barfive"));
                            player.get_cache().remove(&s("barsix"));
                        } else if third == 1 {
                            Functions::say_3(player, n, &arr!([s("Not to bad, my barcrawl card is in my bank now")])).await;
                            Functions::npcsay(player, n, &arr!([s("You need it with you when you are going on a barcrawl")])).await;
                        }
                        return;
                    } else if player.get_cache().has_key(&s("barone")) && player.get_cache().has_key(&s("bartwo")) && player.get_cache().has_key(&s("barthree")) && player.get_cache().has_key(&s("barfour")) && player.get_cache().has_key(&s("barfive")) && player.get_cache().has_key(&s("barsix")) && player.get_carried_items().has_catalog_id_2(ItemId::BARCRAWL_CARD.id(), &Optional::of(&Some(false))) {
                        Functions::say_3(player, n, &arr!([s("I think I jusht about done them all, but I losht count")])).await;
                        Functions::mes(&arr!([s("You give the card to the barbarian")]));
                        Functions::delay_1(3).await;
                        player.get_carried_items().remove(&Item::new(ItemId::BARCRAWL_CARD.id()));
                        Functions::npcsay(player, n, &arr!([s("Yep that seems fine"), s("I never learned to read, but you look like you've drunk plenty"), s("You can come in now")])).await;
                        player.get_cache().store(&s("barcrawl_completed"), Some(true));
                        player.get_cache().remove(&s("barone"));
                        player.get_cache().remove(&s("bartwo"));
                        player.get_cache().remove(&s("barthree"));
                        player.get_cache().remove(&s("barfour"));
                        player.get_cache().remove(&s("barfive"));
                        player.get_cache().remove(&s("barsix"));
                        player.send_mini_game_complete(self.get_mini_game_id(), &Optional::<Str>::empty());
                    } else {
                        Functions::say_3(player, n, &arr!([s("I haven't finished it yet")])).await;
                        Functions::npcsay(player, n, &arr!([s("Well come back when you have, you lightweight")])).await;
                    }
                    return;
                }
                Functions::npcsay(player, n, &arr!([s("Oi whaddya want?")])).await;
                let first: i32 = Functions::multi_3(player, n, &arr!([s("I want to come through this gate"), s("I want some money")])).await;
                if first == 0 {
                    Functions::npcsay(player, n, &arr!([s("Barbarians only"), s("Are you a barbarian?"), s("You don't look like one")])).await;
                    let second: i32 = Functions::multi_3(player, n, &arr!([s("Hmm, yep you've got me there"), s("Looks can be deceiving, I am in fact a barbarian")])).await;
                    if second == 0 {
                    } else if second == 1 {
                        Functions::npcsay(player, n, &arr!([s("If you're a barbarian you need to be able to drink like one"), s("We barbarians like a good drink"), s("And I have the perfect challenge for you"), s("The Alfred Grimhand barcrawl"), s("First done by Alfred Grimhand")])).await;
                        Functions::mes(&arr!([s("The guard hands you a barcrawl card")]));
                        Functions::delay_1(3).await;
                        Functions::give(player, ItemId::BARCRAWL_CARD.id(), 1);
                        Functions::npcsay(player, n, &arr!([s("Take that card to each of the bars named on it"), s("The bartenders all know what it means"), s("We're kinda well known"), s("They'll give you their strongest drink and sign your card"), s("When you done all that, we'll be happy to let you in")])).await;
                        player.get_cache().store(&s("barcrawl"), Some(true));
                    }
                } else if first == 1 {
                    Functions::npcsay(player, n, &arr!([s("Well do I look like a banker to you?")])).await;
                }
            }
        })
    }
}
