// Translated from com.openrsc.server.model.struct.EquipRequest by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub EquipRequest(EquipRequestFields): Obj, "com.openrsc.server.model.struct.EquipRequest" [] {
        player: Player,
        item: Item,
        inventory_slot: i32,
        request_type: EquipRequestRequestType,
        sound: bool,
    }
    methods {
        TO_STRING: fn(&Obj) -> Str = |this| EquipRequest::of(this).to_string();
    }
}

impl EquipRequest {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn new_4(player: &Player, item: &Item, type_: EquipRequestRequestType, sound: Option<bool>) -> Self {
        let this = Self::create();
        this.init_4(player, item, type_, sound);
        this
    }
    pub fn init_4(&self, player: &Player, item: &Item, type_: EquipRequestRequestType, sound: Option<bool>) {
        self.f().player.set(player.clone());
        self.f().item.set(item.clone());
        self.f().request_type.set(type_);
        self.f().sound.set(sound.unwrap());
    }
    pub fn to_string(&self) -> Str {
        return cat!("EquipRequest{player=", self.f().player.get(), ", item=", self.f().item.get(), ch('}'));
    }
}

java_enum! {
    pub EquipRequestRequestType(EquipRequestRequestTypeFields) "com.openrsc.server.model.struct.EquipRequest$RequestType" [] {
    }
    constants {
        FROM_INVENTORY = 0 => |it| it.init();
        FROM_BANK = 1 => |it| it.init();
    }
}

impl EquipRequestRequestType {
    pub fn init(&self) {
    }
}
