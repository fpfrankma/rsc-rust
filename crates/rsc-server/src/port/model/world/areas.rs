// Translated from com.openrsc.server.model.world.Areas by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Areas(AreasFields): Obj, "com.openrsc.server.model.world.Areas" [] {
    }
    methods {
    }
}

impl Areas {
    #[allow(non_snake_case)]
    pub fn areas() -> &'static Field<Map<Str, Area>> {
        Self::class_init();
        static_field!(Map<Str, Area> = Map::<Str, Area>::new())
    }
    fn class_init() {
        once! {
            Areas::add_area(&Area::new_5(796, 799, 3467, 3471, &s("ibans_room")));
        }
    }
    pub fn get_area(name: &Str) -> Area {
        return Areas::areas().get().get(&name.to_lower_case());
    }
    pub fn add_area(area: &Area) {
        if area.get_name().is_null() {
            throw(Throwable::new("IllegalStateException", &s("Area must have a name before adding it to the hashmap").obj().text()));
        }
        Areas::areas().get().put(&area.get_name().to_lower_case(), area);
    }
}
