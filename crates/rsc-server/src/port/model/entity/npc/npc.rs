// Translated from com.openrsc.server.model.entity.npc.Npc by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Npc(NpcFields): Mob, "com.openrsc.server.model.entity.npc.Npc" [] {
        should_respawn: bool,
        is_respawning: bool,
        executed_aggro_script: bool,
        npc_behavior: NpcBehavior,
        death_listeners: List<NpcLootEvent>,
        def: NPCDef,
        loc: NPCLoc,
        combat_damagers: Map<Uuid, Pair<Option<i32>, Option<i64>>>,
        mage_damagers: Map<Uuid, Pair<Option<i32>, Option<i64>>>,
        range_damagers: Map<Uuid, Pair<Option<i32>, Option<i64>>>,
        multi_timeout: i64,
        player_wants_npc: bool,
        interacting_player: Player,
    }
    methods {
        MOB_GET_COMBAT_STYLE: fn(&Obj) -> i32 = |this| Npc::of(this).get_combat_style();
        MOB_GET_ARMOUR_POINTS: fn(&Obj) -> i32 = |this| Npc::of(this).get_armour_points();
        MOB_GET_WEAPON_AIM_POINTS: fn(&Obj) -> i32 = |this| Npc::of(this).get_weapon_aim_points();
        MOB_GET_WEAPON_POWER_POINTS: fn(&Obj) -> i32 = |this| Npc::of(this).get_weapon_power_points();
        MOB_STATE_IS_INVISIBLE: fn(&Obj) -> bool = |this| Npc::of(this).state_is_invisible();
        MOB_STATE_IS_INVULNERABLE: fn(&Obj) -> bool = |this| Npc::of(this).state_is_invulnerable();
        MOB_KILLED_BY: fn(&Obj, &Mob) = |this, mob| Npc::of(this).killed_by(mob);
        ENTITY_REMOVE: fn(&Obj) = |this| Npc::of(this).remove();
        ENTITY_IS_INVISIBLE_TO: fn(&Obj, &Entity) -> bool = |this, observer| Npc::of(this).is_invisible_to(observer);
        TO_STRING: fn(&Obj) -> Str = |this| Npc::of(this).to_string();
        MOB_UPDATE_POSITION: fn(&Obj) = |this| Npc::of(this).update_position();
    }
}

impl Npc {
    #[allow(non_snake_case)]
    pub fn removeHandledInPlugin() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([NpcId::RAT_TUTORIAL.id(), NpcId::DELRITH.id(), NpcId::COUNT_DRAYNOR.id(), NpcId::CHRONOZON.id(), NpcId::SIR_MORDRED.id(), NpcId::LUCIEN_EDGE.id(), NpcId::BLACK_KNIGHT_TITAN.id(), NpcId::PETER_SKIPPIN.id(), NpcId::SPOOKIE.id(), NpcId::SCARIE.id()]))
    }
    pub fn new_4(world: &World, id: i32, x: i32, y: i32) -> Self {
        let this = Self::create();
        this.init_4(world, id, x, y);
        this
    }
    pub fn init_4(&self, world: &World, id: i32, x: i32, y: i32) {
        self.init(world, &NPCLoc::new_7(id, x, y, x - 5, x + 5, y - 5, y + 5));
    }
    pub fn new_5(world: &World, id: i32, x: i32, y: i32, radius: i32) -> Self {
        let this = Self::create();
        this.init_5(world, id, x, y, radius);
        this
    }
    pub fn init_5(&self, world: &World, id: i32, x: i32, y: i32, radius: i32) {
        self.init(world, &NPCLoc::new_7(id, x, y, x - radius, x + radius, y - radius, y + radius));
    }
    pub fn new_8(world: &World, id: i32, start_x: i32, start_y: i32, min_x: i32, max_x: i32, min_y: i32, max_y: i32) -> Self {
        let this = Self::create();
        this.init_8(world, id, start_x, start_y, min_x, max_x, min_y, max_y);
        this
    }
    pub fn init_8(&self, world: &World, id: i32, start_x: i32, start_y: i32, min_x: i32, max_x: i32, min_y: i32, max_y: i32) {
        self.init(world, &NPCLoc::new_7(id, start_x, start_y, min_x, max_x, min_y, max_y));
    }
    pub fn new(world: &World, loc: &NPCLoc) -> Self {
        let this = Self::create();
        this.init(world, loc);
        this
    }
    pub fn init(&self, world: &World, loc: &NPCLoc) {
        Mob::init(self, world, EntityEntityType::NPC);
        self.f().should_respawn.set(true);
        self.f().is_respawning.set(false);
        self.f().executed_aggro_script.set(false);
        self.f().death_listeners.set(List::<NpcLootEvent>::new());
        self.f().combat_damagers.set(Map::<Uuid, Pair<Option<i32>, Option<i64>>>::new());
        self.f().mage_damagers.set(Map::<Uuid, Pair<Option<i32>, Option<i64>>>::new());
        self.f().range_damagers.set(Map::<Uuid, Pair<Option<i32>, Option<i64>>>::new());
        self.f().multi_timeout.set(-1);
        self.f().player_wants_npc.set(false);
        self.f().interacting_player.set(null());
        for i in Constants::UNDEAD_NPCS().get().each() {
            if loc.get_id() == i {
                self.set_attribute(&s("isUndead"), &Object::from(true));
            }
        }
        for i in Constants::ARMOR_NPCS().get().each() {
            if loc.get_id() == i {
                self.set_attribute(&s("hasArmor"), &Object::from(true));
            }
        }
        self.f().def.set(self.get_world().get_server().get_entity_handler().get_npc_def(loc.get_id()));
        if self.f().def.get().is_null() {
            throw(Throwable::new("NullPointerException", &cat!("NPC definition is invalid for NPC ID: ", loc.get_id(), ", coordinates: (", loc.start_x(), ", ", loc.start_y(), ")").obj().text()));
        }
        self.f().loc.set(loc.clone());
        self.set_npc_behavior(&NpcBehavior::new(self));
        Entity::set_id(self, loc.get_id());
        Mob::mob_set_location_2(self, &Point::location(loc.start_x(), loc.start_y()), true);
        self.get_skills().set_level_to(Skill::ATTACK().get().id().unwrap(), self.f().def.get().get_att());
        self.get_skills().set_level_to(Skill::DEFENSE().get().id().unwrap(), self.f().def.get().get_def());
        self.get_skills().set_level_to(Skill::RANGED().get().id().unwrap(), self.f().def.get().get_ranged());
        self.get_skills().set_level_to(Skill::STRENGTH().get().id().unwrap(), self.f().def.get().get_str());
        self.get_skills().set_level_to(Skill::HITS().get().id().unwrap(), self.f().def.get().get_hits());
        self.get_world().get_server().get_game_event_handler().add(&self.get_stat_restoration_event());
    }
    pub fn add_combat_damage(&self, mob: &Player, damage: i32) {
        if self.f().combat_damagers.get().contains_key(&mob.get_uuid()) {
            self.f().combat_damagers.get().put(&mob.get_uuid(), &Pair::of(&Some(self.f().combat_damagers.get().get(&mob.get_uuid()).get_left().unwrap() + damage), &Some(mob.get_username_hash())));
        } else {
            self.f().combat_damagers.get().put(&mob.get_uuid(), &Pair::of(&Some(damage), &Some(mob.get_username_hash())));
        }
    }
    pub fn add_mage_damage(&self, mob: &Player, damage: i32) {
        if self.f().mage_damagers.get().contains_key(&mob.get_uuid()) {
            self.f().mage_damagers.get().put(&mob.get_uuid(), &Pair::of(&Some(self.f().mage_damagers.get().get(&mob.get_uuid()).get_left().unwrap() + damage), &Some(mob.get_username_hash())));
        } else {
            self.f().mage_damagers.get().put(&mob.get_uuid(), &Pair::of(&Some(damage), &Some(mob.get_username_hash())));
        }
    }
    pub fn add_range_damage(&self, mob: &Player, damage: i32) {
        if self.f().range_damagers.get().contains_key(&mob.get_uuid()) {
            self.f().range_damagers.get().put(&mob.get_uuid(), &Pair::of(&Some(self.f().range_damagers.get().get(&mob.get_uuid()).get_left().unwrap() + damage), &Some(mob.get_username_hash())));
        } else {
            self.f().range_damagers.get().put(&mob.get_uuid(), &Pair::of(&Some(damage), &Some(mob.get_username_hash())));
        }
    }
    pub fn display_npc_teleport_bubble(&self, x: i32, y: i32) {
        for o in self.get_view_area().get_players_in_view().each() {
            let o: Object = o.obj();
            let player: Player = o.cast::<Player>();
            ActionSender::send_tele_bubble(&player, x, y, false);
        }
        self.set_teleporting(true);
    }
    pub fn get_npc_combat_level(&self) -> i32 {
        return self.get_def().f().combat_level.get();
    }
    pub fn get_combat_damage_info_by(&self, id: Uuid) -> Pair<Option<i32>, Option<i64>> {
        if !self.f().combat_damagers.get().contains_key(&id) {
            return Pair::of(&Some(0), &Some(0_i64));
        }
        let dmg_done: i32 = self.f().combat_damagers.get().get(&id).get_left().unwrap();
        return Pair::of(&Some(i32::min(dmg_done, self.get_def().get_hits())), &self.f().combat_damagers.get().get(&id).get_right());
    }
    pub fn get_combat_damagers(&self) -> List<Uuid> {
        return List::<Uuid>::new_collection(&self.f().combat_damagers.get().key_set().list());
    }
    pub fn get_combat_style(&self) -> i32 {
        return 0;
    }
    pub fn get_def(&self) -> NPCDef {
        return self.get_world().get_server().get_entity_handler().get_npc_def(self.get_id());
    }
    pub fn get_loc(&self) -> NPCLoc {
        return self.f().loc.get();
    }
    pub fn get_mage_damage_info_by(&self, id: Uuid) -> Pair<Option<i32>, Option<i64>> {
        if !self.f().mage_damagers.get().contains_key(&id) {
            return Pair::of(&Some(0), &Some(0_i64));
        }
        let dmg_done: i32 = self.f().mage_damagers.get().get(&id).get_left().unwrap();
        return Pair::of(&Some(i32::min(dmg_done, self.get_def().get_hits())), &self.f().mage_damagers.get().get(&id).get_right());
    }
    pub fn get_mage_damagers(&self) -> List<Uuid> {
        return List::<Uuid>::new_collection(&self.f().mage_damagers.get().key_set().list());
    }
    pub fn get_range_damage_info_by(&self, id: Uuid) -> Pair<Option<i32>, Option<i64>> {
        if !self.f().range_damagers.get().contains_key(&id) {
            return Pair::of(&Some(0), &Some(0_i64));
        }
        let dmg_done: i32 = self.f().range_damagers.get().get(&id).get_left().unwrap();
        return Pair::of(&Some(i32::min(dmg_done, self.get_def().get_hits())), &self.f().range_damagers.get().get(&id).get_right());
    }
    pub fn get_range_damagers(&self) -> List<Uuid> {
        return List::<Uuid>::new_collection(&self.f().range_damagers.get().key_set().list());
    }
    pub fn get_armour_points(&self) -> i32 {
        return 0;
    }
    pub fn get_weapon_aim_points(&self) -> i32 {
        return 0;
    }
    pub fn get_weapon_power_points(&self) -> i32 {
        return 0;
    }
    pub fn state_is_invisible(&self) -> bool {
        return false;
    }
    pub fn state_is_invulnerable(&self) -> bool {
        return false;
    }
    pub fn killed_by(&self, mob: &Mob) {
        if mob.is_null() {
            self.cure();
            self.f().death_listeners.get().clear();
            return;
        }
        if Mob::f(self).killed.get() {
            return;
        }
        let mut owner: Player = self.get_world().get_player_by_uuid(mob.get_uuid());
        if owner.is_null() {
            let npc_killer: Npc = self.get_world().get_npc_by_uuid(mob.get_uuid());
            if !npc_killer.is_null() && Mob::f(&npc_killer).related_mob.get().is::<Player>() {
                owner = Mob::f(&npc_killer).related_mob.get().cast::<Player>();
            }
        }
        self.cure();
        if owner.is_null() {
            self.f().death_listeners.get().clear();
            self.remove();
            return;
        }
        owner.get_world().get_server().get_plugin_handler().up::<IPluginHandler>().handle_plugin_3(KillNpcTrigger::CLASS, &owner, &arr!([owner.obj(), self.obj()]));
        for npc_id in Npc::removeHandledInPlugin().get().each() {
            if self.get_id() == npc_id {
                if self.get_id() == NpcId::RAT_TUTORIAL.id() {
                    self.remove();
                }
                return;
            }
        }
        owner.set_attribute(&s("can_range_again"), &self.get_world().get_server().get_current_tick().obj());
        let total_blocked_damage: i32 = owner.get_tracked_blocked_damage(self);
        if total_blocked_damage > 0 {
            owner.player_server_message(MessageType::QUEST, &cat!("@dcy@Your defense cape blocked ", total_blocked_damage, " damage!"));
        }
        owner.set_last_npc_killed_id(self.get_id());
        let owner_info: Pair<Uuid, Option<i64>> = self.handle_xp_distribution(mob);
        owner = self.get_world().get_player_by_uuid(owner_info.get_left());
        if owner.is_null() {
            let kill_owner: Player = Player::new_world_long(&self.get_world(), owner_info.get_right().unwrap());
            self.drop_items(&kill_owner);
            self.f().death_listeners.get().clear();
            self.remove();
            return;
        }
        ActionSender::send_sound(&owner, &s("victory"));
        owner.get_world().get_server().get_achievement_system().check_and_inc_slay_npc_tasks(&owner, self);
        owner.inc_npc_kills();
        self.log_npc_kill(&owner);
        ActionSender::send_npc_kills(&owner);
        self.drop_items(&owner);
        for e in self.f().death_listeners.get().each() {
            e.on_loot_npc_death(&mob.cast::<Player>(), self);
        }
        self.f().death_listeners.get().clear();
        self.remove();
    }
    pub fn log_npc_kill(&self, owner: &Player) {
        if owner.get_cache().has_key(&s("npc_kc_messages")) && owner.get_cache().get_boolean(&s("npc_kc_messages")).unwrap() {
            owner.add_npc_kill(self, self.get_config().f().npc_kill_messages_np_cs.get().contains(&self.get_def().get_name()));
        } else {
            owner.add_npc_kill(self, false);
        }
    }
    pub fn drop_items(&self, owner: &Player) {
        let bones: i32 = self.get_bones_drop();
        if bones != ItemId::NOTHING.id() {
            let mut destroy_bones: bool = false;
            if EnchantedCrowns::should_activate(owner, ItemId::CROWN_OF_THE_OCCULT) {
                let conf: i32 = if owner.get_cache().has_key(&s("bone_conf")) { owner.get_cache().get_int(&s("bone_conf")) } else { 7 };
                let bone_tier: i32 = self.get_bone_tier(bones);
                destroy_bones = MathUtil::is_kth_bit_set(conf, bone_tier + 1);
            }
            if !destroy_bones {
                let ground_item: GroundItem = GroundItem::new_6(&owner.get_world(), bones, self.get_x(), self.get_y(), 1, owner);
                ground_item.set_attribute(&s("npcdrop"), &Object::from(true));
                self.get_world().register_item(&ground_item);
            } else {
                EnchantedCrowns::give_bones_experience(owner, &Item::new(bones));
                owner.player_server_message(MessageType::QUEST, &s("Your crown shines and the bone gets destroyed"));
                EnchantedCrowns::use_charge(owner, ItemId::CROWN_OF_THE_OCCULT);
            }
        }
        let mut drops: DropTable = self.get_world().f().npc_drops.get().get_drop_table(self.get_id());
        if drops.is_null() {
            self.f().death_listeners.get().clear();
            self.remove();
            return;
        }
        drops = drops.clone_1(&drops.get_description());
        let invariable_items: List<Item> = drops.invariable_items(owner);
        for item in invariable_items.each() {
            if !self.world_allows_drop(&item) {
                continue;
            }
            let ground_item: GroundItem = GroundItem::new_6(&owner.get_world(), item.get_catalog_id(), self.get_x(), self.get_y(), item.get_amount(), owner);
            ground_item.set_attribute(&s("npcdrop"), &Object::from(true));
            owner.get_world().register_item(&ground_item);
        }
        let mut ring_of_wealth: bool = false;
        if drops.get_total_weight() > 0 {
            let items: List<Item> = drops.roll_item(ring_of_wealth, owner);
            for item in items.each() {
                if !item.is_null() {
                    if !self.world_allows_drop(&item) {
                        continue;
                    }
                    if self.get_world().get_server().get_entity_handler().get_item_def(item.get_catalog_id()).is_stackable() {
                        self.drop_stack_item(item.get_catalog_id(), item.get_amount(), owner);
                    } else {
                        self.drop_standard_item(&item, owner);
                    }
                }
            }
        }
    }
    pub fn world_allows_drop(&self, item: &Item) -> bool {
        if item.get_catalog_id() > 1289 {
            return false;
        }
        return self.get_world().get_server().get_config().f().member_world.get() || !item.get_def(&self.get_world()).is_members_only();
    }
    pub fn get_bone_tier(&self, bone_id: i32) -> i32 {
        match ItemId::get_by_id(Some(bone_id)).checked() {
            ItemId::BIG_BONES => {
                return 1;
            }
            ItemId::DRAGON_BONES => {
                return 2;
            }
            _ => {
                return 0;
            }
        }
        unreachable!()
    }
    pub fn get_herb_tier(&self, bone_id: i32) -> i32 {
        match ItemId::get_by_id(Some(bone_id)).checked() {
            ItemId::UNIDENTIFIED_RANARR_WEED | ItemId::UNIDENTIFIED_IRIT_LEAF | ItemId::UNIDENTIFIED_AVANTOE => {
                return 1;
            }
            ItemId::UNIDENTIFIED_KWUARM | ItemId::UNIDENTIFIED_CADANTINE | ItemId::UNIDENTIFIED_DWARF_WEED => {
                return 2;
            }
            _ => {
                return 0;
            }
        }
        unreachable!()
    }
    pub fn get_bones_drop(&self) -> i32 {
        let mut bones: i32 = ItemId::NOTHING.id();
        if self.get_world().f().npc_drops.get().is_big_boned(Some(self.get_id())) {
            bones = self.bone_item(ItemId::BIG_BONES.id());
        } else if self.get_world().f().npc_drops.get().is_bat_boned(Some(self.get_id())) {
            bones = self.bone_item(ItemId::BAT_BONES.id());
        } else if self.get_world().f().npc_drops.get().is_dragon(Some(self.get_id())) {
            bones = self.bone_item(ItemId::DRAGON_BONES.id());
        } else if self.get_world().f().npc_drops.get().is_demon(Some(self.get_id())) {
            bones = ItemId::ASHES.id();
        } else if !self.get_world().f().npc_drops.get().is_boneless(Some(self.get_id())) {
            bones = self.bone_item(ItemId::BONES.id());
        }
        return bones;
    }
    pub fn bone_item(&self, bone_id: i32) -> i32 {
        return bone_id;
    }
    pub fn drop_stack_item(&self, drop_id: i32, amount: i32, owner: &Player) {
        let mut amount = amount;
        if drop_id == ItemId::COINS.id() && owner.get_carried_items().get_equipment().has_equipped(ItemId::RING_OF_SPLENDOR.id()) {
            amount += Formulae::get_splendor_boost(amount);
            owner.message(&s("Your ring of splendor shines brightly!"));
        }
        let final_amount: i32 = amount;
        if !DropTable::handle_ring_of_avarice(owner, &Item::new_int_int(drop_id, amount)) {
            let ground_item: GroundItem = GroundItem::new_6(&owner.get_world(), drop_id, self.get_x(), self.get_y(), amount, owner);
            ground_item.set_attribute(&s("npcdrop"), &Object::from(true));
            self.get_world().register_item(&ground_item);
        }
    }
    pub fn drop_standard_item(&self, item: &Item, owner: &Player) {
        let drop_id: i32 = item.get_catalog_id();
        let mut amount: i32 = item.get_amount();
        let final_amount: i32 = amount;
        let mut ground_item: GroundItem = null();
        let mut loop_: i32 = amount;
        if item.get_noted() {
            loop_ = 1;
        } else {
            amount = 1;
        }
        {
            let mut count: i32 = 0;
            while count < loop_ {
                'step1: {
                    if drop_id != ItemId::NOTHING.id() && self.get_world().get_server().get_entity_handler().get_item_def(drop_id).is_members_only() && !self.get_config().f().member_world.get() {
                        break 'step1;
                    } else if drop_id != ItemId::NOTHING.id() {
                        let mut destroy_herbs: bool = false;
                        if Formulae::is_unid_herb(&Item::new(drop_id)) && EnchantedCrowns::should_activate(owner, ItemId::CROWN_OF_THE_HERBALIST) {
                            let conf: i32 = if owner.get_cache().has_key(&s("herb_conf")) { owner.get_cache().get_int(&s("herb_conf")) } else { 7 };
                            let herb_tier: i32 = self.get_herb_tier(drop_id);
                            destroy_herbs = MathUtil::is_kth_bit_set(conf, herb_tier + 1);
                        }
                        if !destroy_herbs {
                            ground_item = GroundItem::new_world_int_int_int_int_player_boolean(&owner.get_world(), drop_id, self.get_x(), self.get_y(), amount, owner, item.get_noted());
                            ground_item.set_attribute(&s("npcdrop"), &Object::from(true));
                            self.get_world().register_item(&ground_item);
                        } else {
                            EnchantedCrowns::give_herb_experience(owner, &Item::new(item.get_catalog_id()));
                            owner.player_server_message(MessageType::QUEST, &s("Your crown shines and the herb gets destroyed"));
                            EnchantedCrowns::use_charge(owner, ItemId::CROWN_OF_THE_HERBALIST);
                        }
                    }
                }
                count += 1;
            }
        }
    }
    pub fn handle_xp_distribution(&self, attacker: &Mob) -> Pair<Uuid, Option<i64>> {
        let total_combat_xp: i32 = Formulae::combat_experience(self);
        let mut uuid_with_most_damage: Uuid = attacker.get_uuid();
        let mut hash_with_most_damage: Option<i64> = Some(if attacker.is::<Player>() { attacker.cast::<Player>().get_username_hash() } else { 0 });
        let mut current_highest_damage: i32 = 0;
        for id in self.get_combat_damagers().each() {
            let damage_info_by_player: Pair<Option<i32>, Option<i64>> = self.get_combat_damage_info_by(id);
            let damage_done_by_player: i32 = damage_info_by_player.get_left().unwrap();
            if damage_done_by_player > current_highest_damage {
                uuid_with_most_damage = id;
                hash_with_most_damage = damage_info_by_player.get_right();
                current_highest_damage = damage_done_by_player;
            }
            let player: Player = self.get_world().get_player_by_uuid(id);
            if !player.is_null() {
                let skills_dist: Array<i32> = Array::<i32>::new(Skill::max_id(&arr!([Skill::ATTACK().get().name(), Skill::DEFENSE().get().name(), Skill::STRENGTH().get().name(), Skill::HITS().get().name()])) + 1);
                let total_xp: i32 = ((total_combat_xp as f64) / (self.get_def().f().hits.get() as f64) * (damage_done_by_player as f64)) as i32;
                match player.get_combat_style() {
                    ConstantsSkills::CONTROLLED_MODE => {
                        for skill_id in arr!([Skill::ATTACK().get().id().unwrap(), Skill::DEFENSE().get().id().unwrap(), Skill::STRENGTH().get().id().unwrap()]).each() {
                            skills_dist.set(skill_id, 1);
                        }
                    }
                    ConstantsSkills::AGGRESSIVE_MODE => {
                        skills_dist.set(Skill::STRENGTH().get().id().unwrap(), 3);
                    }
                    ConstantsSkills::ACCURATE_MODE => {
                        skills_dist.set(Skill::ATTACK().get().id().unwrap(), 3);
                    }
                    ConstantsSkills::DEFENSIVE_MODE => {
                        skills_dist.set(Skill::DEFENSE().get().id().unwrap(), 3);
                    }
                    _ => {}
                }
                skills_dist.set(Skill::HITS().get().id().unwrap(), 1);
                player.inc_exp_ints_int_boolean(&skills_dist, total_xp, true);
                player.reset_tracked_damage_and_blocked_damage(self);
            }
        }
        for id in self.get_range_damagers().each() {
            let damage_info_by_player: Pair<Option<i32>, Option<i64>> = self.get_range_damage_info_by(id);
            let damage_done_by_player: i32 = damage_info_by_player.get_left().unwrap();
            if damage_done_by_player > current_highest_damage {
                uuid_with_most_damage = id;
                hash_with_most_damage = damage_info_by_player.get_right();
                current_highest_damage = damage_done_by_player;
            }
            let player: Player = self.get_world().get_player_by_uuid(id);
            if !player.is_null() {
                let max_total_xp: i32 = (((total_combat_xp * 4) as f64) / (self.get_def().f().hits.get() as f64) * (damage_done_by_player as f64)) as i32;
                let already_given_xp: i32 = 0;
                let remainder_xp: i32 = max_total_xp - already_given_xp;
                if remainder_xp > 0 {
                    player.inc_exp(Skill::RANGED().get().id().unwrap(), remainder_xp, true);
                    ActionSender::send_stat(&player, Skill::RANGED().get().id().unwrap());
                }
            }
        }
        for id in self.get_mage_damagers().each() {
            let damage_info_by_player: Pair<Option<i32>, Option<i64>> = self.get_mage_damage_info_by(id);
            let dmg_done_by_player: i32 = damage_info_by_player.get_left().unwrap();
            if dmg_done_by_player > current_highest_damage {
                uuid_with_most_damage = id;
                hash_with_most_damage = damage_info_by_player.get_right();
                current_highest_damage = dmg_done_by_player;
            }
        }
        return Pair::of(&uuid_with_most_damage, &hash_with_most_damage);
    }
    pub fn initialize_talk_script(&self, player: &Player) {
        let npc: Npc = self.clone();
        self.get_world().get_server().get_game_event_handler().add(&NpcImmediateEvent1::new(self, &npc, player, &self.get_world(), &s("Init Talk Script")));
    }
    pub fn set_multi_timeout(&self, current_time_millis: i64) {
        self.f().multi_timeout.set(current_time_millis);
    }
    pub fn set_interacting_player(&self, player: &Player) {
        self.f().interacting_player.set(player.clone());
    }
    pub fn set_player_wants_npc(&self, wants_npc: bool) {
        self.f().player_wants_npc.set(wants_npc);
    }
    pub fn remove(&self) {
        Mob::f(self).killed.set(true);
        let respawn_mult: f64 = self.get_config().f().npc_respawn_multiplier.get();
        let n: Npc = self.clone();
        self.get_world().get_server().get_game_event_handler().add(&NpcGameTickEvent1::new(self, &n, &self.get_world(), &null(), 0, &s("Remove Combat Event"), DuplicationStrategy::ONE_PER_MOB));
        self.set_last_opponent(&null());
        if !self.is_removed() && self.f().should_respawn.get() && self.f().def.get().respawn_time() > 0 {
            Entity::entity_remove(self);
            self.start_respawning();
            self.set_respawning(true);
            self.get_world().get_server().get_game_event_handler().add(&NpcDelayedEvent1::new(self, &n, &self.get_world(), &null(), ((self.f().def.get().respawn_time() as f64) * respawn_mult * 1000.0) as i64, &s("Respawn NPC"), DuplicationStrategy::ONE_PER_MOB));
        } else if !self.f().should_respawn.get() {
            self.set_unregistering(true);
        }
    }
    pub fn is_invisible_to(&self, observer: &Entity) -> bool {
        return false;
    }
    pub fn start_respawning(&self) {
    }
    pub fn set_should_respawn(&self, respawn: bool) {
        self.f().should_respawn.set(respawn);
    }
    pub fn teleport(&self, x: i32, y: i32) {
        self.set_location_2(&Point::location(x, y), true);
    }
    pub fn to_string(&self) -> Str {
        return cat!("[NPC:", self.get_index(), ":", self.get_def().get_name(), " @ (", self.get_x(), ", ", self.get_y(), ")]");
    }
    pub fn move_to_adjacent_tile(&self) {
        let possible_points: List<Point> = List::<Point>::new();
        {
            let mut x: i32 = 1;
            while x >= -1 {
                possible_points.add(&Point::new(self.get_x() + x, self.get_y()));
                x = x - 2;
            }
        }
        {
            let mut y: i32 = 1;
            while y >= -1 {
                possible_points.add(&Point::new(self.get_x(), self.get_y() + y));
                y = y - 2;
            }
        }
        possible_points.add(&Point::new(self.get_x() + 1, self.get_y() + 1));
        possible_points.add(&Point::new(self.get_x() + 1, self.get_y() - 1));
        possible_points.add(&Point::new(self.get_x() - 1, self.get_y() + 1));
        possible_points.add(&Point::new(self.get_x() - 1, self.get_y() - 1));
        for possible_point in possible_points.each() {
            if possible_point.in_bounds(self.get_loc().min_x(), self.get_loc().min_y(), self.get_loc().max_x(), self.get_loc().max_y()) && self.can_walk(&self.get_world(), possible_point.get_x(), possible_point.get_y()) {
                self.walk(possible_point.get_x(), possible_point.get_y());
                break;
            }
        }
    }
    pub fn update_position(&self) {
        let interaction: NpcInteraction = self.get_npc_interaction();
        let player: Player = self.get_interacting_player();
        if !player.is_null() && player.get_interacting_npc().same(self) {
            match interaction.checked() {
                NpcInteraction::NPC_TALK_TO | NpcInteraction::NPC_USE_ITEM => {
                    self.reset_path();
                    self.reset_range();
                }
                _ => {
                }
            }
            match interaction.checked() {
                NpcInteraction::NPC_TALK_TO => {
                    if player.get_location().obj().equals(&self.get_location().obj()) {
                        self.move_to_adjacent_tile();
                    }
                    if self.finished_path() && !self.in_combat() {
                        self.face(&player);
                    }
                }
                NpcInteraction::NPC_USE_ITEM | NpcInteraction::NPC_GNOMEBALL_OP => {
                    if self.finished_path() && !self.in_combat() {
                        self.face(&player);
                    }
                }
                _ => {
                }
            }
        } else {
            self.get_npc_behavior().tick();
        }
        Mob::mob_update_position(self);
    }
    pub fn can_walk(&self, world: &World, x: i32, y: i32) -> bool {
        let my_x: i32 = self.get_x();
        let my_y: i32 = self.get_y();
        let mut new_x: i32 = x;
        let mut new_y: i32 = y;
        let mut my_x_blocked: bool = false;
        let mut my_y_blocked: bool = false;
        let mut new_x_blocked: bool = false;
        let mut new_y_blocked: bool = false;
        if my_x > x {
            my_x_blocked = self.check_blocking(world, my_x - 1, my_y, 8);
            new_x = my_x - 1;
        } else if my_x < x {
            my_x_blocked = self.check_blocking(world, my_x + 1, my_y, 2);
            new_x = my_x + 1;
        }
        if my_y > y {
            my_y_blocked = self.check_blocking(world, my_x, my_y - 1, 4);
            new_y = my_y - 1;
        } else if my_y < y {
            my_y_blocked = self.check_blocking(world, my_x, my_y + 1, 1);
            new_y = my_y + 1;
        }
        if my_x_blocked && my_y_blocked || my_x_blocked && my_y == new_y || my_y_blocked && my_x == new_x {
            return false;
        }
        if new_x > my_x {
            new_x_blocked = self.check_blocking(world, new_x, new_y, 2);
        } else if new_x < my_x {
            new_x_blocked = self.check_blocking(world, new_x, new_y, 8);
        }
        if new_y > my_y {
            new_y_blocked = self.check_blocking(world, new_x, new_y, 1);
        } else if new_y < my_y {
            new_y_blocked = self.check_blocking(world, new_x, new_y, 4);
        }
        if new_x_blocked && new_y_blocked || new_x_blocked && my_y == new_y || my_y_blocked && my_x == new_x {
            return false;
        }
        if my_x_blocked && new_x_blocked || my_y_blocked && new_y_blocked {
            return false;
        }
        return true;
    }
    pub fn check_blocking(&self, world: &World, x: i32, y: i32, bit: i32) -> bool {
        let t: TileValue = world.get_tile_2(x, y);
        let point: Point = Point::new(x, y);
        for n in self.get_view_area().get_npcs_in_view().each() {
            if n.get_location().obj().equals(&point.obj()) {
                return true;
            }
        }
        for area_player in self.get_view_area().get_players_in_view().each() {
            if area_player.get_location().obj().equals(&point.obj()) {
                return true;
            }
        }
        return self.is_blocking(t.f().traversal_mask.get() as i32, bit as i8);
    }
    pub fn is_blocking(&self, object_value: i32, bit: i8) -> bool {
        if object_value & (bit as i32) != 0 {
            return true;
        }
        if object_value & 16 != 0 {
            return true;
        }
        if object_value & 32 != 0 {
            return true;
        }
        if object_value & 64 != 0 {
            return true;
        }
        return false;
    }
    pub fn produce_under_attack(&self) {
        self.get_world().produce_under_attack(self);
    }
    pub fn release_under_attack(&self) {
        self.get_world().release_under_attack(self);
    }
    pub fn is_chasing(&self) -> bool {
        return self.get_npc_behavior().is_chasing();
    }
    pub fn set_chasing(&self, player: &Player) {
        self.get_npc_behavior().set_chasing_player(player);
    }
    pub fn get_behavior(&self) -> NpcBehavior {
        return self.get_npc_behavior();
    }
    pub fn is_respawning(&self) -> bool {
        return self.f().is_respawning.get();
    }
    pub fn set_respawning(&self, is_respawning: bool) {
        self.f().is_respawning.set(is_respawning);
    }
    pub fn super_remove(&self) {
        Entity::entity_remove(self);
    }
    pub fn add_death_listener(&self, event: &NpcLootEvent) -> bool {
        return self.f().death_listeners.get().add(event);
    }
    pub fn set_executed_aggro_script(&self, executed: bool) {
        self.f().executed_aggro_script.set(executed);
    }
    pub fn executed_aggro_script(&self) -> bool {
        return self.f().executed_aggro_script.get();
    }
    pub fn walkable_point(&self, min_p: &Point, max_p: &Point) -> Point {
        let curr_x: i32 = self.get_x();
        let curr_y: i32 = self.get_y();
        let radius: i32 = 8;
        let new_x: i32 = DataConversions::random(i32::max(min_p.get_x(), curr_x - radius), i32::min(max_p.get_x(), curr_x + radius));
        let new_y: i32 = DataConversions::random(i32::max(min_p.get_y(), curr_y - radius), i32::min(max_p.get_y(), curr_y + radius));
        if Point::location(new_x, new_y).in_bounds(680, 491, 696, 511) {
            return Point::location(curr_x, curr_y);
        }
        return Point::location(new_x, new_y);
    }
    pub fn get_npc_behavior(&self) -> NpcBehavior {
        return self.f().npc_behavior.get();
    }
    pub fn set_npc_behavior(&self, npc_behavior: &NpcBehavior) {
        self.f().npc_behavior.set(npc_behavior.clone());
    }
    pub fn walk_to_respawn(&self) {
        self.walk_to_entity_a_star(self.f().loc.get().f().start_x.get(), self.f().loc.get().f().start_y.get());
    }
    pub fn get_multi_timeout(&self) -> i64 {
        return self.f().multi_timeout.get();
    }
    pub fn get_player_wants_npc(&self) -> bool {
        return self.f().player_wants_npc.get();
    }
    pub fn get_interacting_player(&self) -> Player {
        return self.f().interacting_player.get();
    }
}

class! {
    pub NpcImmediateEvent1(NpcImmediateEvent1Fields): ImmediateEvent, "com.openrsc.server.model.entity.npc.Npc$1" [] {
        outer: Npc,
        c_npc: Npc,
        c_player: Player,
    }
    methods {
        SINGLE_TICK_EVENT_ACTION: fn(&Obj) = |this| NpcImmediateEvent1::of(this).action();
    }
}

impl NpcImmediateEvent1 {
    pub fn new(outer: &Npc, c_npc: &Npc, c_player: &Player, world: &World, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_npc.set(c_npc.clone());
        this.f().c_player.set(c_player.clone());
        this.init(world, descriptor);
        this
    }
    pub fn init(&self, world: &World, descriptor: &Str) {
        ImmediateEvent::init(self, world, descriptor);
    }
    pub fn action(&self) {
        let interaction: NpcInteraction = NpcInteraction::NPC_TALK_TO;
        NpcInteraction::set_interactions(&self.f().c_npc.get(), &self.f().c_player.get(), interaction);
        self.f().c_npc.get().set_multi_timeout(-1);
        self.f().c_npc.get().set_player_wants_npc(false);
        self.get_world().get_server().get_plugin_handler().up::<IPluginHandler>().handle_plugin_3(TalkNpcTrigger::CLASS, &self.f().c_player.get(), &arr!([self.f().c_player.get().obj(), self.f().c_npc.get().obj()]));
    }
}

class! {
    pub NpcGameTickEvent1(NpcGameTickEvent1Fields): GameTickEvent, "com.openrsc.server.model.entity.npc.Npc$2" [] {
        outer: Npc,
        c_n: Npc,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| NpcGameTickEvent1::of(this).run();
    }
}

impl NpcGameTickEvent1 {
    pub fn new(outer: &Npc, c_n: &Npc, world: &World, owner: &Mob, ticks: i64, descriptor: &Str, duplication_strategy: DuplicationStrategy) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_n.set(c_n.clone());
        this.init(world, owner, ticks, descriptor, duplication_strategy);
        this
    }
    pub fn init(&self, world: &World, owner: &Mob, ticks: i64, descriptor: &Str, duplication_strategy: DuplicationStrategy) {
        GameTickEvent::init(self, world, owner, ticks, descriptor, duplication_strategy);
    }
    pub fn run(&self) {
        self.f().c_n.get().reset_combat_event();
        GameTickEvent::f(self).running.set(false);
    }
}

class! {
    pub NpcDelayedEvent1(NpcDelayedEvent1Fields): DelayedEvent, "com.openrsc.server.model.entity.npc.Npc$3" [] {
        outer: Npc,
        c_n: Npc,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| NpcDelayedEvent1::of(this).run();
    }
}

impl NpcDelayedEvent1 {
    pub fn new(outer: &Npc, c_n: &Npc, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str, duplication_strategy: DuplicationStrategy) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_n.set(c_n.clone());
        this.init(world, owner, delay_ms, descriptor, duplication_strategy);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str, duplication_strategy: DuplicationStrategy) {
        DelayedEvent::init_5(self, world, owner, delay_ms, descriptor, duplication_strategy);
    }
    pub fn run(&self) {
        Mob::f(&self.f().c_n.get()).killed.set(false);
        self.f().c_n.get().set_removed(false);
        self.f().c_n.get().get_region().add_entity(&self.f().c_n.get());
        self.f().outer.get().teleport(self.f().outer.get().f().loc.get().f().start_x.get(), self.f().outer.get().f().loc.get().f().start_y.get());
        self.f().outer.get().face_2(self.f().outer.get().f().loc.get().f().start_x.get(), self.f().outer.get().f().loc.get().f().start_y.get() - 1);
        self.f().outer.get().set_combat_timer_1(-640 * 4);
        self.f().outer.get().set_respawning(false);
        self.f().outer.get().get_skills().normalize();
        self.f().outer.get().try_resync_hit_event();
        GameTickEvent::f(self).running.set(false);
        self.f().outer.get().f().mage_damagers.get().clear();
        self.f().outer.get().f().range_damagers.get().clear();
        self.f().outer.get().f().combat_damagers.get().clear();
    }
}
