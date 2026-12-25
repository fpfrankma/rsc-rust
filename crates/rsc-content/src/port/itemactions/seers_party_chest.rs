// Translated from com.openrsc.server.plugins.authentic.itemactions.SeersPartyChest by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SeersPartyChest(SeersPartyChestFields): Obj, "com.openrsc.server.plugins.authentic.itemactions.SeersPartyChest" [UseLocTrigger] {
    }
    methods {
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| SeersPartyChest::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| SeersPartyChest::of(this).on_use_loc(player, obj, item);
    }
}

impl SeersPartyChest {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        if obj.get_id() != 18 && obj.get_id() != 17 {
            return false;
        }
        if !obj.get_location().is_in_seers_party_hall() {
            return false;
        }
        if item.get_def(&player.get_world()).is_untradable() && !player.is_admin() {
            return false;
        }
        return true;
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_carried_items().remove(item) <= -1 {
                return;
            }
            ActionSender::send_message_6(player, &null(), MessageType::QUEST, &s("You place the item into the chest..."), 0, &null());
            let upstairs: bool = player.get_location().is_in_seers_party_hall_upstairs();
            for p in player.get_world().get_players().each() {
                if upstairs && p.get_location().is_in_seers_party_hall_upstairs() || !upstairs && p.get_location().is_in_seers_party_hall_downstairs() {
                    ActionSender::send_message_6(&p, &null(), MessageType::QUEST, &cat!(player.get_staff_name(), "@whi@ just dropped: @gre@", item.get_def(&player.get_world()).get_name(), if item.get_amount() > 1 { cat!(" @whi@(", DataConversions::number_format(item.get_amount()), ")") } else { s("") }), 0, &null());
                }
            }
            player.get_world().get_server().get_game_event_handler().add(&SeersPartyChestSingleEvent1::new(self, upstairs, item, player, &player.get_world(), player, DataConversions::random(1000, 5000), &s("Seers Party Hall Drop Delay")));
        })
    }
}

class! {
    pub SeersPartyChestSingleEvent1(SeersPartyChestSingleEvent1Fields): SingleEvent, "com.openrsc.server.plugins.authentic.itemactions.SeersPartyChest$1" [] {
        outer: SeersPartyChest,
        c_upstairs: bool,
        c_item: Item,
        c_player: Player,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| SeersPartyChestSingleEvent1::of(this).action();
    }
}

impl SeersPartyChestSingleEvent1 {
    pub fn new(outer: &SeersPartyChest, c_upstairs: bool, c_item: &Item, c_player: &Player, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_upstairs.set(c_upstairs);
        this.f().c_item.set(c_item.clone());
        this.f().c_player.set(c_player.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        let rand: Random = DataConversions::get_random();
        loop {
            let location: Point = if self.f().c_upstairs.get() { Point::new(rand.below(11) + 490, rand.below(8) + 1408) } else { Point::new(rand.below(11) + 490, rand.below(8) + 464) };
            if (self.get_owner().get_world().get_tile(&location).f().traversal_mask.get() as i32) & 64 != 0 {
                continue;
            }
            self.get_owner().get_world().register_item(&GroundItem::new_world_int_int_int_int_player_boolean(&self.get_owner().get_world(), self.f().c_item.get().get_catalog_id(), location.get_x(), location.get_y(), self.f().c_item.get().get_amount(), &null(), self.f().c_item.get().get_noted()));
            break;
        }
    }
}
