// Translated from com.openrsc.server.event.custom.NpcLootEvent by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub NpcLootEvent(NpcLootEventFields): SingleEvent, "com.openrsc.server.event.custom.NpcLootEvent" [] {
        location: Point,
        npc_id: i32,
        npc_amount: i32,
        item_id: i32,
        item_amount: i32,
        npc_lifetime: i32,
        loot_npc: Npc,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| NpcLootEvent::of(this).action();
    }
}

impl NpcLootEvent {
    pub fn new(world: &World, location: &Point, npc_id: i32, npc_amount: i32, item_id: i32, item_amount: i32, npc_life_time: i32) -> Self {
        let this = Self::create();
        this.init(world, location, npc_id, npc_amount, item_id, item_amount, npc_life_time);
        this
    }
    pub fn init(&self, world: &World, location: &Point, npc_id: i32, npc_amount: i32, item_id: i32, item_amount: i32, npc_life_time: i32) {
        SingleEvent::init(self, world, &null(), 0, &s("NPC Loot Event"));
        self.f().location.set(location.clone());
        self.f().npc_id.set(npc_id);
        self.f().npc_amount.set(npc_amount);
        self.f().item_id.set(item_id);
        self.f().item_amount.set(item_amount);
        self.f().npc_lifetime.set(npc_life_time);
    }
    pub fn on_loot_npc_death(&self, player: &Player, n: &Npc) {
        if !n.obj().equals(&self.f().loot_npc.get().obj()) {
            return;
        }
        let npc_name: Str = n.get_def().get_name();
        let item_def: ItemDefinition = player.get_world().get_server().get_entity_handler().get_item_def(self.f().item_id.get());
        if item_def.is_stackable() {
            self.get_world().register_item(&GroundItem::new_6(&player.get_world(), self.f().item_id.get(), n.get_x(), n.get_y(), self.f().item_amount.get(), player));
        } else {
            {
                let mut i: i32 = 0;
                while i < self.f().item_amount.get() {
                    self.get_world().register_item(&GroundItem::new_6(&player.get_world(), self.f().item_id.get(), n.get_x(), n.get_y(), self.f().item_amount.get(), player));
                    i += 1;
                }
            }
        }
        for informee in self.get_world().get_players().each() {
            informee.message(&cat!(player.get_config().f().message_prefix.get(), player.get_username(), " has killed the special ", npc_name, " and won: ", item_def.get_name(), " x", self.f().item_amount.get()));
        }
        ActionSender::send_box(player, &cat!("You have killed the special ", npc_name, "! % Remember to loot your winnings of ", self.f().item_amount.get(), " ", item_def.get_name()), false);
        self.f().loot_npc.set(null());
        self.stop();
    }
    pub fn action(&self) {
        let prize_index: i32 = DataConversions::random(0, self.f().npc_amount.get() - 1);
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let base_x: i32 = self.f().location.get().get_x();
        let base_y: i32 = self.f().location.get().get_y();
        let mut next_x: i32 = 0;
        let mut next_y: i32 = 0;
        let mut d_x: i32 = 0;
        let mut d_y: i32 = 0;
        let mut min_x: i32 = 0;
        let mut min_y: i32 = 0;
        let mut max_x: i32 = 0;
        let mut max_y: i32 = 0;
        {
            let mut scanned: i32 = 0;
            while scanned < self.f().npc_amount.get() {
                if d_x < 0 {
                    x -= 1;
                    if x == min_x {
                        d_x = 0;
                        d_y = next_y;
                        if d_y < 0 {
                            min_y -= 1;
                        } else {
                            max_y += 1;
                        }
                        next_x = 1;
                    }
                } else if d_x > 0 {
                    x += 1;
                    if x == max_x {
                        d_x = 0;
                        d_y = next_y;
                        if d_y < 0 {
                            min_y -= 1;
                        } else {
                            max_y += 1;
                        }
                        next_x = -1;
                    }
                } else {
                    if d_y < 0 {
                        y -= 1;
                        if y == min_y {
                            d_y = 0;
                            d_x = next_x;
                            if d_x < 0 {
                                min_x -= 1;
                            } else {
                                max_x += 1;
                            }
                            next_y = 1;
                        }
                    } else if d_y > 0 {
                        y += 1;
                        if y == max_y {
                            d_y = 0;
                            d_x = next_x;
                            if d_x < 0 {
                                min_x -= 1;
                            } else {
                                max_x += 1;
                            }
                            next_y = -1;
                        }
                    } else {
                        min_y -= 1;
                        d_y = -1;
                        next_x = 1;
                    }
                }
                if self.get_world().within_world(base_x + x, base_y + y) {
                    if (self.get_world().get_tile(&Point::new(base_x + x, base_y + y)).f().traversal_mask.get() as i32) & 64 == 0 {
                        let n: Npc = Npc::new_8(&self.get_world(), self.f().npc_id.get(), base_x + x, base_y + y, base_x + x - 20, base_x + x + 20, base_y + y - 20, base_y + y + 20);
                        n.set_should_respawn(false);
                        self.get_world().register_npc(&n);
                        self.get_world().get_server().get_game_event_handler().add(&NpcLootEventSingleEvent1::new(self, &n, &self.get_world(), &null(), self.f().npc_lifetime.get() * 60000, &s("NPC Loot Delayed Remover")));
                        if scanned == prize_index {
                            n.add_death_listener(self);
                            self.f().loot_npc.set(n.clone());
                        }
                    }
                }
                scanned += 1;
            }
        }
        self.get_world().get_server().get_game_event_handler().add(&NpcLootEventSingleEvent2::new(self, &self.get_world(), &null(), self.f().npc_lifetime.get() * 60000, &s("NPC Loot Stop Event")));
    }
}

class! {
    pub NpcLootEventSingleEvent1(NpcLootEventSingleEvent1Fields): SingleEvent, "com.openrsc.server.event.custom.NpcLootEvent$1" [] {
        outer: NpcLootEvent,
        c_n: Npc,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| NpcLootEventSingleEvent1::of(this).action();
    }
}

impl NpcLootEventSingleEvent1 {
    pub fn new(outer: &NpcLootEvent, c_n: &Npc, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_n.set(c_n.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        self.f().c_n.get().remove();
    }
}

class! {
    pub NpcLootEventSingleEvent2(NpcLootEventSingleEvent2Fields): SingleEvent, "com.openrsc.server.event.custom.NpcLootEvent$2" [] {
        outer: NpcLootEvent,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| NpcLootEventSingleEvent2::of(this).action();
    }
}

impl NpcLootEventSingleEvent2 {
    pub fn new(outer: &NpcLootEvent, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        self.f().outer.get().f().loot_npc.set(null());
        self.stop();
    }
}
