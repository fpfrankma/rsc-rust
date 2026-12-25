// Translated from com.openrsc.server.event.rsc.impl.projectile.RangeUtils by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub RangeUtils(RangeUtilsFields): Obj, "com.openrsc.server.event.rsc.impl.projectile.RangeUtils" [] {
    }
    methods {
    }
}

impl RangeUtils {
    pub const WEARABLE_ARROWS_ID: i32 = 1000;
    pub const WEARABLE_BOLTS_ID: i32 = 1001;
    #[allow(non_snake_case)]
    pub fn BOWS() -> &'static Field<Set<Option<i32>>> {
        Self::class_init();
        static_field!(Set<Option<i32>> = ImmutableSet::of(&[Some(ItemId::LONGBOW.id()), Some(ItemId::SHORTBOW.id()), Some(ItemId::OAK_LONGBOW.id()), Some(ItemId::OAK_SHORTBOW.id()), Some(ItemId::WILLOW_LONGBOW.id()), Some(ItemId::WILLOW_SHORTBOW.id()), Some(ItemId::MAPLE_LONGBOW.id()), Some(ItemId::MAPLE_SHORTBOW.id()), Some(ItemId::YEW_LONGBOW.id()), Some(ItemId::YEW_SHORTBOW.id()), Some(ItemId::MAGIC_LONGBOW.id()), Some(ItemId::MAGIC_SHORTBOW.id()), Some(ItemId::DRAGON_LONGBOW.id())]))
    }
    #[allow(non_snake_case)]
    pub fn CROSSBOWS() -> &'static Field<Set<Option<i32>>> {
        Self::class_init();
        static_field!(Set<Option<i32>> = ImmutableSet::of(&[Some(ItemId::PHOENIX_CROSSBOW.id()), Some(ItemId::CROSSBOW.id()), Some(ItemId::DRAGON_CROSSBOW.id())]))
    }
    #[allow(non_snake_case)]
    pub fn SHORT_BOWS() -> &'static Field<Set<Option<i32>>> {
        Self::class_init();
        static_field!(Set<Option<i32>> = ImmutableSet::of(&[Some(ItemId::SHORTBOW.id()), Some(ItemId::OAK_SHORTBOW.id()), Some(ItemId::WILLOW_SHORTBOW.id()), Some(ItemId::MAPLE_SHORTBOW.id()), Some(ItemId::YEW_SHORTBOW.id()), Some(ItemId::MAGIC_SHORTBOW.id())]))
    }
    #[allow(non_snake_case)]
    pub fn BASIC_ARROWS() -> &'static Field<Set<Option<i32>>> {
        Self::class_init();
        static_field!(Set<Option<i32>> = ImmutableSet::of(&[Some(ItemId::BRONZE_ARROWS.id()), Some(ItemId::POISON_BRONZE_ARROWS.id()), Some(ItemId::IRON_ARROWS.id()), Some(ItemId::POISON_IRON_ARROWS.id())]))
    }
    #[allow(non_snake_case)]
    pub fn STEEL_ARROWS() -> &'static Field<Set<Option<i32>>> {
        Self::class_init();
        static_field!(Set<Option<i32>> = ImmutableSet::of(&[Some(ItemId::STEEL_ARROWS.id()), Some(ItemId::POISON_STEEL_ARROWS.id())]))
    }
    #[allow(non_snake_case)]
    pub fn MITHRIL_ARROWS() -> &'static Field<Set<Option<i32>>> {
        Self::class_init();
        static_field!(Set<Option<i32>> = ImmutableSet::of(&[Some(ItemId::MITHRIL_ARROWS.id()), Some(ItemId::POISON_MITHRIL_ARROWS.id())]))
    }
    #[allow(non_snake_case)]
    pub fn ADDY_ARROWS() -> &'static Field<Set<Option<i32>>> {
        Self::class_init();
        static_field!(Set<Option<i32>> = ImmutableSet::of(&[Some(ItemId::ADAMANTITE_ARROWS.id()), Some(ItemId::POISON_ADAMANTITE_ARROWS.id())]))
    }
    #[allow(non_snake_case)]
    pub fn ICE_ARROWS() -> &'static Field<Set<Option<i32>>> {
        Self::class_init();
        static_field!(Set<Option<i32>> = ImmutableSet::of(&[Some(ItemId::ICE_ARROWS.id())]))
    }
    #[allow(non_snake_case)]
    pub fn RUNE_ARROWS() -> &'static Field<Set<Option<i32>>> {
        Self::class_init();
        static_field!(Set<Option<i32>> = ImmutableSet::of(&[Some(ItemId::RUNE_ARROWS.id()), Some(ItemId::POISON_RUNE_ARROWS.id())]))
    }
    #[allow(non_snake_case)]
    pub fn DRAGON_ARROWS() -> &'static Field<Set<Option<i32>>> {
        Self::class_init();
        static_field!(Set<Option<i32>> = ImmutableSet::of(&[Some(ItemId::DRAGON_ARROWS.id()), Some(ItemId::POISON_DRAGON_ARROWS.id())]))
    }
    #[allow(non_snake_case)]
    pub fn BASIC_BOLTS() -> &'static Field<Set<Option<i32>>> {
        Self::class_init();
        static_field!(Set<Option<i32>> = ImmutableSet::of(&[Some(ItemId::CROSSBOW_BOLTS.id()), Some(ItemId::POISON_CROSSBOW_BOLTS.id()), Some(ItemId::OYSTER_PEARL_BOLTS.id())]))
    }
    #[allow(non_snake_case)]
    pub fn DRAGON_BOLTS() -> &'static Field<Set<Option<i32>>> {
        Self::class_init();
        static_field!(Set<Option<i32>> = ImmutableSet::of(&[Some(ItemId::DRAGON_BOLTS.id()), Some(ItemId::POISON_DRAGON_BOLTS.id())]))
    }
    #[allow(non_snake_case)]
    pub fn ALLOWED_PROJECTILES() -> &'static Field<Map<Option<i32>, Set<Option<i32>>>> {
        Self::class_init();
        static_field!(Map<Option<i32>, Set<Option<i32>>> = null())
    }
    #[allow(non_snake_case)]
    pub fn THROWING_DARTS() -> &'static Field<Set<Option<i32>>> {
        Self::class_init();
        static_field!(Set<Option<i32>> = ImmutableSet::of(&[Some(ItemId::BRONZE_THROWING_DART.id()), Some(ItemId::IRON_THROWING_DART.id()), Some(ItemId::STEEL_THROWING_DART.id()), Some(ItemId::MITHRIL_THROWING_DART.id()), Some(ItemId::ADAMANTITE_THROWING_DART.id()), Some(ItemId::RUNE_THROWING_DART.id()), Some(ItemId::POISONED_BRONZE_THROWING_DART.id()), Some(ItemId::POISONED_IRON_THROWING_DART.id()), Some(ItemId::POISONED_STEEL_THROWING_DART.id()), Some(ItemId::POISONED_MITHRIL_THROWING_DART.id()), Some(ItemId::POISONED_ADAMANTITE_THROWING_DART.id()), Some(ItemId::POISONED_RUNE_THROWING_DART.id())]))
    }
    #[allow(non_snake_case)]
    pub fn POISONED_ITEMS() -> &'static Field<Set<Option<i32>>> {
        Self::class_init();
        static_field!(Set<Option<i32>> = ImmutableSet::of(&[Some(ItemId::POISONED_BRONZE_THROWING_DART.id()), Some(ItemId::POISONED_BRONZE_SPEAR.id()), Some(ItemId::POISONED_BRONZE_DAGGER.id()), Some(ItemId::POISONED_BRONZE_THROWING_KNIFE.id()), Some(ItemId::POISONED_IRON_THROWING_DART.id()), Some(ItemId::POISONED_IRON_SPEAR.id()), Some(ItemId::POISONED_IRON_DAGGER.id()), Some(ItemId::POISONED_IRON_THROWING_KNIFE.id()), Some(ItemId::POISONED_STEEL_THROWING_DART.id()), Some(ItemId::POISONED_STEEL_SPEAR.id()), Some(ItemId::POISONED_STEEL_DAGGER.id()), Some(ItemId::POISONED_STEEL_THROWING_KNIFE.id()), Some(ItemId::POISONED_MITHRIL_THROWING_DART.id()), Some(ItemId::POISONED_MITHRIL_SPEAR.id()), Some(ItemId::POISONED_MITHRIL_DAGGER.id()), Some(ItemId::POISONED_MITHRIL_THROWING_KNIFE.id()), Some(ItemId::POISONED_ADAMANTITE_THROWING_DART.id()), Some(ItemId::POISONED_ADAMANTITE_SPEAR.id()), Some(ItemId::POISONED_ADAMANTITE_DAGGER.id()), Some(ItemId::POISONED_ADAMANTITE_THROWING_KNIFE.id()), Some(ItemId::POISONED_RUNE_THROWING_DART.id()), Some(ItemId::POISONED_RUNE_SPEAR.id()), Some(ItemId::POISONED_RUNE_DAGGER.id()), Some(ItemId::POISONED_RUNE_THROWING_KNIFE.id()), Some(ItemId::POISON_DRAGON_ARROWS.id()), Some(ItemId::POISON_DRAGON_BOLTS.id()), Some(ItemId::POISONED_DRAGON_DAGGER.id())]))
    }
    fn class_init() {
        once! {
            let allowed_projectiles_map: Map<Option<i32>, Set<Option<i32>>> = Map::<Option<i32>, Set<Option<i32>>>::new();
            allowed_projectiles_map.put(&Some(ItemId::SHORTBOW.id()), &RangeUtils::BASIC_ARROWS().get());
            allowed_projectiles_map.put(&Some(ItemId::LONGBOW.id()), &RangeUtils::BASIC_ARROWS().get());
            allowed_projectiles_map.put(&Some(ItemId::OAK_SHORTBOW.id()), &RangeUtils::combine(&arr!([RangeUtils::BASIC_ARROWS().get(), RangeUtils::STEEL_ARROWS().get()])));
            allowed_projectiles_map.put(&Some(ItemId::OAK_LONGBOW.id()), &RangeUtils::combine(&arr!([RangeUtils::BASIC_ARROWS().get(), RangeUtils::STEEL_ARROWS().get()])));
            allowed_projectiles_map.put(&Some(ItemId::WILLOW_SHORTBOW.id()), &RangeUtils::combine(&arr!([RangeUtils::BASIC_ARROWS().get(), RangeUtils::STEEL_ARROWS().get(), RangeUtils::MITHRIL_ARROWS().get()])));
            allowed_projectiles_map.put(&Some(ItemId::WILLOW_LONGBOW.id()), &RangeUtils::combine(&arr!([RangeUtils::BASIC_ARROWS().get(), RangeUtils::STEEL_ARROWS().get(), RangeUtils::MITHRIL_ARROWS().get()])));
            allowed_projectiles_map.put(&Some(ItemId::MAPLE_SHORTBOW.id()), &RangeUtils::combine(&arr!([RangeUtils::BASIC_ARROWS().get(), RangeUtils::STEEL_ARROWS().get(), RangeUtils::MITHRIL_ARROWS().get(), RangeUtils::ADDY_ARROWS().get()])));
            allowed_projectiles_map.put(&Some(ItemId::MAPLE_LONGBOW.id()), &RangeUtils::combine(&arr!([RangeUtils::BASIC_ARROWS().get(), RangeUtils::STEEL_ARROWS().get(), RangeUtils::MITHRIL_ARROWS().get(), RangeUtils::ADDY_ARROWS().get()])));
            allowed_projectiles_map.put(&Some(ItemId::YEW_SHORTBOW.id()), &RangeUtils::combine(&arr!([RangeUtils::BASIC_ARROWS().get(), RangeUtils::STEEL_ARROWS().get(), RangeUtils::MITHRIL_ARROWS().get(), RangeUtils::ADDY_ARROWS().get(), RangeUtils::ICE_ARROWS().get()])));
            allowed_projectiles_map.put(&Some(ItemId::YEW_LONGBOW.id()), &RangeUtils::combine(&arr!([RangeUtils::BASIC_ARROWS().get(), RangeUtils::STEEL_ARROWS().get(), RangeUtils::MITHRIL_ARROWS().get(), RangeUtils::ADDY_ARROWS().get(), RangeUtils::RUNE_ARROWS().get(), RangeUtils::ICE_ARROWS().get()])));
            allowed_projectiles_map.put(&Some(ItemId::MAGIC_SHORTBOW.id()), &RangeUtils::combine(&arr!([RangeUtils::BASIC_ARROWS().get(), RangeUtils::STEEL_ARROWS().get(), RangeUtils::MITHRIL_ARROWS().get(), RangeUtils::ADDY_ARROWS().get(), RangeUtils::RUNE_ARROWS().get(), RangeUtils::ICE_ARROWS().get()])));
            allowed_projectiles_map.put(&Some(ItemId::MAGIC_LONGBOW.id()), &RangeUtils::combine(&arr!([RangeUtils::BASIC_ARROWS().get(), RangeUtils::STEEL_ARROWS().get(), RangeUtils::MITHRIL_ARROWS().get(), RangeUtils::ADDY_ARROWS().get(), RangeUtils::RUNE_ARROWS().get(), RangeUtils::ICE_ARROWS().get()])));
            allowed_projectiles_map.put(&Some(ItemId::DRAGON_LONGBOW.id()), &RangeUtils::combine(&arr!([RangeUtils::BASIC_ARROWS().get(), RangeUtils::STEEL_ARROWS().get(), RangeUtils::MITHRIL_ARROWS().get(), RangeUtils::ADDY_ARROWS().get(), RangeUtils::RUNE_ARROWS().get(), RangeUtils::DRAGON_ARROWS().get(), RangeUtils::ICE_ARROWS().get()])));
            allowed_projectiles_map.put(&Some(ItemId::CROSSBOW.id()), &RangeUtils::BASIC_BOLTS().get());
            allowed_projectiles_map.put(&Some(ItemId::PHOENIX_CROSSBOW.id()), &RangeUtils::BASIC_BOLTS().get());
            allowed_projectiles_map.put(&Some(ItemId::DRAGON_CROSSBOW.id()), &RangeUtils::combine(&arr!([RangeUtils::BASIC_BOLTS().get(), RangeUtils::DRAGON_BOLTS().get()])));
            RangeUtils::ALLOWED_PROJECTILES().set(ImmutableMap::copy_of(&allowed_projectiles_map));
        }
    }
    pub fn combine<T: Java>(sets: &Array<Set<T>>) -> Set<T> {
        return Stream::of(sets).flat_map(|x| x.stream()).collect(&Collectors::to_set());
    }
    pub fn poison_target(aggressor: &Mob, target: &Mob, poison_damage: i32) {
        target.set_poison_damage(poison_damage);
        target.start_poison_event();
    }
    pub fn apply_dragon_fire_breath(player: &Player, target: &Mob, delivered_first_projectile: bool) {
        if target.is_npc() {
            let npc: Npc = target.cast::<Npc>();
            if !delivered_first_projectile && (npc.get_id() == NpcId::DRAGON.id() || npc.get_id() == NpcId::KING_BLACK_DRAGON.id()) {
                player.player_server_message(MessageType::QUEST, &s("The dragon breathes fire at you"));
                let mut percentage: i32 = 20;
                let mut fire_damage: i32 = 0;
                if player.get_carried_items().get_equipment().has_equipped(ItemId::ANTI_DRAGON_BREATH_SHIELD.id()) {
                    if npc.get_id() == NpcId::DRAGON.id() {
                        percentage = 10;
                    } else if npc.get_id() == NpcId::KING_BLACK_DRAGON.id() {
                        percentage = 4;
                    } else {
                        percentage = 0;
                    }
                    player.player_server_message(MessageType::QUEST, &s("Your shield prevents some of the damage from the flames"));
                }
                fire_damage = f64::floor(((Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) * percentage) as f64) / 100.0) as i32;
                player.damage(fire_damage);
                if npc.get_id() == NpcId::KING_BLACK_DRAGON.id() {
                    let new_level: i32 = Functions::get_current_level(player, Skill::RANGED().get().id().unwrap()) - Formulae::get_levels_to_reduce_attack_kbd(player);
                    player.get_skills().set_level(Skill::RANGED().get().id().unwrap(), new_level);
                }
            }
        }
    }
    pub fn handle_arrow_loss_and_drop(world: &World, player: &Player, target: &Mob, damage: i32, arrow_id: i32) {
        if Formulae::lose_arrow(damage) {
            let arrows: GroundItem = RangeUtils::get_arrows(arrow_id, target, player);
            if !DropTable::handle_ring_of_avarice(player, &Item::new_int_int(arrow_id, 1)) {
                if arrows.is_null() {
                    world.register_item(&GroundItem::new_6(&player.get_world(), arrow_id, target.get_x(), target.get_y(), 1, player));
                } else {
                    arrows.set_amount(arrows.get_amount() + 1);
                }
            }
        }
    }
    pub fn get_arrows(id: i32, target: &Mob, player: &Player) -> GroundItem {
        return target.get_view_area().get_visible_ground_item(id, &target.get_location(), player);
    }
    pub fn apply_poison(player: &Player, target: &Mob, arrow_id: i32) {
        let is_weapon_poisoned: bool = RangeUtils::POISONED_ITEMS().get().contains(&Some(arrow_id));
        if is_weapon_poisoned && target.is_player() {
            if DataConversions::random(1, 8) == 1 {
                RangeUtils::poison_target(player, target, 20);
            }
        }
    }
    pub fn can_fire(weapon_id: i32, arrow_id: i32) -> bool {
        return RangeUtils::ALLOWED_PROJECTILES().get().contains_key(&Some(weapon_id)) && RangeUtils::ALLOWED_PROJECTILES().get().get(&Some(weapon_id)).contains(&Some(arrow_id));
    }
    pub fn do_ranged_damage(attacker: &Mob, bow_id: i32, arrow_id: i32, defender: &Mob, skill_cape: bool) -> i32 {
        return CombatFormula::do_ranged_damage(attacker, bow_id, arrow_id, defender, skill_cape);
        unreachable!()
    }
    pub fn is_crossbow(weapon_id: i32) -> bool {
        return RangeUtils::CROSSBOWS().get().contains(&Some(weapon_id));
    }
    pub fn is_short_bow(weapon_id: i32) -> bool {
        return RangeUtils::SHORT_BOWS().get().contains(&Some(weapon_id));
    }
    pub fn is_bow(weapon_id: i32) -> bool {
        return RangeUtils::BOWS().get().contains(&Some(weapon_id));
    }
}
