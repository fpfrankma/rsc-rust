// Translated from com.openrsc.server.model.states.Action by tools/translate. Do not edit.

use crate::prelude::*;

java_enum! {
    pub Action(ActionFields) "com.openrsc.server.model.states.Action" [] {
        description: Str,
        default_entity_type: StatesEntityType,
    }
    constants {
        idle = 0 => |it| it.init(StatesEntityType::NONE, &s("idle"));
        takeobj = 1 => |it| it.init(StatesEntityType::GROUND_ITEM, &s("takeobj"));
        dropobj = 2 => |it| it.init(StatesEntityType::INVENTORY_ITEM, &s("dropobj"));
        useobj = 3 => |it| it.init(StatesEntityType::GROUND_ITEM, &s("useobj"));
        wearobj = 4 => |it| it.init(StatesEntityType::INVENTORY_ITEM, &s("wearobj"));
        removeobj = 5 => |it| it.init(StatesEntityType::INVENTORY_ITEM, &s("removeobj"));
        spellobj = 6 => |it| it.init(StatesEntityType::GROUND_ITEM, &s("spellobj"));
        talknpc = 7 => |it| it.init(StatesEntityType::NPC, &s("talknpc"));
        attacknpc = 8 => |it| it.init(StatesEntityType::NPC, &s("attacknpc"));
        usenpc = 9 => |it| it.init(StatesEntityType::NPC, &s("usenpc"));
        killnpc = 10 => |it| it.init(StatesEntityType::NPC, &s("killnpc"));
        escapenpc = 11 => |it| it.init(StatesEntityType::NPC, &s("escapenpc"));
        attackbynpc = 12 => |it| it.init(StatesEntityType::NPC, &s("attackbynpc"));
        spellnpc = 13 => |it| it.init(StatesEntityType::NPC, &s("spellnpc"));
        oploc = 14 => |it| it.init(StatesEntityType::LOCATION, &s("oploc"));
        useloc = 15 => |it| it.init(StatesEntityType::LOCATION, &s("useloc"));
        spellloc = 16 => |it| it.init(StatesEntityType::LOCATION, &s("spellloc"));
        opinv = 17 => |it| it.init(StatesEntityType::INVENTORY_ITEM, &s("opinv"));
        useinv = 18 => |it| it.init(StatesEntityType::INVENTORY_ITEM, &s("useinv"));
        spellinv = 19 => |it| it.init(StatesEntityType::INVENTORY_ITEM, &s("spellinv"));
        opbound = 20 => |it| it.init(StatesEntityType::BOUNDARY, &s("opbound"));
        usebound = 21 => |it| it.init(StatesEntityType::BOUNDARY, &s("usebound"));
        spellbound = 22 => |it| it.init(StatesEntityType::BOUNDARY, &s("spellbound"));
        attackplayer = 23 => |it| it.init(StatesEntityType::PLAYER, &s("attackplayer"));
        useplayer = 24 => |it| it.init(StatesEntityType::PLAYER, &s("useplayer"));
        spellplayer = 25 => |it| it.init(StatesEntityType::PLAYER, &s("spellplayer"));
        spellself = 26 => |it| it.init(StatesEntityType::NONE, &s("spellself"));
        spellground = 27 => |it| it.init(StatesEntityType::COORDINATE, &s("spellground"));
        catgrowth = 28 => |it| it.init(StatesEntityType::NONE, &s("catgrowth"));
        wineferment = 29 => |it| it.init(StatesEntityType::NONE, &s("wineferment"));
        command = 30 => |it| it.init(StatesEntityType::NONE, &s("command"));
        playerdeath = 31 => |it| it.init(StatesEntityType::NONE, &s("playerdeath"));
        playerkilledplayer = 32 => |it| it.init(StatesEntityType::PLAYER, &s("playerkilledplayer"));
        playerlogin = 33 => |it| it.init(StatesEntityType::NONE, &s("playerlogin"));
        playerlogout = 34 => |it| it.init(StatesEntityType::NONE, &s("playerlogout"));
        playerrangenpc = 35 => |it| it.init(StatesEntityType::NPC, &s("playerrangenpc"));
        playerrangeplayer = 36 => |it| it.init(StatesEntityType::PLAYER, &s("playerrangeplayer"));
        startup = 37 => |it| it.init(StatesEntityType::NONE, &s("startup"));
        trade = 38 => |it| it.init(StatesEntityType::NONE, &s("opnpc"));
        timedevent = 39 => |it| it.init(StatesEntityType::NONE, &s("timedevent"));
    }
}

impl Action {
    pub fn init(&self, default_entity_type: StatesEntityType, description: &Str) {
        self.f().default_entity_type.set(default_entity_type);
        self.f().description.set(description.clone());
    }
    pub fn get_action_from_plugin(plugin_interface: &Str) -> Action {
        for action in Action::values().each() {
            if action.get_description().equals_ignore_case(plugin_interface) {
                return action;
            }
        }
        return null();
    }
    pub fn to_string(&self) -> Str {
        return self.f().description.get();
    }
    pub fn get_default_entity_type(&self) -> StatesEntityType {
        return self.f().default_entity_type.get();
    }
    pub fn get_description(&self) -> Str {
        return self.f().description.get();
    }
}
