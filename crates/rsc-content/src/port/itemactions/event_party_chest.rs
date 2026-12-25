// Translated from com.openrsc.server.plugins.authentic.itemactions.EventPartyChest by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub EventPartyChest(EventPartyChestFields): Obj, "com.openrsc.server.plugins.authentic.itemactions.EventPartyChest" [UseLocTrigger] {
    }
    methods {
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| EventPartyChest::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| EventPartyChest::of(this).on_use_loc(player, obj, item);
    }
}

impl EventPartyChest {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        if !obj.same(&player.get_world().f().event_chest.get()) {
            return false;
        }
        if obj.get_id() != 257 && obj.get_id() != 247 {
            return false;
        }
        if item.get_def(&player.get_world()).is_untradable() && !player.is_admin() {
            return false;
        }
        return true;
    }
    pub fn is_within_chest_notification_range(&self, player: &Player, chest: &GameObject, p: &Point) -> bool {
        return chest.get_location().get_x() + player.get_world().f().event_chest_radius.get() * 2 >= p.get_x() && chest.get_location().get_x() - player.get_world().f().event_chest_radius.get() * 2 <= p.get_x() && chest.get_location().get_y() + player.get_world().f().event_chest_radius.get() * 2 >= p.get_y() && chest.get_location().get_y() - player.get_world().f().event_chest_radius.get() * 2 <= p.get_y();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_carried_items().remove(item) <= -1 {
                return;
            }
            let result1: Result<Flow<()>, Throwable> = attempt(|| {
                ActionSender::send_message_6(player, &null(), MessageType::QUEST, &s("You place the item into the chest..."), 0, &null());
                for p in player.get_world().get_players().each() {
                    if self.is_within_chest_notification_range(player, obj, &p.get_location()) {
                        ActionSender::send_message_6(&p, &null(), MessageType::QUEST, &cat!(player.get_staff_name(), "@whi@ just dropped: @gre@", item.get_def(&player.get_world()).get_name(), if item.get_amount() > 1 { cat!(" @whi@(", DataConversions::number_format(item.get_amount()), ")") } else { s("") }), 0, &null());
                    }
                }
                Flow::Next
            });
            match result1 {
                Ok(Flow::Next) => {}
                Ok(_) => unreachable!(),
                Err(thrown) => {
                    {
                        let e = thrown;
                    }
                }
            }
            player.get_world().get_server().get_game_event_handler().add(&EventPartyChestSingleEvent1::new(self, obj, player, item, &player.get_world(), player, DataConversions::random(1000, 5000), &s("Event Chest Drop Delay")));
        })
    }
}

class! {
    pub EventPartyChestSingleEvent1(EventPartyChestSingleEvent1Fields): SingleEvent, "com.openrsc.server.plugins.authentic.itemactions.EventPartyChest$1" [] {
        outer: EventPartyChest,
        c_obj: GameObject,
        c_player: Player,
        c_item: Item,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| EventPartyChestSingleEvent1::of(this).action();
    }
}

impl EventPartyChestSingleEvent1 {
    pub fn new(outer: &EventPartyChest, c_obj: &GameObject, c_player: &Player, c_item: &Item, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_obj.set(c_obj.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_item.set(c_item.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        let rand: Random = DataConversions::get_random();
        loop {
            let location: Point = Point::new(self.f().c_obj.get().get_location().get_x() + rand.below(self.f().c_player.get().get_world().f().event_chest_radius.get()), self.f().c_obj.get().get_location().get_y() + rand.below(self.f().c_player.get().get_world().f().event_chest_radius.get()));
            if (self.get_owner().get_world().get_tile(&location).f().traversal_mask.get() as i32) & 64 != 0 {
                continue;
            }
            self.get_owner().get_world().register_item(&GroundItem::new_world_int_int_int_int_player_boolean(&self.get_owner().get_world(), self.f().c_item.get().get_catalog_id(), location.get_x(), location.get_y(), self.f().c_item.get().get_amount(), &null(), self.f().c_item.get().get_noted()));
            break;
        }
    }
}
