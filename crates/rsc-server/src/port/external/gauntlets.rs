// Translated from com.openrsc.server.external.Gauntlets by tools/translate. Do not edit.

use crate::prelude::*;

java_enum! {
    pub Gauntlets(GauntletsFields) "com.openrsc.server.external.Gauntlets" [] {
        id: i32,
        catalog_id: i32,
    }
    constants {
        STEEL = 0 => |it| it.init(0, ItemId::STEEL_GAUNTLETS.id());
        GOLDSMITHING = 1 => |it| it.init(1, ItemId::GAUNTLETS_OF_GOLDSMITHING.id());
        COOKING = 2 => |it| it.init(2, ItemId::GAUNTLETS_OF_COOKING.id());
        CHAOS = 3 => |it| it.init(3, ItemId::GAUNTLETS_OF_CHAOS.id());
    }
}

impl Gauntlets {
    #[allow(non_snake_case)]
    pub fn byId() -> &'static Field<Map<Option<i32>, Gauntlets>> {
        Self::class_init();
        static_field!(Map<Option<i32>, Gauntlets> = Map::<Option<i32>, Gauntlets>::new())
    }
    fn class_init() {
        once! {
            for enchantment in Gauntlets::values().each() {
                if !Gauntlets::byId().get().put(&Some(enchantment.id()), &enchantment).is_null() {
                    throw(Throwable::new("IllegalArgumentException", &cat!("duplicate id: ", enchantment.id()).obj().text()));
                }
            }
        }
    }
    pub fn init(&self, id: i32, catalog_id: i32) {
        self.f().id.set(id);
        self.f().catalog_id.set(catalog_id);
    }
    pub fn get_by_id(id: Option<i32>) -> Gauntlets {
        return Gauntlets::byId().get().get_or_default(&id, &Gauntlets::STEEL);
    }
    pub fn id(&self) -> i32 {
        return self.f().id.get();
    }
    pub fn catalog_id(&self) -> i32 {
        return self.f().catalog_id.get();
    }
}
