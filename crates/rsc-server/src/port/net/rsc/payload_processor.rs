// Translated from com.openrsc.server.net.rsc.PayloadProcessor by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub PayloadProcessor "com.openrsc.server.net.rsc.PayloadProcessor" [] }

impl PayloadProcessor {
    pub fn process_abstractstruct_player(&self, payload: &AbstractStruct, player: &Player) {
        match self.find::<fn(&Obj, &AbstractStruct, &Player)>(PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER) {
            Some(found) => found(self.obj_ref(), payload, player),
            None => missing("net.rsc.PayloadProcessor.process(Struct,com.openrsc.server.model.entity.player.Player)"),
        }
    }
}
