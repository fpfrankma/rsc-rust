// Translated from com.openrsc.server.model.container.Equipment by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Equipment(EquipmentFields): Obj, "com.openrsc.server.model.container.Equipment" [] {
        list: Array<Item>,
        player: Player,
    }
    methods {
    }
}

impl Equipment {
    pub const SLOT_COUNT: i32 = 14;
    pub fn new(player: &Player) -> Self {
        let this = Self::create();
        this.init(player);
        this
    }
    pub fn init(&self, player: &Player) {
        self.f().list.set(Array::<Item>::new(Equipment::SLOT_COUNT));
        {
            self.f().player.set(player.clone());
            for slot_id in 0..Equipment::SLOT_COUNT {
                self.f().list.get().set(slot_id, null());
            }
        }
    }
    pub fn get_list(&self) -> Array<Item> {
        {
            return self.f().list.get();
        }
        unreachable!()
    }
    pub fn get_ring_item(&self) -> Item {
        {
            return self.f().list.get().at(EquipmentEquipmentSlot::SLOT_RING.get_index());
        }
        unreachable!()
    }
    pub fn remove(&self, item: &Item, amount: i32) -> i32 {
        return self.remove_3(item, amount, true);
    }
    pub fn remove_3(&self, item: &Item, amount: i32, update_client: bool) -> i32 {
        {
            let item_id: i64 = item.get_item_id();
            for slot_id in 0..Equipment::SLOT_COUNT {
                let cur_equip: Item = self.f().list.get().at(slot_id);
                if cur_equip.is_null() || cur_equip.get_def(&self.f().player.get().get_world()).is_null() {
                    continue;
                }
                let cur_equip_def: ItemDefinition = cur_equip.get_def(&self.f().player.get().get_world());
                if cur_equip.get_item_id() == item_id {
                    let cur_amount: i32 = cur_equip.get_amount();
                    if !cur_equip_def.is_stackable() && amount > 1 {
                        return -1;
                    }
                    if cur_amount > amount {
                        self.f().list.get().at(slot_id).change_amount(-amount);
                    } else if cur_amount < amount {
                        return -1;
                    } else {
                        self.f().list.get().set(slot_id, null());
                        let mut appearance_id: i32 = self.f().player.get().get_settings().get_appearance().get_sprite(cur_equip_def.get_wield_position());
                        let wield_position: i32 = cur_equip_def.get_wield_position();
                        if wield_position > 4 {
                            appearance_id = 0;
                        }
                        self.f().player.get().update_worn_items_4(wield_position, appearance_id, cur_equip_def.get_wearable_id(), false);
                    }
                    if update_client {
                        ActionSender::send_equipment_stats(&self.f().player.get());
                    }
                    return slot_id;
                }
            }
            return -1;
        }
        unreachable!()
    }
    pub fn unequip_item(&self, request: &UnequipRequest) -> bool {
        return self.unequip_item_2(request, true);
    }
    pub fn unequip_item_2(&self, request: &UnequipRequest, update_client: bool) -> bool {
        if request.f().item.get().is_null() || !request.f().item.get().is_wieldable(&self.f().player.get().get_world()) {
            return false;
        }
        if !self.has_equipped(request.f().item.get().get_catalog_id()) {
            self.f().player.get().set_suspicious_player(true, &s("tried to unequip something they don't have equipped"));
            return false;
        }
        if request.f().request_type.get() == UnequipRequestRequestType::FROM_EQUIPMENT || request.f().request_type.get() == UnequipRequestRequestType::FROM_BANK {
            self.f().player.get().set_suspicious_player(true, &s("tried to unequip from a container they can't"));
            return false;
        }
        match request.f().request_type.get().checked() {
            UnequipRequestRequestType::FROM_INVENTORY => {
                request.f().item.get().set_wielded(false);
                let cur_equip_def: ItemDefinition = request.f().item.get().get_def(&self.f().player.get().get_world());
                self.f().player.get().update_worn_items_4(cur_equip_def.get_wield_position(), self.f().player.get().get_settings().get_appearance().get_sprite(cur_equip_def.get_wield_position()), cur_equip_def.get_wearable_id(), false);
            }
            UnequipRequestRequestType::FROM_EQUIPMENT => {
                {
                    {
                        if self.f().player.get().get_carried_items().get_inventory().full() {
                            self.f().player.get().message(&s("You need more inventory space to unequip that."));
                            return false;
                        }
                        if self.remove(&request.f().item.get(), request.f().item.get().get_amount()) == -1 {
                            return false;
                        }
                        request.f().item.get().set_wielded(false);
                        let mut item_to_add: Item = request.f().item.get();
                        self.f().player.get().get_carried_items().get_inventory().add_2(&item_to_add, update_client);
                    }
                }
            }
            UnequipRequestRequestType::FROM_BANK => {
                {
                    {
                        if self.f().player.get().get_bank().full() {
                            self.f().player.get().message(&s("You need more bank space to unequip that."));
                            return false;
                        }
                        if self.remove(&request.f().item.get(), request.f().item.get().get_amount()) == -1 {
                            return false;
                        }
                        request.f().item.get().set_wielded(false);
                        let mut item_to_add: Item = request.f().item.get();
                        self.f().player.get().get_bank().add_2(&item_to_add, update_client);
                        if update_client {
                            ActionSender::show_bank(&self.f().player.get());
                        }
                    }
                }
            }
            UnequipRequestRequestType::CHECK_IF_EQUIPMENT_TAB => {
                request.f().request_type.set(UnequipRequestRequestType::FROM_INVENTORY);
                return self.unequip_item(request);
            }
            _ => {}
        }
        let appearance: AppearanceId = AppearanceId::get_by_id(Some(request.f().item.get().get_def(&self.f().player.get().get_world()).get_appearance_id()));
        if appearance.get_suggested_wield_position() == AppearanceId::SLOT_MORPHING_RING {
            self.f().player.get().exit_morph();
        }
        if request.f().sound.get().unwrap() {
            self.f().player.get().play_sound(&s("click"));
        }
        if update_client {
            ActionSender::send_equipment_stats_2(&self.f().player.get(), request.f().item.get().get_def(&self.f().player.get().get_world()).get_wield_position());
            self.f().player.get().get_update_flags().set_appearance_changed(true);
            ActionSender::send_inventory(&self.f().player.get());
        }
        return true;
    }
    pub fn equip_item(&self, request: &EquipRequest) -> bool {
        return self.equip_item_2(request, true);
    }
    pub fn equip_item_2(&self, request: &EquipRequest, update_client: bool) -> bool {
        if request.f().item.get().get_noted() {
            return false;
        }
        if !self.able_to_equip(&request.f().item.get()) {
            return false;
        }
        match request.f().request_type.get().checked() {
            EquipRequestRequestType::FROM_INVENTORY => {
                if !self.equip_item_from_inventory(request, update_client) {
                    return false;
                }
            }
            EquipRequestRequestType::FROM_BANK => {
                if !self.equip_item_from_bank(request, update_client) {
                    return false;
                }
            }
            _ => {
                return false;
            }
        }
        if request.f().sound.get() {
            self.f().player.get().play_sound(&s("click"));
        }
        let item_def: ItemDefinition = request.f().item.get().get_def(&self.f().player.get().get_world());
        if self.morph_allows_update(&item_def) {
            self.f().player.get().update_worn_items_4(item_def.get_wield_position(), item_def.get_appearance_id(), item_def.get_wearable_id(), true);
        }
        if update_client {
            ActionSender::send_equipment_stats_2(&self.f().player.get(), request.f().item.get().get_def(&self.f().player.get().get_world()).get_wield_position());
            self.f().player.get().get_update_flags().set_appearance_changed(true);
        }
        return true;
    }
    pub fn morph_allows_update(&self, newly_wielded_item: &ItemDefinition) -> bool {
        if newly_wielded_item.get_wield_position() == AppearanceId::SLOT_MORPHING_RING {
            return true;
        } else {
            if self.f().player.get().get_carried_items().get_equipment().is_null() {
                return true;
            }
            if self.f().player.get().get_carried_items().get_equipment().get_ring_item().is_null() {
                return true;
            }
            let worn_ring_def: ItemDefinition = self.f().player.get().get_carried_items().get_equipment().get_ring_item().get_def(&self.f().player.get().get_world());
            if worn_ring_def.get_appearance_id() == AppearanceId::NOTHING.id() {
                return true;
            }
        }
        return false;
    }
    pub fn equip_item_from_inventory(&self, request: &EquipRequest, update_client: bool) -> bool {
        {
            self.unequip_conflicting_items(request);
            request.f().item.get().set_wielded(true);
        }
        if update_client {
            ActionSender::send_inventory(&self.f().player.get());
        }
        return true;
    }
    pub fn equip_item_from_bank(&self, request: &EquipRequest, update_client: bool) -> bool {
        {
            {
                request.f().player.get().set_suspicious_player(true, &s("Tried to equip from bank on a world without equipment tab"));
                return false;
            }
        }
        if update_client {
            ActionSender::show_bank(&self.f().player.get());
        }
        return true;
    }
    pub fn unequip_conflicting_items(&self, request: &EquipRequest) -> bool {
        {
            for item in self.f().player.get().get_carried_items().get_inventory().get_items().each() {
                if request.f().item.get().wielding_affects_item(&self.f().player.get().get_world(), &item) && item.is_wielded() {
                    if !self.f().player.get().get_carried_items().get_equipment().unequip_item_2(&UnequipRequest::new_4(&self.f().player.get(), &item, UnequipRequestRequestType::FROM_INVENTORY, Some(false)), false) {
                        return false;
                    }
                }
            }
        }
        return true;
    }
    pub fn search_equipment_for_item(&self, id: i32) -> i32 {
        {
            let mut item: Item = null();
            for slot_id in 0..Equipment::SLOT_COUNT {
                item = self.f().list.get().at(slot_id);
                if !item.is_null() && item.get_catalog_id() == id {
                    return slot_id;
                }
            }
            return -1;
        }
        unreachable!()
    }
    pub fn has_catalog_id(&self, catalog_id: i32) -> bool {
        return self.search_equipment_for_item(catalog_id) != -1;
    }
    pub fn get(&self, slot_id: i32) -> Item {
        {
            if slot_id < 0 || slot_id >= Equipment::SLOT_COUNT {
                return null();
            }
            return self.f().list.get().at(slot_id);
        }
        unreachable!()
    }
    pub fn has_equipped(&self, id: i32) -> bool {
        for i in self.f().player.get().get_carried_items().get_inventory().get_items().each() {
            if i.get_catalog_id() == id && i.is_wielded() {
                return true;
            }
        }
        return false;
    }
    pub fn able_to_equip(&self, item: &Item) -> bool {
        let has_requirement: bool = true;
        let required_level: i32 = if has_requirement { item.get_def(&self.f().player.get().get_world()).get_required_level() } else { 1 };
        let required_skill_index: i32 = item.get_def(&self.f().player.get().get_world()).get_required_skill_index();
        let item_lower: Str = item.get_def(&self.f().player.get().get_world()).get_name().to_lower_case();
        let mut optional_level: Optional<Option<i32>> = Optional::<Option<i32>>::empty();
        let mut optional_skill_index: Optional<Option<i32>> = Optional::<Option<i32>>::empty();
        let mut able_to_wield: bool = true;
        let bypass: bool = item_lower.starts_with(&s("poisoned")) && (item_lower.ends_with(&s("throwing dart")) || item_lower.ends_with(&s("throwing knife")) || item_lower.ends_with(&s("spear")));
        if item_lower.ends_with(&s("spear")) || item_lower.ends_with(&s("throwing knife")) {
            optional_level = Optional::of(&Some(if required_level <= 10 { required_level } else { required_level + 5 }));
            optional_skill_index = Optional::of(&Skill::ATTACK().get().id());
        }
        if item.get_catalog_id() == ItemId::STAFF_OF_IBAN.id() {
            optional_level = Optional::of(&Some(required_level));
            optional_skill_index = Optional::of(&Skill::ATTACK().get().id());
        }
        if item_lower.contains(&s("battlestaff")) {
            optional_level = Optional::of(&Some(required_level));
            optional_skill_index = Optional::of(&Skill::ATTACK().get().id());
        }
        if optional_level.is_present() && !has_requirement {
            optional_level = Optional::of(&Some(1));
        }
        if self.f().player.get().get_skills().get_max_stat(required_skill_index) < required_level {
            if !bypass {
                self.f().player.get().message(&s("You are not a high enough level to use this item"));
                self.f().player.get().message(&cat!("You need to have a ", self.f().player.get().get_world().get_server().get_constants().get_skills().get_skill_name(required_skill_index), " level of ", required_level));
                able_to_wield = false;
            }
        }
        if optional_skill_index.is_present() && self.f().player.get().get_skills().get_max_stat(optional_skill_index.get().unwrap()) < optional_level.get().unwrap() {
            if !bypass {
                self.f().player.get().message(&s("You are not a high enough level to use this item"));
                self.f().player.get().message(&cat!("You need to have a ", self.f().player.get().get_world().get_server().get_constants().get_skills().get_skill_name(optional_skill_index.get().unwrap()), " level of ", optional_level.get()));
                able_to_wield = false;
            }
        }
        if item.get_def(&self.f().player.get().get_world()).is_female_only() && self.f().player.get().is_male() {
            self.f().player.get().message(&s("It doesn't fit!"));
            self.f().player.get().message(&s("Perhaps I should get someone to adjust it for me"));
            able_to_wield = false;
        }
        if (item.get_catalog_id() == ItemId::RUNE_PLATE_MAIL_BODY.id() || item.get_catalog_id() == ItemId::RUNE_PLATE_MAIL_TOP.id()) && self.f().player.get().get_quest_stage(ServerConstantsQuests::DRAGON_SLAYER) != -1 {
            self.f().player.get().message(&s("you have not earned the right to wear this yet"));
            self.f().player.get().message(&s("you need to complete the dragon slayer quest"));
            return false;
        } else if item.get_catalog_id() == ItemId::DRAGON_SWORD.id() && self.f().player.get().get_quest_stage(ServerConstantsQuests::LOST_CITY) != -1 {
            self.f().player.get().message(&s("you have not earned the right to wear this yet"));
            self.f().player.get().message(&s("you need to complete the Lost city of zanaris quest"));
            return false;
        } else if item.get_catalog_id() == ItemId::DRAGON_AXE.id() && self.f().player.get().get_quest_stage(ServerConstantsQuests::HEROS_QUEST) != -1 {
            self.f().player.get().message(&s("you have not earned the right to wear this yet"));
            self.f().player.get().message(&s("you need to complete the Hero's guild entry quest"));
            return false;
        } else if item.get_catalog_id() == ItemId::DRAGON_SQUARE_SHIELD.id() && self.f().player.get().get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) != -1 {
            self.f().player.get().message(&s("you have not earned the right to wear this yet"));
            self.f().player.get().message(&s("you need to complete the legend's guild quest"));
            return false;
        } else if item.get_catalog_id() == ItemId::STAFF_OF_GUTHIX.id() && (self.has_equipped(ItemId::ZAMORAK_CAPE.id()) || self.has_equipped(ItemId::SARADOMIN_CAPE.id())) {
            self.f().player.get().message(&s("you may not wield this staff while wearing a cape of another god"));
            return false;
        } else if item.get_catalog_id() == ItemId::STAFF_OF_SARADOMIN.id() && (self.has_equipped(ItemId::ZAMORAK_CAPE.id()) || self.has_equipped(ItemId::GUTHIX_CAPE.id())) {
            self.f().player.get().message(&s("you may not wield this staff while wearing a cape of another god"));
            return false;
        } else if item.get_catalog_id() == ItemId::STAFF_OF_ZAMORAK.id() && (self.has_equipped(ItemId::SARADOMIN_CAPE.id()) || self.has_equipped(ItemId::GUTHIX_CAPE.id())) {
            self.f().player.get().message(&s("you may not wield this staff while wearing a cape of another god"));
            return false;
        } else if item.get_catalog_id() == ItemId::GUTHIX_CAPE.id() && (self.has_equipped(ItemId::STAFF_OF_ZAMORAK.id()) || self.has_equipped(ItemId::STAFF_OF_SARADOMIN.id())) {
            self.f().player.get().message(&s("you may not wear this cape while wielding staffs of the other gods"));
            return false;
        } else if item.get_catalog_id() == ItemId::SARADOMIN_CAPE.id() && (self.has_equipped(ItemId::STAFF_OF_ZAMORAK.id()) || self.has_equipped(ItemId::STAFF_OF_GUTHIX.id())) {
            self.f().player.get().message(&s("you may not wear this cape while wielding staffs of the other gods"));
            return false;
        } else if item.get_catalog_id() == ItemId::ZAMORAK_CAPE.id() && (self.has_equipped(ItemId::STAFF_OF_GUTHIX.id()) || self.has_equipped(ItemId::STAFF_OF_SARADOMIN.id())) {
            self.f().player.get().message(&s("you may not wear this cape while wielding staffs of the other gods"));
            return false;
        } else if item.get_catalog_id() == ItemId::IRONMAN_HELM.id() || item.get_catalog_id() == ItemId::IRONMAN_PLATEBODY.id() || item.get_catalog_id() == ItemId::IRONMAN_PLATE_TOP.id() || item.get_catalog_id() == ItemId::IRONMAN_PLATELEGS.id() || item.get_catalog_id() == ItemId::IRONMAN_PLATED_SKIRT.id() {
            self.f().player.get().message(&s("You need to be an Ironman to wear this"));
            return false;
        } else if item.get_catalog_id() == ItemId::ULTIMATE_IRONMAN_HELM.id() || item.get_catalog_id() == ItemId::ULTIMATE_IRONMAN_PLATEBODY.id() || item.get_catalog_id() == ItemId::ULTIMATE_IRONMAN_PLATE_TOP.id() || item.get_catalog_id() == ItemId::ULTIMATE_IRONMAN_PLATELEGS.id() || item.get_catalog_id() == ItemId::ULTIMATE_IRONMAN_PLATED_SKIRT.id() {
            self.f().player.get().message(&s("You need to be an Ultimate Ironman to wear this"));
            return false;
        } else if item.get_catalog_id() == ItemId::HARDCORE_IRONMAN_HELM.id() || item.get_catalog_id() == ItemId::HARDCORE_IRONMAN_PLATEBODY.id() || item.get_catalog_id() == ItemId::HARDCORE_IRONMAN_PLATE_TOP.id() || item.get_catalog_id() == ItemId::HARDCORE_IRONMAN_PLATELEGS.id() || item.get_catalog_id() == ItemId::HARDCORE_IRONMAN_PLATED_SKIRT.id() {
            self.f().player.get().message(&s("You need to be a Hardcore Ironman to wear this"));
            return false;
        } else if item.get_catalog_id() == 2254 && self.f().player.get().get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) != -1 {
            self.f().player.get().message(&s("you have not earned the right to wear this yet"));
            self.f().player.get().message(&s("you need to complete the Legends Quest"));
            return false;
        }
        return able_to_wield;
    }
    pub fn get_weapon_aim(&self) -> i32 {
        let mut total: i32 = 1;
        {
            for item in self.f().player.get().get_carried_items().get_inventory().get_items().each() {
                if item.is_wielded() {
                    total += item.get_def(&self.f().player.get().get_world()).get_weapon_aim_bonus();
                }
            }
        }
        return total;
    }
    pub fn get_weapon_power(&self) -> i32 {
        let mut total: i32 = 1;
        {
            for item in self.f().player.get().get_carried_items().get_inventory().get_items().each() {
                if item.is_wielded() {
                    total += item.get_def(&self.f().player.get().get_world()).get_weapon_power_bonus();
                }
            }
        }
        return total;
    }
    pub fn get_armour(&self) -> i32 {
        let mut total: i32 = 1;
        {
            for item in self.f().player.get().get_carried_items().get_inventory().get_items().each() {
                if item.is_wielded() {
                    total = ((total as i64) + (item.get_def(&self.f().player.get().get_world()).get_armour_bonus())) as i32;
                }
            }
        }
        return total;
    }
    pub fn get_magic(&self) -> i32 {
        let mut total: i32 = 1;
        {
            for item in self.f().player.get().get_carried_items().get_inventory().get_items().each() {
                if item.is_wielded() {
                    total += item.get_def(&self.f().player.get().get_world()).get_magic_bonus();
                }
            }
        }
        return total;
    }
    pub fn get_prayer(&self) -> i32 {
        let mut total: i32 = 1;
        {
            for item in self.f().player.get().get_carried_items().get_inventory().get_items().each() {
                if item.is_wielded() {
                    total += item.get_def(&self.f().player.get().get_world()).get_prayer_bonus();
                }
            }
        }
        return total;
    }
}

java_enum! {
    pub EquipmentEquipmentSlot(EquipmentEquipmentSlotFields) "com.openrsc.server.model.container.Equipment$EquipmentSlot" [] {
        index: i32,
    }
    constants {
        SLOT_LARGE_HELMET = 0 => |it| it.init(0);
        SLOT_PLATE_BODY = 1 => |it| it.init(1);
        SLOT_PLATE_LEGS = 2 => |it| it.init(2);
        SLOT_OFFHAND = 3 => |it| it.init(3);
        SLOT_MAINHAND = 4 => |it| it.init(4);
        SLOT_MEDIUM_HELMET = 5 => |it| it.init(5);
        SLOT_CHAIN_BODY = 6 => |it| it.init(6);
        SLOT_SKIRT = 7 => |it| it.init(7);
        SLOT_GLOVES = 8 => |it| it.init(8);
        SLOT_BOOTS = 9 => |it| it.init(9);
        SLOT_NECK = 10 => |it| it.init(10);
        SLOT_CAPE = 11 => |it| it.init(11);
        SLOT_AMMO = 12 => |it| it.init(12);
        SLOT_RING = 13 => |it| it.init(13);
    }
}

impl EquipmentEquipmentSlot {
    pub fn init(&self, index: i32) {
        self.f().index.set(index);
    }
    pub fn get_index(&self) -> i32 {
        return self.f().index.get();
    }
    pub fn get(index: i32) -> EquipmentEquipmentSlot {
        for slot in EquipmentEquipmentSlot::values().each() {
            if slot.get_index() == index {
                return slot;
            }
        }
        return null();
    }
}
