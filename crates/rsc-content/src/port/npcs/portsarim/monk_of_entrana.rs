// Translated from com.openrsc.server.plugins.authentic.npcs.portsarim.MonkOfEntrana by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub MonkOfEntrana(MonkOfEntranaFields): Obj, "com.openrsc.server.plugins.authentic.npcs.portsarim.MonkOfEntrana" [OpLocTrigger, TalkNpcTrigger] {
        blocked_items: Array<i32>,
        blocked_items_custom: Array<i32>,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| MonkOfEntrana::of(this).block_talk_npc(player, npc);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| MonkOfEntrana::of(this).on_talk_npc(player, npc);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, game_object, command| MonkOfEntrana::of(this).on_op_loc(player, game_object, command);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, game_object, command| MonkOfEntrana::of(this).block_op_loc(player, game_object, command);
    }
}

impl MonkOfEntrana {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().blocked_items.set(arr!([ItemId::BRONZE_ARROWS.id(), ItemId::IRON_ARROWS.id(), ItemId::STEEL_ARROWS.id(), ItemId::MITHRIL_ARROWS.id(), ItemId::ADAMANTITE_ARROWS.id(), ItemId::RUNE_ARROWS.id(), ItemId::ICE_ARROWS.id(), ItemId::POISON_BRONZE_ARROWS.id(), ItemId::POISON_IRON_ARROWS.id(), ItemId::POISON_STEEL_ARROWS.id(), ItemId::POISON_MITHRIL_ARROWS.id(), ItemId::POISON_ADAMANTITE_ARROWS.id(), ItemId::POISON_RUNE_ARROWS.id(), ItemId::BRONZE_ARROW_HEADS.id(), ItemId::IRON_ARROW_HEADS.id(), ItemId::STEEL_ARROW_HEADS.id(), ItemId::MITHRIL_ARROW_HEADS.id(), ItemId::ADAMANTITE_ARROW_HEADS.id(), ItemId::RUNE_ARROW_HEADS.id(), ItemId::BRONZE_AXE.id(), ItemId::IRON_AXE.id(), ItemId::STEEL_AXE.id(), ItemId::BLACK_AXE.id(), ItemId::MITHRIL_AXE.id(), ItemId::ADAMANTITE_AXE.id(), ItemId::RUNE_AXE.id(), ItemId::BRONZE_BATTLE_AXE.id(), ItemId::IRON_BATTLE_AXE.id(), ItemId::STEEL_BATTLE_AXE.id(), ItemId::BLACK_BATTLE_AXE.id(), ItemId::MITHRIL_BATTLE_AXE.id(), ItemId::ADAMANTITE_BATTLE_AXE.id(), ItemId::RUNE_BATTLE_AXE.id(), ItemId::DRAGON_AXE.id(), ItemId::BATTLESTAFF.id(), ItemId::BATTLESTAFF_OF_AIR.id(), ItemId::BATTLESTAFF_OF_WATER.id(), ItemId::BATTLESTAFF_OF_EARTH.id(), ItemId::BATTLESTAFF_OF_FIRE.id(), ItemId::ENCHANTED_BATTLESTAFF_OF_AIR.id(), ItemId::ENCHANTED_BATTLESTAFF_OF_WATER.id(), ItemId::ENCHANTED_BATTLESTAFF_OF_EARTH.id(), ItemId::ENCHANTED_BATTLESTAFF_OF_FIRE.id(), ItemId::LONGBOW.id(), ItemId::OAK_LONGBOW.id(), ItemId::WILLOW_LONGBOW.id(), ItemId::MAPLE_LONGBOW.id(), ItemId::YEW_LONGBOW.id(), ItemId::MAGIC_LONGBOW.id(), ItemId::SHORTBOW.id(), ItemId::OAK_SHORTBOW.id(), ItemId::WILLOW_SHORTBOW.id(), ItemId::MAPLE_SHORTBOW.id(), ItemId::YEW_SHORTBOW.id(), ItemId::MAGIC_SHORTBOW.id(), ItemId::LEATHER_ARMOUR.id(), ItemId::BRONZE_CHAIN_MAIL_BODY.id(), ItemId::IRON_CHAIN_MAIL_BODY.id(), ItemId::STEEL_CHAIN_MAIL_BODY.id(), ItemId::BLACK_CHAIN_MAIL_BODY.id(), ItemId::MITHRIL_CHAIN_MAIL_BODY.id(), ItemId::ADAMANTITE_CHAIN_MAIL_BODY.id(), ItemId::RUNE_CHAIN_MAIL_BODY.id(), ItemId::PHOENIX_CROSSBOW.id(), ItemId::CROSSBOW.id(), ItemId::CROSSBOW_BOLTS.id(), ItemId::POISON_CROSSBOW_BOLTS.id(), ItemId::OYSTER_PEARL_BOLTS.id(), ItemId::OYSTER_PEARL_BOLT_TIPS.id(), ItemId::BRONZE_DAGGER.id(), ItemId::IRON_DAGGER.id(), ItemId::STEEL_DAGGER.id(), ItemId::BLACK_DAGGER.id(), ItemId::MITHRIL_DAGGER.id(), ItemId::ADAMANTITE_DAGGER.id(), ItemId::RUNE_DAGGER.id(), ItemId::POISONED_BRONZE_DAGGER.id(), ItemId::POISONED_IRON_DAGGER.id(), ItemId::POISONED_STEEL_DAGGER.id(), ItemId::POISONED_BLACK_DAGGER.id(), ItemId::POISONED_MITHRIL_DAGGER.id(), ItemId::POISONED_ADAMANTITE_DAGGER.id(), ItemId::POISONED_RUNE_DAGGER.id(), ItemId::DWARF_CANNON_BASE.id(), ItemId::DWARF_CANNON_STAND.id(), ItemId::DWARF_CANNON_BARRELS.id(), ItemId::DWARF_CANNON_FURNACE.id(), ItemId::MEDIUM_BRONZE_HELMET.id(), ItemId::MEDIUM_IRON_HELMET.id(), ItemId::MEDIUM_STEEL_HELMET.id(), ItemId::MEDIUM_BLACK_HELMET.id(), ItemId::MEDIUM_MITHRIL_HELMET.id(), ItemId::MEDIUM_ADAMANTITE_HELMET.id(), ItemId::MEDIUM_RUNE_HELMET.id(), ItemId::DRAGON_MEDIUM_HELMET.id(), ItemId::LARGE_BRONZE_HELMET.id(), ItemId::LARGE_IRON_HELMET.id(), ItemId::LARGE_STEEL_HELMET.id(), ItemId::LARGE_BLACK_HELMET.id(), ItemId::LARGE_MITHRIL_HELMET.id(), ItemId::LARGE_ADAMANTITE_HELMET.id(), ItemId::LARGE_RUNE_HELMET.id(), ItemId::BRONZE_MACE.id(), ItemId::IRON_MACE.id(), ItemId::STEEL_MACE.id(), ItemId::BLACK_MACE.id(), ItemId::MITHRIL_MACE.id(), ItemId::ADAMANTITE_MACE.id(), ItemId::RUNE_MACE.id(), ItemId::BRONZE_PLATE_MAIL_BODY.id(), ItemId::IRON_PLATE_MAIL_BODY.id(), ItemId::STEEL_PLATE_MAIL_BODY.id(), ItemId::BLACK_PLATE_MAIL_BODY.id(), ItemId::MITHRIL_PLATE_MAIL_BODY.id(), ItemId::ADAMANTITE_PLATE_MAIL_BODY.id(), ItemId::RUNE_PLATE_MAIL_BODY.id(), ItemId::BRONZE_PLATE_MAIL_LEGS.id(), ItemId::IRON_PLATE_MAIL_LEGS.id(), ItemId::STEEL_PLATE_MAIL_LEGS.id(), ItemId::BLACK_PLATE_MAIL_LEGS.id(), ItemId::MITHRIL_PLATE_MAIL_LEGS.id(), ItemId::ADAMANTITE_PLATE_MAIL_LEGS.id(), ItemId::RUNE_PLATE_MAIL_LEGS.id(), ItemId::BRONZE_PLATE_MAIL_TOP.id(), ItemId::IRON_PLATE_MAIL_TOP.id(), ItemId::STEEL_PLATE_MAIL_TOP.id(), ItemId::BLACK_PLATE_MAIL_TOP.id(), ItemId::MITHRIL_PLATE_MAIL_TOP.id(), ItemId::ADAMANTITE_PLATE_MAIL_TOP.id(), ItemId::RUNE_PLATE_MAIL_TOP.id(), ItemId::BRONZE_PLATED_SKIRT.id(), ItemId::IRON_PLATED_SKIRT.id(), ItemId::STEEL_PLATED_SKIRT.id(), ItemId::BLACK_PLATED_SKIRT.id(), ItemId::MITHRIL_PLATED_SKIRT.id(), ItemId::ADAMANTITE_PLATED_SKIRT.id(), ItemId::RUNE_SKIRT.id(), ItemId::BRONZE_SCIMITAR.id(), ItemId::IRON_SCIMITAR.id(), ItemId::STEEL_SCIMITAR.id(), ItemId::BLACK_SCIMITAR.id(), ItemId::MITHRIL_SCIMITAR.id(), ItemId::ADAMANTITE_SCIMITAR.id(), ItemId::RUNE_SCIMITAR.id(), ItemId::BRONZE_SQUARE_SHIELD.id(), ItemId::IRON_SQUARE_SHIELD.id(), ItemId::STEEL_SQUARE_SHIELD.id(), ItemId::BLACK_SQUARE_SHIELD.id(), ItemId::MITHRIL_SQUARE_SHIELD.id(), ItemId::ADAMANTITE_SQUARE_SHIELD.id(), ItemId::RUNE_SQUARE_SHIELD.id(), ItemId::DRAGON_SQUARE_SHIELD.id(), ItemId::BRONZE_KITE_SHIELD.id(), ItemId::IRON_KITE_SHIELD.id(), ItemId::STEEL_KITE_SHIELD.id(), ItemId::BLACK_KITE_SHIELD.id(), ItemId::MITHRIL_KITE_SHIELD.id(), ItemId::ADAMANTITE_KITE_SHIELD.id(), ItemId::RUNE_KITE_SHIELD.id(), ItemId::WOODEN_SHIELD.id(), ItemId::ANTI_DRAGON_BREATH_SHIELD.id(), ItemId::BRONZE_SPEAR.id(), ItemId::IRON_SPEAR.id(), ItemId::STEEL_SPEAR.id(), ItemId::MITHRIL_SPEAR.id(), ItemId::ADAMANTITE_SPEAR.id(), ItemId::RUNE_SPEAR.id(), ItemId::POISONED_BRONZE_SPEAR.id(), ItemId::POISONED_IRON_SPEAR.id(), ItemId::POISONED_STEEL_SPEAR.id(), ItemId::POISONED_MITHRIL_SPEAR.id(), ItemId::POISONED_ADAMANTITE_SPEAR.id(), ItemId::POISONED_RUNE_SPEAR.id(), ItemId::BRONZE_2_HANDED_SWORD.id(), ItemId::IRON_2_HANDED_SWORD.id(), ItemId::STEEL_2_HANDED_SWORD.id(), ItemId::BLACK_2_HANDED_SWORD.id(), ItemId::MITHRIL_2_HANDED_SWORD.id(), ItemId::ADAMANTITE_2_HANDED_SWORD.id(), ItemId::RUNE_2_HANDED_SWORD.id(), ItemId::BRONZE_SHORT_SWORD.id(), ItemId::IRON_SHORT_SWORD.id(), ItemId::STEEL_SHORT_SWORD.id(), ItemId::BLACK_SHORT_SWORD.id(), ItemId::MITHRIL_SHORT_SWORD.id(), ItemId::ADAMANTITE_SHORT_SWORD.id(), ItemId::RUNE_SHORT_SWORD.id(), ItemId::BRONZE_LONG_SWORD.id(), ItemId::IRON_LONG_SWORD.id(), ItemId::STEEL_LONG_SWORD.id(), ItemId::BLACK_LONG_SWORD.id(), ItemId::MITHRIL_LONG_SWORD.id(), ItemId::ADAMANTITE_LONG_SWORD.id(), ItemId::RUNE_LONG_SWORD.id(), ItemId::DRAGON_SWORD.id(), ItemId::BRONZE_THROWING_DART.id(), ItemId::IRON_THROWING_DART.id(), ItemId::STEEL_THROWING_DART.id(), ItemId::MITHRIL_THROWING_DART.id(), ItemId::ADAMANTITE_THROWING_DART.id(), ItemId::RUNE_THROWING_DART.id(), ItemId::BRONZE_DART_TIPS.id(), ItemId::IRON_DART_TIPS.id(), ItemId::STEEL_DART_TIPS.id(), ItemId::MITHRIL_DART_TIPS.id(), ItemId::ADAMANTITE_DART_TIPS.id(), ItemId::RUNE_DART_TIPS.id(), ItemId::POISONED_BRONZE_THROWING_DART.id(), ItemId::POISONED_IRON_THROWING_DART.id(), ItemId::POISONED_STEEL_THROWING_DART.id(), ItemId::POISONED_MITHRIL_THROWING_DART.id(), ItemId::POISONED_ADAMANTITE_THROWING_DART.id(), ItemId::POISONED_RUNE_THROWING_DART.id(), ItemId::BRONZE_THROWING_KNIFE.id(), ItemId::IRON_THROWING_KNIFE.id(), ItemId::STEEL_THROWING_KNIFE.id(), ItemId::BLACK_THROWING_KNIFE.id(), ItemId::MITHRIL_THROWING_KNIFE.id(), ItemId::ADAMANTITE_THROWING_KNIFE.id(), ItemId::RUNE_THROWING_KNIFE.id(), ItemId::POISONED_BRONZE_THROWING_KNIFE.id(), ItemId::POISONED_IRON_THROWING_KNIFE.id(), ItemId::POISONED_STEEL_THROWING_KNIFE.id(), ItemId::POISONED_BLACK_THROWING_KNIFE.id(), ItemId::POISONED_MITHRIL_THROWING_KNIFE.id(), ItemId::POISONED_ADAMANTITE_THROWING_KNIFE.id(), ItemId::POISONED_RUNE_THROWING_KNIFE.id(), ItemId::SILVERLIGHT.id(), ItemId::STAKE.id(), ItemId::EXCALIBUR.id(), ItemId::FALADIAN_KNIGHTS_SWORD.id(), ItemId::MACE_OF_ZAMORAK.id(), ItemId::KHAZARD_HELMET.id(), ItemId::KHAZARD_CHAINMAIL.id(), ItemId::BLOODY_AXE_OF_ZAMORAK.id(), ItemId::CARNILLEAN_ARMOUR.id(), ItemId::CATTLE_PROD.id(), ItemId::STAFF_OF_IBAN.id(), ItemId::STAFF_OF_ARMADYL.id(), ItemId::PROTOTYPE_THROWING_DART.id(), ItemId::PROTOTYPE_DART_TIP.id()]));
        self.f().blocked_items_custom.set(arr!([ItemId::HALLOWEEN_CRACKER.id(), ItemId::DRAGON_ARROWS.id(), ItemId::POISON_DRAGON_ARROWS.id(), ItemId::DRAGON_BOLTS.id(), ItemId::POISON_DRAGON_BOLTS.id()]));
    }
    pub fn item_is_blocked(&self, player: &Player, item: &Item) -> bool {
        if item.get_catalog_id() <= ItemId::SCYTHE.id() {
            return DataConversions::in_array(&self.f().blocked_items.get(), item.get_catalog_id());
        } else {
            let def: ItemDefinition = item.get_def(&player.get_world());
            if def.is_wieldable() {
                if def.get_wield_position() == EquipmentEquipmentSlot::SLOT_NECK.get_index() || def.get_wield_position() == EquipmentEquipmentSlot::SLOT_CAPE.get_index() {
                    return false;
                }
                if def.get_required_skill_index() == Skill::RANGED().get().id().unwrap() {
                    return true;
                }
                return def.get_weapon_power_bonus() != 0 || def.get_weapon_aim_bonus() != 0 || def.get_armour_bonus() != 0;
            }
            return DataConversions::in_array(&self.f().blocked_items_custom.get(), item.get_catalog_id());
        }
        unreachable!()
    }
    pub fn player_not_allowed_on_entrana(&self, player: &Player) -> bool {
        {
            for item in player.get_carried_items().get_inventory().get_items().each() {
                if self.item_is_blocked(player, &item) {
                    return true;
                }
            }
        }
        return false;
    }
    pub fn block_talk_npc(&self, player: &Player, npc: &Npc) -> bool {
        return npc.get_id() == NpcId::MONK_OF_ENTRANA_PORTSARIM.id() || npc.get_id() == NpcId::MONK_OF_ENTRANA_UNRELEASED.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if !player.get_world().get_server().get_config().f().member_world.get() {
                return;
            }
            if npc.get_id() == NpcId::MONK_OF_ENTRANA_PORTSARIM.id() {
                Functions::npcsay(player, npc, &arr!([s("Are you looking to take passage to our holy island?"), s("If so your weapons and armour must be left behind")])).await;
                if Functions::multi_3(player, npc, &arr!([s("No I don't wish to go"), s("Yes, Okay I'm ready to go")])).await == 1 {
                    Functions::mes(&arr!([s("The monk quickly searches you")]));
                    Functions::delay_1(5).await;
                    if self.player_not_allowed_on_entrana(player) {
                        Functions::npcsay(player, npc, &arr!([s("Sorry we cannow allow you on to our island"), s("Make sure you are not carrying weapons or armour please")])).await;
                    } else {
                        Functions::mes(&arr!([s("You board the ship")]));
                        Functions::delay_1(5).await;
                        player.teleport_3(418, 570, false);
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("The ship arrives at Entrana")]));
                    }
                }
            } else if npc.get_id() == NpcId::MONK_OF_ENTRANA_UNRELEASED.id() {
                Functions::npcsay(player, npc, &arr!([s("Are you looking to take passage back to port sarim?")])).await;
                if Functions::multi_3(player, npc, &arr!([s("No I don't wish to go"), s("Yes, Okay I'm ready to go")])).await == 1 {
                    Functions::mes(&arr!([s("You board the ship")]));
                    Functions::delay_1(3).await;
                    player.teleport_3(264, 660, false);
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("The ship arrives at Port Sarim")]));
                    Functions::delay_1(3).await;
                }
                return;
            }
        })
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, game_object: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            let monk: Npc = Functions::ifnearvisnpc(player, NpcId::MONK_OF_ENTRANA_PORTSARIM.id(), 10);
            if !monk.is_null() {
                monk.initialize_talk_script(player);
            } else {
                player.message(&s("I need to speak to the monk before boarding the ship."));
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, game_object: &GameObject, command: &Str) -> bool {
        return game_object.get_id() == SceneryId::SHIP_BACK_ENTRANA.id() || game_object.get_id() == SceneryId::SHIP_MIDDLE_ENTRANA.id() || game_object.get_id() == SceneryId::SHIP_FRONT_ENTRANA.id();
    }
}
