// Translated from com.openrsc.server.constants.IronmanMode by tools/translate. Do not edit.

use crate::prelude::*;

java_enum! {
    pub IronmanMode(IronmanModeFields) "com.openrsc.server.constants.IronmanMode" [] {
        mode: i32,
    }
    constants {
        None = 0 => |it| it.init(0);
        Ironman = 1 => |it| it.init(1);
        Ultimate = 2 => |it| it.init(2);
        Hardcore = 3 => |it| it.init(3);
        Transfer = 4 => |it| it.init(4);
    }
}

impl IronmanMode {
    pub fn init(&self, mode: i32) {
        self.f().mode.set(mode);
    }
    pub fn id(&self) -> i32 {
        return self.f().mode.get();
    }
}
