// Translated from com.openrsc.server.plugins.authentic.npcs.varrock.Thrander by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Thrander(ThranderFields): Obj, "com.openrsc.server.plugins.authentic.npcs.varrock.Thrander" [TalkNpcTrigger, UseNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Thrander::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Thrander::of(this).on_talk_npc(player, n);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| Thrander::of(this).block_use_npc(player, npc, item);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, npc, item| Thrander::of(this).on_use_npc(player, npc, item);
    }
}

impl Thrander {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::THRANDER.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            RuneScript::npcsay(&arr!([s("Hello I'm Thrander the smith"), s("I'm an expert in armour modification"), s("Give me your armour designed for men"), s("And I can convert it into something more comfortable for a women"), s("And visa versa")])).await;
        })
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return npc.get_id() == NpcId::THRANDER.id() && (self.is_exchangeable(player, item) || self.is_dragon(player, item));
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if self.is_exchangeable(player, item) {
                let new_id: i32 = self.get_new_id(item);
                let new_item: Item = Item::new(new_id);
                let mut item_name_lower: Str = item.get_def(&player.get_world()).get_name().to_lower_case();
                let mut new_item_name_lower: Str = new_item.get_def(&player.get_world()).get_name().to_lower_case();
                let metal: Str = item_name_lower.substring(0, item_name_lower.index_of_char(ch(' ') as i32));
                if metal.equals(&s("steel")) {
                    item_name_lower = cat!(item_name_lower.substring(0, 1).to_upper_case(), item_name_lower.substring_from(1));
                    new_item_name_lower = cat!(new_item_name_lower.substring(0, 1).to_upper_case(), new_item_name_lower.substring_from(1));
                }
                if !RuneScript::ifheld(item.get_catalog_id(), 1) {
                    RuneScript::mes(&arr!([s("Nothing interesting happens.")]));
                    return;
                }
                RuneScript::remove(item.get_catalog_id(), 1);
                if item_name_lower.contains(&s("top")) || item_name_lower.contains(&s("body")) {
                    RuneScript::mes(&arr!([cat!("You give Thrander a ", item_name_lower)]));
                    RuneScript::delay_1(3).await;
                    RuneScript::mes(&arr!([s("Thrander hammers it for a bit")]));
                    RuneScript::delay_1(3).await;
                    RuneScript::mes(&arr!([cat!("Thrander gives you a ", new_item_name_lower)]));
                } else if item_name_lower.contains(&s("skirt")) {
                    RuneScript::mes(&arr!([cat!("You give Thrander a ", metal, " skirt")]));
                    RuneScript::delay_1(3).await;
                    RuneScript::mes(&arr!([s("Thrander hammers it for a bit")]));
                    RuneScript::delay_1(3).await;
                    RuneScript::mes(&arr!([cat!("Thrander gives you some ", new_item_name_lower)]));
                } else if item_name_lower.contains(&s("legs")) {
                    RuneScript::mes(&arr!([cat!("You give Thrander some ", item_name_lower)]));
                    RuneScript::delay_1(3).await;
                    RuneScript::mes(&arr!([s("Thrander hammers it for a bit")]));
                    RuneScript::delay_1(3).await;
                    RuneScript::mes(&arr!([cat!("Thrander gives you a ", metal, " skirt")]));
                }
                RuneScript::give(new_id, 1);
            } else if self.is_dragon(player, item) {
                RuneScript::npcsay(&arr!([s("Where did you get that?"), s("I'm sorry"), s("But I can't work this kind of metal")])).await;
            } else {
                RuneScript::mes(&arr!([s("Nothing interesting happens")]));
            }
        })
    }
    pub fn get_new_id(&self, item: &Item) -> i32 {
        let mut new_id: i32 = ItemId::NOTHING.id();
        match ItemId::get_by_id(Some(item.get_catalog_id())).checked() {
            ItemId::BRONZE_PLATE_MAIL_TOP => {
                new_id = ItemId::BRONZE_PLATE_MAIL_BODY.id();
            }
            ItemId::IRON_PLATE_MAIL_TOP => {
                new_id = ItemId::IRON_PLATE_MAIL_BODY.id();
            }
            ItemId::STEEL_PLATE_MAIL_TOP => {
                new_id = ItemId::STEEL_PLATE_MAIL_BODY.id();
            }
            ItemId::BLACK_PLATE_MAIL_TOP => {
                new_id = ItemId::BLACK_PLATE_MAIL_BODY.id();
            }
            ItemId::MITHRIL_PLATE_MAIL_TOP => {
                new_id = ItemId::MITHRIL_PLATE_MAIL_BODY.id();
            }
            ItemId::ADAMANTITE_PLATE_MAIL_TOP => {
                new_id = ItemId::ADAMANTITE_PLATE_MAIL_BODY.id();
            }
            ItemId::RUNE_PLATE_MAIL_TOP => {
                new_id = ItemId::RUNE_PLATE_MAIL_BODY.id();
            }
            ItemId::BRONZE_PLATE_MAIL_BODY => {
                new_id = ItemId::BRONZE_PLATE_MAIL_TOP.id();
            }
            ItemId::IRON_PLATE_MAIL_BODY => {
                new_id = ItemId::IRON_PLATE_MAIL_TOP.id();
            }
            ItemId::STEEL_PLATE_MAIL_BODY => {
                new_id = ItemId::STEEL_PLATE_MAIL_TOP.id();
            }
            ItemId::BLACK_PLATE_MAIL_BODY => {
                new_id = ItemId::BLACK_PLATE_MAIL_TOP.id();
            }
            ItemId::MITHRIL_PLATE_MAIL_BODY => {
                new_id = ItemId::MITHRIL_PLATE_MAIL_TOP.id();
            }
            ItemId::ADAMANTITE_PLATE_MAIL_BODY => {
                new_id = ItemId::ADAMANTITE_PLATE_MAIL_TOP.id();
            }
            ItemId::RUNE_PLATE_MAIL_BODY => {
                new_id = ItemId::RUNE_PLATE_MAIL_TOP.id();
            }
            ItemId::BRONZE_PLATED_SKIRT => {
                new_id = ItemId::BRONZE_PLATE_MAIL_LEGS.id();
            }
            ItemId::IRON_PLATED_SKIRT => {
                new_id = ItemId::IRON_PLATE_MAIL_LEGS.id();
            }
            ItemId::STEEL_PLATED_SKIRT => {
                new_id = ItemId::STEEL_PLATE_MAIL_LEGS.id();
            }
            ItemId::BLACK_PLATED_SKIRT => {
                new_id = ItemId::BLACK_PLATE_MAIL_LEGS.id();
            }
            ItemId::MITHRIL_PLATED_SKIRT => {
                new_id = ItemId::MITHRIL_PLATE_MAIL_LEGS.id();
            }
            ItemId::ADAMANTITE_PLATED_SKIRT => {
                new_id = ItemId::ADAMANTITE_PLATE_MAIL_LEGS.id();
            }
            ItemId::RUNE_SKIRT => {
                new_id = ItemId::RUNE_PLATE_MAIL_LEGS.id();
            }
            ItemId::BRONZE_PLATE_MAIL_LEGS => {
                new_id = ItemId::BRONZE_PLATED_SKIRT.id();
            }
            ItemId::IRON_PLATE_MAIL_LEGS => {
                new_id = ItemId::IRON_PLATED_SKIRT.id();
            }
            ItemId::STEEL_PLATE_MAIL_LEGS => {
                new_id = ItemId::STEEL_PLATED_SKIRT.id();
            }
            ItemId::BLACK_PLATE_MAIL_LEGS => {
                new_id = ItemId::BLACK_PLATED_SKIRT.id();
            }
            ItemId::MITHRIL_PLATE_MAIL_LEGS => {
                new_id = ItemId::MITHRIL_PLATED_SKIRT.id();
            }
            ItemId::ADAMANTITE_PLATE_MAIL_LEGS => {
                new_id = ItemId::ADAMANTITE_PLATED_SKIRT.id();
            }
            ItemId::RUNE_PLATE_MAIL_LEGS => {
                new_id = ItemId::RUNE_SKIRT.id();
            }
            ItemId::BRONZE_CHAIN_MAIL_TOP => {
                new_id = ItemId::BRONZE_CHAIN_MAIL_BODY.id();
            }
            ItemId::IRON_CHAIN_MAIL_TOP => {
                new_id = ItemId::IRON_CHAIN_MAIL_BODY.id();
            }
            ItemId::STEEL_CHAIN_MAIL_TOP => {
                new_id = ItemId::STEEL_CHAIN_MAIL_BODY.id();
            }
            ItemId::BLACK_CHAIN_MAIL_TOP => {
                new_id = ItemId::BLACK_CHAIN_MAIL_BODY.id();
            }
            ItemId::MITHRIL_CHAIN_MAIL_TOP => {
                new_id = ItemId::MITHRIL_CHAIN_MAIL_BODY.id();
            }
            ItemId::ADAMANTITE_CHAIN_MAIL_TOP => {
                new_id = ItemId::ADAMANTITE_CHAIN_MAIL_BODY.id();
            }
            ItemId::RUNE_CHAIN_MAIL_TOP => {
                new_id = ItemId::RUNE_CHAIN_MAIL_BODY.id();
            }
            ItemId::BRONZE_CHAIN_MAIL_BODY => {
                new_id = ItemId::BRONZE_CHAIN_MAIL_TOP.id();
            }
            ItemId::IRON_CHAIN_MAIL_BODY => {
                new_id = ItemId::IRON_CHAIN_MAIL_TOP.id();
            }
            ItemId::STEEL_CHAIN_MAIL_BODY => {
                new_id = ItemId::STEEL_CHAIN_MAIL_TOP.id();
            }
            ItemId::BLACK_CHAIN_MAIL_BODY => {
                new_id = ItemId::BLACK_CHAIN_MAIL_TOP.id();
            }
            ItemId::MITHRIL_CHAIN_MAIL_BODY => {
                new_id = ItemId::MITHRIL_CHAIN_MAIL_TOP.id();
            }
            ItemId::ADAMANTITE_CHAIN_MAIL_BODY => {
                new_id = ItemId::ADAMANTITE_CHAIN_MAIL_TOP.id();
            }
            ItemId::RUNE_CHAIN_MAIL_BODY => {
                new_id = ItemId::RUNE_CHAIN_MAIL_TOP.id();
            }
            ItemId::IRONMAN_PLATE_TOP => {
                new_id = ItemId::IRONMAN_PLATEBODY.id();
            }
            ItemId::IRONMAN_PLATED_SKIRT => {
                new_id = ItemId::IRONMAN_PLATELEGS.id();
            }
            ItemId::ULTIMATE_IRONMAN_PLATE_TOP => {
                new_id = ItemId::ULTIMATE_IRONMAN_PLATEBODY.id();
            }
            ItemId::ULTIMATE_IRONMAN_PLATED_SKIRT => {
                new_id = ItemId::ULTIMATE_IRONMAN_PLATELEGS.id();
            }
            ItemId::HARDCORE_IRONMAN_PLATE_TOP => {
                new_id = ItemId::HARDCORE_IRONMAN_PLATEBODY.id();
            }
            ItemId::HARDCORE_IRONMAN_PLATED_SKIRT => {
                new_id = ItemId::HARDCORE_IRONMAN_PLATELEGS.id();
            }
            ItemId::IRONMAN_PLATEBODY => {
                new_id = ItemId::IRONMAN_PLATE_TOP.id();
            }
            ItemId::IRONMAN_PLATELEGS => {
                new_id = ItemId::IRONMAN_PLATED_SKIRT.id();
            }
            ItemId::ULTIMATE_IRONMAN_PLATEBODY => {
                new_id = ItemId::ULTIMATE_IRONMAN_PLATE_TOP.id();
            }
            ItemId::ULTIMATE_IRONMAN_PLATELEGS => {
                new_id = ItemId::ULTIMATE_IRONMAN_PLATED_SKIRT.id();
            }
            ItemId::HARDCORE_IRONMAN_PLATEBODY => {
                new_id = ItemId::HARDCORE_IRONMAN_PLATE_TOP.id();
            }
            ItemId::HARDCORE_IRONMAN_PLATELEGS => {
                new_id = ItemId::HARDCORE_IRONMAN_PLATED_SKIRT.id();
            }
            _ => {
            }
        }
        return new_id;
    }
    pub fn is_exchangeable(&self, player: &Player, item: &Item) -> bool {
        let is_authentic_item: bool = Functions::in_array_object_objects(&item.get_catalog_id().obj(), &arr!([ItemId::BRONZE_PLATE_MAIL_TOP.id().obj(), ItemId::IRON_PLATE_MAIL_TOP.id().obj(), ItemId::STEEL_PLATE_MAIL_TOP.id().obj(), ItemId::BLACK_PLATE_MAIL_TOP.id().obj(), ItemId::MITHRIL_PLATE_MAIL_TOP.id().obj(), ItemId::ADAMANTITE_PLATE_MAIL_TOP.id().obj(), ItemId::RUNE_PLATE_MAIL_TOP.id().obj(), ItemId::BRONZE_PLATE_MAIL_BODY.id().obj(), ItemId::IRON_PLATE_MAIL_BODY.id().obj(), ItemId::STEEL_PLATE_MAIL_BODY.id().obj(), ItemId::BLACK_PLATE_MAIL_BODY.id().obj(), ItemId::MITHRIL_PLATE_MAIL_BODY.id().obj(), ItemId::ADAMANTITE_PLATE_MAIL_BODY.id().obj(), ItemId::RUNE_PLATE_MAIL_BODY.id().obj(), ItemId::BRONZE_PLATED_SKIRT.id().obj(), ItemId::IRON_PLATED_SKIRT.id().obj(), ItemId::STEEL_PLATED_SKIRT.id().obj(), ItemId::BLACK_PLATED_SKIRT.id().obj(), ItemId::MITHRIL_PLATED_SKIRT.id().obj(), ItemId::ADAMANTITE_PLATED_SKIRT.id().obj(), ItemId::RUNE_SKIRT.id().obj(), ItemId::BRONZE_PLATE_MAIL_LEGS.id().obj(), ItemId::IRON_PLATE_MAIL_LEGS.id().obj(), ItemId::STEEL_PLATE_MAIL_LEGS.id().obj(), ItemId::BLACK_PLATE_MAIL_LEGS.id().obj(), ItemId::MITHRIL_PLATE_MAIL_LEGS.id().obj(), ItemId::ADAMANTITE_PLATE_MAIL_LEGS.id().obj(), ItemId::RUNE_PLATE_MAIL_LEGS.id().obj()]));
        let mut is_chainmail: bool = false;
        let mut is_ironman_item: bool = false;
        return is_authentic_item || is_chainmail || is_ironman_item;
    }
    pub fn is_dragon(&self, player: &Player, item: &Item) -> bool {
        return false;
    }
}
