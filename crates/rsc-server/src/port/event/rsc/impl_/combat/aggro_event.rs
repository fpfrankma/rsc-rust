// Translated from com.openrsc.server.event.rsc.impl.combat.AggroEvent by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub AggroEvent(AggroEventFields): GameTickEvent, "com.openrsc.server.event.rsc.impl.combat.AggroEvent" [] {
        npc: Npc,
        mob: Mob,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| AggroEvent::of(this).run();
    }
}

impl AggroEvent {
    pub fn new(world: &World, npc: &Npc, mob: &Mob) -> Self {
        let this = Self::create();
        this.init(world, npc, mob);
        this
    }
    pub fn init(&self, world: &World, npc: &Npc, mob: &Mob) {
        GameTickEvent::init(self, world, &null(), 0, &s("Aggro Event"), DuplicationStrategy::ALLOW_MULTIPLE);
        self.f().npc.set(npc.clone());
        self.f().mob.set(mob.clone());
        mob.get_world().get_server().get_combat_script_loader().check_and_execute_combat_aggro_script(npc, mob);
        npc.set_executed_aggro_script(true);
    }
    pub fn run(&self) {
    }
}
