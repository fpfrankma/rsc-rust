// Translated from com.openrsc.server.login.LoginRequest by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LoginRequest(LoginRequestFields): LoginExecutorProcess, "com.openrsc.server.login.LoginRequest" [] {
        server: Server,
        channel: Channel,
        ip_address: Str,
        username: Str,
        password: Str,
        username_hash: i64,
        client_version: i32,
        authentic_client: bool,
        reconnecting: bool,
        is_sim_login: bool,
        nonces: Array<i32>,
        username_change_type: UsernameChangeType,
    }
    methods {
        LOGIN_EXECUTOR_PROCESS_PROCESS_INTERNAL: fn(&Obj) = |this| LoginRequest::of(this).process_internal();
    }
}

impl LoginRequest {
    pub fn init_8(&self, server: &Server, channel: &Channel, username: &Str, password: &Str, is_authentic_client: bool, client_version: i32, reconnecting: bool, nonces: &Array<i32>) {
        LoginExecutorProcess::init(self);
        self.f().username_change_type.set(UsernameChangeType::NOT_RENAMED);
        self.f().server.set(server.clone());
        self.f().channel.set(channel.clone());
        self.set_username(&DataConversions::sanitize_username(username));
        self.set_password(password);
        self.set_authentic_client(is_authentic_client);
        self.set_ip_address(&channel.remote_address().cast::<InetSocketAddress>().get_address().get_host_address());
        self.set_client_version(client_version);
        self.set_username_hash(DataConversions::username_to_hash(username));
        self.f().reconnecting.set(reconnecting);
        self.f().is_sim_login.set(false);
        self.f().nonces.set(nonces.clone());
    }
    pub fn init(&self, server: &Server, username: &Str, ip: &Str, client_version: i32) {
        LoginExecutorProcess::init(self);
        self.f().username_change_type.set(UsernameChangeType::NOT_RENAMED);
        self.f().server.set(server.clone());
        self.f().channel.set(null());
        self.set_username(&DataConversions::sanitize_username(username));
        self.set_authentic_client(client_version <= 235);
        self.set_ip_address(ip);
        self.set_client_version(client_version);
        self.set_username_hash(DataConversions::username_to_hash(username));
        self.f().reconnecting.set(false);
        self.f().is_sim_login.set(true);
    }
    pub fn get_ip_address(&self) -> Str {
        return self.f().ip_address.get();
    }
    pub fn set_ip_address(&self, ip_address: &Str) {
        self.f().ip_address.set(ip_address.clone());
    }
    pub fn get_username(&self) -> Str {
        return self.f().username.get();
    }
    pub fn set_username(&self, username: &Str) {
        self.f().username.set(username.clone());
    }
    pub fn get_password(&self) -> Str {
        return self.f().password.get();
    }
    pub fn set_password(&self, password: &Str) {
        self.f().password.set(password.clone());
    }
    pub fn get_username_hash(&self) -> i64 {
        return self.f().username_hash.get();
    }
    pub fn set_username_hash(&self, username_hash: i64) {
        self.f().username_hash.set(username_hash);
    }
    pub fn set_authentic_client(&self, authentic_client: bool) {
        self.f().authentic_client.set(authentic_client);
    }
    pub fn get_channel(&self) -> Channel {
        return self.f().channel.get();
    }
    pub fn get_server(&self) -> Server {
        return self.f().server.get();
    }
    pub fn get_client_version(&self) -> i32 {
        return self.f().client_version.get();
    }
    pub fn set_client_version(&self, client_version: i32) {
        self.f().client_version.set(client_version);
    }
    pub fn login_validated(&self, response: i32) {
        match self.find::<fn(&Obj, i32)>(LOGIN_REQUEST_LOGIN_VALIDATED) {
            Some(found) => found(self.obj_ref(), response),
            None => missing("login.LoginRequest.loginValidated(int)"),
        }
    }
    pub fn loading_complete(&self, loaded_player: &Player) {
        match self.find::<fn(&Obj, &Player)>(LOGIN_REQUEST_LOADING_COMPLETE) {
            Some(found) => found(self.obj_ref(), loaded_player),
            None => missing("login.LoginRequest.loadingComplete(com.openrsc.server.model.entity.player.Player)"),
        }
    }
    pub fn process_internal(&self) {
        let vl: ValidatedLogin = self.validate_login();
        let mut login_response: i32 = vl.f().response_code.get();
        if self.f().client_version.get() <= 204 {
            login_response = RegisterLoginResponse::translate_new_to_old(login_response, self.f().client_version.get(), false);
        }
        self.login_validated(login_response);
        if !self.f().is_sim_login.get() && self.is_login_successful(login_response) {
            let loaded_player: Player = self.get_server().get_player_service().load_player(self);
            loaded_player.set_logged_in(true);
            self.get_server().get_game_event_handler().add(&LoginRequestImmediateEvent1::new(self, &loaded_player, &self.get_server().get_world(), &s("Login Player")));
        }
    }
    pub fn validate_login(&self) -> ValidatedLogin {
        let mut player_data: PlayerLoginData = null();
        let mut group_id: i32 = Group::USER;
        let result1: Result<Flow<ValidatedLogin>, Throwable> = attempt(|| {
            if self.get_server().is_restarting() || self.get_server().is_shutting_down() || !self.get_server().get_login_executor().is_running() {
                return Flow::Return(ValidatedLogin::new(LoginResponse::WORLD_DOES_NOT_ACCEPT_NEW_PLAYERS));
            }
            if !self.get_server().get_packet_filter().should_allow_login(&self.get_ip_address(), false) {
                return Flow::Return(ValidatedLogin::new(LoginResponse::LOGIN_ATTEMPTS_EXCEEDED));
            }
            player_data = self.get_server().get_database().get_player_login_data(&self.f().username.get());
            if player_data.is_null() {
                let old_username: InvoluntaryChangeDetails = self.get_server().get_database().query_former_name_involuntary_change(&self.f().username.get());
                if !old_username.is_null() {
                    self.f().username.set(old_username.f().username.get());
                    player_data = self.get_server().get_database().get_player_login_data(&self.f().username.get());
                    self.f().username_change_type.set(old_username.f().change_type.get());
                }
            } else {
                if !DataConversions::check_password(&self.get_password(), &player_data.f().salt.get(), &player_data.f().password.get()) {
                    let former_player_data: PlayerLoginData = self.get_server().get_database().get_player_login_data_by_former_name(&cat!("$", self.f().username.get()));
                    if !former_player_data.is_null() && DataConversions::check_password(&self.get_password(), &former_player_data.f().salt.get(), &former_player_data.f().password.get()) {
                        self.f().username_change_type.set(UsernameChangeType::RELEASED);
                        self.f().username.set(former_player_data.f().username.get());
                        player_data = former_player_data.clone();
                    }
                }
            }
            let mut is_admin: bool = self.get_server().get_packet_filter().is_host_admin(&self.get_ip_address());
            if !player_data.is_null() {
                group_id = player_data.f().group_id.get();
                is_admin = is_admin || group_id == Group::OWNER || group_id == Group::ADMIN;
            }
            if !self.get_ip_address().equals(&s("127.0.0.1")) && self.get_server().get_packet_filter().get_password_attempts_count(&self.get_ip_address()) >= 10 && !is_admin {
                return Flow::Return(ValidatedLogin::new(LoginResponse::LOGIN_ATTEMPTS_EXCEEDED));
            }
            if self.get_server().get_packet_filter().is_host_ip_banned(&self.get_ip_address()) && !is_admin {
                return Flow::Return(ValidatedLogin::new(LoginResponse::ACCOUNT_TEMP_DISABLED));
            }
            if self.get_client_version() != 10010 && !is_admin {
                if self.get_client_version() > 10000 {
                    return Flow::Return(ValidatedLogin::new(LoginResponse::CLIENT_UPDATED));
                } else {
                }
            }
            let i: i64 = self.get_server().get_time_until_shutdown();
            if i > 0 && i < 30000 && !is_admin {
                return Flow::Return(ValidatedLogin::new(LoginResponse::WORLD_DOES_NOT_ACCEPT_NEW_PLAYERS));
            }
            if player_data.is_null() {
                self.f().server.get().get_packet_filter().add_password_attempt(&self.get_ip_address());
                return Flow::Return(ValidatedLogin::new(LoginResponse::INVALID_CREDENTIALS));
            }
            if self.get_server().get_world().get_players().size() >= self.get_server().get_config().f().max_players.get() && !is_admin {
                return Flow::Return(ValidatedLogin::new(LoginResponse::WORLD_IS_FULL));
            }
            if !self.get_server().get_world().get_player_long(self.get_username_hash()).is_null() {
                return Flow::Return(ValidatedLogin::new(LoginResponse::ACCOUNT_LOGGEDIN));
            }
            let players_count: i32 = self.get_server().get_packet_filter().get_players_count(&self.get_ip_address());
            if !is_admin && !self.get_ip_address().equals(&s("127.0.0.1")) && players_count >= 3 {
                return Flow::Return(ValidatedLogin::new(LoginResponse::IP_IN_USE));
            }
            let ban_expires: i64 = player_data.f().banned.get();
            if ban_expires == -1 {
                return Flow::Return(ValidatedLogin::new(LoginResponse::ACCOUNT_PERM_DISABLED));
            }
            let time_ban_left: f64 = (ban_expires - System::current_time_millis()) as f64;
            if time_ban_left >= 1.0 {
                return Flow::Return(ValidatedLogin::new(LoginResponse::ACCOUNT_TEMP_DISABLED));
            }
            if !self.f().is_sim_login.get() && !DataConversions::check_password(&self.get_password(), &player_data.f().salt.get(), &player_data.f().password.get()) {
                self.f().server.get().get_packet_filter().add_password_attempt(&self.get_ip_address());
                return Flow::Return(ValidatedLogin::new(LoginResponse::INVALID_CREDENTIALS));
            }
            if !self.f().is_sim_login.get() && !self.get_server().get_database().query_insert_login_attempt(&LoginLog::new(player_data.f().id.get(), &self.get_ip_address(), self.f().client_version.get(), &self.f().nonces.get())) {
                return Flow::Return(ValidatedLogin::new(LoginResponse::INVALID_CREDENTIALS));
            }
            if is_admin {
                self.get_server().get_packet_filter().add_admin_host(&self.get_ip_address());
            }
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(Flow::Return(value)) => {
                return value;
            }
            Ok(_) => unreachable!(),
            Err(thrown) => {
                if thrown.is_a("GameDatabaseException") {
                    let e = thrown;
                    return ValidatedLogin::new(LoginResponse::LOGIN_UNSUCCESSFUL);
                } else { throw(thrown) }
            }
        }
        if self.f().reconnecting.get() && self.f().client_version.get() <= 204 {
            return ValidatedLogin::new(LoginResponse::RECONNECT_SUCCESFUL);
        }
        self.get_server().get_packet_filter().add_logged_in_player(&self.get_ip_address(), Some(self.get_username_hash()));
        return ValidatedLogin::new(LoginResponse::LOGIN_SUCCESSFUL().get().at(group_id));
    }
    pub fn is_login_successful(&self, login_response: i32) -> bool {
        return login_response & 64 != LoginResponse::LOGIN_UNSUCCESSFUL || (login_response == 0 || login_response == 1) && self.f().client_version.get() <= 204;
    }
}

class! {
    pub LoginRequestImmediateEvent1(LoginRequestImmediateEvent1Fields): ImmediateEvent, "com.openrsc.server.login.LoginRequest$1" [] {
        outer: LoginRequest,
        c_loaded_player: Player,
    }
    methods {
        SINGLE_TICK_EVENT_ACTION: fn(&Obj) = |this| LoginRequestImmediateEvent1::of(this).action();
    }
}

impl LoginRequestImmediateEvent1 {
    pub fn new(outer: &LoginRequest, c_loaded_player: &Player, world: &World, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_loaded_player.set(c_loaded_player.clone());
        this.init(world, descriptor);
        this
    }
    pub fn init(&self, world: &World, descriptor: &Str) {
        ImmediateEvent::init(self, world, descriptor);
    }
    pub fn action(&self) {
        self.f().outer.get().loading_complete(&self.f().c_loaded_player.get());
        self.f().c_loaded_player.get().desert_heat_init();
        ActionSender::send_released_name_explanation(&self.f().c_loaded_player.get(), self.f().outer.get().f().username_change_type.get());
        let current_ip_muted: bool = self.f().outer.get().f().server.get().get_packet_filter().is_host_ip_muted(&self.f().c_loaded_player.get().get_current_ip());
        let last_ip_muted: bool = self.f().outer.get().f().server.get().get_packet_filter().is_host_ip_muted(&self.f().c_loaded_player.get().get_last_ip());
        if current_ip_muted || last_ip_muted {
            if self.f().c_loaded_player.get().get_mute_expires() == 0 {
                self.f().c_loaded_player.get().set_mute_expires((if current_ip_muted { self.f().outer.get().f().server.get().get_packet_filter().get_ip_mutes().get(&self.f().c_loaded_player.get().get_current_ip()) } else { self.f().outer.get().f().server.get().get_packet_filter().get_ip_mutes().get(&self.f().c_loaded_player.get().get_last_ip()) }).unwrap());
            }
        }
    }
}
