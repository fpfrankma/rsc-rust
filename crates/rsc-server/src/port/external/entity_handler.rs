// Translated from com.openrsc.server.external.EntityHandler by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub EntityHandler(EntityHandlerFields): Obj, "com.openrsc.server.external.EntityHandler" [] {
        server: Server,
        persistence_manager: PersistenceManager,
        items: List<ItemDefinition>,
        items_patch: List<ItemDefinition>,
        npcs: List<NPCDef>,
        npcs_patch: List<NPCDef>,
        npc_names: Set<Str>,
        npc_names_lower_case: Set<Str>,
        spells: Array<SpellDef>,
        arrow_heads: Map<Option<i32>, ItemArrowHeadDef>,
        bow_string: Map<Option<i32>, ItemBowStringDef>,
        certers: Map<Option<i32>, CerterDef>,
        dart_tips: Map<Option<i32>, ItemDartTipDef>,
        doors: Array<DoorDef>,
        firemaking: Map<Option<i32>, FiremakingDef>,
        game_objects: Array<GameObjectDef>,
        gems: Map<Option<i32>, ItemGemDef>,
        herb_seconds: Array<ItemHerbSecond>,
        item_affected_types: Map<Option<i32>, Array<i32>>,
        item_cooking: Map<Option<i32>, ItemCookingDef>,
        item_perfect_cooking: Map<Option<i32>, ItemPerfectCookingDef>,
        item_crafting: Map<Option<i32>, ItemCraftingDef>,
        item_edible_heals: Map<Option<i32>, Option<i32>>,
        item_herb: Map<Option<i32>, ItemHerbDef>,
        item_smelting: Map<Option<i32>, ItemSmeltingDef>,
        item_smithing: Array<ItemSmithingDef>,
        item_un_ident_herb: Map<Option<i32>, ItemUnIdentHerbDef>,
        log_cut: Map<Option<i32>, ItemLogCutDef>,
        object_fishing: Map<Option<i32>, Array<ObjectFishingDef>>,
        object_mining: Map<Option<i32>, ObjectMiningDef>,
        object_tele_points: Map<Point, TelePoint>,
        object_woodcutting: Map<Option<i32>, ObjectWoodcuttingDef>,
        object_runecraft: Map<Option<i32>, ObjectRunecraftDef>,
        object_harvesting: Map<Option<i32>, ObjectHarvestingDef>,
        prayers: Array<PrayerDef>,
        tiles: Array<TileDef>,
    }
    methods {
    }
}

impl EntityHandler {
    pub fn new(server: &Server) -> Self {
        let this = Self::create();
        this.init(server);
        this
    }
    pub fn init(&self, server: &Server) {
        self.f().server.set(server.clone());
        self.f().persistence_manager.set(PersistenceManager::new(&self.get_server()));
    }
    pub fn load(&self) {
        self.f().npcs.set(List::<NPCDef>::new());
        self.f().npcs_patch.set(List::<NPCDef>::new());
        self.f().npc_names.set(Set::<Str>::new());
        self.f().npc_names_lower_case.set(Set::<Str>::new());
        self.load_npcs(&cat!(self.get_server().get_config().f().config_dir.get(), "/defs/NpcDefs.json"));
        self.load_npcs(&cat!(self.get_server().get_config().f().config_dir.get(), "/defs/NpcDefsCustom.json"));
        self.patch_npcs();
        self.custom_npc_conditions();
        self.load_npc_names();
        self.f().items.set(List::<ItemDefinition>::new());
        self.f().items_patch.set(List::<ItemDefinition>::new());
        self.load_items(&cat!(self.get_server().get_config().f().config_dir.get(), "/defs/ItemDefs.json"));
        self.load_items(&cat!(self.get_server().get_config().f().config_dir.get(), "/defs/ItemDefsCustom.json"));
        self.patch_items();
        self.custom_item_conditions();
        self.f().doors.set(self.get_persistence_manager().load(&s("defs/DoorDef.xml")).cast::<Array<DoorDef>>());
        self.f().game_objects.set(self.get_persistence_manager().load(&s("defs/GameObjectDef.xml")).cast::<Array<GameObjectDef>>());
        self.f().prayers.set(self.get_persistence_manager().load(&s("defs/PrayerDef.xml")).cast::<Array<PrayerDef>>());
        self.f().spells.set(self.get_persistence_manager().load(&s("defs/SpellDef.xml")).cast::<Array<SpellDef>>());
        self.f().tiles.set(self.get_persistence_manager().load(&s("defs/TileDef.xml")).cast::<Array<TileDef>>());
        self.f().herb_seconds.set(self.get_persistence_manager().load(&self.get_path(&s("defs/extras/ItemHerbSecond.xml"))).cast::<Array<ItemHerbSecond>>());
        self.f().dart_tips.set(self.get_persistence_manager().load(&self.get_path(&s("defs/extras/ItemDartTipDef.xml"))).cast::<Map<Option<i32>, ItemDartTipDef>>());
        self.f().gems.set(self.get_persistence_manager().load(&self.get_path(&s("defs/extras/ItemGemDef.xml"))).cast::<Map<Option<i32>, ItemGemDef>>());
        self.f().log_cut.set(self.get_persistence_manager().load(&self.get_path(&s("defs/extras/ItemLogCutDef.xml"))).cast::<Map<Option<i32>, ItemLogCutDef>>());
        self.f().bow_string.set(self.get_persistence_manager().load(&self.get_path(&s("defs/extras/ItemBowStringDef.xml"))).cast::<Map<Option<i32>, ItemBowStringDef>>());
        self.f().arrow_heads.set(self.get_persistence_manager().load(&self.get_path(&s("defs/extras/ItemArrowHeadDef.xml"))).cast::<Map<Option<i32>, ItemArrowHeadDef>>());
        self.f().firemaking.set(self.get_persistence_manager().load(&self.get_path(&s("defs/extras/FiremakingDef.xml"))).cast::<Map<Option<i32>, FiremakingDef>>());
        self.f().item_affected_types.set(self.get_persistence_manager().load(&self.get_path(&s("defs/extras/ItemAffectedTypes.xml"))).cast::<Map<Option<i32>, Array<i32>>>());
        self.f().item_un_ident_herb.set(self.get_persistence_manager().load(&self.get_path(&s("defs/extras/ItemUnIdentHerbDef.xml"))).cast::<Map<Option<i32>, ItemUnIdentHerbDef>>());
        self.f().item_herb.set(self.get_persistence_manager().load(&self.get_path(&s("defs/extras/ItemHerbDef.xml"))).cast::<Map<Option<i32>, ItemHerbDef>>());
        self.f().item_edible_heals.set(self.get_persistence_manager().load(&self.get_path(&s("defs/extras/ItemEdibleHeals.xml"))).cast::<Map<Option<i32>, Option<i32>>>());
        self.f().item_cooking.set(self.get_persistence_manager().load(&self.get_path(&s("defs/extras/ItemCookingDef.xml"))).cast::<Map<Option<i32>, ItemCookingDef>>());
        self.f().item_perfect_cooking.set(self.get_persistence_manager().load(&self.get_path(&s("defs/extras/ItemPerfectCookingDef.xml"))).cast::<Map<Option<i32>, ItemPerfectCookingDef>>());
        self.f().item_smelting.set(self.get_persistence_manager().load(&self.get_path(&s("defs/extras/ItemSmeltingDef.xml"))).cast::<Map<Option<i32>, ItemSmeltingDef>>());
        self.f().item_smithing.set(self.get_persistence_manager().load(&self.get_path(&s("defs/extras/ItemSmithingDef.xml"))).cast::<Array<ItemSmithingDef>>());
        self.f().item_crafting.set(self.get_persistence_manager().load(&self.get_path(&s("defs/extras/ItemCraftingDef.xml"))).cast::<Map<Option<i32>, ItemCraftingDef>>());
        self.f().object_mining.set(self.get_persistence_manager().load(&self.get_path(&s("defs/extras/ObjectMining.xml"))).cast::<Map<Option<i32>, ObjectMiningDef>>());
        self.f().object_woodcutting.set(self.get_persistence_manager().load(&self.get_path(&s("defs/extras/ObjectWoodcutting.xml"))).cast::<Map<Option<i32>, ObjectWoodcuttingDef>>());
        self.f().object_runecraft.set(self.get_persistence_manager().load(&self.get_path(&s("defs/extras/ObjectRunecraft.xml"))).cast::<Map<Option<i32>, ObjectRunecraftDef>>());
        self.f().object_fishing.set(self.get_persistence_manager().load(&self.get_path(&s("defs/extras/ObjectFishing.xml"))).cast::<Map<Option<i32>, Array<ObjectFishingDef>>>());
        self.f().object_harvesting.set(self.get_persistence_manager().load(&self.get_path(&s("defs/extras/ObjectHarvesting.xml"))).cast::<Map<Option<i32>, ObjectHarvestingDef>>());
        self.f().object_tele_points.set(self.get_persistence_manager().load(&self.get_path(&s("defs/extras/ObjectTelePoints.xml"))).cast::<Map<Point, TelePoint>>());
        self.f().certers.set(self.get_persistence_manager().load(&self.get_path(&s("defs/extras/NpcCerters.xml"))).cast::<Map<Option<i32>, CerterDef>>());
        for fish_spot in self.f().object_fishing.get().key_set().each() {
            let fish_spot: i32 = fish_spot.unwrap();
            for fish_def in self.f().object_fishing.get().get(&Some(fish_spot)).each() {
                fish_def.calculate_fish_rates();
            }
        }
        for tree in self.f().object_woodcutting.get().key_set().each() {
            let tree: i32 = tree.unwrap();
            self.f().object_woodcutting.get().get(&Some(tree)).calculate_wood_rates();
        }
    }
    pub fn get_path(&self, file_path: &Str) -> Str {
        let mut path: Str = file_path.clone();
        return path.clone();
    }
    pub fn load_npcs(&self, filename: &Str) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            let object: JSONObject = JSONObject::new_string(&Str::new_bytes(&Files::read_all_bytes(&Paths::get(filename, &Array::<Str>::new(0)))));
            let npc_defs: JSONArray = object.get_json_array(&JSONObject::get_names(&object).at(0));
            {
                let mut i: i32 = 0;
                while i < npc_defs.length() {
                    let def: NPCDef = NPCDef::new();
                    let npc: JSONObject = npc_defs.get_json_object(i);
                    EntityDef::f(&def).name.set(npc.get_string(&s("name")));
                    EntityDef::f(&def).description.set(npc.get_string(&s("description")));
                    def.f().command1.set(npc.get_string(&s("command")));
                    def.f().command2.set(npc.get_string(&s("command2")));
                    def.f().attack.set(npc.get_int(&s("attack")));
                    def.f().strength.set(npc.get_int(&s("strength")));
                    def.f().hits.set(npc.get_int(&s("hits")));
                    def.f().defense.set(npc.get_int(&s("defense")));
                    def.f().ranged.set(if npc.get_boolean(&s("ranged")) { 1 } else { 0 });
                    def.f().combat_level.set(npc.get_int(&s("combatlvl")));
                    def.f().members.set(Some(npc.get_int(&s("isMembers")) == 1));
                    def.f().attackable.set(Some(npc.get_int(&s("attackable")) == 1));
                    def.f().aggressive.set(Some(npc.get_int(&s("aggressive")) == 1));
                    def.f().respawn_time.set(npc.get_int(&s("respawnTime")));
                    let sprites: Array<i32> = Array::<i32>::new(12);
                    for j in 0..12 {
                        sprites.set(j, npc.get_int(&cat!("sprites", j + 1)));
                    }
                    def.f().sprites.set(sprites.clone());
                    def.f().hair_colour.set(npc.get_int(&s("hairColour")));
                    def.f().top_colour.set(npc.get_int(&s("topColour")));
                    def.f().bottom_colour.set(npc.get_int(&s("bottomColour")));
                    def.f().skin_colour.set(npc.get_int(&s("skinColour")));
                    def.f().camera1.set(npc.get_int(&s("camera1")));
                    def.f().camera2.set(npc.get_int(&s("camera2")));
                    def.f().walk_model.set(npc.get_int(&s("walkModel")));
                    def.f().combat_model.set(npc.get_int(&s("combatModel")));
                    def.f().combat_sprite.set(npc.get_int(&s("combatSprite")));
                    def.f().round_mode.set(npc.get_int(&s("roundMode")));
                    self.f().npcs.get().add(&def);
                    i += 1;
                }
            }
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let e = thrown;
                }
            }
        }
    }
    pub fn patch_npcs(&self) {
        let mut file: File = null();
    }
    pub fn load_npc_names(&self) {
        for npc in self.get_server().get_entity_handler().f().npcs.get().each() {
            self.f().npc_names.get().add(&npc.get_name());
        }
        for npc in self.get_server().get_entity_handler().f().npcs.get().each() {
            self.f().npc_names_lower_case.get().add(&npc.get_name().to_lower_case());
        }
    }
    pub fn custom_npc_conditions(&self) {
        self.f().npcs.get().get(NpcId::GUARD_KHAZARD.id()).set_command1(&s("pickpocket"));
        self.f().npcs.get().get(NpcId::GUARD_KHAZARD_MACE.id()).set_command1(&s("pickpocket"));
    }
    pub fn load_items(&self, filename: &Str) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            let object: JSONObject = JSONObject::new_string(&Str::new_bytes(&Files::read_all_bytes(&Paths::get(filename, &Array::<Str>::new(0)))));
            let item_defs: JSONArray = object.get_json_array(&JSONObject::get_names(&object).at(0));
            {
                let mut i: i32 = 0;
                while i < item_defs.length() {
                    let item: JSONObject = item_defs.get_json_object(i);
                    let to_add: ItemDefinition = ItemDefinition::new(item.get_int(&s("id")), &item.get_string(&s("name")), &item.get_string(&s("description")), &item.get_string(&s("command")).split(&s(",")), item.get_int(&s("isFemaleOnly")) == 1, item.get_int(&s("isMembersOnly")) == 1, item.get_int(&s("isStackable")) == 1, item.get_int(&s("isUntradable")) == 1, item.get_int(&s("isWearable")) == 1, item.get_int(&s("appearanceID")), item.get_int(&s("wearableID")), item.get_int(&s("wearSlot")), item.get_int(&s("requiredLevel")), item.get_int(&s("requiredSkillID")), item.get_long(&s("armourBonus")), item.get_int(&s("weaponAimBonus")), item.get_int(&s("weaponPowerBonus")), item.get_int(&s("magicBonus")), item.get_int(&s("prayerBonus")), item.get_int(&s("basePrice")), item.get_int(&s("isNoteable")) == 1);
                    if to_add.get_command().len() == 1 && s("").equals(&to_add.get_command().at(0)) {
                        to_add.null_command();
                    }
                    self.f().items.get().add(&to_add);
                    i += 1;
                }
            }
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let e = thrown;
                }
            }
        }
    }
    pub fn patch_items(&self) {
        let mut file: File = null();
    }
    pub fn custom_item_conditions(&self) {
    }
    pub fn get_certer_def(&self, id: i32) -> CerterDef {
        return self.f().certers.get().get(&Some(id));
    }
    pub fn get_crafting_def(&self, id: i32) -> ItemCraftingDef {
        return self.f().item_crafting.get().get_or_default(&Some(id), &null::<ItemCraftingDef>());
    }
    pub fn get_door_def(&self, id: i32) -> DoorDef {
        if id < 0 || id >= self.f().doors.get().len() {
            return null();
        }
        return self.f().doors.get().at(id);
    }
    pub fn get_firemaking_def(&self, id: i32) -> FiremakingDef {
        return self.f().firemaking.get().get(&Some(id));
    }
    pub fn get_game_object_def(&self, id: i32) -> GameObjectDef {
        if id < 0 || id >= self.f().game_objects.get().len() {
            return null();
        }
        return self.f().game_objects.get().at(id);
    }
    pub fn get_affected_types(&self, type_: i32) -> Array<i32> {
        let affected_types: Array<i32> = self.f().item_affected_types.get().get(&Some(type_));
        if !affected_types.is_null() {
            return affected_types.clone();
        }
        return Array::<i32>::new(0);
    }
    pub fn get_item_arrow_head_def(&self, id: i32) -> ItemArrowHeadDef {
        return self.f().arrow_heads.get().get(&Some(id));
    }
    pub fn get_item_bow_string_def(&self, id: i32) -> ItemBowStringDef {
        return self.f().bow_string.get().get(&Some(id));
    }
    pub fn get_item_cooking_def(&self, id: i32) -> ItemCookingDef {
        return self.f().item_cooking.get().get(&Some(id));
    }
    pub fn get_item_perfect_cooking_def(&self, id: i32) -> ItemPerfectCookingDef {
        return self.f().item_perfect_cooking.get().get(&Some(id));
    }
    pub fn get_item_dart_tip_def(&self, id: i32) -> ItemDartTipDef {
        return self.f().dart_tips.get().get(&Some(id));
    }
    pub fn get_item_count(&self) -> i32 {
        return self.f().items.get().size();
    }
    pub fn get_item_def(&self, id: i32) -> ItemDefinition {
        if id < 0 || id >= self.f().items.get().size() {
            return null();
        }
        return self.f().items.get().get(id);
    }
    pub fn get_item_edible_heals(&self, id: i32) -> i32 {
        let heals: Option<i32> = self.f().item_edible_heals.get().get(&Some(id));
        if !heals.is_null() {
            return heals.unwrap();
        }
        return 0;
    }
    pub fn get_item_gem_def(&self, id: i32) -> ItemGemDef {
        return self.f().gems.get().get(&Some(id));
    }
    pub fn get_item_herb_def(&self, id: i32) -> ItemHerbDef {
        return self.f().item_herb.get().get(&Some(id));
    }
    pub fn get_item_herb_second(&self, second_id: i32, unfinished_id: i32) -> ItemHerbSecond {
        for def in self.f().herb_seconds.get().each() {
            if def.get_second_id() == second_id && def.get_unfinished_id() == unfinished_id {
                return def.clone();
            }
        }
        return null();
    }
    pub fn get_item_log_cut_def(&self, id: i32) -> ItemLogCutDef {
        return self.f().log_cut.get().get(&Some(id));
    }
    pub fn get_item_smelting_def(&self, id: i32) -> ItemSmeltingDef {
        return self.f().item_smelting.get().get(&Some(id));
    }
    pub fn get_item_un_ident_herb_def(&self, id: i32) -> ItemUnIdentHerbDef {
        return self.f().item_un_ident_herb.get().get(&Some(id));
    }
    pub fn get_npc_def(&self, id: i32) -> NPCDef {
        if id < 0 || id >= self.f().npcs.get().size() {
            return null();
        }
        return self.f().npcs.get().get(id);
    }
    pub fn get_object_fishing_def(&self, id: i32, click: i32) -> ObjectFishingDef {
        let defs: Array<ObjectFishingDef> = self.f().object_fishing.get().get(&Some(id));
        if defs.is_null() {
            return null();
        }
        return defs.at(click);
    }
    pub fn get_object_mining_def(&self, id: i32) -> ObjectMiningDef {
        return self.f().object_mining.get().get(&Some(id));
    }
    pub fn get_object_tele_point(&self, location: &Point, command: &Str) -> TelePoint {
        let point: TelePoint = self.f().object_tele_points.get().get(location);
        if point.is_null() {
            return null();
        }
        if command.is_null() || point.get_command().equals_ignore_case(command) {
            return point.clone();
        }
        return null();
    }
    pub fn get_object_woodcutting_def(&self, id: i32) -> ObjectWoodcuttingDef {
        return self.f().object_woodcutting.get().get(&Some(id));
    }
    pub fn get_prayer_def(&self, id: i32) -> PrayerDef {
        if id < 0 || id >= self.f().prayers.get().len() {
            return null();
        }
        return self.f().prayers.get().at(id);
    }
    pub fn get_smithing_def(&self, id: i32) -> ItemSmithingDef {
        if id < 0 || id >= self.f().item_smithing.get().len() {
            return null();
        }
        return self.f().item_smithing.get().at(id);
    }
    pub fn get_spell_def(&self, spell_enum: Spells) -> SpellDef {
        let mut result: SpellDef = null();
        let mut def_name: Str = null();
        for spell in self.f().spells.get().each() {
            def_name = spell.get_name().replace_all(&s("[-()]"), &s("")).replace_all(&s(" "), &s("_"));
            if spell_enum.known().text().equals_ignore_case(&def_name) {
                result = spell.clone();
                break;
            }
        }
        return result.clone();
    }
    pub fn get_tile_def(&self, id: i32) -> TileDef {
        if id < 0 || id >= self.f().tiles.get().len() {
            return null();
        }
        return self.f().tiles.get().at(id);
    }
    pub fn get_server(&self) -> Server {
        return self.f().server.get();
    }
    pub fn get_persistence_manager(&self) -> PersistenceManager {
        return self.f().persistence_manager.get();
    }
}
