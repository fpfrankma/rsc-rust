// Translated from com.openrsc.server.net.rsc.struct.AbstractStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub AbstractStruct(AbstractStructFields): Obj, "com.openrsc.server.net.rsc.struct.AbstractStruct" [] {
        opcode: Object,
    }
    methods {
    }
}

impl AbstractStruct {
    pub fn init(&self) {
    }
    pub fn get_opcode(&self) -> Object {
        return self.f().opcode.get();
    }
    pub fn set_opcode(&self, opcode: &Object) {
        self.f().opcode.set(opcode.clone());
    }
}
