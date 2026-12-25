// Translated from com.openrsc.server.net.rsc.handlers.SpellHandler by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SpellHandler(SpellHandlerFields): Obj, "com.openrsc.server.net.rsc.handlers.SpellHandler" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| SpellHandler::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl SpellHandler {
    pub const AMULET: Str = s("amulet");
    pub const RING: Str = s("ring");
    pub const NECKLACE: Str = s("necklace");
    pub const CROWN: Str = s("crown");
    pub const DEFAULT: Str = s("");
    #[allow(non_snake_case)]
    pub fn staffs() -> &'static Field<Map<Option<i32>, Array<Item>>> {
        Self::class_init();
        static_field!(Map<Option<i32>, Array<Item>> = Map::<Option<i32>, Array<Item>>::sorted())
    }
    #[allow(non_snake_case)]
    pub fn elementalRunes() -> &'static Field<Array<i32>> {
        Self::class_init();
        static_field!(Array<i32> = Array::<i32>::new(4))
    }
    fn class_init() {
        once! {
            SpellHandler::staffs().get().put(&Some(ItemId::FIRE_RUNE.id()), &arr!([Item::new(ItemId::STAFF_OF_FIRE.id()), Item::new(ItemId::BATTLESTAFF_OF_FIRE.id()), Item::new(ItemId::ENCHANTED_BATTLESTAFF_OF_FIRE.id())]));
            SpellHandler::staffs().get().put(&Some(ItemId::WATER_RUNE.id()), &arr!([Item::new(ItemId::STAFF_OF_WATER.id()), Item::new(ItemId::BATTLESTAFF_OF_WATER.id()), Item::new(ItemId::ENCHANTED_BATTLESTAFF_OF_WATER.id())]));
            SpellHandler::staffs().get().put(&Some(ItemId::AIR_RUNE.id()), &arr!([Item::new(ItemId::STAFF_OF_AIR.id()), Item::new(ItemId::BATTLESTAFF_OF_AIR.id()), Item::new(ItemId::ENCHANTED_BATTLESTAFF_OF_AIR.id())]));
            SpellHandler::staffs().get().put(&Some(ItemId::EARTH_RUNE.id()), &arr!([Item::new(ItemId::STAFF_OF_EARTH.id()), Item::new(ItemId::BATTLESTAFF_OF_EARTH.id()), Item::new(ItemId::ENCHANTED_BATTLESTAFF_OF_EARTH.id())]));
            SpellHandler::elementalRunes().get().set(0, ItemId::AIR_RUNE.id());
            SpellHandler::elementalRunes().get().set(1, ItemId::WATER_RUNE.id());
            SpellHandler::elementalRunes().get().set(2, ItemId::EARTH_RUNE.id());
            SpellHandler::elementalRunes().get().set(3, ItemId::FIRE_RUNE.id());
        }
    }
    pub fn get_magic_id(player: &Player, spell: &SpellDef) -> i32 {
        return Skill::MAGIC().get().id().unwrap();
        unreachable!()
    }
    pub fn can_cast(player: &Player) -> bool {
        if !player.cast_timer(false) {
            player.message(&cat!("You need to wait ", player.get_spell_wait(), " seconds before you can cast another spell"));
            player.reset_path();
            return false;
        }
        return true;
    }
    pub fn check_spell_runes(player: &Player, spell: &SpellDef, roll_magic_cape: bool) -> Set<Entry<Option<i32>, Option<i32>>> {
        if roll_magic_cape && SkillCapes::should_activate(player, ItemId::MAGIC_CAPE) {
            player.message(&s("You manage to cast the spell without using any runes"));
            return null();
        }
        let runes_to_consume: Set<Entry<Option<i32>, Option<i32>>> = Set::<Entry<Option<i32>, Option<i32>>>::new();
        for e in spell.get_runes_required().each() {
            let mut skip_rune: bool = false;
            for staff in SpellHandler::get_staffs(e.get_key().unwrap()).each() {
                {
                    if player.get_carried_items().get_inventory().contains(&staff) {
                        for item in player.get_carried_items().get_inventory().get_items().each() {
                            if item.obj().equals(&staff.obj()) && item.is_wielded() {
                                skip_rune = true;
                                break;
                            }
                        }
                    }
                }
            }
            if skip_rune {
                continue;
            }
            if player.get_carried_items().get_inventory().count_id(e.get_key().unwrap()) < e.get_value().unwrap() {
                player.set_suspicious_player(true, &s("player not all reagents for spell"));
                player.message(&s("You don't have all the reagents you need for this spell"));
                throw(Throwable::new("SpellFailureException", &s("Player does not have all the reagents you need for this spell").obj().text()));
            }
            runes_to_consume.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&e.get_key(), &e.get_value()));
        }
        return runes_to_consume.clone();
    }
    pub fn check_and_remove_runes(player: &Player, spell: &SpellDef) -> bool {
        return SpellHandler::check_and_remove_runes_3(player, spell, null());
    }
    pub fn check_and_remove_runes_3(player: &Player, spell: &SpellDef, magic_cape_activated: Option<bool>) -> bool {
        if magic_cape_activated.is_null() || !magic_cape_activated.unwrap() {
            let result1: Result<Flow<bool>, Throwable> = attempt(|| {
                let runes_to_consume: Set<Entry<Option<i32>, Option<i32>>> = SpellHandler::check_spell_runes(player, spell, magic_cape_activated.is_null());
                if !runes_to_consume.is_null() {
                    for r in runes_to_consume.each() {
                        player.get_carried_items().remove(&Item::new_int_int(r.get_key().unwrap(), r.get_value().unwrap()));
                    }
                }
                Flow::Next
            });
            match result1 {
                Ok(Flow::Next) => {}
                Ok(_) => unreachable!(),
                Err(thrown) => {
                    if thrown.is_a("SpellFailureException") {
                        let re = thrown;
                        return false;
                    } else { throw(thrown) }
                }
            }
        }
        return true;
    }
    pub fn get_staffs(rune_id: i32) -> Array<Item> {
        let items: Array<Item> = SpellHandler::staffs().get().get(&Some(rune_id));
        if items.is_null() {
            return Array::<Item>::new(0);
        }
        return items.clone();
    }
    pub fn spell_sanity_checks(&self, spell_enum: Spells, player: &Player, opcode: OpcodeIn) -> SpellDef {
        let spell: SpellDef = player.get_world().get_server().get_entity_handler().get_spell_def(spell_enum);
        if spell.is_null() {
            return null();
        }
        if spell.is_members() && !player.get_config().f().member_world.get() {
            player.message(&s("You need to login to a members world to use this spell"));
            player.reset_path();
            return null();
        }
        if player.get_skills().get_level(SpellHandler::get_magic_id(player, &spell)) < spell.get_req_level() {
            player.set_suspicious_player(true, &s("player magic ability not high enough"));
            player.message(&s("Your magic ability is not high enough for this spell."));
            player.reset_path();
            return null();
        }
        if opcode == OpcodeIn::CAST_ON_SELF && spell.get_spell_type() == 0 && !self.can_teleport(player, &spell, spell_enum) {
            return null();
        }
        if opcode != OpcodeIn::PLAYER_CAST_PVP && player.get_duel().is_duel_active() {
            player.message(&s("You can't do that during a duel!"));
            return null();
        }
        return spell.clone();
    }
    pub fn spell_success_check(&self, player: &Player, spell: &SpellDef) -> bool {
        if !Formulae::cast_spell(spell, player.get_skills().get_level(SpellHandler::get_magic_id(player, spell)), player.get_magic_points()) {
            player.message(&s("The spell fails! You may try again in 20 seconds"));
            player.play_sound(&s("spellfail"));
            player.set_spell_fail();
            player.reset_path();
            return false;
        }
        return true;
    }
    pub fn process_abstractstruct_player(&self, payload: &SpellStruct, player: &Player) {
        if player.is_busy() && !player.in_combat() || player.is_ranging() {
            return;
        }
        if !SpellHandler::can_cast(player) {
            return;
        }
        let opcode: OpcodeIn = payload.get_opcode().cast::<OpcodeIn>();
        if opcode.is_null() {
            return;
        }
        if opcode == OpcodeIn::CAST_ON_INVENTORY_ITEM && (player.get_trade().is_trade_active() || player.get_duel().is_duel_active() && !player.in_combat()) {
            return;
        }
        player.reset_all_except_dueling();
        {
            let mut spell: SpellDef = null();
            match opcode.checked() {
                OpcodeIn::CAST_ON_SELF => {
                    spell = self.spell_sanity_checks(payload.f().spell.get(), player, opcode);
                    if spell.is_null() {
                        return;
                    }
                    if !self.spell_success_check(player, &spell) {
                        return;
                    }
                    if spell.get_spell_type() == 0 && !self.is_boost_spell(player, payload.f().spell.get()) {
                        self.handle_teleport(player, &spell, payload.f().spell.get());
                        return;
                    } else if self.is_boost_spell(player, payload.f().spell.get()) {
                        self.handle_boost(player, &spell, payload.f().spell.get());
                        return;
                    }
                    self.handle_ground_cast(player, &spell, payload.f().spell.get());
                }
                OpcodeIn::PLAYER_CAST_PVP => {
                    let affected_player: Player = player.get_world().get_player(payload.f().target_index.get());
                    spell = self.spell_sanity_checks(payload.f().spell.get(), player, opcode);
                    if spell.is_null() {
                        return;
                    }
                    if !self.spell_success_check(player, &spell) {
                        return;
                    }
                    if spell.get_spell_type() == 1 || spell.get_spell_type() == 2 {
                        if affected_player.is_null() {
                            player.reset_path();
                            return;
                        }
                        if self.check_cast_on_player(player, &affected_player, payload.f().spell.get()) {
                            return;
                        }
                        self.handle_mob_cast(player, &affected_player, payload.f().spell.get(), spell.get_spell_type());
                    }
                }
                OpcodeIn::CAST_ON_NPC => {
                    let affected_npc: Npc = player.get_world().get_npc(payload.f().target_index.get());
                    spell = self.spell_sanity_checks(payload.f().spell.get(), player, opcode);
                    if spell.is_null() {
                        return;
                    }
                    if !self.spell_success_check(player, &spell) {
                        return;
                    }
                    if spell.get_spell_type() == 2 {
                        if affected_npc.is_null() {
                            player.reset_path();
                            return;
                        }
                        if self.check_cast_on_npc(player, &affected_npc, &spell) {
                            return;
                        }
                        self.handle_mob_cast(player, &affected_npc, payload.f().spell.get(), spell.get_spell_type());
                    }
                }
                OpcodeIn::CAST_ON_INVENTORY_ITEM => {
                    let runecraft: bool = false;
                    let inv_index: i32 = payload.f().target_index.get();
                    let item: Item = player.get_carried_items().get_inventory().get(inv_index);
                    spell = self.spell_sanity_checks(payload.f().spell.get(), player, opcode);
                    if spell.is_null() {
                        return;
                    }
                    if !self.spell_success_check(player, &spell) {
                        return;
                    }
                    if spell.get_spell_type() == 3 || runecraft && (payload.f().spell.get() == Spells::CURSE || payload.f().spell.get() == Spells::ENFEEBLE) {
                        if item.is_null() {
                            player.reset_path();
                            return;
                        }
                        if item.get_noted() {
                            player.message(&s("Nothing interesting happens"));
                            return;
                        }
                        if player.get_world().get_server().get_plugin_handler().up::<IPluginHandler>().handle_plugin_3(SpellInvTrigger::CLASS, player, &arr!([player.obj(), inv_index.obj(), item.get_catalog_id().obj(), payload.f().spell.get().obj()])) {
                            return;
                        }
                        self.handle_item_cast_player_spelldef_spells_item(player, &spell, payload.f().spell.get(), &item);
                    }
                }
                OpcodeIn::CAST_ON_BOUNDARY => {
                    player.message(&s("@or1@This type of spell is not yet implemented."));
                }
                OpcodeIn::CAST_ON_SCENERY => {
                    let object_x: i32 = payload.f().target_coord.get().get_x();
                    let object_y: i32 = payload.f().target_coord.get().get_y();
                    spell = self.spell_sanity_checks(payload.f().spell.get(), player, opcode);
                    if spell.is_null() {
                        return;
                    }
                    if !self.spell_success_check(player, &spell) {
                        return;
                    }
                    let game_object: GameObject = player.get_view_area().get_game_object(&Point::location(object_x, object_y));
                    if game_object.is_null() {
                        return;
                    }
                    if player.get_world().get_server().get_plugin_handler().up::<IPluginHandler>().handle_plugin_3(SpellLocTrigger::CLASS, player, &arr!([player.obj(), game_object.obj(), spell.obj()])) {
                        return;
                    }
                    self.handle_charge_orb(player, &game_object, payload.f().spell.get(), &spell);
                }
                OpcodeIn::CAST_ON_GROUND_ITEM => {
                    let location: Point = Point::location(payload.f().target_coord.get().get_x(), payload.f().target_coord.get().get_y());
                    let item_id: i32 = payload.f().target_index.get();
                    spell = self.spell_sanity_checks(payload.f().spell.get(), player, opcode);
                    if spell.is_null() {
                        return;
                    }
                    if !self.spell_success_check(player, &spell) {
                        return;
                    }
                    let affected_item: GroundItem = player.get_view_area().get_visible_ground_item(item_id, &location, player);
                    if affected_item.is_null() {
                        return;
                    }
                    self.handle_item_cast(player, &spell, payload.f().spell.get(), &affected_item);
                }
                OpcodeIn::CAST_ON_LAND => {
                    let location_land: Point = Point::location(payload.f().target_coord.get().get_x(), payload.f().target_coord.get().get_y());
                    spell = self.spell_sanity_checks(payload.f().spell.get(), player, opcode);
                    if spell.is_null() {
                        return;
                    }
                    if !self.spell_success_check(player, &spell) {
                        return;
                    }
                    self.handle_ground_cast(player, &spell, payload.f().spell.get());
                }
                _ => {
                }
            }
        }
    }
    pub fn check_cast_on_player(&self, player: &Player, affected_player: &Player, spell_enum: Spells) -> bool {
        if player.get_duel().is_duel_active() && player.get_duel().get_duel_setting(1) {
            player.message(&s("Magic cannot be used during this duel!"));
            return true;
        }
        if player.within_range_entity_int(affected_player, 4) {
            player.reset_path();
        }
        return player.get_world().get_server().get_plugin_handler().up::<IPluginHandler>().handle_plugin_3(SpellPlayerTrigger::CLASS, player, &arr!([player.obj(), affected_player.obj(), spell_enum.obj()]));
    }
    pub fn check_cast_on_npc(&self, player: &Player, affected_npc: &Npc, spell: &SpellDef) -> bool {
        let interaction: NpcInteraction = NpcInteraction::NPC_CAST_SPELL;
        if affected_npc.get_id() == NpcId::DELRITH.id() {
            player.message(&s("Delrith can not be attacked without the Silverlight sword"));
            return true;
        }
        if affected_npc.get_id() == NpcId::LUCIEN_EDGE.id() && (player.get_quest_stage(ServerConstantsQuests::TEMPLE_OF_IKOV) == -1 || player.get_quest_stage(ServerConstantsQuests::TEMPLE_OF_IKOV) == -2) {
            player.message(&s("You have already completed this quest"));
            return true;
        }
        if affected_npc.get_id() == NpcId::LUCIEN_EDGE.id() && !player.get_carried_items().get_equipment().has_equipped(ItemId::PENDANT_OF_ARMADYL.id()) {
            at_once(Functions::npcsay(player, affected_npc, &arr!([s("I'm sure you don't want to attack me really"), s("I am your friend")])));
            Functions::mes(&arr!([s("You decide you don't want to attack Lucien really")]));
            at_once(Functions::delay_1(3));
            Functions::mes(&arr!([s("He is your friend")]));
            at_once(Functions::delay_1(3));
            return true;
        }
        if player.within_range_entity_int(affected_npc, 4) {
            player.reset_path();
        }
        if affected_npc.get_id() == NpcId::CHRONOZON.id() {
            if spell.get_name().contains(&s("blast")) {
                let elemental_type: Str = spell.get_name().split(&s(" ")).at(0).to_lower_case();
                player.message(&s("chronozon weakens"));
                if !player.get_attribute_2(&cat!("chronoz_", elemental_type), &Some(false)).unwrap() {
                    player.set_attribute(&cat!("chronoz_", elemental_type), &Object::from(true));
                }
            }
        }
        NpcInteraction::set_interactions(affected_npc, player, interaction);
        return player.get_world().get_server().get_plugin_handler().up::<IPluginHandler>().handle_plugin_3(SpellNpcTrigger::CLASS, player, &arr!([player.obj(), affected_npc.obj()]));
    }
    pub fn finalize_spell_no_message(&self, player: &Player, spell: &SpellDef) {
        SpellHandler::finalize_spell(player, spell, &null());
    }
    pub fn finalize_spell(player: &Player, spell: &SpellDef, message: &Str) {
        SpellHandler::finalize_spell_4(player, spell, message, true);
    }
    pub fn finalize_spell_4(player: &Player, spell: &SpellDef, message: &Str, give_exp: bool) {
        player.f().last_cast.set(System::current_time_millis());
        player.play_sound(&s("spellok"));
        if !message.is_null() {
            player.player_server_message(MessageType::QUEST, &(if message.trim().is_empty() { s("Cast spell successfully") } else { message.clone() }));
        }
        if give_exp {
            player.inc_exp(SpellHandler::get_magic_id(player, spell), spell.get_exp(), true);
        }
        player.set_cast_timer();
    }
    pub fn god_spell_object(&self, player: &Player, affected_mob: &Mob, spell_enum: Spells) {
        match spell_enum.checked() {
            Spells::CLAWS_OF_GUTHIX => {
                let guthix: GameObject = GameObject::new_5(&affected_mob.get_world(), &affected_mob.get_location(), 1142, 0, 0);
                player.get_world().register_game_object(&guthix);
                player.get_world().get_server().get_game_event_handler().add(&ObjectRemover::new(&player.get_world(), &guthix, 2));
            }
            Spells::SARADOMIN_STRIKE => {
                let sara: GameObject = GameObject::new_5(&affected_mob.get_world(), &affected_mob.get_location(), 1031, 0, 0);
                player.get_world().register_game_object(&sara);
                player.get_world().get_server().get_game_event_handler().add(&ObjectRemover::new(&player.get_world(), &sara, 2));
            }
            Spells::FLAMES_OF_ZAMORAK => {
                let zammy: GameObject = GameObject::new_5(&affected_mob.get_world(), &affected_mob.get_location(), 1036, 0, 0);
                player.get_world().register_game_object(&zammy);
                player.get_world().get_server().get_game_event_handler().add(&ObjectRemover::new(&player.get_world(), &zammy, 2));
            }
            Spells::CHARGE => {
                let charge: GameObject = GameObject::new_5(&affected_mob.get_world(), &affected_mob.get_location(), 1147, 0, 0);
                player.get_world().register_game_object(&charge);
                player.get_world().get_server().get_game_event_handler().add(&ObjectRemover::new(&player.get_world(), &charge, 2));
            }
            _ => {}
        }
        if spell_enum != Spells::CHARGE {
            let mut affects_stat: i32 = -1;
            if spell_enum == Spells::CLAWS_OF_GUTHIX {
                affects_stat = Skill::DEFENSE().get().id().unwrap();
            } else if spell_enum == Spells::SARADOMIN_STRIKE {
                affects_stat = Skill::PRAYER().get().id().unwrap();
            } else if spell_enum == Spells::FLAMES_OF_ZAMORAK {
                affects_stat = Skill::MAGIC().get().id().unwrap();
            }
            let mut lower_by: i32 = 0;
            if spell_enum != Spells::SARADOMIN_STRIKE {
                lower_by = 1 + (((affected_mob.get_skills().get_level(affects_stat) as f64) * 0.05) as i32);
            } else {
                lower_by = 1;
            }
            let new_stat: i32 = affected_mob.get_skills().get_level(affects_stat) - lower_by;
            if spell_enum != Spells::SARADOMIN_STRIKE {
                if affected_mob.get_skills().get_level(affects_stat) < affected_mob.get_skills().get_max_stat(affects_stat) {
                    let skill_name: Str = player.get_world().get_server().get_constants().get_skills().get_skill(affects_stat).get_long_name().to_lower_case();
                    player.player_server_message(MessageType::QUEST, &cat!("Your opponent already has weakened ", skill_name));
                    return;
                }
                if affected_mob.is_player() {
                    let aff: Player = affected_mob.cast::<Player>();
                    let skill_name: Str = if spell_enum == Spells::CLAWS_OF_GUTHIX { s("defence") } else { s("magic") };
                    aff.message(&Str::format(&s("Your %s has been reduced by the spell!"), &arr!([skill_name.obj()])));
                }
            }
            affected_mob.get_skills().set_level(affects_stat, new_stat);
        }
    }
    pub fn handle_ground_cast(&self, player: &Player, spell: &SpellDef, spell_enum: Spells) {
        match spell_enum.checked() {
            Spells::BONES_TO_BANANAS => {
                if !SpellHandler::check_and_remove_runes(player, spell) {
                    return;
                }
                let bone_count: i32 = player.get_carried_items().get_inventory().count_id_2(ItemId::BONES.id(), &Optional::of(&Some(false)));
                if bone_count == 0 {
                    player.message(&s("You aren't holding any bones!"));
                    return;
                }
                for i in 0..bone_count {
                    player.get_carried_items().remove(&player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(ItemId::BONES.id(), &Optional::of(&Some(false)))));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::BANANA.id()));
                }
                SpellHandler::finalize_spell(player, spell, &SpellHandler::DEFAULT);
            }
            Spells::CHARGE => {
                if !player.get_location().in_mage_arena() {
                    if !player.get_cache().has_key(&s("Flames of Zamorak_casts")) && !player.get_cache().has_key(&s("Saradomin strike_casts")) && !player.get_cache().has_key(&s("Claws of Guthix_casts")) || player.get_cache().has_key(&s("Saradomin strike_casts")) && player.get_cache().get_int(&s("Saradomin strike_casts")) < 100 || player.get_cache().has_key(&s("Flames of Zamorak_casts")) && player.get_cache().get_int(&s("Flames of Zamorak_casts")) < 100 || player.get_cache().has_key(&s("Claws of Guthix_casts")) && player.get_cache().get_int(&s("Claws of Guthix_casts")) < 100 {
                        player.message(&s("this spell can only be used in the mage arena"));
                        return;
                    }
                }
                if !player.get_view_area().get_game_object(&player.get_location()).is_null() {
                    player.message(&s("You can't charge power here, please move to a different area"));
                    return;
                }
                if !SpellHandler::check_and_remove_runes(player, spell) {
                    return;
                }
                player.message(&s("@gre@You feel charged with magic power"));
                player.add_charge((6 * 60000) as i64);
                player.get_cache().store_string_long(&s("charge_remaining"), (6 * 60000) as i64);
                self.god_spell_object(player, player, Spells::CHARGE);
                SpellHandler::finalize_spell(player, spell, &SpellHandler::DEFAULT);
                return;
            }
            _ => {}
        }
    }
    pub fn handle_item_cast_player_spelldef_spells_item(&self, player: &Player, spell: &SpellDef, spell_enum: Spells, affected_item: &Item) {
        match spell_enum.checked() {
            Spells::ENCHANT_LVL1_AMULET => {
                self.enchant_tier_one_jewelry(player, affected_item, spell);
            }
            Spells::CURSE | Spells::ENFEEBLE => {
                self.buff_talisman(player, affected_item, spell);
            }
            Spells::LOW_LEVEL_ALCHEMY => {
                self.low_level_alchemy(player, affected_item, spell);
            }
            Spells::ENCHANT_LVL2_AMULET => {
                self.enchant_tier_two_jewelry(player, affected_item, spell);
            }
            Spells::SUPERHEAT_ITEM => {
                self.superheat_item(player, affected_item, spell);
            }
            Spells::ENCHANT_LVL3_AMULET => {
                self.enchant_tier_three_jewelry(player, affected_item, spell);
            }
            Spells::HIGH_LEVEL_ALCHEMY => {
                self.high_level_alchemy(player, affected_item, spell);
            }
            Spells::ENCHANT_LVL4_AMULET => {
                self.enchant_tier_four_jewelry(player, affected_item, spell);
            }
            Spells::ENCHANT_LVL5_AMULET => {
                self.enchant_tier_five_jewelry(player, affected_item, spell);
            }
            _ => {}
        }
        if affected_item.is_wielded() {
            player.get_carried_items().get_equipment().unequip_item(&UnequipRequest::new_4(player, affected_item, UnequipRequestRequestType::CHECK_IF_EQUIPMENT_TAB, Some(false)));
        }
    }
    pub fn enchant_tier_one_jewelry(&self, player: &Player, affected_item: &Item, spell: &SpellDef) {
        if affected_item.get_catalog_id() == ItemId::SAPPHIRE_AMULET.id() {
            if !SpellHandler::check_and_remove_runes(player, spell) {
                return;
            }
            let mut item_id: i32 = 0;
            let mut jewelry_type: Str = s("");
            match ItemId::get_by_id(Some(affected_item.get_catalog_id())).checked() {
                ItemId::SAPPHIRE_AMULET => {
                    item_id = ItemId::SAPPHIRE_AMULET_OF_MAGIC.id();
                    jewelry_type = SpellHandler::AMULET;
                }
                ItemId::SAPPHIRE_CROWN => {
                    item_id = ItemId::CROWN_OF_DEW.id();
                    jewelry_type = SpellHandler::CROWN;
                }
                ItemId::SAPPHIRE_RING => {
                    item_id = ItemId::RING_OF_RECOIL.id();
                    jewelry_type = SpellHandler::RING;
                }
                ItemId::SAPPHIRE_NECKLACE => {
                    jewelry_type = SpellHandler::NECKLACE;
                }
                ItemId::OPAL_RING => {
                    item_id = ItemId::DWARVEN_RING.id();
                    jewelry_type = SpellHandler::RING;
                }
                _ => {}
            }
            if player.get_carried_items().remove(affected_item) == -1 {
                return;
            }
            player.get_carried_items().get_inventory().add(&Item::new(item_id));
            SpellHandler::finalize_spell(player, spell, &cat!("You succesfully enchant the ", jewelry_type));
        } else {
            player.player_server_message(MessageType::QUEST, &cat!("This spell can only be used on unenchanted sapphire ", s("amulets")));
        }
    }
    pub fn buff_talisman(&self, player: &Player, item: &Item, spell: &SpellDef) {
        let mut item = item.clone();
        let talismen: Array<i32> = arr!([ItemId::AIR_TALISMAN.id(), ItemId::MIND_TALISMAN.id(), ItemId::WATER_TALISMAN.id(), ItemId::EARTH_TALISMAN.id(), ItemId::FIRE_TALISMAN.id(), ItemId::BODY_TALISMAN.id(), ItemId::COSMIC_TALISMAN.id(), ItemId::CHAOS_TALISMAN.id(), ItemId::NATURE_TALISMAN.id(), ItemId::LAW_TALISMAN.id(), ItemId::DEATH_TALISMAN.id(), ItemId::BLOOD_TALISMAN.id()]);
        let curse: i32 = 9;
        let enfeeble: i32 = 44;
        let mut talisman_index: i32 = -1;
        {
            let mut i: i32 = 0;
            while i < talismen.len() {
                if item.get_catalog_id() == talismen.at(i) {
                    talisman_index = i;
                    break;
                }
                i += 1;
            }
        }
        if talisman_index == -1 || item.get_item_status().get_noted() {
            player.message(&s("Nothing interesting happens"));
            return;
        }
        if !SpellHandler::check_and_remove_runes(player, spell) {
            return;
        }
        item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(item.get_catalog_id(), &Optional::of(&Some(false))));
        if item.is_null() {
            return;
        }
        let mut new_talisman: Item = null();
        if spell.get_name().equals_ignore_case(&s("curse")) {
            new_talisman = Item::new(ItemId::CURSED_AIR_TALISMAN.id() + talisman_index);
        } else if spell.get_name().equals_ignore_case(&s("enfeeble")) {
            new_talisman = Item::new(ItemId::ENFEEBLED_AIR_TALISMAN.id() + talisman_index);
        }
        if new_talisman.is_null() {
            return;
        }
        if player.get_carried_items().remove(&item) == -1 {
            return;
        }
        player.get_carried_items().get_inventory().add(&new_talisman);
        SpellHandler::finalize_spell(player, spell, &cat!("You successfully cast ", spell.get_name(), " on the ", item.get_def(&player.get_world()).get_name()));
    }
    pub fn enchant_tier_two_jewelry(&self, player: &Player, affected_item: &Item, spell: &SpellDef) {
        if affected_item.get_catalog_id() == ItemId::EMERALD_AMULET.id() {
            if !SpellHandler::check_and_remove_runes(player, spell) {
                return;
            }
            let mut item_id: i32 = 0;
            let mut jewelry_type: Str = s("");
            match ItemId::get_by_id(Some(affected_item.get_catalog_id())).checked() {
                ItemId::EMERALD_AMULET => {
                    item_id = ItemId::EMERALD_AMULET_OF_PROTECTION.id();
                    jewelry_type = SpellHandler::AMULET;
                }
                ItemId::EMERALD_CROWN => {
                    item_id = ItemId::CROWN_OF_MIMICRY.id();
                    jewelry_type = SpellHandler::CROWN;
                }
                ItemId::EMERALD_RING => {
                    item_id = ItemId::RING_OF_SPLENDOR.id();
                    jewelry_type = SpellHandler::RING;
                }
                ItemId::EMERALD_NECKLACE => {
                    jewelry_type = SpellHandler::NECKLACE;
                }
                _ => {}
            }
            if player.get_carried_items().remove(affected_item) == -1 {
                return;
            }
            player.get_carried_items().get_inventory().add(&Item::new(item_id));
            SpellHandler::finalize_spell(player, spell, &cat!("You succesfully enchant the ", jewelry_type));
        } else {
            player.player_server_message(MessageType::QUEST, &cat!("This spell can only be used on unenchanted emerald ", s("amulets")));
        }
    }
    pub fn enchant_tier_three_jewelry(&self, player: &Player, affected_item: &Item, spell: &SpellDef) {
        if affected_item.get_catalog_id() == ItemId::RUBY_AMULET.id() {
            if !SpellHandler::check_and_remove_runes(player, spell) {
                return;
            }
            let mut item_id: i32 = 0;
            let mut jewelry_type: Str = s("");
            match ItemId::get_by_id(Some(affected_item.get_catalog_id())).checked() {
                ItemId::RUBY_AMULET => {
                    item_id = ItemId::RUBY_AMULET_OF_STRENGTH.id();
                    jewelry_type = SpellHandler::AMULET;
                }
                ItemId::RUBY_CROWN => {
                    item_id = ItemId::CROWN_OF_THE_ARTISAN.id();
                    jewelry_type = SpellHandler::CROWN;
                }
                ItemId::RUBY_RING => {
                    item_id = ItemId::RING_OF_FORGING.id();
                    jewelry_type = SpellHandler::RING;
                }
                ItemId::RUBY_NECKLACE => {
                    jewelry_type = SpellHandler::NECKLACE;
                }
                _ => {}
            }
            if player.get_carried_items().remove(affected_item) == -1 {
                return;
            }
            player.get_carried_items().get_inventory().add(&Item::new(item_id));
            SpellHandler::finalize_spell(player, spell, &cat!("You succesfully enchant the ", jewelry_type));
        } else {
            player.player_server_message(MessageType::QUEST, &cat!("This spell can only be used on unenchanted ruby ", s("amulets")));
        }
    }
    pub fn enchant_tier_four_jewelry(&self, player: &Player, affected_item: &Item, spell: &SpellDef) {
        if affected_item.get_catalog_id() == ItemId::DIAMOND_AMULET.id() {
            if !SpellHandler::check_and_remove_runes(player, spell) {
                return;
            }
            let mut item_id: i32 = 0;
            let mut jewelry_type: Str = s("");
            match ItemId::get_by_id(Some(affected_item.get_catalog_id())).checked() {
                ItemId::DIAMOND_AMULET => {
                    item_id = ItemId::DIAMOND_AMULET_OF_POWER.id();
                    jewelry_type = SpellHandler::AMULET;
                }
                ItemId::DIAMOND_CROWN => {
                    item_id = ItemId::CROWN_OF_THE_ITEMS.id();
                    jewelry_type = SpellHandler::CROWN;
                }
                ItemId::DIAMOND_RING => {
                    item_id = ItemId::RING_OF_LIFE.id();
                    jewelry_type = SpellHandler::RING;
                }
                ItemId::DIAMOND_NECKLACE => {
                    jewelry_type = SpellHandler::NECKLACE;
                }
                _ => {}
            }
            if player.get_carried_items().remove(affected_item) == -1 {
                return;
            }
            player.get_carried_items().get_inventory().add(&Item::new(item_id));
            SpellHandler::finalize_spell(player, spell, &cat!("You succesfully enchant the ", jewelry_type));
        } else {
            player.player_server_message(MessageType::QUEST, &cat!("This spell can only be used on unenchanted diamond ", s("amulets")));
        }
    }
    pub fn enchant_tier_five_jewelry(&self, player: &Player, affected_item: &Item, spell: &SpellDef) {
        if affected_item.get_catalog_id() == ItemId::UNENCHANTED_DRAGONSTONE_AMULET.id() {
            let mut item_id: i32 = 0;
            let mut jewelry_type: Str = s("");
            match ItemId::get_by_id(Some(affected_item.get_catalog_id())).checked() {
                ItemId::UNENCHANTED_DRAGONSTONE_AMULET => {
                    item_id = ItemId::DRAGONSTONE_AMULET.id();
                    jewelry_type = SpellHandler::AMULET;
                }
                ItemId::DRAGONSTONE_NECKLACE => {
                    jewelry_type = SpellHandler::NECKLACE;
                }
                _ => {}
            }
            if !SpellHandler::check_and_remove_runes(player, spell) {
                return;
            }
            if player.get_carried_items().remove(affected_item) == -1 {
                return;
            }
            player.get_carried_items().get_inventory().add(&Item::new(item_id));
            SpellHandler::finalize_spell(player, spell, &cat!("You succesfully enchant the ", jewelry_type));
        } else {
            player.player_server_message(MessageType::QUEST, &cat!("This spell can only be used on unenchanted dragonstone ", s("amulets")));
        }
    }
    pub fn low_level_alchemy(&self, player: &Player, affected_item: &Item, spell: &SpellDef) {
        if affected_item.get_catalog_id() == ItemId::COINS.id() {
            player.player_server_message(MessageType::QUEST, &s("That's already made of gold!"));
            return;
        }
        if affected_item.get_noted() {
            player.message(&s("You can't alch noted items"));
            return;
        }
        if !SpellHandler::check_and_remove_runes(player, spell) {
            return;
        }
        if affected_item.get_catalog_id() == ItemId::ANA_IN_A_BARREL.id() {
            player.message(&s("@gre@Ana: Don't you start casting spells on me!"));
            self.finalize_spell_no_message(player, spell);
        } else {
            if player.get_carried_items().remove(&Item::new_int_int(affected_item.get_catalog_id(), affected_item.get_amount())) == -1 {
                return;
            }
            let value: i32 = ((affected_item.get_def(&player.get_world()).get_default_price() as f64) * 0.4 * (affected_item.get_amount() as f64)) as i32;
            player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::COINS.id(), value));
            SpellHandler::finalize_spell(player, spell, &s("Alchemy spell successful"));
        }
    }
    pub fn high_level_alchemy(&self, player: &Player, affected_item: &Item, spell: &SpellDef) {
        if affected_item.get_catalog_id() == ItemId::COINS.id() {
            player.player_server_message(MessageType::QUEST, &s("That's already made of gold!"));
            return;
        }
        if affected_item.get_noted() {
            player.message(&s("You can't alch noted items"));
            return;
        }
        if !SpellHandler::check_and_remove_runes(player, spell) {
            return;
        }
        if affected_item.get_catalog_id() == ItemId::ANA_IN_A_BARREL.id() {
            player.message(&s("@gre@Ana: Don't you start casting spells on me!"));
            self.finalize_spell_no_message(player, spell);
        } else {
            if player.get_carried_items().remove(&Item::new_int_int(affected_item.get_catalog_id(), affected_item.get_amount())) == -1 {
                return;
            }
            let value: i32 = ((affected_item.get_def(&player.get_world()).get_default_price() as f64) * 0.6 * (affected_item.get_amount() as f64)) as i32;
            player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::COINS.id(), value));
            SpellHandler::finalize_spell(player, spell, &s("Alchemy spell successful"));
        }
    }
    pub fn superheat_item(&self, player: &Player, affected_item: &Item, spell: &SpellDef) {
        let mut smelting_def: ItemSmeltingDef = affected_item.get_smelting_def(&player.get_world());
        if smelting_def.is_null() || affected_item.get_catalog_id() == ItemId::COAL.id() {
            player.player_server_message(MessageType::QUEST, &s("This spell can only be used on ore"));
            return;
        }
        for req_ore in smelting_def.get_req_ores().each() {
            if player.get_carried_items().get_inventory().count_id(req_ore.get_id()) < req_ore.get_amount() {
                if affected_item.get_catalog_id() == ItemId::IRON_ORE.id() {
                    smelting_def = player.get_world().get_server().get_entity_handler().get_item_smelting_def(9999);
                    break;
                }
                if affected_item.get_catalog_id() == ItemId::TIN_ORE.id() || affected_item.get_catalog_id() == ItemId::COPPER_ORE.id() {
                    player.player_server_message(MessageType::QUEST, &cat!("You also need some ", if affected_item.get_catalog_id() == ItemId::TIN_ORE.id() { s("copper") } else { s("tin") }, " to make bronze"));
                    return;
                }
                player.player_server_message(MessageType::QUEST, &cat!("You need ", req_ore.get_amount(), " heaps of ", player.get_world().get_server().get_entity_handler().get_item_def(req_ore.get_id()).get_name().to_lower_case(), " to smelt ", affected_item.get_def(&player.get_world()).get_name().to_lower_case().replace_all(&s("ore"), &s(""))));
                return;
            }
        }
        if player.get_skills().get_level(Skill::SMITHING().get().id().unwrap()) < smelting_def.get_req_level() {
            player.player_server_message(MessageType::QUEST, &cat!("You need to be at least level-", smelting_def.get_req_level(), " smithing to smelt ", player.get_world().get_server().get_entity_handler().get_item_def(smelting_def.f().bar_id.get()).get_name().to_lower_case().replace_all(&s("bar"), &s(""))));
            return;
        }
        if !SpellHandler::check_and_remove_runes(player, spell) {
            return;
        }
        let bar: Item = Item::new(smelting_def.get_bar_id());
        if player.get_carried_items().remove(affected_item) == -1 {
            return;
        }
        for req_ore in smelting_def.get_req_ores().each() {
            let mut to_use: i32 = req_ore.get_amount();
            if req_ore.get_id() == ItemId::COAL.id() && SkillCapes::should_activate(player, ItemId::SMITHING_CAPE) {
                to_use = req_ore.get_amount() / 2;
                player.message(&s("You heat the ore using half the usual amount of coal"));
            }
            {
                let mut i: i32 = 0;
                while i < to_use {
                    player.get_carried_items().remove(&Item::new(req_ore.get_id()));
                    i += 1;
                }
            }
        }
        player.player_server_message(MessageType::QUEST, &cat!("You make a bar of ", bar.get_def(&player.get_world()).get_name().replace(&s("bar"), &s("")).to_lower_case()));
        player.get_carried_items().get_inventory().add(&bar);
        player.inc_exp(Skill::SMITHING().get().id().unwrap(), smelting_def.get_exp(), true);
        self.finalize_spell_no_message(player, spell);
    }
    pub fn handle_item_cast(&self, player: &Player, spell: &SpellDef, spell_enum: Spells, affected_item: &GroundItem) {
        player.set_walk_to_action(&SpellHandlerWalkToPointAction1::new(self, affected_item, spell_enum, spell, player, &affected_item.get_location(), 4));
    }
    pub fn handle_mob_cast(&self, player: &Player, affected_mob: &Mob, spell_enum: Spells, spell_type: i32) {
        if player.get_duel().is_duel_active() && affected_mob.is_player() {
            let aff: Player = affected_mob.cast::<Player>();
            if !player.get_duel().get_duel_recipient().get_username().to_lower_case().equals(&aff.get_username().to_lower_case()) {
                return;
            }
        }
        if !PathValidation::check_path(&player.get_world(), &player.get_location(), &affected_mob.get_location()) {
            player.player_server_message(MessageType::QUEST, &s("I can't get a clear shot from here"));
            player.reset_path();
            return;
        }
        if affected_mob.is_player() {
            let other: Player = affected_mob.cast::<Player>();
            let is_in_pk_zone: bool = player.get_location().in_wilderness();
            if is_in_pk_zone && !other.can_be_reattacked() {
                player.reset_path();
                player.reset_ran_away_timer();
                return;
            }
            if is_in_pk_zone && !player.can_be_reattacked() {
                player.reset_path();
                return;
            }
        }
        if !player.within_range_entity_int(affected_mob, 4) && player.in_combat() {
            return;
        }
        player.set_following(affected_mob);
        player.set_walk_to_action(&SpellHandlerWalkToMobAction1::new(self, affected_mob, spell_enum, player, player, affected_mob, 4, false, ActionType::ATTACKMAGIC));
    }
    pub fn is_boost_spell(&self, player: &Player, spell_enum: Spells) -> bool {
        return spell_enum == Spells::THICK_SKIN || spell_enum == Spells::BURST_OF_STRENGTH || spell_enum == Spells::CAMOFLAUGE || spell_enum == Spells::ROCK_SKIN;
    }
    pub fn can_teleport(&self, player: &Player, spell: &SpellDef, spell_enum: Spells) -> bool {
        let mut can_teleport: bool = true;
        if player.get_location().wilderness_level() >= 20 || player.get_location().is_in_fisher_king_realm() || player.get_location().is_inside_grand_tree_ground() || player.get_location().in_mod_room() && !player.is_admin() {
            player.message(&s("A mysterious force blocks your teleport spell!"));
            player.message(&s("You can't use teleport after level 20 wilderness"));
            can_teleport = false;
        } else if player.get_carried_items().get_inventory().count_id(ItemId::ANA_IN_A_BARREL.id()) > 0 {
            Functions::mes(&arr!([s("You can't teleport while holding Ana,")]));
            at_once(Functions::delay_1(3));
            Functions::mes(&arr!([s("It's just too difficult to concentrate.")]));
            at_once(Functions::delay_1(3));
            can_teleport = false;
        } else if !player.get_cache().has_key(&s("ardougne_scroll")) && spell_enum == Spells::ARDOUGNE_TELEPORT {
            player.message(&s("You don't know how to cast this spell yet"));
            player.message(&s("You need to do the plague city quest"));
            can_teleport = false;
        } else if !player.get_cache().has_key(&s("watchtower_scroll")) && spell_enum == Spells::WATCHTOWER_TELEPORT {
            player.message(&s("You cannot cast this spell"));
            player.message(&s("You need to finish the watchtower quest first"));
            can_teleport = false;
        }
        if player.get_location().in_mod_room() {
            can_teleport = false;
        }
        return can_teleport;
    }
    pub fn handle_teleport(&self, player: &Player, spell: &SpellDef, spell_enum: Spells) {
        if !SpellHandler::check_and_remove_runes(player, spell) {
            return;
        }
        if player.get_location().in_karamja() || player.get_location().in_brimhaven() {
            while player.get_carried_items().get_inventory().count_id(ItemId::KARAMJA_RUM.id()) > 0 {
                player.get_carried_items().remove(&Item::new(ItemId::KARAMJA_RUM.id()));
            }
        }
        if player.get_carried_items().has_catalog_id(ItemId::KARAMJA_RUM.id()) && player.get_location().in_karamja() {
            player.get_carried_items().remove(&Item::new(ItemId::KARAMJA_RUM.id()));
        }
        if player.get_carried_items().has_catalog_id(ItemId::PLAGUE_SAMPLE.id()) {
            player.message(&s("the plague sample is too delicate..."));
            player.message(&s("it disintegrates in the crossing"));
            while player.get_carried_items().get_inventory().count_id(ItemId::PLAGUE_SAMPLE.id()) > 0 {
                player.get_carried_items().remove(&Item::new(ItemId::PLAGUE_SAMPLE.id()));
            }
        }
        match spell_enum.checked() {
            Spells::VARROCK_TELEPORT => {
                player.teleport_3(120, 504, true);
            }
            Spells::LUMBRIDGE_TELEPORT => {
                player.teleport_3(120, 648, true);
            }
            Spells::FALADOR_TELEPORT => {
                player.teleport_3(312, 552, true);
            }
            Spells::CAMELOT_TELEPORT => {
                player.teleport_3(456, 456, true);
            }
            Spells::ARDOUGNE_TELEPORT => {
                player.teleport_3(588, 621, true);
            }
            Spells::WATCHTOWER_TELEPORT => {
                player.teleport_3(493, 3525, true);
            }
            _ => {
            }
        }
        self.finalize_spell_no_message(player, spell);
    }
    pub fn handle_boost(&self, player: &Player, spell: &SpellDef, spell_enum: Spells) {
        match spell_enum.checked() {
            Spells::BURST_OF_STRENGTH | Spells::CAMOFLAUGE | Spells::ROCK_SKIN | Spells::THICK_SKIN => {
                let mut raises_by: f64 = 0.0;
                let mut affected_stat: i32 = -1;
                if spell_enum == Spells::BURST_OF_STRENGTH {
                    raises_by = 0.05;
                    affected_stat = Skill::STRENGTH().get().id().unwrap();
                } else if spell_enum == Spells::THICK_SKIN {
                    raises_by = 0.05;
                    affected_stat = Skill::DEFENSE().get().id().unwrap();
                } else if spell_enum == Spells::ROCK_SKIN {
                    raises_by = 0.1;
                    affected_stat = Skill::DEFENSE().get().id().unwrap();
                } else if spell_enum == Spells::CAMOFLAUGE {
                    affected_stat = Skill::NONE().get().id().unwrap();
                }
                if !SpellHandler::check_and_remove_runes(player, spell) {
                    return;
                }
                if affected_stat != Skill::NONE().get().id().unwrap() {
                    let base_stat: i32 = if player.get_skills().get_level(affected_stat) > player.get_skills().get_max_stat(affected_stat) { player.get_skills().get_max_stat(affected_stat) } else { player.get_skills().get_level(affected_stat) };
                    let new_stat: i32 = base_stat + DataConversions::round_up((player.get_skills().get_max_stat(affected_stat) as f64) * raises_by);
                    let send_update: bool = player.get_client_limitations().f().supports_skill_update.get();
                    if new_stat > player.get_skills().get_level(affected_stat) {
                        player.get_skills().set_level_3(affected_stat, new_stat, send_update);
                        if !send_update {
                            player.get_skills().send_update_all();
                        }
                    }
                }
                SpellHandler::finalize_spell(player, spell, &SpellHandler::DEFAULT);
                return;
            }
            _ => {}
        }
    }
    pub fn handle_charge_orb(&self, player: &Player, game_object: &GameObject, spell_enum: Spells, spell: &SpellDef) {
        let mut charged_orb: i32 = ItemId::NOTHING.id();
        match spell_enum.checked() {
            Spells::CHARGE_AIR_ORB => {
                if game_object.get_id() == 303 {
                    charged_orb = ItemId::AIR_ORB.id();
                } else {
                    player.player_server_message(MessageType::QUEST, &s("This spell can only be used on air obelisks"));
                }
            }
            Spells::CHARGE_WATER_ORB => {
                if game_object.get_id() == 300 {
                    charged_orb = ItemId::WATER_ORB.id();
                } else {
                    player.player_server_message(MessageType::QUEST, &s("This spell can only be used on water obelisks"));
                }
            }
            Spells::CHARGE_EARTH_ORB => {
                if game_object.get_id() == 304 {
                    charged_orb = ItemId::EARTH_ORB.id();
                } else {
                    player.player_server_message(MessageType::QUEST, &s("This spell can only be used on earth obelisks"));
                }
            }
            Spells::CHARGE_FIRE_ORB => {
                if game_object.get_id() == 301 {
                    charged_orb = ItemId::FIRE_ORB.id();
                } else {
                    player.player_server_message(MessageType::QUEST, &s("This spell can only be used on fire obelisks"));
                }
            }
            _ => {}
        }
        if charged_orb == ItemId::NOTHING.id() {
            return;
        }
        if !SpellHandler::check_and_remove_runes(player, spell) {
            return;
        }
        player.get_carried_items().get_inventory().add(&Item::new(charged_orb));
        player.f().last_cast.set(System::current_time_millis());
        player.play_sound(&s("spellok"));
        player.player_server_message(MessageType::QUEST, &s("You succesfully charge the orb"));
        player.inc_exp(SpellHandler::get_magic_id(player, spell), spell.get_exp(), true);
        player.set_cast_timer();
    }
}

class! {
    pub SpellHandlerWalkToPointAction1(SpellHandlerWalkToPointAction1Fields): WalkToPointAction, "com.openrsc.server.net.rsc.handlers.SpellHandler$1" [] {
        outer: SpellHandler,
        c_affected_item: GroundItem,
        c_spell_enum: Spells,
        c_spell: SpellDef,
    }
    methods {
        WALK_TO_ACTION_EXECUTE_INTERNAL: fn(&Obj) = |this| SpellHandlerWalkToPointAction1::of(this).execute_internal();
    }
}

impl SpellHandlerWalkToPointAction1 {
    pub fn new(outer: &SpellHandler, c_affected_item: &GroundItem, c_spell_enum: Spells, c_spell: &SpellDef, owner: &Player, action_location: &Point, radius: i32) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_affected_item.set(c_affected_item.clone());
        this.f().c_spell_enum.set(c_spell_enum);
        this.f().c_spell.set(c_spell.clone());
        this.init(owner, action_location, radius);
        this
    }
    pub fn init(&self, owner: &Player, action_location: &Point, radius: i32) {
        WalkToPointAction::init(self, owner, action_location, radius);
    }
    pub fn execute_internal(&self) {
        self.get_player().reset_path();
        if !SpellHandler::can_cast(&self.get_player()) || self.get_player().get_view_area().get_visible_ground_item(self.f().c_affected_item.get().get_id(), &self.get_location(), &self.get_player()).is_null() || self.f().c_affected_item.get().is_removed() {
            return;
        }
        if !PathValidation::check_path(&self.get_player().get_world(), &self.get_player().get_location(), &self.f().c_affected_item.get().get_location()) {
            self.get_player().player_server_message(MessageType::QUEST, &s("I can't see the object from here"));
            self.get_player().reset_path();
            return;
        }
        self.get_player().reset_all_except_dueling();
        match self.f().c_spell_enum.get().checked() {
            Spells::TELEKINETIC_GRAB => {
                if self.f().c_affected_item.get().is_invisible_to_player(&self.get_player()) {
                    return;
                }
                let ungrabbable_arr: Array<i32> = arr!([ItemId::SCYTHE.id(), ItemId::BUNNY_EARS.id(), ItemId::ORB_OF_LIGHT_WHITE.id(), ItemId::ORB_OF_LIGHT_BLUE.id(), ItemId::ORB_OF_LIGHT_PINK.id(), ItemId::ORB_OF_LIGHT_YELLOW.id(), ItemId::KARDIA_CAT.id(), ItemId::ZAMORAK_CAPE.id(), ItemId::SARADOMIN_CAPE.id(), ItemId::GUTHIX_CAPE.id(), ItemId::HOLY_GRAIL.id(), ItemId::LARGE_COG_BLUE.id(), ItemId::LARGE_COG_BLACK.id(), ItemId::LARGE_COG_RED.id(), ItemId::LARGE_COG_PURPLE.id(), ItemId::STAFF_OF_ARMADYL.id(), ItemId::ICE_ARROWS.id(), ItemId::RED_FIREBIRD_FEATHER.id(), ItemId::BALL.id(), ItemId::QUEST_SKULL.id()]);
                let ungrabbables: List<Option<i32>> = List::<Option<i32>>::new();
                for item in ungrabbable_arr.each() {
                    ungrabbables.add(&Some(item));
                }
                let ground_item_id: i32 = self.f().c_affected_item.get().get_id();
                let ground_item_x: i32 = self.f().c_affected_item.get().get_x();
                let ground_item_y: i32 = self.f().c_affected_item.get().get_y();
                let is_legends_quest_gem: bool = ground_item_id == ItemId::OPAL.id() && ground_item_x == 471 && ground_item_y == 3722 || ground_item_id == ItemId::EMERALD.id() && ground_item_x == 474 && ground_item_y == 3730 || ground_item_id == ItemId::RUBY.id() && ground_item_x == 471 && ground_item_y == 3734 || ground_item_id == ItemId::DIAMOND.id() && ground_item_x == 466 && ground_item_y == 3739 || ground_item_id == ItemId::SAPPHIRE.id() && ground_item_x == 460 && ground_item_y == 3737 || ground_item_id == ItemId::RED_TOPAZ.id() && ground_item_x == 464 && ground_item_y == 3730 || ground_item_id == ItemId::JADE.id() && ground_item_x == 469 && ground_item_y == 3728;
                if is_legends_quest_gem {
                    return;
                }
                if self.f().c_affected_item.get().get_id() == ItemId::PRESENT.id() {
                    return;
                } else if ungrabbables.contains(&Some(self.f().c_affected_item.get().get_id())) {
                    self.get_player().player_server_message(MessageType::QUEST, &s("I can't use telekinetic grab on this object"));
                    return;
                }
                if !self.get_player().get_world().is_telegrab_enabled() {
                    self.get_player().message(&s("Telegrab has been disabled"));
                    return;
                }
                if self.f().c_affected_item.get().get_location().is_in_seers_party_hall_upstairs() {
                    self.get_player().message(&s("You can't cast this spell within the vicinity of the party hall"));
                    return;
                }
                if self.f().c_affected_item.get().get_location().is_in_watchtower_pedestal() {
                    self.get_player().player_server_message(MessageType::QUEST, &s("I can't see the object from here"));
                    return;
                }
                if self.f().c_affected_item.get().get_id() == ItemId::A_BLUE_WIZARDS_HAT.id() {
                    self.get_player().message(&s("The spell fizzles as the magical hat resists your spell."));
                    return;
                }
                if self.f().c_affected_item.get().get_id() == ItemId::GERTRUDES_CAT.id() {
                    self.get_player().message(&s("I can't use telekinetic grab on the cat"));
                    return;
                }
                if self.f().c_affected_item.get().get_id() == ItemId::ANA_IN_A_BARREL.id() {
                    self.get_player().message(&s("I can't use telekinetic grab on Ana"));
                    return;
                }
                if self.f().c_affected_item.get().get_id() == ItemId::COINS.id() && self.f().c_affected_item.get().get_location().obj().equals(&Point::new(358, 3626).obj()) {
                    self.get_player().message(&s("The coins turn to dust in your inventory..."));
                    return;
                }
                if self.f().c_affected_item.get().get_location().in_bounds(97, 1428, 106, 1440) {
                    self.get_player().message(&s("Telekinetic grab cannot be used in here"));
                    return;
                }
                if !self.f().c_affected_item.get().belongs_to(&self.get_player()) && self.f().c_affected_item.get().get_attribute_2(&s("isTransferIronmanItem"), &Some(false)).unwrap() {
                    self.get_player().message(&s("That belongs to a Transfer Ironman player."));
                    return;
                }
                if CertUtil::is_cert(self.f().c_affected_item.get().get_id()) && self.get_player().get_cert_opt_out() && self.f().c_affected_item.get().get_owner_username_hash() != 0 && !self.f().c_affected_item.get().belongs_to(&self.get_player()) {
                    self.get_player().message(&s("You have opted out of taking certs that other players have dropped."));
                    return;
                }
                if self.f().c_affected_item.get().is_removed() {
                    return;
                }
                if !SpellHandler::check_and_remove_runes(&self.get_player(), &self.f().c_spell.get()) {
                    return;
                }
                ActionSender::send_tele_bubble(&self.get_player(), self.get_location().get_x(), self.get_location().get_y(), true);
                for player in self.get_player().get_view_area().get_players_in_view().each() {
                    ActionSender::send_tele_bubble(&player, self.get_location().get_x(), self.get_location().get_y(), true);
                }
                self.get_player().get_world().unregister_item(&self.f().c_affected_item.get());
                SpellHandler::finalize_spell(&self.get_player(), &self.f().c_spell.get(), &s("Spell successful"));
                let item: Item = Item::new_3(self.f().c_affected_item.get().get_id(), self.f().c_affected_item.get().get_amount(), self.f().c_affected_item.get().get_noted());
                if self.f().c_affected_item.get().get_owner_username_hash() == 0 || self.f().c_affected_item.get().get_attribute_2(&s("npcdrop"), &Some(false)).unwrap() {
                    item.set_attribute(&s("npcdrop"), &Object::from(true));
                }
                self.get_player().get_carried_items().get_inventory().add(&item);
            }
            _ => {}
        }
    }
}

class! {
    pub SpellHandlerWalkToMobAction1(SpellHandlerWalkToMobAction1Fields): WalkToMobAction, "com.openrsc.server.net.rsc.handlers.SpellHandler$2" [] {
        outer: SpellHandler,
        c_affected_mob: Mob,
        c_spell_enum: Spells,
        c_player: Player,
    }
    methods {
        WALK_TO_ACTION_EXECUTE_INTERNAL: fn(&Obj) = |this| SpellHandlerWalkToMobAction1::of(this).execute_internal();
    }
}

impl SpellHandlerWalkToMobAction1 {
    pub fn new(outer: &SpellHandler, c_affected_mob: &Mob, c_spell_enum: Spells, c_player: &Player, owner: &Player, mob: &Mob, radius: i32, ignore_projectile_allowed: bool, action_type: ActionType) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_affected_mob.set(c_affected_mob.clone());
        this.f().c_spell_enum.set(c_spell_enum);
        this.f().c_player.set(c_player.clone());
        this.init(owner, mob, radius, ignore_projectile_allowed, action_type);
        this
    }
    pub fn init(&self, owner: &Player, mob: &Mob, radius: i32, ignore_projectile_allowed: bool, action_type: ActionType) {
        WalkToMobAction::init_5(self, owner, mob, radius, ignore_projectile_allowed, action_type);
    }
    pub fn execute_internal(&self) {
        if !PathValidation::check_path(&self.get_player().get_world(), &self.get_player().get_location(), &self.f().c_affected_mob.get().get_location()) {
            self.get_player().player_server_message(MessageType::QUEST, &s("I can't get a clear shot from here"));
            self.get_player().reset_path();
            return;
        }
        self.get_player().reset_following();
        self.get_player().reset_path();
        let spell: SpellDef = self.get_player().get_world().get_server().get_entity_handler().get_spell_def(self.f().c_spell_enum.get());
        if !SpellHandler::can_cast(&self.get_player()) || self.f().c_affected_mob.get().get_skills().get_level(Skill::HITS().get().id().unwrap()) <= 0 {
            self.get_player().reset_path();
            return;
        }
        if !self.get_player().check_attack(&self.f().c_affected_mob.get(), true) && self.f().c_affected_mob.get().is_player() {
            self.get_player().reset_path();
            return;
        }
        if !self.get_player().check_attack(&self.f().c_affected_mob.get(), true) && self.f().c_affected_mob.get().is_npc() {
            let in_combat: bool = self.get_player().in_combat();
            let is_right_mob: bool = Functions::in_array(self.f().c_affected_mob.get().get_id(), &arr!([NpcId::SHAPESHIFTER_SPIDER.id(), NpcId::SHAPESHIFTER_BEAR.id(), NpcId::SHAPESHIFTER_WOLF.id(), NpcId::THRANTAX.id(), NpcId::GUARDIAN_OF_ARMADYL_FEMALE.id(), NpcId::GUARDIAN_OF_ARMADYL_MALE.id(), NpcId::OGRE_TRADER_FOOD.id(), NpcId::OGRE_TRADER_ROCKCAKE.id(), NpcId::OGRE_TRADER_FOOD.id(), NpcId::CITY_GUARD.id(), NpcId::TOBAN.id()]));
            let should_cast_spell: bool = in_combat && is_right_mob;
            if !should_cast_spell {
                self.get_player().message(&s("I can't attack that"));
                self.get_player().reset_path();
                return;
            }
        }
        let mut set_chasing: bool = true;
        let mut necessary_runes: Set<Entry<Option<i32>, Option<i32>>> = null();
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            necessary_runes = SpellHandler::check_spell_runes(&self.f().c_player.get(), &spell, true);
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                if thrown.is_a("SpellFailureException") {
                    let re = thrown;
                    self.get_player().reset_path();
                    return;
                } else { throw(thrown) }
            }
        }
        let cape_activated: bool = necessary_runes.is_null();
        if self.f().c_affected_mob.get().is_npc() {
            let n: Npc = self.f().c_affected_mob.get().cast::<Npc>();
            if n.get_id() == NpcId::DRAGON.id() || n.get_id() == NpcId::KING_BLACK_DRAGON.id() {
                self.get_player().player_server_message(MessageType::QUEST, &s("The dragon breathes fire at you"));
                let mut percentage: i32 = 20;
                let mut fire_damage: i32 = 0;
                if self.get_player().get_carried_items().get_equipment().has_equipped(ItemId::ANTI_DRAGON_BREATH_SHIELD.id()) {
                    if n.get_id() == NpcId::DRAGON.id() {
                        percentage = 10;
                    } else if n.get_id() == NpcId::KING_BLACK_DRAGON.id() {
                        percentage = 4;
                    } else {
                        percentage = 0;
                    }
                    self.get_player().player_server_message(MessageType::QUEST, &s("Your shield prevents some of the damage from the flames"));
                }
                fire_damage = f64::floor(((Functions::get_current_level(&self.get_player(), Skill::HITS().get().id().unwrap()) * percentage) as f64) / 100.0) as i32;
                self.get_player().damage(fire_damage);
                if n.get_id() == NpcId::KING_BLACK_DRAGON.id() {
                    let new_level: i32 = Functions::get_current_level(&self.get_player(), Skill::RANGED().get().id().unwrap()) - Formulae::get_levels_to_reduce_attack_kbd(&self.get_player());
                    self.get_player().get_skills().set_level(Skill::RANGED().get().id().unwrap(), new_level);
                }
            } else if Functions::in_array_object_objects(&n.get_id().obj(), &arr!([NpcId::KOLODION_HUMAN.id().obj(), NpcId::KOLODION_OGRE.id().obj(), NpcId::KOLODION_SPIDER.id().obj(), NpcId::KOLODION_SOULESS.id().obj(), NpcId::KOLODION_DEMON.id().obj(), NpcId::BATTLE_MAGE_GUTHIX.id().obj(), NpcId::BATTLE_MAGE_ZAMORAK.id().obj(), NpcId::BATTLE_MAGE_SARADOMIN.id().obj()])) && self.get_player().get_location().in_mage_arena() {
                set_chasing = false;
                self.get_player().set_attribute(&s("maged_kolodion"), &Object::from(true));
            }
            if self.f().c_spell_enum.get() == Spells::FEAR {
                set_chasing = false;
            }
        }
        self.get_player().reset_all_except_dueling();
        let entity_type: EntityEntityType = if WalkToMobAction::f(self).mob.get().is_player() { EntityEntityType::PLAYER } else { EntityEntityType::NPC };
        let mut is_claws: bool = false;
        match self.f().c_spell_enum.get().checked() {
            Spells::FEAR => {
                self.get_player().player_server_message(MessageType::QUEST, &s("This world does not support fear spell"));
                return;
            }
            Spells::CONFUSE_R => {
                let reduce_by: f64 = 0.02;
                let stats: Array<i32> = arr!([Skill::ATTACK().get().id().unwrap(), Skill::DEFENSE().get().id().unwrap()]);
                for affected_stat in stats.each() {
                    if self.f().c_affected_mob.get().get_skills().get_level(affected_stat) < self.f().c_affected_mob.get().get_skills().get_max_stat(affected_stat) {
                        self.get_player().player_server_message(MessageType::QUEST, &s("Your opponent already has weakened stats"));
                        return;
                    }
                }
                if !SpellHandler::check_and_remove_runes_3(&self.get_player(), &spell, Some(cape_activated)) {
                    return;
                }
                self.get_player().get_world().get_server().get_game_event_handler().add(&SpellHandlerCustomProjectileEvent2::new(self, &stats, &self.f().c_affected_mob.get(), reduce_by, &self.get_player().get_world(), &self.get_player(), &self.f().c_affected_mob.get(), 1, set_chasing));
                SpellHandler::finalize_spell(&self.get_player(), &spell, &SpellHandler::DEFAULT);
                return;
            }
            Spells::CONFUSE | Spells::WEAKEN | Spells::CURSE | Spells::VULNERABILITY | Spells::ENFEEBLE | Spells::STUN => {
                let mut lowers_by: f64 = 0.0;
                let mut affects_stat: i32 = -1;
                let mut message: Str = null();
                if self.f().c_spell_enum.get() == Spells::CONFUSE {
                    lowers_by = 0.05;
                    affects_stat = Skill::ATTACK().get().id().unwrap();
                    message = s("Your attack has been reduced by a confuse spell!");
                } else if self.f().c_spell_enum.get() == Spells::WEAKEN {
                    lowers_by = 0.05;
                    affects_stat = Skill::STRENGTH().get().id().unwrap();
                    message = s("Your strength has been reduced by a weaken spell!");
                } else if self.f().c_spell_enum.get() == Spells::CURSE {
                    lowers_by = 0.05;
                    affects_stat = Skill::DEFENSE().get().id().unwrap();
                    message = s("Your defense has been reduced by a curse spell!");
                } else if self.f().c_spell_enum.get() == Spells::VULNERABILITY {
                    lowers_by = 0.1;
                    affects_stat = Skill::DEFENSE().get().id().unwrap();
                    message = s("Your defense has been reduced by a vulnerability spell!");
                } else if self.f().c_spell_enum.get() == Spells::ENFEEBLE {
                    lowers_by = 0.1;
                    affects_stat = Skill::STRENGTH().get().id().unwrap();
                    message = s("Your strength has been reduced by an enfeeble spell!");
                } else if self.f().c_spell_enum.get() == Spells::STUN {
                    lowers_by = 0.1;
                    affects_stat = Skill::ATTACK().get().id().unwrap();
                    message = s("Your attack has been reduced by a stun spell!");
                } else {
                    message = s("Undefined spell");
                }
                let lower_by: i32 = f64::ceil((self.f().c_affected_mob.get().get_skills().get_level(affects_stat) as f64) * lowers_by) as i32;
                let new_stat: i32 = self.f().c_affected_mob.get().get_skills().get_level(affects_stat) - lower_by;
                if self.f().c_affected_mob.get().get_skills().get_level(affects_stat) < self.f().c_affected_mob.get().get_skills().get_max_stat(affects_stat) {
                    let skill_name: Str = self.get_player().get_world().get_server().get_constants().get_skills().get_skill(affects_stat).get_long_name().to_lower_case();
                    self.get_player().player_server_message(MessageType::QUEST, &cat!("Your opponent already has weakened ", skill_name));
                    return;
                }
                if !SpellHandler::check_and_remove_runes_3(&self.get_player(), &spell, Some(cape_activated)) {
                    return;
                }
                let stat: i32 = affects_stat;
                self.get_player().get_world().get_server().get_game_event_handler().add(&SpellHandlerCustomProjectileEvent3::new(self, &self.f().c_affected_mob.get(), stat, new_stat, &message, &self.get_player().get_world(), &self.get_player(), &self.f().c_affected_mob.get(), 1, set_chasing));
                SpellHandler::finalize_spell(&self.get_player(), &spell, &SpellHandler::DEFAULT);
                return;
            }
            Spells::CRUMBLE_UNDEAD => {
                if self.f().c_affected_mob.get().is_player() {
                    self.get_player().message(&s("You can not use this spell on a Player"));
                    return;
                }
                let n: Npc = self.f().c_affected_mob.get().cast::<Npc>();
                let npc_name: Str = n.get_def().get_name().to_lower_case();
                let is_crumble_target: bool = npc_name.contains(&s("skeleton")) || npc_name.contains(&s("zombie")) || npc_name.contains(&s("ghost"));
                if !is_crumble_target {
                    self.get_player().player_server_message(MessageType::QUEST, &s("This spell can only be used on skeletons, zombies and ghosts"));
                    return;
                }
                let damaga: i32 = CombatFormula::calculate_magic_damage(Constants::CRUMBLE_UNDEAD_MAX as f64);
                if !SpellHandler::check_and_remove_runes_3(&self.get_player(), &spell, Some(cape_activated)) {
                    return;
                }
                self.get_player().get_world().get_server().get_game_event_handler().add(&ProjectileEvent::new_6(&self.get_player().get_world(), &self.get_player(), &self.f().c_affected_mob.get(), damaga, 1, set_chasing));
                SpellHandler::finalize_spell(&self.get_player(), &spell, &SpellHandler::DEFAULT);
                return;
            }
            Spells::IBAN_BLAST => {
                if self.get_player().get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) != -1 {
                    self.get_player().message(&s("you need to complete underground pass quest to cast this spell"));
                    return;
                }
                if !self.get_player().get_carried_items().get_equipment().has_equipped(ItemId::STAFF_OF_IBAN.id()) {
                    self.get_player().message(&s("you need the staff of iban to cast this spell"));
                    return;
                }
                if self.get_player().get_cache().has_key(&cat!(spell.get_name(), "_casts")) && self.get_player().get_cache().get_int(&cat!(spell.get_name(), "_casts")) < 1 {
                    self.get_player().message(&s("you need to recharge the staff of iban"));
                    self.get_player().message(&s("at iban's temple"));
                    return;
                }
                if !SpellHandler::check_and_remove_runes_3(&self.get_player(), &spell, Some(cape_activated)) {
                    return;
                }
                if self.get_player().get_cache().has_key(&cat!(spell.get_name(), "_casts")) {
                    let casts: i32 = self.get_player().get_cache().get_int(&cat!(spell.get_name(), "_casts"));
                    self.get_player().get_cache().set(&cat!(spell.get_name(), "_casts"), casts - 1);
                }
                self.get_player().get_world().get_server().get_game_event_handler().add(&ProjectileEvent::new_6(&self.get_player().get_world(), &self.get_player(), &self.f().c_affected_mob.get(), CombatFormula::calculate_iban_spell_damage(), 4, set_chasing));
                SpellHandler::finalize_spell(&self.get_player(), &spell, &SpellHandler::DEFAULT);
            }
            Spells::CLAWS_OF_GUTHIX => {
                is_claws = true;
                if !self.get_player().get_carried_items().get_equipment().has_equipped(ItemId::STAFF_OF_GUTHIX.id()) && self.f().c_spell_enum.get() == Spells::CLAWS_OF_GUTHIX {
                    self.get_player().message(&s("you must weild the staff of guthix to cast this spell"));
                    return;
                }
                if !self.get_player().get_carried_items().get_equipment().has_equipped(ItemId::STAFF_OF_SARADOMIN.id()) && self.f().c_spell_enum.get() == Spells::SARADOMIN_STRIKE {
                    self.get_player().message(&s("you must weild the staff of saradomin to cast this spell"));
                    return;
                }
                if !self.get_player().get_carried_items().get_equipment().has_equipped(ItemId::STAFF_OF_ZAMORAK.id()) && self.f().c_spell_enum.get() == Spells::FLAMES_OF_ZAMORAK {
                    self.get_player().message(&s("you must weild the staff of zamorak to cast this spell"));
                    return;
                }
                if !self.get_player().get_location().in_mage_arena() {
                    if !self.get_player().get_cache().has_key(&cat!(spell.get_name(), "_casts")) || self.get_player().get_cache().has_key(&cat!(spell.get_name(), "_casts")) && self.get_player().get_cache().get_int(&cat!(spell.get_name(), "_casts")) < 100 {
                        self.get_player().message(&s("this spell can only be used in the mage arena"));
                        self.get_player().message(&cat!("You must learn this spell first, you need ", if self.get_player().get_cache().has_key(&cat!(spell.get_name(), "_casts")) { Object::from(100 - self.get_player().get_cache().get_int(&cat!(spell.get_name(), "_casts"))) } else { s("100").obj() }, " more casts in the mage arena"));
                        return;
                    }
                }
                if !SpellHandler::check_and_remove_runes_3(&self.get_player(), &spell, Some(cape_activated)) {
                    return;
                }
                if self.get_player().get_location().in_mage_arena() {
                    if self.get_player().get_cache().has_key(&cat!(spell.get_name(), "_casts")) {
                        let casts: i32 = self.get_player().get_cache().get_int(&cat!(spell.get_name(), "_casts"));
                        self.get_player().get_cache().set(&cat!(spell.get_name(), "_casts"), casts + 1);
                        if casts == 99 {
                            self.get_player().message(&cat!("Well done .. you can now use the ", spell.get_name(), " outside the arena"));
                        }
                    } else {
                        self.get_player().get_cache().set(&cat!(spell.get_name(), "_casts"), 1);
                    }
                }
                let mut give_exp: bool = true;
                if self.f().c_affected_mob.get().get_region().get_game_object_2(&self.f().c_affected_mob.get().get_location(), &self.get_player()).is_null() {
                    if is_claws && self.f().c_affected_mob.get().get_skills().get_level(Skill::DEFENSE().get().id().unwrap()) < self.f().c_affected_mob.get().get_skills().get_max_stat(Skill::DEFENSE().get().id().unwrap()) {
                        give_exp = false;
                    }
                    self.f().outer.get().god_spell_object(&self.get_player(), &self.f().c_affected_mob.get(), self.f().c_spell_enum.get());
                }
                self.get_player().get_world().get_server().get_game_event_handler().add(&ProjectileEvent::new_6(&self.get_player().get_world(), &self.get_player(), &self.f().c_affected_mob.get(), CombatFormula::calculate_god_spell_damage(&self.get_player()), 1, set_chasing));
                SpellHandler::finalize_spell_4(&self.get_player(), &spell, &SpellHandler::DEFAULT, give_exp);
            }
            Spells::SARADOMIN_STRIKE | Spells::FLAMES_OF_ZAMORAK => {
                if !self.get_player().get_carried_items().get_equipment().has_equipped(ItemId::STAFF_OF_GUTHIX.id()) && self.f().c_spell_enum.get() == Spells::CLAWS_OF_GUTHIX {
                    self.get_player().message(&s("you must weild the staff of guthix to cast this spell"));
                    return;
                }
                if !self.get_player().get_carried_items().get_equipment().has_equipped(ItemId::STAFF_OF_SARADOMIN.id()) && self.f().c_spell_enum.get() == Spells::SARADOMIN_STRIKE {
                    self.get_player().message(&s("you must weild the staff of saradomin to cast this spell"));
                    return;
                }
                if !self.get_player().get_carried_items().get_equipment().has_equipped(ItemId::STAFF_OF_ZAMORAK.id()) && self.f().c_spell_enum.get() == Spells::FLAMES_OF_ZAMORAK {
                    self.get_player().message(&s("you must weild the staff of zamorak to cast this spell"));
                    return;
                }
                if !self.get_player().get_location().in_mage_arena() {
                    if !self.get_player().get_cache().has_key(&cat!(spell.get_name(), "_casts")) || self.get_player().get_cache().has_key(&cat!(spell.get_name(), "_casts")) && self.get_player().get_cache().get_int(&cat!(spell.get_name(), "_casts")) < 100 {
                        self.get_player().message(&s("this spell can only be used in the mage arena"));
                        self.get_player().message(&cat!("You must learn this spell first, you need ", if self.get_player().get_cache().has_key(&cat!(spell.get_name(), "_casts")) { Object::from(100 - self.get_player().get_cache().get_int(&cat!(spell.get_name(), "_casts"))) } else { s("100").obj() }, " more casts in the mage arena"));
                        return;
                    }
                }
                if !SpellHandler::check_and_remove_runes_3(&self.get_player(), &spell, Some(cape_activated)) {
                    return;
                }
                if self.get_player().get_location().in_mage_arena() {
                    if self.get_player().get_cache().has_key(&cat!(spell.get_name(), "_casts")) {
                        let casts: i32 = self.get_player().get_cache().get_int(&cat!(spell.get_name(), "_casts"));
                        self.get_player().get_cache().set(&cat!(spell.get_name(), "_casts"), casts + 1);
                        if casts == 99 {
                            self.get_player().message(&cat!("Well done .. you can now use the ", spell.get_name(), " outside the arena"));
                        }
                    } else {
                        self.get_player().get_cache().set(&cat!(spell.get_name(), "_casts"), 1);
                    }
                }
                let mut give_exp: bool = true;
                if self.f().c_affected_mob.get().get_region().get_game_object_2(&self.f().c_affected_mob.get().get_location(), &self.get_player()).is_null() {
                    if is_claws && self.f().c_affected_mob.get().get_skills().get_level(Skill::DEFENSE().get().id().unwrap()) < self.f().c_affected_mob.get().get_skills().get_max_stat(Skill::DEFENSE().get().id().unwrap()) {
                        give_exp = false;
                    }
                    self.f().outer.get().god_spell_object(&self.get_player(), &self.f().c_affected_mob.get(), self.f().c_spell_enum.get());
                }
                self.get_player().get_world().get_server().get_game_event_handler().add(&ProjectileEvent::new_6(&self.get_player().get_world(), &self.get_player(), &self.f().c_affected_mob.get(), CombatFormula::calculate_god_spell_damage(&self.get_player()), 1, set_chasing));
                SpellHandler::finalize_spell_4(&self.get_player(), &spell, &SpellHandler::DEFAULT, give_exp);
            }
            Spells::CHILL_BOLT | Spells::SHOCK_BOLT | Spells::ELEMENTAL_BOLT | Spells::WIND_BOLT_R => {
                if !SpellHandler::check_and_remove_runes_3(&self.get_player(), &spell, Some(cape_activated)) {
                    return;
                }
                let max_r: f64 = self.get_player().get_world().get_server().get_constants().get_spell_damages().get_spell_damage_3(self.f().c_spell_enum.get(), entity_type, SpellDamagesMagicType::GOODEVILMAGIC);
                let damage_r: i32 = CombatFormula::calculate_magic_damage(max_r);
                self.get_player().get_world().get_server().get_game_event_handler().add(&ProjectileEvent::new_6(&self.get_player().get_world(), &self.get_player(), &self.f().c_affected_mob.get(), damage_r, 1, set_chasing));
                self.get_player().set_kill_type(KillType::MAGIC);
                SpellHandler::finalize_spell(&self.get_player(), &spell, &SpellHandler::DEFAULT);
            }
            _ => {
                if !SpellHandler::check_and_remove_runes_3(&self.get_player(), &spell, Some(cape_activated)) {
                    return;
                }
                if self.f().c_affected_mob.get().get_id() == NpcId::SALARIN_THE_TWISTED.id() && (self.f().c_spell_enum.get() == Spells::WIND_STRIKE || self.f().c_spell_enum.get() == Spells::WATER_STRIKE || self.f().c_spell_enum.get() == Spells::EARTH_STRIKE || self.f().c_spell_enum.get() == Spells::FIRE_STRIKE) {
                    let mut first_damage: i32 = 0;
                    let mut second_additional_damage: i32 = 0;
                    if self.f().c_spell_enum.get() == Spells::FIRE_STRIKE {
                        first_damage = 12;
                        second_additional_damage = DataConversions::get_random().below(5);
                    } else if self.f().c_spell_enum.get() == Spells::EARTH_STRIKE {
                        first_damage = 11;
                        second_additional_damage = DataConversions::get_random().below(4);
                    } else if self.f().c_spell_enum.get() == Spells::WATER_STRIKE {
                        first_damage = 10;
                        second_additional_damage = DataConversions::get_random().below(3);
                    } else {
                        first_damage = 9;
                        second_additional_damage = DataConversions::get_random().below(2);
                    }
                    self.f().c_affected_mob.get().get_update_flags().set_chat_message(&ChatMessage::new_mob_string_mob(&self.f().c_affected_mob.get(), &s("Aaarrgh my head"), &self.get_player()));
                    self.get_player().get_world().get_server().get_game_event_handler().add(&ProjectileEvent::new(&self.get_player().get_world(), &self.get_player(), &self.f().c_affected_mob.get(), first_damage, 1));
                    self.get_player().get_world().get_server().get_game_event_handler().add(&SpellHandlerMiniEvent1::new(self, &self.f().c_affected_mob.get(), second_additional_damage, &self.get_player().get_world(), &self.get_player(), 640, &s("Salarin the Twisted Strike")));
                    self.get_player().f().last_cast.set(System::current_time_millis());
                    self.get_player().player_server_message(MessageType::QUEST, &s("Cast spell successfully"));
                    self.get_player().set_cast_timer();
                    return;
                }
                let mut max: f64 = self.get_player().get_world().get_server().get_constants().get_spell_damages().get_spell_damage_3(self.f().c_spell_enum.get(), entity_type, SpellDamagesMagicType::MODERNMAGIC);
                let gauntlet_bonus: bool = self.get_player().get_carried_items().get_equipment().has_equipped(ItemId::GAUNTLETS_OF_CHAOS.id()) && self.get_player().get_cache().get_int(&s("famcrest_gauntlets")) == Gauntlets::CHAOS.id();
                if gauntlet_bonus && spell.get_name().contains(&s("bolt")) {
                    max += 1.0;
                }
                let damage: i32 = CombatFormula::calculate_magic_damage(max);
                self.get_player().get_world().get_server().get_game_event_handler().add(&ProjectileEvent::new_6(&self.get_player().get_world(), &self.get_player(), &self.f().c_affected_mob.get(), damage, 1, set_chasing));
                self.get_player().set_kill_type(KillType::MAGIC);
                SpellHandler::finalize_spell(&self.get_player(), &spell, &SpellHandler::DEFAULT);
            }
        }
    }
}

class! {
    pub SpellHandlerCustomProjectileEvent2(SpellHandlerCustomProjectileEvent2Fields): CustomProjectileEvent, "com.openrsc.server.net.rsc.handlers.SpellHandler$2$2" [] {
        outer: SpellHandlerWalkToMobAction1,
        c_stats: Array<i32>,
        c_affected_mob: Mob,
        c_reduce_by: f64,
    }
    methods {
        CUSTOM_PROJECTILE_EVENT_DO_SPELL: fn(&Obj) = |this| SpellHandlerCustomProjectileEvent2::of(this).do_spell();
    }
}

impl SpellHandlerCustomProjectileEvent2 {
    pub fn new(outer: &SpellHandlerWalkToMobAction1, c_stats: &Array<i32>, c_affected_mob: &Mob, c_reduce_by: f64, world: &World, caster: &Mob, opponent: &Mob, type_: i32, set_chasing: bool) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_stats.set(c_stats.clone());
        this.f().c_affected_mob.set(c_affected_mob.clone());
        this.f().c_reduce_by.set(c_reduce_by);
        this.init(world, caster, opponent, type_, set_chasing);
        this
    }
    pub fn init(&self, world: &World, caster: &Mob, opponent: &Mob, type_: i32, set_chasing: bool) {
        CustomProjectileEvent::init_5(self, world, caster, opponent, type_, set_chasing);
    }
    pub fn do_spell(&self) {
        for stat in self.f().c_stats.get().each() {
            let lower_by: i32 = f64::ceil((self.f().c_affected_mob.get().get_skills().get_level(stat) as f64) * self.f().c_reduce_by.get()) as i32;
            let new_stat: i32 = self.f().c_affected_mob.get().get_skills().get_level(stat) - lower_by;
            self.f().c_affected_mob.get().get_skills().set_level(stat, new_stat);
        }
        if self.f().c_affected_mob.get().is_player() {
            self.f().c_affected_mob.get().cast::<Player>().message(&s("Your Attack and Defense have been lowered from a confuse spell!"));
        }
    }
}

class! {
    pub SpellHandlerCustomProjectileEvent3(SpellHandlerCustomProjectileEvent3Fields): CustomProjectileEvent, "com.openrsc.server.net.rsc.handlers.SpellHandler$2$3" [] {
        outer: SpellHandlerWalkToMobAction1,
        c_affected_mob: Mob,
        c_stat: i32,
        c_new_stat: i32,
        c_message: Str,
    }
    methods {
        CUSTOM_PROJECTILE_EVENT_DO_SPELL: fn(&Obj) = |this| SpellHandlerCustomProjectileEvent3::of(this).do_spell();
    }
}

impl SpellHandlerCustomProjectileEvent3 {
    pub fn new(outer: &SpellHandlerWalkToMobAction1, c_affected_mob: &Mob, c_stat: i32, c_new_stat: i32, c_message: &Str, world: &World, caster: &Mob, opponent: &Mob, type_: i32, set_chasing: bool) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_affected_mob.set(c_affected_mob.clone());
        this.f().c_stat.set(c_stat);
        this.f().c_new_stat.set(c_new_stat);
        this.f().c_message.set(c_message.clone());
        this.init(world, caster, opponent, type_, set_chasing);
        this
    }
    pub fn init(&self, world: &World, caster: &Mob, opponent: &Mob, type_: i32, set_chasing: bool) {
        CustomProjectileEvent::init_5(self, world, caster, opponent, type_, set_chasing);
    }
    pub fn do_spell(&self) {
        self.f().c_affected_mob.get().get_skills().set_level(self.f().c_stat.get(), self.f().c_new_stat.get());
        if self.f().c_affected_mob.get().is_player() {
            self.f().c_affected_mob.get().cast::<Player>().message(&self.f().c_message.get());
        }
    }
}

class! {
    pub SpellHandlerMiniEvent1(SpellHandlerMiniEvent1Fields): MiniEvent, "com.openrsc.server.net.rsc.handlers.SpellHandler$2$4" [] {
        outer: SpellHandlerWalkToMobAction1,
        c_affected_mob: Mob,
        c_second_additional_damage: i32,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| SpellHandlerMiniEvent1::of(this).action();
    }
}

impl SpellHandlerMiniEvent1 {
    pub fn new(outer: &SpellHandlerWalkToMobAction1, c_affected_mob: &Mob, c_second_additional_damage: i32, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_affected_mob.set(c_affected_mob.clone());
        this.f().c_second_additional_damage.set(c_second_additional_damage);
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        MiniEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        self.f().c_affected_mob.get().get_skills().subtract_level_3(Skill::HITS().get().id().unwrap(), self.f().c_second_additional_damage.get(), false);
        self.f().c_affected_mob.get().get_update_flags().set_damage(&Damage::new(&self.f().c_affected_mob.get(), self.f().c_second_additional_damage.get()));
        if self.f().c_affected_mob.get().is_player() {
        }
        if self.f().c_affected_mob.get().get_skills().get_level(Skill::HITS().get().id().unwrap()) <= 0 {
            self.f().c_affected_mob.get().killed_by(&self.f().outer.get().get_player());
        }
    }
}
