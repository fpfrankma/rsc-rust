// Translated from com.openrsc.server.database.struct.UsernameChangeType by tools/translate. Do not edit.

use crate::prelude::*;

java_enum! {
    pub UsernameChangeType(UsernameChangeTypeFields) "com.openrsc.server.database.struct.UsernameChangeType" [] {
        change_type: i32,
    }
    constants {
        NOT_RENAMED = 0 => |it| it.init(-1);
        VOLUNTARY = 1 => |it| it.init(0);
        INAPPROPRIATE = 2 => |it| it.init(1);
        CAPITALIZATION = 3 => |it| it.init(2);
        RELEASED = 4 => |it| it.init(3);
        INVALID = 5 => |it| it.init(4);
        REMOVE_FORMER_NAME = 6 => |it| it.init(5);
    }
}

impl UsernameChangeType {
    #[allow(non_snake_case)]
    pub fn byId() -> &'static Field<Map<Option<i32>, UsernameChangeType>> {
        Self::class_init();
        static_field!(Map<Option<i32>, UsernameChangeType> = Map::<Option<i32>, UsernameChangeType>::new())
    }
    fn class_init() {
        once! {
            for change_type in UsernameChangeType::values().each() {
                if !UsernameChangeType::byId().get().put(&Some(change_type.id()), &change_type).is_null() {
                    throw(Throwable::new("IllegalArgumentException", &cat!("duplicate id: ", change_type.id()).obj().text()));
                }
            }
        }
    }
    pub fn init(&self, change_type: i32) {
        self.f().change_type.set(change_type);
    }
    pub fn id(&self) -> i32 {
        return self.f().change_type.get();
    }
    pub fn get_by_id(id: Option<i32>) -> UsernameChangeType {
        return UsernameChangeType::byId().get().get_or_default(&id, &UsernameChangeType::NOT_RENAMED);
    }
}
