// Translated from com.openrsc.server.model.entity.player.Group by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Group(GroupFields): Obj, "com.openrsc.server.model.entity.player.Group" [] {
    }
    methods {
    }
}

impl Group {
    pub const OWNER: i32 = 0;
    pub const ADMIN: i32 = 1;
    pub const SUPER_MOD: i32 = 2;
    pub const MOD: i32 = 3;
    pub const DEV: i32 = 5;
    pub const EVENT: i32 = 7;
    pub const PLAYER_MOD: i32 = 8;
    pub const TESTER: i32 = 9;
    pub const USER: i32 = 10;
    pub const DEFAULT_GROUP: i32 = 10;
    #[allow(non_snake_case)]
    pub fn GROUP_NAMES() -> &'static Field<Map<Option<i32>, Str>> {
        Self::class_init();
        static_field!(Map<Option<i32>, Str> = Map::<Option<i32>, Str>::new())
    }
    fn class_init() {
        once! {
            Group::GROUP_NAMES().get().put(&Some(Group::OWNER), &s("Owner"));
            Group::GROUP_NAMES().get().put(&Some(Group::ADMIN), &s("Admin"));
            Group::GROUP_NAMES().get().put(&Some(Group::SUPER_MOD), &s("Super Moderator"));
            Group::GROUP_NAMES().get().put(&Some(Group::MOD), &s("Moderator"));
            Group::GROUP_NAMES().get().put(&Some(Group::DEV), &s("Developer"));
            Group::GROUP_NAMES().get().put(&Some(Group::EVENT), &s("Event"));
            Group::GROUP_NAMES().get().put(&Some(Group::PLAYER_MOD), &s("Player Moderator"));
            Group::GROUP_NAMES().get().put(&Some(Group::TESTER), &s("Tester"));
            Group::GROUP_NAMES().get().put(&Some(Group::USER), &s("User"));
        }
    }
    pub fn get_global_message_name(group_id: i32) -> Str {
        match group_id {
            Group::OWNER | Group::ADMIN => {
                return s("Admin");
            }
            Group::SUPER_MOD | Group::MOD => {
                return s("Mod");
            }
            Group::DEV | Group::EVENT => {
                return s("Event");
            }
            Group::PLAYER_MOD => {
                return s("Pmod");
            }
            _ => {
                return s("");
            }
        }
        unreachable!()
    }
    pub fn get_name_colour(world: &World, group_id: i32) -> Str {
        return s("");
        unreachable!()
    }
    pub fn get_name_sprite(group_id: i32) -> Str {
        return s("");
    }
    pub fn get_staff_prefix(world: &World, group_id: i32) -> Str {
        return cat!(Group::get_name_sprite(group_id), Group::get_name_colour(world, group_id));
    }
}
