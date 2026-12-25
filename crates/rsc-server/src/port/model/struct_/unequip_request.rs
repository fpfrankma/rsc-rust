// Translated from com.openrsc.server.model.struct.UnequipRequest by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub UnequipRequest(UnequipRequestFields): Obj, "com.openrsc.server.model.struct.UnequipRequest" [] {
        player: Player,
        item: Item,
        request_type: UnequipRequestRequestType,
        equipment_slot: EquipmentEquipmentSlot,
        inventory_slot: i32,
        sound: Option<bool>,
    }
    methods {
        TO_STRING: fn(&Obj) -> Str = |this| UnequipRequest::of(this).to_string();
    }
}

impl UnequipRequest {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn new_4(player: &Player, item: &Item, type_: UnequipRequestRequestType, sound: Option<bool>) -> Self {
        let this = Self::create();
        this.init_4(player, item, type_, sound);
        this
    }
    pub fn init_4(&self, player: &Player, item: &Item, type_: UnequipRequestRequestType, sound: Option<bool>) {
        self.f().player.set(player.clone());
        self.f().item.set(item.clone());
        self.f().request_type.set(type_);
        self.f().sound.set(sound);
        if self.f().request_type.get() == UnequipRequestRequestType::CHECK_IF_EQUIPMENT_TAB {
            self.f().request_type.set(UnequipRequestRequestType::FROM_INVENTORY);
        }
    }
    pub fn to_string(&self) -> Str {
        return cat!("UnequipRequest{player=", self.f().player.get(), ", item=", self.f().item.get(), ch('}'));
    }
}

java_enum! {
    pub UnequipRequestRequestType(UnequipRequestRequestTypeFields) "com.openrsc.server.model.struct.UnequipRequest$RequestType" [] {
    }
    constants {
        FROM_INVENTORY = 0 => |it| it.init();
        FROM_EQUIPMENT = 1 => |it| it.init();
        FROM_BANK = 2 => |it| it.init();
        CHECK_IF_EQUIPMENT_TAB = 3 => |it| it.init();
    }
}

impl UnequipRequestRequestType {
    pub fn init(&self) {
    }
}
