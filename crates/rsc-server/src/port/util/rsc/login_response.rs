// Translated from com.openrsc.server.util.rsc.LoginResponse by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LoginResponse(LoginResponseFields): Obj, "com.openrsc.server.util.rsc.LoginResponse" [] {
    }
    methods {
    }
}

impl LoginResponse {
    pub const SERVER_TIMEOUT: i32 = -1;
    pub const LOGIN_UNSUCCESSFUL: i32 = 0;
    pub const RECONNECT_SUCCESFUL: i32 = 1;
    pub const UNRECOGNIZED_LOGIN: i32 = 2;
    pub const INVALID_CREDENTIALS: i32 = 3;
    pub const ACCOUNT_LOGGEDIN: i32 = 4;
    pub const CLIENT_UPDATED: i32 = 5;
    pub const IP_IN_USE: i32 = 6;
    pub const LOGIN_ATTEMPTS_EXCEEDED: i32 = 7;
    pub const SERVER_REJECT: i32 = 8;
    pub const UNDER_13_YEARS_OLD: i32 = 9;
    pub const USERNAME_ALREADY_IN_USE: i32 = 10;
    pub const ACCOUNT_TEMP_DISABLED: i32 = 11;
    pub const ACCOUNT_PERM_DISABLED: i32 = 12;
    pub const WORLD_IS_FULL: i32 = 14;
    pub const NEED_MEMBERS_ACCOUNT: i32 = 15;
    pub const LOGINSERVER_OFFLINE: i32 = 16;
    pub const FAILED_TO_DECODE_PROFILE: i32 = 17;
    pub const ACCOUNT_SUSPECTED_STOLEN: i32 = 18;
    pub const LOGINSERVER_MISMATCH: i32 = 20;
    pub const NOT_VETERAN_ACCOUNT: i32 = 21;
    pub const PASSWORD_STOLEN: i32 = 22;
    pub const NEED_TO_SET_DISPLAY_NAME: i32 = 23;
    pub const WORLD_DOES_NOT_ACCEPT_NEW_PLAYERS: i32 = 24;
    pub const NONE_OF_YOUR_CHARACTERS_CAN_LOGIN: i32 = 25;
    #[allow(non_snake_case)]
    pub fn LOGIN_SUCCESSFUL() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([87, 86, 83, 82, 89, 89, 88, 88, 85, 84, 64, 89]))
    }
}
