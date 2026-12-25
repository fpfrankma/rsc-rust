// Translated from com.openrsc.server.plugins.authentic.npcs.tutorial.IronMan by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub IronMan(IronManFields): Obj, "com.openrsc.server.plugins.authentic.npcs.tutorial.IronMan" [TalkNpcTrigger, OpNpcTrigger, TakeObjTrigger] {
        ironman_armour_pieces: Array<i32>,
    }
    methods {
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, item| IronMan::of(this).on_take_obj(player, item);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| IronMan::of(this).on_talk_npc(player, npc);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| IronMan::of(this).block_talk_npc(player, n);
        OP_NPC_TRIGGER_BLOCK_OP_NPC: fn(&Obj, &Player, &Npc, &Str) -> bool = |this, player, n, command| IronMan::of(this).block_op_npc(player, n, command);
        OP_NPC_TRIGGER_ON_OP_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Str) -> Later<'b, ()> = |this, player, n, command| IronMan::of(this).on_op_npc(player, n, command);
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, i| IronMan::of(this).block_take_obj(player, i);
    }
}

impl IronMan {
    #[allow(non_snake_case)]
    pub fn IRON_MAN() -> &'static Field<i32> {
        static_field!(i32 = NpcId::IRONMAN.id())
    }
    #[allow(non_snake_case)]
    pub fn ULTIMATE_IRON_MAN() -> &'static Field<i32> {
        static_field!(i32 = NpcId::ULTIMATE_IRONMAN.id())
    }
    #[allow(non_snake_case)]
    pub fn HARDCORE_IRON_MAN() -> &'static Field<i32> {
        static_field!(i32 = NpcId::HARDCORE_IRONMAN.id())
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().ironman_armour_pieces.set(arr!([ItemId::IRONMAN_HELM.id(), ItemId::IRONMAN_PLATEBODY.id(), ItemId::IRONMAN_PLATE_TOP.id(), ItemId::IRONMAN_PLATELEGS.id(), ItemId::IRONMAN_PLATED_SKIRT.id(), ItemId::ULTIMATE_IRONMAN_HELM.id(), ItemId::ULTIMATE_IRONMAN_PLATEBODY.id(), ItemId::ULTIMATE_IRONMAN_PLATE_TOP.id(), ItemId::ULTIMATE_IRONMAN_PLATELEGS.id(), ItemId::ULTIMATE_IRONMAN_PLATED_SKIRT.id(), ItemId::HARDCORE_IRONMAN_HELM.id(), ItemId::HARDCORE_IRONMAN_PLATEBODY.id(), ItemId::HARDCORE_IRONMAN_PLATE_TOP.id(), ItemId::HARDCORE_IRONMAN_PLATELEGS.id(), ItemId::HARDCORE_IRONMAN_PLATED_SKIRT.id()]));
    }
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, item: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            if DataConversions::in_array(&self.f().ironman_armour_pieces.get(), item.get_id()) {
                player.message(&s("I'd better speak to an Ironman Npc for a replacement"));
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            player.set_suspicious_player(true, &s("trying to talk to ironman npc when config is disabled."));
            return;
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == IronMan::IRON_MAN().get() || n.get_id() == IronMan::ULTIMATE_IRON_MAN().get() || n.get_id() == IronMan::HARDCORE_IRON_MAN().get();
    }
    pub fn block_op_npc(&self, player: &Player, n: &Npc, command: &Str) -> bool {
        return n.get_id() == IronMan::IRON_MAN().get() || n.get_id() == IronMan::ULTIMATE_IRON_MAN().get() || n.get_id() == IronMan::HARDCORE_IRON_MAN().get() && command.equals_ignore_case(&s("Armour"));
    }
    pub fn on_op_npc<'a>(&'a self, player: &'a Player, n: &'a Npc, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            return;
        })
    }
    pub fn armour_option<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("You're not an Ironman."), s("Our armour is only for them.")])).await;
        })
    }
    pub fn missing_armour(&self, player: &Player, part: IronManArmourPart) -> bool {
        let mut missing_helm: bool = false;
        let mut missing_body: bool = false;
        let mut missing_legs: bool = false;
        if part == IronManArmourPart::HELM || part == IronManArmourPart::ANY {
            missing_helm = !Functions::ifbankorheld(player, self.get_armour_id(IronManArmourPart::HELM, player.get_iron_man()));
        }
        if part == IronManArmourPart::BODY || part == IronManArmourPart::ANY {
            missing_body = !Functions::ifbankorheld(player, self.get_armour_id(IronManArmourPart::BODY, player.get_iron_man())) && !Functions::ifbankorheld(player, self.get_armour_id(IronManArmourPart::TOP, player.get_iron_man()));
        }
        if part == IronManArmourPart::LEGS || part == IronManArmourPart::ANY {
            missing_legs = !Functions::ifbankorheld(player, self.get_armour_id(IronManArmourPart::LEGS, player.get_iron_man())) && !Functions::ifbankorheld(player, self.get_armour_id(IronManArmourPart::SKIRT, player.get_iron_man()));
        }
        return missing_helm || missing_body || missing_legs;
    }
    pub fn get_armour_id(&self, part: IronManArmourPart, ironman_mode: i32) -> i32 {
        match part.checked() {
            IronManArmourPart::HELM => {
                if ironman_mode == IronmanMode::Ironman.id() {
                    return ItemId::IRONMAN_HELM.id();
                } else if ironman_mode == IronmanMode::Ultimate.id() {
                    return ItemId::ULTIMATE_IRONMAN_HELM.id();
                } else if ironman_mode == IronmanMode::Hardcore.id() {
                    return ItemId::HARDCORE_IRONMAN_HELM.id();
                }
            }
            IronManArmourPart::BODY => {
                if ironman_mode == IronmanMode::Ironman.id() {
                    return ItemId::IRONMAN_PLATEBODY.id();
                } else if ironman_mode == IronmanMode::Ultimate.id() {
                    return ItemId::ULTIMATE_IRONMAN_PLATEBODY.id();
                } else if ironman_mode == IronmanMode::Hardcore.id() {
                    return ItemId::HARDCORE_IRONMAN_PLATEBODY.id();
                }
            }
            IronManArmourPart::TOP => {
                if ironman_mode == IronmanMode::Ironman.id() {
                    return ItemId::IRONMAN_PLATE_TOP.id();
                } else if ironman_mode == IronmanMode::Ultimate.id() {
                    return ItemId::ULTIMATE_IRONMAN_PLATE_TOP.id();
                } else if ironman_mode == IronmanMode::Hardcore.id() {
                    return ItemId::HARDCORE_IRONMAN_PLATE_TOP.id();
                }
            }
            IronManArmourPart::LEGS => {
                if ironman_mode == IronmanMode::Ironman.id() {
                    return ItemId::IRONMAN_PLATELEGS.id();
                } else if ironman_mode == IronmanMode::Ultimate.id() {
                    return ItemId::ULTIMATE_IRONMAN_PLATELEGS.id();
                } else if ironman_mode == IronmanMode::Hardcore.id() {
                    return ItemId::HARDCORE_IRONMAN_PLATELEGS.id();
                }
            }
            IronManArmourPart::SKIRT => {
                if ironman_mode == IronmanMode::Ironman.id() {
                    return ItemId::IRONMAN_PLATED_SKIRT.id();
                } else if ironman_mode == IronmanMode::Ultimate.id() {
                    return ItemId::ULTIMATE_IRONMAN_PLATED_SKIRT.id();
                } else if ironman_mode == IronmanMode::Hardcore.id() {
                    return ItemId::HARDCORE_IRONMAN_PLATED_SKIRT.id();
                }
            }
            _ => {}
        }
        return -1;
    }
    pub fn block_take_obj(&self, player: &Player, i: &GroundItem) -> bool {
        return DataConversions::in_array(&self.f().ironman_armour_pieces.get(), i.get_id());
    }
}

java_enum! {
    pub IronManArmourPart(IronManArmourPartFields) "com.openrsc.server.plugins.authentic.npcs.tutorial.IronMan$ArmourPart" [] {
    }
    constants {
        ANY = 0 => |it| it.init();
        HELM = 1 => |it| it.init();
        BODY = 2 => |it| it.init();
        TOP = 3 => |it| it.init();
        LEGS = 4 => |it| it.init();
        SKIRT = 5 => |it| it.init();
    }
}

impl IronManArmourPart {
    pub fn init(&self) {
    }
}
