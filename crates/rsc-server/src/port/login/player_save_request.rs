// Translated from com.openrsc.server.login.PlayerSaveRequest by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerSaveRequest(PlayerSaveRequestFields): LoginExecutorProcess, "com.openrsc.server.login.PlayerSaveRequest" [] {
        server: Server,
        player: Player,
        logout: bool,
    }
    methods {
        LOGIN_EXECUTOR_PROCESS_PROCESS_INTERNAL: fn(&Obj) = |this| PlayerSaveRequest::of(this).process_internal();
        EQUALS: fn(&Obj, &Object) -> bool = |this, o| PlayerSaveRequest::of(this).equals(o);
        HASH_CODE: fn(&Obj) -> i32 = |this| PlayerSaveRequest::of(this).hash_code();
    }
}

impl PlayerSaveRequest {
    pub fn new(server: &Server, player: &Player, logout: bool) -> Self {
        let this = Self::create();
        this.init(server, player, logout);
        this
    }
    pub fn init(&self, server: &Server, player: &Player, logout: bool) {
        LoginExecutorProcess::init(self);
        self.f().server.set(server.clone());
        self.f().player.set(player.clone());
        self.f().logout.set(logout);
    }
    pub fn get_player(&self) -> Player {
        return self.f().player.get();
    }
    pub fn get_server(&self) -> Server {
        return self.f().server.get();
    }
    pub fn process_internal(&self) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            let success: bool = self.get_server().get_player_service().save_player(&self.f().player.get());
            if success && self.f().logout.get() {
                self.logout_save_success();
            }
            self.get_player().set_saving(false);
            if self.f().logout.get() {
                self.get_player().set_logging_out(false);
            }
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                if thrown.is_a("GameDatabaseException") {
                    let ex = thrown;
                    if !self.get_player().is_null() {
                        self.get_player().set_saving(false);
                        self.get_player().set_logging_out(false);
                    }
                } else { throw(thrown) }
            }
        }
    }
    pub fn logout_save_success(&self) {
        self.get_server().get_game_event_handler().get_player_events(&self.get_player()).for_each(|x| x.stop());
        self.get_server().get_packet_filter().remove_logged_in_player(&self.get_player().get_current_ip(), Some(self.get_player().get_username_hash()));
        self.get_player().remove();
        self.get_server().get_world().get_players().remove(&self.get_player());
        self.get_server().get_world().remove_player(self.get_player().get_username_hash());
        self.get_player().set_logged_in(false);
        self.update_friends_lists();
    }
    pub fn update_friends_lists(&self) {
        let world: World = self.get_player().get_world();
        for other in world.get_players().each() {
            other.get_social().alert_of_logout(&self.get_player());
        }
        world.get_clan_manager().check_and_unattach_from_clan(&self.get_player());
        world.get_party_manager().check_and_unattach_from_party(&self.get_player());
    }
    pub fn equals(&self, o: &Object) -> bool {
        if self.obj().same(&o.obj()) {
            return true;
        }
        if o.is_null() || !self.class().same(&o.class()) {
            return false;
        }
        let request: PlayerSaveRequest = o.cast::<PlayerSaveRequest>();
        return self.f().logout.get() == request.f().logout.get() && Objects::equals(&self.f().player.get().obj(), &request.f().player.get().obj());
    }
    pub fn hash_code(&self) -> i32 {
        return Objects::hash(&arr!([self.f().player.get().obj(), self.f().logout.get().obj()]));
    }
}
