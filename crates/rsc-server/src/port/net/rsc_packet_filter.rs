// Translated from com.openrsc.server.net.RSCPacketFilter by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub RSCPacketFilter(RSCPacketFilterFields): Obj, "com.openrsc.server.net.RSCPacketFilter" [] {
        server: Server,
        connection_attempts: Map<Str, List<Option<i64>>>,
        login_attempts: Map<Str, List<Option<i64>>>,
        connections: Map<Str, List<Channel>>,
        connection_counts: Map<Str, Option<i32>>,
        admin_hosts: List<Str>,
        packets: Map<Channel, List<Option<i64>>>,
        ip_bans: Map<Str, Option<i64>>,
        ip_mutes: Map<Str, Option<i64>>,
        logged_in_tracker: Map<Str, Set<Option<i64>>>,
        password_attempts: Map<Str, List<Option<i64>>>,
    }
    methods {
    }
}

impl RSCPacketFilter {
    pub const BAN_FILE_PATH: Str = s("ipbans.txt");
    pub const BAN_TEMPFILE_PATH: Str = s("ipbans.temp");
    pub const MUTE_FILE_PATH: Str = s("ipmutes.txt");
    pub const MUTE_TEMPFILE_PATH: Str = s("ipmutes.temp");
    pub fn new(server: &Server) -> Self {
        let this = Self::create();
        this.init(server);
        this
    }
    pub fn init(&self, server: &Server) {
        self.f().server.set(server.clone());
        self.f().connection_attempts.set(Map::<Str, List<Option<i64>>>::new());
        self.f().login_attempts.set(Map::<Str, List<Option<i64>>>::new());
        self.f().connections.set(Map::<Str, List<Channel>>::new());
        self.f().connection_counts.set(Map::<Str, Option<i32>>::new());
        self.f().admin_hosts.set(List::<Str>::new());
        self.f().packets.set(Map::<Channel, List<Option<i64>>>::new());
        self.f().ip_bans.set(Map::<Str, Option<i64>>::new());
        self.f().ip_mutes.set(Map::<Str, Option<i64>>::new());
        self.f().logged_in_tracker.set(Map::<Str, Set<Option<i64>>>::new());
        self.f().password_attempts.set(Map::<Str, List<Option<i64>>>::new());
    }
    pub fn ip_ban_host(&self, host_address: &Str, until: i64, reason: &Str) {
        ip_ban(self, host_address, until)
    }
    pub fn is_host_ip_banned(&self, host_address: &Str) -> bool {
        if self.is_host_admin(host_address) {
            return false;
        }
        {
            return self.f().ip_bans.get().contains_key(host_address) && (self.f().ip_bans.get().get(host_address).unwrap() >= System::current_time_millis() || self.f().ip_bans.get().get(host_address).unwrap() == -1);
        }
        unreachable!()
    }
    pub fn is_host_ip_muted(&self, host_address: &Str) -> bool {
        if self.is_host_admin(host_address) {
            return false;
        }
        {
            return self.f().ip_mutes.get().contains_key(host_address) && (self.f().ip_mutes.get().get(host_address).unwrap() >= System::current_time_millis() || self.f().ip_mutes.get().get(host_address).unwrap() == -1);
        }
        unreachable!()
    }
    pub fn should_allow_packet(&self, connection: &Channel, do_ip_bans: bool) -> bool {
        let host_address: Str = connection.remote_address().cast::<InetSocketAddress>().get_address().get_host_address();
        self.add_packet(connection);
        if do_ip_bans && self.is_host_ip_banned(&host_address) {
            return false;
        }
        let att: ConnectionAttachment = connection.attr(&RSCConnectionHandler::attachment().get()).get();
        let mut player: Player = null();
        if !att.is_null() {
            player = att.f().player.get().get();
        }
        let pps: i32 = self.get_server().get_packet_filter().get_packets_per_second(connection);
        let allow_packet: bool = self.is_host_admin(&host_address) || pps <= 100;
        if !allow_packet {
            if do_ip_bans {
                self.ip_ban_host(&host_address, System::current_time_millis() + ((5 * 60 * 1000) as i64), &s("packets per second limit"));
            }
        }
        return allow_packet;
    }
    pub fn should_allow_connection(&self, channel: &Channel, host_address: &Str, do_ip_bans: bool) -> bool {
        self.add_connection_attempt(host_address, channel);
        if do_ip_bans && self.is_host_ip_banned(host_address) {
            return false;
        }
        let att: ConnectionAttachment = channel.attr(&RSCConnectionHandler::attachment().get()).get();
        let mut player: Player = null();
        if !att.is_null() {
            player = att.f().player.get().get();
        }
        let cps: i32 = self.get_connections_per_second(host_address);
        let connection_count: i32 = self.get_connection_count(host_address);
        let connection_count_exceeds: bool = connection_count > 20;
        let connection_rate_exceeds: bool = cps > 20;
        let allow_connection: bool = host_address.equals(&s("127.0.0.1")) || self.is_host_admin(host_address) || !connection_count_exceeds && !connection_rate_exceeds;
        if !allow_connection {
            if connection_rate_exceeds {
            }
            if connection_count_exceeds {
            }
            if do_ip_bans {
                self.ip_ban_host(host_address, System::current_time_millis() + ((5 * 60 * 1000) as i64), &s("connections per second or connection count limit"));
            }
        }
        return allow_connection;
    }
    pub fn should_allow_login(&self, host_address: &Str, do_ip_bans: bool) -> bool {
        self.add_login_attempt(host_address);
        if do_ip_bans && self.is_host_ip_banned(host_address) {
            return false;
        }
        let lps: i32 = self.get_logins_per_second(host_address);
        let allow_connection: bool = self.is_host_admin(host_address) || lps <= 2;
        return allow_connection;
    }
    pub fn add_password_attempt(&self, host_address: &Str) {
        {
            let mut attempts: List<Option<i64>> = self.f().password_attempts.get().get(host_address);
            if attempts.is_null() {
                attempts = List::<Option<i64>>::new();
            }
            attempts.add(&Some(System::current_time_millis()));
            self.f().password_attempts.get().put(host_address, &attempts);
        }
    }
    pub fn add_packet(&self, connection: &Channel) {
        {
            let mut packet_times: List<Option<i64>> = self.f().packets.get().get(connection);
            if packet_times.is_null() {
                packet_times = List::<Option<i64>>::new();
            }
            packet_times.add(&Some(System::current_time_millis()));
            self.f().packets.get().put(connection, &packet_times);
        }
    }
    pub fn remove_player_conn_packet(&self, connection: &Channel) {
        {
            if !self.f().logged_in_tracker.get().contains_key(&connection.remote_address().known().text()) {
                if self.f().packets.get().contains_key(connection) {
                    self.f().packets.get().remove(connection);
                }
            }
        }
    }
    pub fn add_connection_attempt(&self, host_address: &Str, channel: &Channel) {
        self.add_connection(host_address, channel);
        {
            let mut connection_times: List<Option<i64>> = self.f().connection_attempts.get().get(host_address);
            if connection_times.is_null() {
                connection_times = List::<Option<i64>>::new();
            }
            connection_times.add(&Some(System::current_time_millis()));
            self.f().connection_attempts.get().put(host_address, &connection_times);
        }
    }
    pub fn add_connection(&self, host_address: &Str, channel: &Channel) {
        {
            let mut host_connections: List<Channel> = self.f().connections.get().get(host_address);
            if host_connections.is_null() {
                host_connections = List::<Channel>::new();
            }
            host_connections.add(channel);
            self.f().connections.get().put(host_address, &host_connections);
        }
        {
            self.f().connection_counts.get().put(host_address, &Some(self.f().connection_counts.get().get_or_default(host_address, &Some(0)).unwrap() + 1));
        }
    }
    pub fn remove_connection(&self, host_address: &Str, channel: &Channel) {
        {
            let host_connections: List<Channel> = self.f().connections.get().get(host_address);
            if !host_connections.is_null() {
                host_connections.remove(channel);
                self.f().connections.get().put(host_address, &host_connections);
            }
        }
        {
            let count: Option<i32> = self.f().connection_counts.get().get_or_default(host_address, &Some(0));
            if count.unwrap() > 1 {
                self.f().connection_counts.get().put(host_address, &Some(count.unwrap() - 1));
            } else {
                self.f().connection_counts.get().remove(host_address);
            }
        }
    }
    pub fn add_login_attempt(&self, host_address: &Str) {
        {
            let mut login_times: List<Option<i64>> = self.f().login_attempts.get().get(host_address);
            if login_times.is_null() {
                login_times = List::<Option<i64>>::new();
            }
            login_times.add(&Some(System::current_time_millis()));
            self.f().login_attempts.get().put(host_address, &login_times);
        }
    }
    pub fn add_admin_host(&self, host_address: &Str) {
        {
            self.f().admin_hosts.get().add(host_address);
        }
    }
    pub fn remove_logged_in_player(&self, host_address: &Str, player_hash: Option<i64>) {
        {
            if self.f().logged_in_tracker.get().contains_key(host_address) {
                let players: Set<Option<i64>> = self.f().logged_in_tracker.get().get(host_address);
                players.remove(&player_hash);
                self.f().logged_in_tracker.get().put(host_address, &players);
            }
        }
    }
    pub fn add_logged_in_player(&self, host_address: &Str, player_hash: Option<i64>) {
        {
            if !self.f().logged_in_tracker.get().contains_key(host_address) {
                self.f().logged_in_tracker.get().put(host_address, &({
                    let it = Set::<Option<i64>>::new();
                    it.add(&player_hash);
                    it
                }));
            } else {
                let players: Set<Option<i64>> = self.f().logged_in_tracker.get().get(host_address);
                players.add(&player_hash);
                self.f().logged_in_tracker.get().put(host_address, &players);
            }
        }
    }
    pub fn get_packets_per_second(&self, connection: &Channel) -> i32 {
        let now: i64 = System::current_time_millis();
        let mut pps: i32 = 0;
        {
            if self.f().packets.get().contains_key(connection) {
                let packet_times: List<Option<i64>> = self.f().packets.get().get(connection);
                let packets_to_remove: List<Option<i64>> = List::<Option<i64>>::new();
                for packet_creation_time in packet_times.each() {
                    if now - packet_creation_time.unwrap() < 1000 {
                        pps += 1;
                    } else {
                        packets_to_remove.add(&packet_creation_time);
                    }
                }
                packet_times.remove_all(&packets_to_remove);
            }
        }
        return pps;
    }
    pub fn get_connections_per_second(&self, host_address: &Str) -> i32 {
        let now: i64 = System::current_time_millis();
        let mut cps: i32 = 0;
        {
            if self.f().connection_attempts.get().contains_key(host_address) {
                let connection_times: List<Option<i64>> = self.f().connection_attempts.get().get(host_address);
                let connections_to_remove: List<Option<i64>> = List::<Option<i64>>::new();
                for connection_creation_time in connection_times.each() {
                    if now - connection_creation_time.unwrap() < 1000 {
                        cps += 1;
                    } else {
                        connections_to_remove.add(&connection_creation_time);
                    }
                }
                connection_times.remove_all(&connections_to_remove);
            }
        }
        return cps;
    }
    pub fn get_password_attempts_count(&self, host_address: &Str) -> i32 {
        let now: i64 = System::current_time_millis();
        let mut count_attempts: i32 = 0;
        {
            if self.f().password_attempts.get().contains_key(host_address) {
                let attempts: List<Option<i64>> = self.f().password_attempts.get().get(host_address);
                let attempts_to_remove: List<Option<i64>> = List::<Option<i64>>::new();
                for connection_creation_time in attempts.each() {
                    if now - connection_creation_time.unwrap() < ((5 * 60 * 1000) as i64) {
                        count_attempts += 1;
                    } else {
                        attempts_to_remove.add(&connection_creation_time);
                    }
                }
                attempts.remove_all(&attempts_to_remove);
            }
        }
        return count_attempts;
    }
    pub fn get_connection_count(&self, host_address: &Str) -> i32 {
        {
            return self.f().connection_counts.get().get_or_default(host_address, &Some(0)).unwrap();
        }
        unreachable!()
    }
    pub fn get_logins_per_second(&self, host_address: &Str) -> i32 {
        let now: i64 = System::current_time_millis();
        let mut lps: i32 = 0;
        {
            if self.f().login_attempts.get().contains_key(host_address) {
                let login_times: List<Option<i64>> = self.f().login_attempts.get().get(host_address);
                let logins_to_remove: List<Option<i64>> = List::<Option<i64>>::new();
                for login_time in login_times.each() {
                    if now - login_time.unwrap() < 1000 {
                        lps += 1;
                    } else {
                        logins_to_remove.add(&login_time);
                    }
                }
                login_times.remove_all(&logins_to_remove);
            }
        }
        return lps;
    }
    pub fn is_host_admin(&self, host_address: &Str) -> bool {
        {
            return self.f().admin_hosts.get().contains(host_address);
        }
        unreachable!()
    }
    pub fn get_players_count(&self, host_address: &Str) -> i32 {
        {
            if self.f().logged_in_tracker.get().contains_key(host_address) {
                return self.f().logged_in_tracker.get().get(host_address).size();
            } else {
                return 0;
            }
        }
        unreachable!()
    }
    pub fn get_ip_mutes(&self) -> Map<Str, Option<i64>> {
        return self.f().ip_mutes.get();
    }
    pub fn get_server(&self) -> Server {
        return self.f().server.get();
    }
}
