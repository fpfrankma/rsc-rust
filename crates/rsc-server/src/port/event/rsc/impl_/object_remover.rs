// Translated from com.openrsc.server.event.rsc.impl.ObjectRemover by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ObjectRemover(ObjectRemoverFields): GameTickEvent, "com.openrsc.server.event.rsc.impl.ObjectRemover" [] {
        object: GameObject,
    }
    methods {
        EQUALS: fn(&Obj, &Object) -> bool = |this, o| ObjectRemover::of(this).equals(o);
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| ObjectRemover::of(this).run();
    }
}

impl ObjectRemover {
    pub fn new(world: &World, object: &GameObject, ticks: i32) -> Self {
        let this = Self::create();
        this.init(world, object, ticks);
        this
    }
    pub fn init(&self, world: &World, object: &GameObject, ticks: i32) {
        GameTickEvent::init(self, world, &null(), ticks as i64, &s("Object Remover"), DuplicationStrategy::ALLOW_MULTIPLE);
        self.f().object.set(object.clone());
    }
    pub fn equals(&self, o: &Object) -> bool {
        if o.is::<ObjectRemover>() {
            return o.cast::<ObjectRemover>().get_object().obj().equals(&self.get_object().obj());
        }
        return false;
    }
    pub fn get_object(&self) -> GameObject {
        return self.f().object.get();
    }
    pub fn run(&self) {
        self.get_world().unregister_game_object(&self.f().object.get());
        self.stop();
    }
}
