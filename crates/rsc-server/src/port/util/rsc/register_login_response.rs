// Translated from com.openrsc.server.util.rsc.RegisterLoginResponse by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub RegisterLoginResponse(RegisterLoginResponseFields): Obj, "com.openrsc.server.util.rsc.RegisterLoginResponse" [] {
    }
    methods {
    }
}

impl RegisterLoginResponse {
    pub const SERVER_TIMEOUT: i32 = -1;
    pub const LOGIN_SUCCESSFUL: i32 = 0;
    pub const RECONNECT_SUCCESFUL: i32 = 1;
    pub const REGISTER_SUCCESSFUL: i32 = 2;
    pub const USERNAME_TAKEN_OR_INVALID: i32 = 3;
    pub const ACCOUNT_LOGGEDIN: i32 = 4;
    pub const CLIENT_UPDATED: i32 = 5;
    pub const IP_IN_USE: i32 = 6;
    pub const LOGIN_ATTEMPTS_EXCEEDED: i32 = 7;
    pub const ACCOUNT_TEMP_DISABLED: i32 = 11;
    pub const ACCOUNT_PERM_DISABLED: i32 = 12;
    pub const USERNAME_TAKEN_DISALLOWED: i32 = 13;
    pub const WORLD_IS_FULL: i32 = 14;
    pub const NEED_MEMBERS_ACCOUNT: i32 = 15;
    pub const LOGIN_MEMBERS_SERVER: i32 = 16;
    pub const UNSUCCESSFUL: i32 = 100;
    pub const WORLD_IS_FULL_RETRO: i32 = 2;
    pub const USERNAME_TAKEN_RETRO: i32 = 3;
    pub const INVALID_USERNAME_OR_PASSWORD_RETRO: i32 = 3;
    pub const USERNAME_ALREADY_IN_USE_RETRO: i32 = 4;
    pub const CLIENT_UPDATED_RETRO: i32 = 5;
    pub fn translate_new_to_old(response_code: i32, clientversion: i32, registering: bool) -> i32 {
        {
            let mut i: i32 = 0;
            while i < LoginResponse::LOGIN_SUCCESSFUL().get().len() {
                if response_code == LoginResponse::LOGIN_SUCCESSFUL().get().at(i) {
                    return RegisterLoginResponse::LOGIN_SUCCESSFUL;
                }
                i += 1;
            }
        }
        if clientversion >= 93 {
            if registering && response_code == RegisterLoginResponse::REGISTER_SUCCESSFUL {
                return RegisterLoginResponse::REGISTER_SUCCESSFUL;
            }
            match response_code {
                LoginResponse::SERVER_TIMEOUT => {
                    return RegisterLoginResponse::SERVER_TIMEOUT;
                }
                LoginResponse::LOGIN_UNSUCCESSFUL => {
                    return RegisterLoginResponse::UNSUCCESSFUL;
                }
                LoginResponse::RECONNECT_SUCCESFUL => {
                    return RegisterLoginResponse::RECONNECT_SUCCESFUL;
                }
                LoginResponse::INVALID_CREDENTIALS => {
                    return RegisterLoginResponse::USERNAME_TAKEN_OR_INVALID;
                }
                LoginResponse::ACCOUNT_LOGGEDIN => {
                    return RegisterLoginResponse::ACCOUNT_LOGGEDIN;
                }
                LoginResponse::CLIENT_UPDATED => {
                    return RegisterLoginResponse::CLIENT_UPDATED;
                }
                LoginResponse::IP_IN_USE => {
                    return RegisterLoginResponse::IP_IN_USE;
                }
                LoginResponse::LOGIN_ATTEMPTS_EXCEEDED => {
                    return RegisterLoginResponse::LOGIN_ATTEMPTS_EXCEEDED;
                }
                LoginResponse::ACCOUNT_TEMP_DISABLED => {
                    return RegisterLoginResponse::ACCOUNT_TEMP_DISABLED;
                }
                LoginResponse::ACCOUNT_PERM_DISABLED => {
                    return RegisterLoginResponse::ACCOUNT_PERM_DISABLED;
                }
                LoginResponse::WORLD_IS_FULL => {
                    return RegisterLoginResponse::WORLD_IS_FULL;
                }
                LoginResponse::NEED_MEMBERS_ACCOUNT => {
                    return RegisterLoginResponse::NEED_MEMBERS_ACCOUNT;
                }
                LoginResponse::LOGINSERVER_OFFLINE | LoginResponse::FAILED_TO_DECODE_PROFILE | LoginResponse::ACCOUNT_SUSPECTED_STOLEN | LoginResponse::LOGINSERVER_MISMATCH | LoginResponse::NOT_VETERAN_ACCOUNT | LoginResponse::PASSWORD_STOLEN | LoginResponse::NEED_TO_SET_DISPLAY_NAME | LoginResponse::WORLD_DOES_NOT_ACCEPT_NEW_PLAYERS | LoginResponse::NONE_OF_YOUR_CHARACTERS_CAN_LOGIN | LoginResponse::UNRECOGNIZED_LOGIN | LoginResponse::SERVER_REJECT | LoginResponse::UNDER_13_YEARS_OLD | LoginResponse::USERNAME_ALREADY_IN_USE => {
                    return RegisterLoginResponse::UNSUCCESSFUL;
                }
                _ => {}
            }
        } else {
            match response_code {
                LoginResponse::RECONNECT_SUCCESFUL | RegisterLoginResponse::REGISTER_SUCCESSFUL => {
                    return RegisterLoginResponse::LOGIN_SUCCESSFUL;
                }
                LoginResponse::CLIENT_UPDATED => {
                    return RegisterLoginResponse::CLIENT_UPDATED_RETRO;
                }
                LoginResponse::INVALID_CREDENTIALS => {
                    if !registering {
                        return RegisterLoginResponse::INVALID_USERNAME_OR_PASSWORD_RETRO;
                    } else {
                        return RegisterLoginResponse::USERNAME_TAKEN_RETRO;
                    }
                }
                LoginResponse::ACCOUNT_LOGGEDIN | LoginResponse::IP_IN_USE | LoginResponse::USERNAME_ALREADY_IN_USE => {
                    return RegisterLoginResponse::USERNAME_ALREADY_IN_USE_RETRO;
                }
                LoginResponse::WORLD_IS_FULL => {
                    return RegisterLoginResponse::WORLD_IS_FULL_RETRO;
                }
                LoginResponse::SERVER_TIMEOUT | LoginResponse::LOGIN_UNSUCCESSFUL | LoginResponse::LOGIN_ATTEMPTS_EXCEEDED | LoginResponse::ACCOUNT_TEMP_DISABLED | LoginResponse::ACCOUNT_PERM_DISABLED | LoginResponse::NEED_MEMBERS_ACCOUNT | LoginResponse::LOGINSERVER_OFFLINE | LoginResponse::FAILED_TO_DECODE_PROFILE | LoginResponse::ACCOUNT_SUSPECTED_STOLEN | LoginResponse::LOGINSERVER_MISMATCH | LoginResponse::NOT_VETERAN_ACCOUNT | LoginResponse::PASSWORD_STOLEN | LoginResponse::NEED_TO_SET_DISPLAY_NAME | LoginResponse::WORLD_DOES_NOT_ACCEPT_NEW_PLAYERS | LoginResponse::NONE_OF_YOUR_CHARACTERS_CAN_LOGIN | LoginResponse::SERVER_REJECT | LoginResponse::UNDER_13_YEARS_OLD => {
                    return RegisterLoginResponse::UNSUCCESSFUL;
                }
                _ => {}
            }
        }
        return RegisterLoginResponse::UNSUCCESSFUL;
    }
}
