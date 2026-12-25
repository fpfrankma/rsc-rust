// Translated from com.openrsc.server.plugins.triggers.TimedEventTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub TimedEventTrigger "com.openrsc.server.plugins.triggers.TimedEventTrigger" [] }

impl TimedEventTrigger {
    pub fn on_timed_event<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()>>(TIMED_EVENT_TRIGGER_ON_TIMED_EVENT) {
            Some(found) => found(self.obj_ref(), player),
            None => missing("plugins.triggers.TimedEventTrigger.onTimedEvent(com.openrsc.server.model.entity.player.Player)"),
        }
    }
    pub fn block_timed_event(&self, player: &Player) -> bool {
        match self.find::<fn(&Obj, &Player) -> bool>(TIMED_EVENT_TRIGGER_BLOCK_TIMED_EVENT) {
            Some(found) => found(self.obj_ref(), player),
            None => missing("plugins.triggers.TimedEventTrigger.blockTimedEvent(com.openrsc.server.model.entity.player.Player)"),
        }
    }
}
