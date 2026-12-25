// Translated from com.openrsc.server.plugins.authentic.quests.members.legendsquest.mechanism.LegendsQuestHolyWater by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LegendsQuestHolyWater(LegendsQuestHolyWaterFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.mechanism.LegendsQuestHolyWater" [OpInvTrigger, UseInvTrigger] {
    }
    methods {
        USE_INV_TRIGGER_BLOCK_USE_INV: fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool = |this, player, inv_index, item1, item2| LegendsQuestHolyWater::of(this).block_use_inv(player, inv_index, item1, item2);
        USE_INV_TRIGGER_ON_USE_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()> = |this, player, inv_index, item1, item2| LegendsQuestHolyWater::of(this).on_use_inv(player, inv_index, item1, item2);
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| LegendsQuestHolyWater::of(this).block_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| LegendsQuestHolyWater::of(this).on_op_inv(player, inv_index, item, command);
    }
}

impl LegendsQuestHolyWater {
    #[allow(non_snake_case)]
    pub fn playerEventMap() -> &'static Field<Map<Player, RestartableDelayedEvent>> {
        static_field!(Map<Player, RestartableDelayedEvent> = Map::<Player, RestartableDelayedEvent>::new())
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_use_inv(&self, player: &Player, inv_index: Option<i32>, item1: &Item, item2: &Item) -> bool {
        return Functions::compare_items_ids(item1, item2, ItemId::BLESSED_GOLDEN_BOWL_WITH_PURE_WATER.id(), ItemId::ENCHANTED_VIAL.id()) || Functions::compare_items_ids(item1, item2, ItemId::BLESSED_GOLDEN_BOWL_WITH_PURE_WATER.id(), ItemId::EMPTY_VIAL.id());
    }
    pub fn on_use_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item1: &'a Item, item2: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::compare_items_ids(item1, item2, ItemId::BLESSED_GOLDEN_BOWL_WITH_PURE_WATER.id(), ItemId::ENCHANTED_VIAL.id()) {
                Functions::mes(&arr!([s("You pour some of the sacred water into the enchanted vial.")]));
                Functions::delay().await;
                Functions::mes(&arr!([s("You now have a vial of holy water.")]));
                Functions::delay().await;
                player.get_carried_items().remove(&Item::new(ItemId::ENCHANTED_VIAL.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::HOLY_WATER_VIAL.id()));
                if !player.get_cache().has_key(&s("remaining_blessed_bowl")) {
                    player.get_cache().set(&s("remaining_blessed_bowl"), DataConversions::random(1, 15));
                } else {
                    let remain: i32 = player.get_cache().get_int(&s("remaining_blessed_bowl"));
                    if remain > 1 {
                        player.get_cache().put(&s("remaining_blessed_bowl"), &Object::from(remain - 1));
                    } else {
                        player.message(&s("The pure water in the golden bowl has run out..."));
                        player.get_carried_items().remove(&Item::new(ItemId::BLESSED_GOLDEN_BOWL_WITH_PURE_WATER.id()));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::BLESSED_GOLDEN_BOWL.id()));
                        player.get_cache().remove(&s("remaining_blessed_bowl"));
                    }
                }
            } else if Functions::compare_items_ids(item1, item2, ItemId::BLESSED_GOLDEN_BOWL_WITH_PURE_WATER.id(), ItemId::EMPTY_VIAL.id()) {
                Functions::mes(&arr!([s("You pour some of the water into the empty vial")]));
                Functions::delay().await;
                Functions::mes(&arr!([s("The water seems to loose some of it's effervescence.")]));
                Functions::delay().await;
                player.get_carried_items().remove(&Item::new(ItemId::EMPTY_VIAL.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::VIAL.id()));
                if !player.get_cache().has_key(&s("remaining_blessed_bowl")) {
                    player.get_cache().set(&s("remaining_blessed_bowl"), DataConversions::random(1, 15));
                } else {
                    let remain: i32 = player.get_cache().get_int(&s("remaining_blessed_bowl"));
                    if remain > 1 {
                        player.get_cache().put(&s("remaining_blessed_bowl"), &Object::from(remain - 1));
                    } else {
                        player.message(&s("The pure water in the golden bowl has run out..."));
                        player.get_carried_items().remove(&Item::new(ItemId::BLESSED_GOLDEN_BOWL_WITH_PURE_WATER.id()));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::BLESSED_GOLDEN_BOWL.id()));
                        player.get_cache().remove(&s("remaining_blessed_bowl"));
                    }
                }
            }
        })
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return item.get_catalog_id() == ItemId::HOLY_WATER_VIAL.id();
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if !player.get_carried_items().get_equipment().has_equipped(ItemId::HOLY_WATER_VIAL.id()) {
                player.message(&s("You need to equip this item to throw it."));
            } else {
                let mut ungadulu: Npc = Functions::ifnearvisnpc(player, NpcId::UNGADULU.id(), 4);
                if ungadulu.is_null() || player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) > 3 {
                    player.message(&s("You see no one suitable to throw it at."));
                } else {
                    player.message(&s("You throw the holy watervial at Ungadulu."));
                    player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                    player.play_sound(&s("projectile"));
                    player.get_world().get_server().get_game_event_handler().add(&LegendsQuestHolyWaterCustomProjectileEvent1::new(self, &player.get_world(), player, &ungadulu, 1));
                    let mut player_event: RestartableDelayedEvent = LegendsQuestHolyWater::playerEventMap().get().get(player);
                    if player_event.is_null() {
                        player_event = LegendsQuestHolyWaterRestartableDelayedEvent1::new(self, player, &player.get_world(), player, 1000, &s("Legends Quest User Holy Water")).up();
                        LegendsQuestHolyWater::playerEventMap().get().put(player, &player_event);
                        if !player.get_cache().has_key(&s("holy_water_neiz")) {
                            player.get_cache().store(&s("holy_water_neiz"), Some(true));
                        }
                        player.get_world().get_server().get_game_event_handler().add(&player_event);
                    } else {
                        player_event.reset();
                    }
                    ungadulu = Functions::changenpc(&ungadulu, NpcId::EVIL_UNGADULU.id(), true);
                    Functions::npcsay(player, &ungadulu, &arr!([s("Vile serpent...you will pay for that...")])).await;
                    ungadulu = Functions::changenpc(&ungadulu, NpcId::UNGADULU.id(), true);
                    Functions::npcsay(player, &ungadulu, &arr!([s("What...what happened...why am I all wet?")])).await;
                }
            }
        })
    }
}

class! {
    pub LegendsQuestHolyWaterCustomProjectileEvent1(LegendsQuestHolyWaterCustomProjectileEvent1Fields): CustomProjectileEvent, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.mechanism.LegendsQuestHolyWater$1" [] {
        outer: LegendsQuestHolyWater,
    }
    methods {
        CUSTOM_PROJECTILE_EVENT_DO_SPELL: fn(&Obj) = |this| LegendsQuestHolyWaterCustomProjectileEvent1::of(this).do_spell();
    }
}

impl LegendsQuestHolyWaterCustomProjectileEvent1 {
    pub fn new(outer: &LegendsQuestHolyWater, world: &World, caster: &Mob, opponent: &Mob, type_: i32) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init(world, caster, opponent, type_);
        this
    }
    pub fn init(&self, world: &World, caster: &Mob, opponent: &Mob, type_: i32) {
        CustomProjectileEvent::init(self, world, caster, opponent, type_);
    }
    pub fn do_spell(&self) {
    }
}

class! {
    pub LegendsQuestHolyWaterRestartableDelayedEvent1(LegendsQuestHolyWaterRestartableDelayedEvent1Fields): RestartableDelayedEvent, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.mechanism.LegendsQuestHolyWater$2" [] {
        times_ran: i32,
        outer: LegendsQuestHolyWater,
        c_player: Player,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| LegendsQuestHolyWaterRestartableDelayedEvent1::of(this).run();
        RESTARTABLE_DELAYED_EVENT_RESET: fn(&Obj) = |this| LegendsQuestHolyWaterRestartableDelayedEvent1::of(this).reset();
    }
}

impl LegendsQuestHolyWaterRestartableDelayedEvent1 {
    pub fn new(outer: &LegendsQuestHolyWater, c_player: &Player, world: &World, owner: &Player, delay_ms: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.init(world, owner, delay_ms, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay_ms: i32, descriptor: &Str) {
        RestartableDelayedEvent::init(self, world, owner, delay_ms, descriptor);
        self.f().times_ran.set(0);
    }
    pub fn run(&self) {
        if self.f().times_ran.get() > 300 {
            if self.f().c_player.get().get_cache().has_key(&s("holy_water_neiz")) {
                self.f().c_player.get().get_cache().remove(&s("holy_water_neiz"));
            }
            self.stop();
            LegendsQuestHolyWater::playerEventMap().get().remove(&self.f().c_player.get());
        }
        self.f().times_ran.add(1);
    }
    pub fn reset(&self) {
        self.f().times_ran.set(0);
    }
}
