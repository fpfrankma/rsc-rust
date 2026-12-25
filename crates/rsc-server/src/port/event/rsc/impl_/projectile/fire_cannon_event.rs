// Translated from com.openrsc.server.event.rsc.impl.projectile.FireCannonEvent by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub FireCannonEvent(FireCannonEventFields): GameTickEvent, "com.openrsc.server.event.rsc.impl.projectile.FireCannonEvent" [] {
        player: Player,
        world: World,
        comparator: Comparator<Mob>,
        target_npc: Mob,
        shots: i32,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| FireCannonEvent::of(this).run();
    }
}

impl FireCannonEvent {
    pub const MAX_DISTANCE: i32 = 8;
    pub const MAX_SHOTS: i32 = 20;
    pub fn new(world: &World, player: &Player) -> Self {
        let this = Self::create();
        this.init(world, player);
        this
    }
    pub fn init(&self, world: &World, player: &Player) {
        GameTickEvent::init(self, world, player, 1, &s("Fire Canon Event"), DuplicationStrategy::ONE_PER_MOB);
        self.f().world.set(world.clone());
        self.f().player.set(player.clone());
        self.f().comparator.set({ let it = FireCannonEventMobClockwiseComparator::new(self.f().player.get().get_x(), self.f().player.get().get_y()); Comparator::<Mob>::new(move |a, b| it.compare(a, b)) });
    }
    pub fn run(&self) {
        if ({ self.f().shots.add(1); self.f().shots.get() }) >= FireCannonEvent::MAX_SHOTS {
            self.f().player.get().reset_cannon_event();
            return;
        }
        let carried_items: CarriedItems = self.f().player.get().get_carried_items();
        if !carried_items.has_catalog_id(ItemId::MULTI_CANNON_BALL.id()) {
            self.f().player.get().message(&s("you're out of ammo"));
            self.f().player.get().reset_cannon_event();
            return;
        }
        self.f().player.get().message(&s("searching for targets"));
        let valid_targets: List<Npc> = List::<Npc>::new();
        for npc in self.f().player.get().get_local_npcs().each() {
            if self.is_valid_target(&npc) {
                valid_targets.add(&npc);
            }
        }
        if valid_targets.is_empty() {
            self.f().player.get().message(&s("there are no available creatures to target"));
            self.f().player.get().reset_cannon_event();
            return;
        }
        if carried_items.remove(&Item::new(ItemId::MULTI_CANNON_BALL.id())) == -1 {
            return;
        }
        valid_targets.sort(&self.f().comparator.get().for_others());
        self.f().target_npc.set(valid_targets.get(0).up());
        self.f().player.get().face(&self.f().target_npc.get());
        let max_hit: i32 = self.f().player.get().get_skills().get_max_stat(Skill::RANGED().get().id().unwrap()) / 3 + 2;
        let damage: i32 = DataConversions::random(0, max_hit);
        let pj_event: ProjectileEvent = ProjectileEvent::new_7(&self.f().world.get(), &self.f().player.get(), &self.f().target_npc.get(), damage, 5, false, DuplicationStrategy::ALLOW_MULTIPLE);
        self.f().world.get().get_server().get_game_event_handler().add(&pj_event);
        self.f().player.get().play_sound(&s("shoot"));
    }
    pub fn is_valid_target(&self, npc: &Npc) -> bool {
        let x: i32 = self.f().player.get().get_x();
        let y: i32 = self.f().player.get().get_y();
        return (self.f().target_npc.get().is_null() || !self.f().target_npc.get().get_uuid().same(&npc.get_uuid())) && npc.get_def().is_attackable() && npc.get_skills().get_level(Skill::HITS().get().id().unwrap()) > 0 && npc.get_location().in_bounds(x - FireCannonEvent::MAX_DISTANCE, y - FireCannonEvent::MAX_DISTANCE, x + FireCannonEvent::MAX_DISTANCE, y + FireCannonEvent::MAX_DISTANCE) && PathValidation::check_path(&self.f().player.get().get_world(), &self.f().player.get().get_location(), &npc.get_location());
    }
}

class! {
    pub FireCannonEventMobClockwiseComparator(FireCannonEventMobClockwiseComparatorFields): Obj, "com.openrsc.server.event.rsc.impl.projectile.FireCannonEvent$MobClockwiseComparator" [] {
        center_x: i32,
        center_y: i32,
    }
    methods {
    }
}

impl FireCannonEventMobClockwiseComparator {
    pub fn new(center_x: i32, center_y: i32) -> Self {
        let this = Self::create();
        this.init(center_x, center_y);
        this
    }
    pub fn init(&self, center_x: i32, center_y: i32) {
        self.f().center_x.set(center_x);
        self.f().center_y.set(center_y);
    }
    pub fn compare(&self, a: &Mob, b: &Mob) -> i32 {
        let adx: i32 = a.get_x() - self.f().center_x.get();
        let ady: i32 = a.get_y() - self.f().center_y.get();
        let bdx: i32 = b.get_x() - self.f().center_x.get();
        let bdy: i32 = b.get_y() - self.f().center_y.get();
        if adx < 0 && bdx >= 0 {
            return -1;
        }
        if adx >= 0 && bdx < 0 {
            return 1;
        }
        if adx == 0 && bdx == 0 {
            if ady >= 0 || bdy >= 0 {
                return a.get_y() - b.get_y();
            }
            return b.get_y() - a.get_y();
        }
        let det: i32 = adx * bdy - bdx * ady;
        if det < 0 {
            return -1;
        }
        if det > 0 {
            return 1;
        }
        let d1: i32 = adx * adx + ady * ady;
        let d2: i32 = bdx * bdx + bdy * bdy;
        return d1 - d2;
    }
}
