// Translated from com.openrsc.server.util.rsc.MessageType by tools/translate. Do not edit.

use crate::prelude::*;

java_enum! {
    pub MessageType(MessageTypeFields) "com.openrsc.server.util.rsc.MessageType" [] {
        color: Str,
        rs_id: i32,
    }
    constants {
        GAME = 0 => |it| it.init(0, &s("@whi@"));
        PRIVATE_RECIEVE = 1 => |it| it.init(1, &s("@cya@"));
        PRIVATE_SEND = 2 => |it| it.init(2, &s("@cya@"));
        QUEST = 3 => |it| it.init(3, &s("@whi@"));
        CHAT = 4 => |it| it.init(4, &s("@yel@"));
        FRIEND_STATUS = 5 => |it| it.init(5, &s("@cya@"));
        TRADE = 6 => |it| it.init(6, &s("@whi@"));
        INVENTORY = 7 => |it| it.init(7, &s("@whi@"));
        GLOBAL_CHAT = 8 => |it| it.init(8, &s("@yel@"));
        CLAN_CHAT = 9 => |it| it.init(9, &s("@yel@"));
    }
}

impl MessageType {
    #[allow(non_snake_case)]
    pub fn map() -> &'static Field<Array<MessageType>> {
        Self::class_init();
        static_field!(Array<MessageType> = null())
    }
    fn class_init() {
        once! {
            let mut cap: i32 = 0;
            for t in MessageType::values().each() {
                cap = i32::max(1 + t.get_rs_id(), cap);
            }
            MessageType::map().set(Array::<MessageType>::new(cap));
            for t in MessageType::values().each() {
                if t.get_rs_id() >= 0 {
                    MessageType::map().get().set(t.get_rs_id(), t);
                }
            }
        }
    }
    pub fn init(&self, rs_id: i32, color: &Str) {
        self.f().rs_id.set(rs_id);
        self.f().color.set(color.clone());
    }
    pub fn lookup(rs_id: i32) -> MessageType {
        if rs_id >= 0 && rs_id < MessageType::map().get().len() {
            return MessageType::map().get().at(rs_id);
        }
        return null();
    }
    pub fn get_rs_id(&self) -> i32 {
        return self.f().rs_id.get();
    }
}
