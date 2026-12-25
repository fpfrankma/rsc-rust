// Translated from com.openrsc.server.event.custom.HolidayDropEvent by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub HolidayDropEvent(HolidayDropEventFields): HourlyEvent, "com.openrsc.server.event.custom.HolidayDropEvent" [] {
        items: List<Option<i32>>,
        event_message: Str,
    }
    methods {
        HOURLY_EVENT_ACTION: fn(&Obj) = |this| HolidayDropEvent::of(this).action();
    }
}

impl HolidayDropEvent {
    pub fn is_entrana_blocked(&self, world: &World, x: i32, y: i32, item_catalog_id: i32) -> bool {
        if !(x > 394 && x < 443 && y > 524 && y < 575) {
            return false;
        }
        return false;
    }
    pub fn action(&self) {
        let mut total_items_dropped: i32 = 0;
        {
            let mut y: i32 = 96;
            while y < 912 {
                {
                    let mut x: i32 = 1;
                    while x < 770 {
                        let traversal: i32 = self.get_world().get_tile_2(x, y).f().traversal_mask.get() as i32;
                        let is_blocking: bool = traversal != 0;
                        let cur_item_catalog_id: i32 = self.get_items().get(DataConversions::random(0, self.get_items().size() - 1)).unwrap();
                        if !is_blocking {
                            if !self.is_entrana_blocked(&self.get_world(), x, y, cur_item_catalog_id) {
                                self.get_world().register_item(&GroundItem::new_6(&self.get_world(), cur_item_catalog_id, x, y, 1, &null::<Player>()));
                                total_items_dropped += 1;
                            }
                        }
                        x += DataConversions::random(14, 28);
                    }
                }
                y += DataConversions::random(2, 5);
            }
        }
        for p in self.get_world().get_players().each() {
            if !p.is_admin() {
                continue;
            }
            p.player_server_message(MessageType::QUEST, &cat!(self.get_world().get_server().get_config().f().message_prefix.get(), "Dropped ", total_items_dropped, " of item IDs: ", StringUtils::join(&self.get_items(), &s(", "))));
        }
        if !self.get_event_message().is_null() {
            for p in self.get_world().get_players().each() {
                ActionSender::send_message_6(&p, &null(), MessageType::QUEST, &self.get_event_message(), 0, &null());
            }
        }
    }
    pub fn get_items(&self) -> List<Option<i32>> {
        return self.f().items.get();
    }
    pub fn is_occurring(player: &Player) -> bool {
        for event in player.get_world().get_server().get_game_event_handler().get_events().each() {
            if !event.is::<HolidayDropEvent>() {
                continue;
            }
            return true;
        }
        return false;
    }
    pub fn get_event_message(&self) -> Str {
        return self.f().event_message.get();
    }
}
