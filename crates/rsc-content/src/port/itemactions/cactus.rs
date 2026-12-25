// Translated from com.openrsc.server.plugins.authentic.itemactions.Cactus by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Cactus(CactusFields): Obj, "com.openrsc.server.plugins.authentic.itemactions.Cactus" [UseLocTrigger] {
    }
    methods {
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| Cactus::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, object, item| Cactus::of(this).on_use_loc(player, object, item);
    }
}

impl Cactus {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == 35 && item.get_catalog_id() == ItemId::KNIFE.id();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, object: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() != ItemId::KNIFE.id() {
                player.message(&s("Nothing interesting happens"));
                return;
            }
            player.message(&s("You use your woodcutting skill to extract some water from the cactus."));
            let skins: Array<i32> = arr!([ItemId::WATER_SKIN_MOSTLY_FULL.id(), ItemId::WATER_SKIN_MOSTLY_EMPTY.id(), ItemId::WATER_SKIN_MOUTHFUL_LEFT.id(), ItemId::EMPTY_WATER_SKIN.id()]);
            Functions::thinkbubble(item);
            Functions::delay_1(2).await;
            for s_ in skins.each() {
                let to_remove: Item = Item::new_int_int(s_, 1);
                if player.get_carried_items().remove(&to_remove) > -1 {
                    let fail: bool = Formulae::cut_cacti();
                    if fail {
                        player.message(&s("You make a mistake and fail to fill your waterskin."));
                        player.inc_exp(Skill::WOODCUTTING().get().id().unwrap(), 4, true);
                        player.get_carried_items().get_inventory().add(&Item::new_int_int(s_, 1));
                        return;
                    }
                    player.message(&s("You collect some precious water in your waterskin."));
                    let mut new_skin: i32 = ItemId::EMPTY_WATER_SKIN.id();
                    if s_ == ItemId::WATER_SKIN_MOSTLY_FULL.id() {
                        new_skin = ItemId::FULL_WATER_SKIN.id();
                    } else {
                        new_skin = s_ - 1;
                    }
                    player.get_carried_items().get_inventory().add(&Item::new_int_int(new_skin, 1));
                    let loc: Point = object.get_location();
                    let cacti: GameObject = GameObject::new_5(&player.get_world(), &loc, 1028, 0, 0);
                    player.get_world().register_game_object(&cacti);
                    player.get_world().unregister_game_object(object);
                    player.inc_exp(Skill::WOODCUTTING().get().id().unwrap(), 100, true);
                    player.get_world().get_server().get_game_event_handler().add(&CactusSingleEvent1::new(self, &cacti, player, &loc, &player.get_world(), &null(), 640 * 50, &s("Cactus Respawn")));
                } else {
                    continue;
                }
                return;
            }
            player.message(&s("You need to have a non-full waterskin to contain the fluid."));
        })
    }
}

class! {
    pub CactusSingleEvent1(CactusSingleEvent1Fields): SingleEvent, "com.openrsc.server.plugins.authentic.itemactions.Cactus$1" [] {
        outer: Cactus,
        c_cacti: GameObject,
        c_player: Player,
        c_loc: Point,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| CactusSingleEvent1::of(this).action();
    }
}

impl CactusSingleEvent1 {
    pub fn new(outer: &Cactus, c_cacti: &GameObject, c_player: &Player, c_loc: &Point, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_cacti.set(c_cacti.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_loc.set(c_loc.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        if !self.f().c_cacti.get().is_null() {
            self.f().c_player.get().get_world().register_game_object(&GameObject::new_5(&self.f().c_player.get().get_world(), &self.f().c_loc.get(), 35, 0, 0));
            self.f().c_player.get().get_world().unregister_game_object(&self.f().c_cacti.get());
        }
    }
}
