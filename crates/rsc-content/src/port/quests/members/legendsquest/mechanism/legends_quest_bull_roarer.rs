// Translated from com.openrsc.server.plugins.authentic.quests.members.legendsquest.mechanism.LegendsQuestBullRoarer by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LegendsQuestBullRoarer(LegendsQuestBullRoarerFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.mechanism.LegendsQuestBullRoarer" [OpInvTrigger] {
    }
    methods {
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| LegendsQuestBullRoarer::of(this).block_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| LegendsQuestBullRoarer::of(this).on_op_inv(player, inv_index, item, command);
    }
}

impl LegendsQuestBullRoarer {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn in_kharazi_jungle(&self, player: &Player) -> bool {
        return player.get_location().in_bounds(338, 869, 477, 908);
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return item.get_catalog_id() == ItemId::BULL_ROARER.id();
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::BULL_ROARER.id() {
                Functions::mes(&arr!([s("You start to swing the bullroarer above your head.")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("You feel a bit silly at first, but soon it makes an interesting sound.")]));
                Functions::delay_1(2).await;
                if self.in_kharazi_jungle(player) {
                    Functions::mes(&arr!([s("You see some movement in the trees...")]));
                    Functions::delay_1(2).await;
                    self.attract_natives(player).await;
                } else {
                    Functions::mes(&arr!([s("Nothing much seems to happen though.")]));
                    Functions::delay_1(2).await;
                    let forester: Npc = Functions::ifnearvisnpc(player, NpcId::JUNGLE_FORESTER.id(), 10);
                    if !forester.is_null() {
                        Functions::npcsay(player, &forester, &arr!([s("You might like to use that when you get into the "), s("Kharazi jungle, it might attract more natives...")])).await;
                    }
                }
            }
        })
    }
    pub fn attract_natives<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let control_random: i32 = DataConversions::get_random().below(4);
            if control_random == 0 {
                Functions::mes(&arr!([s("...but nothing else much seems to happen.")]));
                Functions::delay_1(2).await;
            } else if control_random >= 1 && control_random <= 2 {
                Functions::mes(&arr!([s("...and a tall, dark, charismatic looking native approaches you.")]));
                Functions::delay_1(2).await;
                let mut gujuo: Npc = Functions::ifnearvisnpc(player, NpcId::GUJUO.id(), 15);
                if gujuo.is_null() {
                    gujuo = Functions::addnpc(&player.get_world(), NpcId::GUJUO.id(), player.get_x(), player.get_y());
                    self.delayed_remove_gujuo(player, &gujuo);
                }
                if !gujuo.is_null() {
                    gujuo.reset_path();
                    gujuo.teleport(player.get_x(), player.get_y());
                    gujuo.initialize_talk_script(player);
                    Functions::delay().await;
                    Functions::npc_walk_from_player(player, &gujuo);
                }
            } else if control_random == 3 {
                let native_npc: Npc = Functions::ifnearvisnpc_player_int_ints(player, 5, &arr!([NpcId::OOMLIE_BIRD.id(), NpcId::KARAMJA_WOLF.id(), NpcId::JUNGLE_SPIDER.id(), NpcId::JUNGLE_SAVAGE.id()]));
                if !native_npc.is_null() {
                    Functions::mes(&arr!([cat!("...and a nearby ", if native_npc.get_def().get_name().contains(&s("bird")) { native_npc.get_def().get_name() } else { cat!("Kharazi ", native_npc.get_def().get_name().to_lower_case()) }, " takes a sudden dislike to you.")]));
                    Functions::delay_1(2).await;
                    native_npc.set_chasing(player);
                    Functions::mes(&arr!([s("And attacks...")]));
                    Functions::delay().await;
                } else {
                    self.attract_natives(player).await;
                }
            }
        })
    }
    pub fn delayed_remove_gujuo(&self, player: &Player, n: &Npc) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            player.get_world().get_server().get_game_event_handler().add(&LegendsQuestBullRoarerDelayedEvent1::new(self, player, n, &player.get_world(), &null(), (TimeUnit::SECONDS.to_millis(150) as i32) as i64, &s("Delayed Remove Gujuo")));
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let e = thrown;
                }
            }
        }
    }
}

class! {
    pub LegendsQuestBullRoarerDelayedEvent1(LegendsQuestBullRoarerDelayedEvent1Fields): DelayedEvent, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.mechanism.LegendsQuestBullRoarer$1" [] {
        outer: LegendsQuestBullRoarer,
        c_player: Player,
        c_n: Npc,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| LegendsQuestBullRoarerDelayedEvent1::of(this).run();
    }
}

impl LegendsQuestBullRoarerDelayedEvent1 {
    pub fn new(outer: &LegendsQuestBullRoarer, c_player: &Player, c_n: &Npc, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_n.set(c_n.clone());
        this.init(world, owner, delay_ms, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) {
        DelayedEvent::init(self, world, owner, delay_ms, descriptor);
    }
    pub fn run(&self) {
        if !self.f().c_player.get().is_logged_in() || self.f().c_player.get().is_removed() {
            self.f().c_n.get().remove();
            self.stop();
            return;
        }
        if self.f().c_n.get().is_removed() {
            self.stop();
            return;
        }
        if !self.f().outer.get().in_kharazi_jungle(&self.f().c_player.get()) {
            self.f().c_n.get().remove();
            self.stop();
            return;
        }
        let yell: i32 = DataConversions::random(0, 3);
        if yell == 0 {
            at_once(Functions::npcsay(&self.f().c_player.get(), &self.f().c_n.get(), &arr!([s("I am tired Bwana, I must go and rest...")])));
        }
        if yell == 1 {
            at_once(Functions::npcsay(&self.f().c_player.get(), &self.f().c_n.get(), &arr!([s("I must visit my people now...")])));
        } else if yell == 2 {
            at_once(Functions::npcsay(&self.f().c_player.get(), &self.f().c_n.get(), &arr!([s("I must go and hunt now Bwana..")])));
        } else if yell == 3 {
            at_once(Functions::npcsay(&self.f().c_player.get(), &self.f().c_n.get(), &arr!([s("I have to collect herbs now Bwana...")])));
        } else {
            at_once(Functions::npcsay(&self.f().c_player.get(), &self.f().c_n.get(), &arr!([s("I have work to do Bwana, I may see you again...")])));
        }
        self.get_world().get_server().get_game_event_handler().add(&LegendsQuestBullRoarerSingleEvent1::new(self, &self.f().c_player.get(), &self.f().c_n.get(), &self.f().c_player.get().get_world(), &null(), 640 * 3, &s("Legends Quest Gujuo Disappears")));
        self.stop();
    }
}

class! {
    pub LegendsQuestBullRoarerSingleEvent1(LegendsQuestBullRoarerSingleEvent1Fields): SingleEvent, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.mechanism.LegendsQuestBullRoarer$1$1" [] {
        outer: LegendsQuestBullRoarerDelayedEvent1,
        c_player: Player,
        c_n: Npc,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| LegendsQuestBullRoarerSingleEvent1::of(this).action();
    }
}

impl LegendsQuestBullRoarerSingleEvent1 {
    pub fn new(outer: &LegendsQuestBullRoarerDelayedEvent1, c_player: &Player, c_n: &Npc, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_n.set(c_n.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        if !self.f().c_player.get().is_null() {
            self.f().c_player.get().message(&s("Gujuo disapears into the Kharazi jungle as swiftly as he appeared..."));
        }
        if !self.f().c_n.get().is_null() {
            self.f().c_n.get().remove();
        }
    }
}
