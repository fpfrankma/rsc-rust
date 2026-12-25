//! Parts of the original that this port leaves out, as they are not in the authentic game: they do nothing.

use crate::prelude::*;

macro_rules! nothing {
    ($($name:ident $fields:ident $java:literal { $($code:tt)* })*) => {$(
        class! {
            pub $name($fields): Obj, $java [] {
            }
            methods {
            }
        }
        impl $name {
            $($code)*
        }
    )*};
}

nothing! {
    Achievement AchievementFields "com.openrsc.server.content.achievement.Achievement" {
        pub fn get_name(&self) -> Str { s("") }
    }
    AchievementSystem AchievementSystemFields "com.openrsc.server.content.achievement.AchievementSystem" {
        pub fn check_and_inc_slay_npc_tasks(&self, _: &Player, _: &Npc) {}
        pub fn get_available_quests_for_entity(&self, _: &Player, _: &Entity) -> List<Achievement> { List::new() }
    }
    AvatarGenerator AvatarGeneratorFields "com.openrsc.server.avatargenerator.AvatarGenerator" {
        pub fn generate_avatar(&self, _: i32, _: &PlayerAppearance, _: &Array<i32>) {}
    }
    ClanManager ClanManagerFields "com.openrsc.server.content.clan.ClanManager" {
        pub fn check_and_attach_to_clan(&self, _: &Player) {}
        pub fn check_and_unattach_from_clan(&self, _: &Player) {}
    }
    Party PartyFields "com.openrsc.server.content.party.Party" {
        pub fn send_party(&self) {}
    }
    PartyManager PartyManagerFields "com.openrsc.server.content.party.PartyManager" {
        pub fn check_and_attach_to_party(&self, _: &Player) {}
        pub fn check_and_unattach_from_party(&self, _: &Player) {}
    }
    Market MarketFields "com.openrsc.server.content.market.Market" {
        pub fn add_player_collect_items_task(&self, _: &Player) {}
        pub fn add_request_open_auction_house_task(&self, _: &Player) {}
    }
    DeathLog DeathLogFields "com.openrsc.server.database.impl.mysql.queries.logging.DeathLog" {
        pub fn new(_: &Player, _: &Mob, _: bool) -> Self { Self::create() }
        pub fn add_dropped_item(&self, _: &Item) {}
        pub fn build(&self) {}
    }
    GameReport GameReportFields "com.openrsc.server.database.impl.mysql.queries.logging.GameReport" {
        pub fn new(_: &Player, _: &Str, _: i8, _: bool, _: bool) -> Self { Self::create() }
    }
    PluginJarLoader PluginJarLoaderFields "com.openrsc.server.plugins.io.PluginJarLoader" {
        pub fn new() -> Self { Self::create() }
    }
    LoginLog LoginLogFields "com.openrsc.server.database.impl.mysql.queries.logging.LoginLog" {
        pub fn new(_: i32, _: &Str, _: i32, _: &Array<i32>) -> Self { Self::create() }
    }
}

interface! { pub SimpleSubscriber "com.openrsc.server.util.SimpleSubscriber" [] }
impl SimpleSubscriber {
    pub fn update_object(&self, _: &Object) {}
}

pub struct AppearanceRetroConverter;
impl AppearanceRetroConverter {
    pub fn convert(id: i32) -> Option<i32> {
        Some(id)
    }
}

/// Scripts of quests that OpenRSC made up. They are never on, so nothing asks for these.
macro_rules! custom {
    ($($name:ident { $(fn $method:ident($($arg:ident: $type:ty),*);)* })*) => {$(
        pub struct $name;
        impl $name {
            $(pub fn $method<'a>($($arg: $type),*) -> Later<'a, ()> { Box::pin(async {}) })*
        }
    )*};
}
custom! {
    ABoneToPick { fn make_aluminium_cog(player: &'a Player); fn oddenstein_dialogue(player: &'a Player, npc: &'a Npc); }
    ALumbridgeCarol { fn duke_dialogue(player: &'a Player, npc: &'a Npc, dialogue: &'a Str); }
    ArmyOfObscurity { fn burn_necronomicon(player: &'a Player); fn recover_boomstick(player: &'a Player, npc: &'a Npc); }
    PeelingTheOnion { fn free_makeover(player: &'a Player, npc: &'a Npc); fn make_another_clay(player: &'a Player, npc: &'a Npc, after: bool); }
    RuneMysteries { fn aubury_dialog(player: &'a Player, npc: &'a Npc); fn duke_dialog(stage: i32, player: &'a Player, npc: &'a Npc); }
}

pub struct RunecraftPotion;
impl RunecraftPotion {
    pub fn runecraftPotions() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = Array::from_vec(Vec::new()))
    }
}

pub struct MiceQuestStates;
impl MiceQuestStates {
    pub const NOT_STARTED: i32 = 0;
    pub const TALKED_TO_HETTY: i32 = 1;
    pub const NEED_ASH_TO_ENCHANT: i32 = 3;
    pub const EAK_CAN_TALK: i32 = 4;
    pub const AGREED_TO_BRING_BETTY_INGREDIENTS: i32 = 5;
    pub const GIVEN_BETTY_IMMORTAL_MOUSE_INGREDIENTS: i32 = 6;
    pub const EAK_IS_IMMORTAL: i32 = 7;
    pub const EAK_HAS_COMPLETED_RECON: i32 = 8;
    pub const EAK_HAS_TOLD_PLAYER_RECON_INFO: i32 = 9;
    pub const AGGIE_HAS_GIVEN_PIE: i32 = 10;
}

class! {
    /// Notes who is online.
    pub PlayerOnlineFlagQuery(PlayerOnlineFlagQueryFields): Obj, "com.openrsc.server.database.impl.mysql.queries.player.PlayerOnlineFlagQuery" [] {
        player_id: i32,
        ip: Str,
    }
    methods {
    }
}
impl PlayerOnlineFlagQuery {
    pub fn new_4(_: &Server, player_id: i32, ip: &Str, _online: bool) -> Self {
        let this = Self::create();
        this.f().player_id.set(player_id);
        this.f().ip.set(ip.clone());
        this
    }
}

class! {
    pub MySqlGameLogger(MySqlGameLoggerFields): Obj, "com.openrsc.server.database.impl.mysql.MySqlGameLogger" [] {
        server: Server,
    }
    methods {
    }
}
impl MySqlGameLogger {
    pub fn new(server: &Server) -> Self {
        let this = Self::create();
        this.f().server.set(server.clone());
        this
    }
    pub fn run_1(&self, query: &PlayerOnlineFlagQuery) {
        let store = self.f().server.get().get_database();
        Store::of(&store).set_online(query.f().player_id.get(), &query.f().ip.get());
    }
}

pub struct SystemUtil;
impl SystemUtil {
    pub fn exit(code: i32) {
        throw_new("IllegalStateException", &format!("the server gave up ({code})"));
    }
}
