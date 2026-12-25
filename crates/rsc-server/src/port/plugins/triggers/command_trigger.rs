// Translated from com.openrsc.server.plugins.triggers.CommandTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub CommandTrigger "com.openrsc.server.plugins.triggers.CommandTrigger" [] }

impl CommandTrigger {
    pub fn on_command<'a>(&'a self, player: &'a Player, cmd: &'a Str, args: &'a Array<Str>) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, &'b Str, &'b Array<Str>) -> Later<'b, ()>>(COMMAND_TRIGGER_ON_COMMAND) {
            Some(found) => found(self.obj_ref(), player, cmd, args),
            None => missing("plugins.triggers.CommandTrigger.onCommand(com.openrsc.server.model.entity.player.Player,java.lang.String,java.lang.String[])"),
        }
    }
    pub fn block_command(&self, player: &Player, cmd: &Str, args: &Array<Str>) -> bool {
        match self.find::<fn(&Obj, &Player, &Str, &Array<Str>) -> bool>(COMMAND_TRIGGER_BLOCK_COMMAND) {
            Some(found) => found(self.obj_ref(), player, cmd, args),
            None => missing("plugins.triggers.CommandTrigger.blockCommand(com.openrsc.server.model.entity.player.Player,java.lang.String,java.lang.String[])"),
        }
    }
}
