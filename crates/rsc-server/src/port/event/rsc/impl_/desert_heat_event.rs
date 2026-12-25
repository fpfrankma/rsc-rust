// Translated from com.openrsc.server.event.rsc.impl.DesertHeatEvent by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DesertHeatEvent(DesertHeatEventFields): GameTickEvent, "com.openrsc.server.event.rsc.impl.DesertHeatEvent" [] {
        mob: Mob,
        desert_heat_messaged: bool,
        desert_heat_counter: i32,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| DesertHeatEvent::of(this).run();
    }
}

impl DesertHeatEvent {
    pub fn new(world: &World, owner: &Mob) -> Self {
        let this = Self::create();
        this.init(world, owner);
        this
    }
    pub fn init(&self, world: &World, owner: &Mob) {
        GameTickEvent::init(self, world, owner, 0, &s("Desert Heat"), DuplicationStrategy::ONE_PER_MOB);
        self.f().desert_heat_messaged.set(false);
        self.f().desert_heat_counter.set(i32::MIN);
        self.f().mob.set(owner.clone());
        let player: Player = self.f().mob.get().cast::<Player>();
        if player.get_cache().has_key(&s("desert_heat_counter")) {
            self.f().desert_heat_counter.set(player.get_cache().get_long(&s("desert_heat_counter")) as i32);
            player.get_cache().remove(&s("desert_heat_counter"));
        }
    }
    pub fn run(&self) {
        self.do_desert_heat();
    }
    pub fn do_desert_heat(&self) {
        if self.in_desert() {
            if self.f().desert_heat_counter.get() == i32::MIN {
                self.f().desert_heat_counter.set(self.calculate_heat_delay());
                self.do_evaporate();
            }
            self.f().desert_heat_counter.sub(1);
            if self.f().desert_heat_counter.get() <= 0 {
                self.do_heat_stroke();
                self.f().desert_heat_counter.set(self.calculate_heat_delay());
            }
        } else if self.f().desert_heat_counter.get() != i32::MIN {
            self.f().desert_heat_counter.set(i32::MIN);
            self.f().desert_heat_messaged.set(false);
        }
    }
    pub fn in_desert(&self) -> bool {
        let player: Player = self.f().mob.get().cast::<Player>();
        let loc: Point = player.get_location();
        let x: i32 = loc.get_x();
        let y: i32 = loc.get_y();
        if loc.in_bounds(48, 721, 189, 815) {
            if loc.in_bounds(59, 721, 67, 732) {
                return false;
            } else if y <= 722 && x <= 82 {
                return false;
            } else if loc.in_bounds(80, 799, 91, 812) {
                return false;
            } else if x >= 160 && y >= 784 {
                return false;
            }
            return true;
        }
        return false;
    }
    pub fn calculate_heat_delay(&self) -> i32 {
        let player: Player = self.f().mob.get().cast::<Player>();
        let mut tick_delay: i32 = 140;
        let mut item: Item = player.get_equipped_chest();
        if !item.is_null() {
            if item.get_catalog_id() == ItemId::DESERT_SHIRT.id() {
                tick_delay += 20;
            } else if item.get_def(&self.get_world()).get_armour_bonus() > 0 {
                tick_delay -= 40;
            }
        }
        item = player.get_equipped_legs();
        if !item.is_null() {
            if item.get_catalog_id() == ItemId::DESERT_ROBE.id() {
                tick_delay += 20;
            } else if item.get_def(&self.get_world()).get_armour_bonus() > 0 {
                tick_delay -= 30;
            }
        }
        item = player.get_equipped_boots();
        if !item.is_null() {
            if item.get_catalog_id() == ItemId::DESERT_BOOTS.id() {
                tick_delay += 10;
            } else if item.get_def(&self.get_world()).get_armour_bonus() > 0 {
                tick_delay -= 10;
            }
        }
        item = player.get_equipped_gloves();
        if !item.is_null() {
            if item.get_def(&self.get_world()).get_armour_bonus() > 0 {
                tick_delay -= 10;
            }
        }
        item = player.get_equipped_helmet();
        if !item.is_null() {
            if item.get_def(&self.get_world()).get_armour_bonus() > 0 {
                tick_delay -= 10;
            }
        }
        return tick_delay;
    }
    pub fn do_heat_stroke(&self) {
        let player: Player = self.f().mob.get().cast::<Player>();
        let ci: CarriedItems = player.get_carried_items();
        if ci.remove(&Item::new_int_int(ItemId::WATER_SKIN_MOUTHFUL_LEFT.id(), 1)) >= 0 {
            ci.get_inventory().add(&Item::new_int_int(ItemId::EMPTY_WATER_SKIN.id(), 1));
        } else if ci.remove(&Item::new_int_int(ItemId::WATER_SKIN_MOSTLY_EMPTY.id(), 1)) >= 0 {
            ci.get_inventory().add(&Item::new_int_int(ItemId::WATER_SKIN_MOUTHFUL_LEFT.id(), 1));
        } else if ci.remove(&Item::new_int_int(ItemId::WATER_SKIN_MOSTLY_FULL.id(), 1)) >= 0 {
            ci.get_inventory().add(&Item::new_int_int(ItemId::WATER_SKIN_MOSTLY_EMPTY.id(), 1));
        } else if ci.remove(&Item::new_int_int(ItemId::FULL_WATER_SKIN.id(), 1)) >= 0 {
            ci.get_inventory().add(&Item::new_int_int(ItemId::WATER_SKIN_MOSTLY_FULL.id(), 1));
        } else {
            if !self.f().desert_heat_messaged.get() {
                player.message(&s("You start dying of thirst while you're in the desert."));
                self.f().desert_heat_messaged.set(true);
            }
            let damage: i32 = DataConversions::get_random().below(10);
            player.damage(damage + 1);
            return;
        }
        self.f().desert_heat_messaged.set(false);
    }
    pub fn do_evaporate(&self) {
        let player: Player = self.f().mob.get().cast::<Player>();
        let ci: CarriedItems = player.get_carried_items();
        let mut jug_count: i32 = 0;
        let mut bowl_count: i32 = 0;
        let mut bucket_count: i32 = 0;
        while ci.remove_item_boolean(&Item::new_int_int(ItemId::JUG_OF_WATER.id(), 1), false) >= 0 {
            jug_count += 1;
            ci.get_inventory().add_2(&Item::new_int_int(ItemId::JUG.id(), 1), false);
        }
        while ci.remove_item_boolean(&Item::new_int_int(ItemId::BOWL_OF_WATER.id(), 1), false) >= 0 {
            bowl_count += 1;
            ci.get_inventory().add_2(&Item::new_int_int(ItemId::BOWL.id(), 1), false);
        }
        while ci.remove_item_boolean(&Item::new_int_int(ItemId::BUCKET_OF_WATER.id(), 1), false) >= 0 {
            bucket_count += 1;
            ci.get_inventory().add_2(&Item::new_int_int(ItemId::BUCKET.id(), 1), false);
        }
        if jug_count > 1 {
            player.message(&s("The water in your jugs evaporates in the desert heat."));
        } else if jug_count > 0 {
            player.message(&s("The water in your jug evaporates in the desert heat."));
        }
        if bowl_count > 1 {
            player.message(&s("The water in your bowls evaporates in the desert heat."));
        } else if bowl_count > 0 {
            player.message(&s("The water in your bowl evaporates in the desert heat."));
        }
        if bucket_count > 1 {
            player.message(&s("The water in your buckets evaporates in the desert heat."));
        } else if bucket_count > 0 {
            player.message(&s("The water in your bucket evaporates in the desert heat."));
        }
        if jug_count > 0 || bowl_count > 0 || bucket_count > 0 {
            ActionSender::send_inventory(&player);
        }
    }
}
