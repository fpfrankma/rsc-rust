// Translated from com.openrsc.server.content.minigame.fishingtrawler.FishingTrawler by tools/translate. Do not edit.

use crate::prelude::*;

java_enum! {
    pub FishingTrawlerTrawlerBoat(FishingTrawlerTrawlerBoatFields) "com.openrsc.server.content.minigame.fishingtrawler.FishingTrawler$TrawlerBoat" [] {
        id: i32,
    }
    constants {
        WEST = 0 => |it| it.init(0);
        EAST = 1 => |it| it.init(1);
    }
}

impl FishingTrawlerTrawlerBoat {
    pub fn init(&self, id: i32) {
        self.f().id.set(id);
    }
}

class! {
    pub FishingTrawler(FishingTrawlerFields): DelayedEvent, "com.openrsc.server.content.minigame.fishingtrawler.FishingTrawler" [] {
        leak1: i32,
        base_tick: i32,
        ship_area: Area,
        spawn_location: Point,
        ship_area_water: Area,
        ship_area_water_spawn: Point,
        boat: FishingTrawlerTrawlerBoat,
        spawn_fail: Point,
        net_broken: bool,
        water_level: i32,
        fish_caught: i32,
        time_till_return: i32,
        ticks_till_next_leak: i32,
        current_stage: FishingTrawlerState,
        current_clean_tries: i32,
        leaks: Array<GameObject>,
        players: List<Player>,
        unteled_players: List<Player>,
        murphys_messages_ship1: Array<Str>,
        murphys_messages_ship2: Array<Str>,
        subscribers: List<SimpleSubscriber>,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| FishingTrawler::of(this).run();
    }
}

impl FishingTrawler {
    pub const MAX_PLAYERS: i32 = 10;
    pub const SHIP_WATER_LIMIT_SECOND_BOAT: i32 = 500;
    pub const SHIP_WATER_LIMIT_SINK: i32 = 1000;
    #[allow(non_snake_case)]
    pub fn SPAWN_LAND() -> &'static Field<Point> {
        static_field!(Point = Point::new(538, 703))
    }
    #[allow(non_snake_case)]
    pub fn SPAWN_EAST_FAIL() -> &'static Field<Point> {
        static_field!(Point = Point::new(254, 759))
    }
    #[allow(non_snake_case)]
    pub fn SPAWN_WEST_FAIL() -> &'static Field<Point> {
        static_field!(Point = Point::new(302, 759))
    }
    pub fn new(world: &World, selected_boat: FishingTrawlerTrawlerBoat) -> Self {
        let this = Self::create();
        this.init(world, selected_boat);
        this
    }
    pub fn init(&self, world: &World, selected_boat: FishingTrawlerTrawlerBoat) {
        DelayedEvent::init(self, world, &null(), 640, &s("Fishing Trawler Event"));
        self.f().leak1.set(1077);
        self.f().base_tick.set(640);
        self.f().net_broken.set(false);
        self.f().fish_caught.set(0);
        self.f().time_till_return.set(0);
        self.f().ticks_till_next_leak.set(6);
        self.f().current_stage.set(FishingTrawlerState::STANDBY);
        self.f().leaks.set(Array::<GameObject>::new(14));
        self.f().players.set(List::<Player>::copy_on_write());
        self.f().unteled_players.set(List::<Player>::copy_on_write());
        self.f().murphys_messages_ship1.set(arr!([s("That's the stuff, fill those holes"), s("it's a fierce sea today traveller"), s("check those nets")]));
        self.f().murphys_messages_ship2.set(arr!([s("we're going under"), s("we'll all end up in a watery grave"), s("check those nets")]));
        self.f().subscribers.set(List::<SimpleSubscriber>::new());
        if selected_boat == FishingTrawlerTrawlerBoat::EAST {
            self.f().ship_area.set(Area::new_5(270, 278, 740, 744, &s("FishingTrawler: Fine")));
            self.f().spawn_location.set(Point::new(272, 742));
            self.set_ship_area_water(&Area::new_5(245, 253, 727, 731, &s("FishingTrawler: Water")));
            self.f().ship_area_water_spawn.set(Point::new(251, 729));
            self.f().spawn_fail.set(FishingTrawler::SPAWN_EAST_FAIL().get());
        } else {
            self.f().ship_area.set(Area::new_5(318, 326, 740, 744, &s("FishingTrawler: Fine")));
            self.f().spawn_location.set(Point::new(320, 742));
            self.set_ship_area_water(&Area::new_5(293, 301, 727, 731, &s("FishingTrawler: Water")));
            self.f().ship_area_water_spawn.set(Point::new(299, 729));
            self.f().spawn_fail.set(FishingTrawler::SPAWN_WEST_FAIL().get());
        }
        self.f().current_clean_tries.set(0);
        self.f().boat.set(selected_boat);
    }
    pub fn get_boat(&self) -> FishingTrawlerTrawlerBoat {
        return self.f().boat.get();
    }
    pub fn is_available(&self) -> bool {
        return self.f().current_stage.get() == FishingTrawlerState::STANDBY || self.f().current_stage.get() == FishingTrawlerState::FIRST_SHIP && self.f().time_till_return.get() >= 4 * (60 * 1000) / 640 && self.f().players.get().size() < FishingTrawler::MAX_PLAYERS;
    }
    pub fn register(&self, subscriber: &SimpleSubscriber) -> bool {
        return self.f().subscribers.get().add(subscriber);
    }
    pub fn unregister_all(&self) {
        self.f().subscribers.get().clear();
    }
    pub fn run(&self) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            if self.f().current_stage.get() == FishingTrawlerState::CLEANUP {
                let it: Iter<Player> = self.f().unteled_players.get().iterator();
                let mut a_player: Player = null();
                self.f().current_clean_tries.add(1);
                while it.has_next() {
                    a_player = it.next();
                    let result2: Result<Flow<()>, Throwable> = attempt(|| {
                        a_player.set_location_2(&self.f().spawn_fail.get(), true);
                        self.f().unteled_players.get().remove(&a_player);
                        Flow::Next
                    });
                    match result2 {
                        Ok(Flow::Next) => {}
                        Ok(_) => unreachable!(),
                        Err(thrown) => {
                            if thrown.is_a("RuntimeException") {
                                let e = thrown;
                            } else { throw(thrown) }
                        }
                    }
                }
                if self.f().unteled_players.get().size() == 0 || self.f().current_clean_tries.get() > 5 {
                    self.f().unteled_players.get().clear();
                    self.reset_game();
                    self.stop();
                    self.f().subscribers.get().parallel_stream().for_each(|subscriber: &SimpleSubscriber| {
                        subscriber.update_object(&self.obj());
                    });
                    self.unregister_all();
                }
                return Flow::Return(());
            }
            if self.f().current_stage.get() == FishingTrawlerState::STANDBY {
            } else {
                let iter: Iter<Player> = self.f().players.get().iterator();
                let mut pl: Player = null();
                while iter.has_next() {
                    {
                        pl = iter.next();
                        if !pl.is_logged_in() || pl.is_removed() {
                            let result3: Result<Flow<()>, Throwable> = attempt(|| {
                                self.disconnect_player(&pl, false);
                                Flow::Next
                            });
                            match result3 {
                                Ok(Flow::Next) => {}
                                Ok(_) => unreachable!(),
                                Err(thrown) => {
                                    if thrown.is_a("RuntimeException") {
                                        let e = thrown;
                                    } else { throw(thrown) }
                                }
                            }
                        }
                    }
                }
                if self.f().players.get().size() == 0 {
                    self.reset_game();
                } else if self.f().current_stage.get() == FishingTrawlerState::FIRST_SHIP {
                    if self.get_water_level() >= FishingTrawler::SHIP_WATER_LIMIT_SECOND_BOAT {
                        for player in self.f().players.get().each() {
                            player.message(&s("the boats full of water"));
                            player.message(&s("it's sinking!"));
                            let result4: Result<Flow<()>, Throwable> = attempt(|| {
                                player.set_location_2(&self.f().ship_area_water_spawn.get(), true);
                                Flow::Next
                            });
                            match result4 {
                                Ok(Flow::Next) => {}
                                Ok(_) => unreachable!(),
                                Err(thrown) => {
                                    if thrown.is_a("RuntimeException") {
                                        let e = thrown;
                                        self.f().unteled_players.get().add(&player);
                                    } else { throw(thrown) }
                                }
                            }
                        }
                        {
                            let mut i: i32 = 0;
                            while i < self.f().leaks.get().len() {
                                if !self.f().leaks.get().at(i).is_null() {
                                    self.get_world().unregister_game_object(&self.f().leaks.get().at(i));
                                    self.f().leaks.get().set(i, null());
                                }
                                i += 1;
                            }
                        }
                        self.f().current_stage.set(FishingTrawlerState::SECOND_SHIP);
                    }
                } else if self.f().current_stage.get() == FishingTrawlerState::SECOND_SHIP {
                    let it: Iter<Player> = self.f().unteled_players.get().iterator();
                    let mut a_player: Player = null();
                    while it.has_next() {
                        a_player = it.next();
                        let result6: Result<Flow<()>, Throwable> = attempt(|| {
                            a_player.set_location_2(&self.f().ship_area_water_spawn.get(), true);
                            self.f().unteled_players.get().remove(&a_player);
                            Flow::Next
                        });
                        match result6 {
                            Ok(Flow::Next) => {}
                            Ok(_) => unreachable!(),
                            Err(thrown) => {
                                if thrown.is_a("RuntimeException") {
                                    let e = thrown;
                                } else { throw(thrown) }
                            }
                        }
                    }
                    if self.get_water_level() >= FishingTrawler::SHIP_WATER_LIMIT_SINK {
                        for player in self.f().players.get().each() {
                            player.message(&s("the boats gone under"));
                            player.message(&s("you're lost at sea!"));
                            self.register_failure(&player);
                            let result7: Result<Flow<()>, Throwable> = attempt(|| {
                                player.set_location_2(&self.f().spawn_fail.get(), true);
                                Flow::Next
                            });
                            match result7 {
                                Ok(Flow::Next) => {}
                                Ok(_) => unreachable!(),
                                Err(thrown) => {
                                    if thrown.is_a("RuntimeException") {
                                        let e = thrown;
                                        self.f().unteled_players.get().add(&player);
                                    } else { throw(thrown) }
                                }
                            }
                            ActionSender::hide_fishing_trawler_interface(&player);
                        }
                        self.reset_game();
                    }
                }
                self.clean_removed_leaks();
                if ({ let was = self.f().ticks_till_next_leak.get(); self.f().ticks_till_next_leak.sub(1); was }) <= 0 {
                    let mut minimum_leaks: i32 = 4;
                    let mut maximum_leaks: i32 = 5 + self.f().players.get().size();
                    if self.f().players.get().size() == 2 {
                        minimum_leaks = 2;
                        maximum_leaks = 6;
                    } else if self.f().players.get().size() == 1 {
                        minimum_leaks = 1;
                        maximum_leaks = 5;
                    }
                    let new_leak_max: i32 = DataConversions::random(minimum_leaks, maximum_leaks);
                    self.create_leaks(new_leak_max);
                    self.catch_fish();
                    self.net_break();
                    self.murphy_speak();
                    let mut minimum_break: i32 = 5 - self.f().players.get().size() / 2;
                    let mut maximum_break: i32 = 10;
                    if self.f().players.get().size() == 2 {
                        minimum_break = 8;
                        maximum_break = 15;
                    } else if self.f().players.get().size() == 1 {
                        minimum_break = 15;
                        maximum_break = 24;
                    }
                    self.f().ticks_till_next_leak.set(DataConversions::random(minimum_break, maximum_break) * 640 / 640);
                }
                self.set_water_level(self.get_water_level() + self.get_leak_count());
                self.update_interfaces();
                if ({ let was = self.f().time_till_return.get(); self.f().time_till_return.sub(1); was }) <= 0 {
                    self.end_game();
                }
            }
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(Flow::Return(value)) => {
                return;
            }
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let e = thrown;
                }
            }
        }
    }
    pub fn update_interfaces(&self) {
        let minutes_left: i32 = self.f().time_till_return.get() * 640 / (1000 * 60);
        for player in self.f().players.get().each() {
            ActionSender::update_fishing_trawler(&player, self.f().water_level.get(), minutes_left, self.f().fish_caught.get(), self.is_net_broken());
        }
    }
    pub fn clean_removed_leaks(&self) {
        {
            let mut leak_index: i32 = 0;
            while leak_index < self.f().leaks.get().len() {
                let leak: GameObject = self.f().leaks.get().at(leak_index);
                if !leak.is_null() && leak.is_removed() {
                    self.f().leaks.get().set(leak_index, null());
                }
                leak_index += 1;
            }
        }
    }
    pub fn catch_fish(&self) {
        if !self.is_net_broken() && DataConversions::random(0, 1) == 0 {
            self.f().fish_caught.add(DataConversions::random(0, self.f().players.get().size() + 3));
        }
    }
    pub fn net_break(&self) {
        if DataConversions::random(0, 100) >= 75 {
            self.set_net_broken(true);
            for player in self.f().players.get().each() {
                ActionSender::send_box(&player, &s("@red@ The trawler net is damaged% %you cannot catch any fish with a damaged net"), false);
            }
        }
    }
    pub fn murphy_speak(&self) {
        let mut npc: Npc = null();
        let mut message: Str = s("");
        if self.f().current_stage.get() == FishingTrawlerState::FIRST_SHIP {
            npc = self.get_world().get_npc_5(NpcId::MURPHY_BOAT.id(), self.f().ship_area.get().get_min_x(), self.f().ship_area.get().get_max_x(), self.f().ship_area.get().get_min_y(), self.f().ship_area.get().get_max_y());
            message = self.f().murphys_messages_ship1.get().at(DataConversions::random(0, self.f().murphys_messages_ship1.get().len() - 1));
        } else if self.f().current_stage.get() == FishingTrawlerState::SECOND_SHIP {
            npc = self.get_world().get_npc_5(NpcId::MURPHY_BOAT.id(), self.get_ship_area_water().get_min_x(), self.get_ship_area_water().get_max_x(), self.get_ship_area_water().get_min_y(), self.get_ship_area_water().get_max_y());
            message = self.f().murphys_messages_ship2.get().at(DataConversions::random(0, self.f().murphys_messages_ship2.get().len() - 1));
        }
        if !npc.is_null() {
            npc.get_update_flags().set_chat_message(&ChatMessage::new_mob_string_mob(&npc, &message, &null()));
        }
    }
    pub fn end_game(&self) {
        if self.f().players.get().size() == 0 || self.f().fish_caught.get() == 0 {
        } else {
            let reward_for_each: i32 = 2 * self.f().fish_caught.get() / self.f().players.get().size();
            for player in self.f().players.get().each() {
                let mut successful_trips: i32 = 1;
                if player.get_cache().has_key(&s("fishing_trawler_success")) {
                    successful_trips += player.get_cache().get_int(&s("fishing_trawler_success"));
                }
                ActionSender::send_box(&player, &s("@yel@you have trawled a full net% %@yel@It's time to go back in and inspect the catch"), false);
                player.message(&s("murphy turns the boat towards shore"));
                player.set_location_2(&FishingTrawler::SPAWN_LAND().get(), true);
                player.get_cache().set(&s("fishing_trawler_reward"), reward_for_each);
                player.get_cache().set(&s("fishing_trawler_success"), successful_trips);
                ActionSender::hide_fishing_trawler_interface(&player);
            }
        }
        self.f().players.get().clear();
        self.reset_game();
        self.f().current_stage.set(FishingTrawlerState::CLEANUP);
    }
    pub fn start(&self) {
        self.f().time_till_return.set(DataConversions::random(5, 12) * 60 * 1000);
        self.f().time_till_return.set(self.f().time_till_return.get() / 640);
        self.f().current_stage.set(FishingTrawlerState::FIRST_SHIP);
    }
    pub fn reset_game(&self) {
        self.set_fish_caught(0);
        self.set_time_till_return(-1);
        self.set_water_level(0);
        self.set_net_broken(false);
        {
            let mut i: i32 = 0;
            while i < self.f().leaks.get().len() {
                if !self.f().leaks.get().at(i).is_null() {
                    self.get_world().unregister_game_object(&self.f().leaks.get().at(i));
                    self.f().leaks.get().set(i, null());
                }
                i += 1;
            }
        }
        self.f().players.get().clear();
    }
    pub fn is_net_broken(&self) -> bool {
        return self.f().net_broken.get();
    }
    pub fn set_net_broken(&self, net_broken: bool) {
        self.f().net_broken.set(net_broken);
    }
    pub fn get_water_level(&self) -> i32 {
        return self.f().water_level.get();
    }
    pub fn set_water_level(&self, water_level: i32) {
        self.f().water_level.set(water_level);
    }
    pub fn get_ship_area(&self) -> Area {
        return self.f().ship_area.get();
    }
    pub fn create_leaks(&self, count: i32) {
        for i in 0..count {
            let mut x: i32 = -1;
            let mut y: i32 = -1;
            if self.f().current_stage.get() == FishingTrawlerState::FIRST_SHIP {
                x = DataConversions::random(self.f().ship_area.get().get_min_x() + 1, self.f().ship_area.get().get_max_x() - 1);
                y = if DataConversions::random(0, 1) == 0 { self.f().spawn_location.get().get_y() - 1 } else { self.f().spawn_location.get().get_y() + 1 };
            } else if self.f().current_stage.get() == FishingTrawlerState::SECOND_SHIP {
                x = DataConversions::random(self.f().ship_area_water.get().get_min_x() + 1, self.f().ship_area_water.get().get_max_x() - 1);
                y = if DataConversions::random(0, 1) == 0 { self.f().ship_area_water_spawn.get().get_y() - 1 } else { self.f().ship_area_water_spawn.get().get_y() + 1 };
            }
            let free_leak_index: i32 = self.get_free_leak_index();
            if free_leak_index == -1 {
                break;
            } else if !self.get_world().get_region_manager().get_region_2(x, y).get_game_object(&Point::new(x, y)).is_null() {
                continue;
            }
            let south_side: i32 = if self.f().current_stage.get() == FishingTrawlerState::FIRST_SHIP { self.f().spawn_location.get().get_y() - 1 } else { self.f().ship_area_water_spawn.get().get_y() - 1 };
            let north_side: i32 = if self.f().current_stage.get() == FishingTrawlerState::FIRST_SHIP { self.f().spawn_location.get().get_y() + 1 } else { self.f().ship_area_water_spawn.get().get_y() + 1 };
            if y == south_side {
                let new_hole_north: GameObject = GameObject::new_5(&self.get_world(), &Point::new(x, y), 1077, 0, 0);
                self.get_world().register_game_object(&new_hole_north);
                self.f().leaks.get().set(self.get_free_leak_index(), new_hole_north.clone());
            } else if y == north_side {
                let new_hole_south: GameObject = GameObject::new_5(&self.get_world(), &Point::new(x, y), 1077, 4, 0);
                self.get_world().register_game_object(&new_hole_south);
                self.f().leaks.get().set(self.get_free_leak_index(), new_hole_south.clone());
            }
        }
    }
    pub fn get_free_leak_index(&self) -> i32 {
        {
            let mut i: i32 = 0;
            while i < self.f().leaks.get().len() {
                if self.f().leaks.get().at(i).is_null() {
                    return i;
                }
                i += 1;
            }
        }
        return -1;
    }
    pub fn get_leak_count(&self) -> i32 {
        let mut count: i32 = 0;
        {
            let mut i: i32 = 0;
            while i < self.f().leaks.get().len() {
                if !self.f().leaks.get().at(i).is_null() {
                    count += 1;
                }
                i += 1;
            }
        }
        return count;
    }
    pub fn set_fish_caught(&self, fish_caught: i32) {
        self.f().fish_caught.set(fish_caught);
    }
    pub fn set_time_till_return(&self, time_till_return: i32) {
        self.f().time_till_return.set(time_till_return);
    }
    pub fn get_players(&self) -> List<Player> {
        return self.f().players.get();
    }
    pub fn bail_water(&self) {
        if self.f().current_stage.get() == FishingTrawlerState::FIRST_SHIP {
            self.f().water_level.sub(DataConversions::random(1, 3));
        } else if self.f().current_stage.get() == FishingTrawlerState::SECOND_SHIP {
            self.f().water_level.sub(DataConversions::random(2, 4));
        }
        if self.f().water_level.get() < 0 {
            self.f().water_level.set(0);
        }
    }
    pub fn add_player(&self, player: &Player) {
        player.set_location_2(&self.f().spawn_location.get(), true);
        self.f().players.get().add(player);
        ActionSender::show_fishing_trawler_interface(player);
        if self.f().current_stage.get() == FishingTrawlerState::STANDBY {
            self.start();
        }
    }
    pub fn disconnect_player(&self, player: &Player, from_action: bool) {
        self.register_failure(player);
        self.f().players.get().remove(player);
        player.set_location_2(&self.f().spawn_fail.get(), true);
        if from_action {
            ActionSender::hide_fishing_trawler_interface(player);
        }
    }
    pub fn quit_player(&self, player: &Player) {
        self.register_failure(player);
        self.f().players.get().remove(player);
        player.set_location_2(&FishingTrawler::SPAWN_WEST_FAIL().get(), true);
        ActionSender::hide_fishing_trawler_interface(player);
    }
    pub fn register_failure(&self, player: &Player) {
        let mut failed_trips: i32 = 1;
        if player.get_cache().has_key(&s("fishing_trawler_failures")) {
            failed_trips += player.get_cache().get_int(&s("fishing_trawler_failures"));
        }
        player.get_cache().set(&s("fishing_trawler_failures"), failed_trips);
    }
    pub fn get_ship_area_water(&self) -> Area {
        return self.f().ship_area_water.get();
    }
    pub fn set_ship_area_water(&self, ship_area_water: &Area) {
        self.f().ship_area_water.set(ship_area_water.clone());
    }
}

java_enum! {
    pub FishingTrawlerState(FishingTrawlerStateFields) "com.openrsc.server.content.minigame.fishingtrawler.FishingTrawler$State" [] {
        id: i32,
    }
    constants {
        CLEANUP = 0 => |it| it.init(-1);
        STANDBY = 1 => |it| it.init(0);
        FIRST_SHIP = 2 => |it| it.init(1);
        SECOND_SHIP = 3 => |it| it.init(2);
    }
}

impl FishingTrawlerState {
    pub fn init(&self, id: i32) {
        self.f().id.set(id);
    }
}
