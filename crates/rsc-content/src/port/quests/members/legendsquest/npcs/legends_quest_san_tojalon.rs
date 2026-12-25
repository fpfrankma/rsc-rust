// Translated from com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.LegendsQuestSanTojalon by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LegendsQuestSanTojalon(LegendsQuestSanTojalonFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.LegendsQuestSanTojalon" [AttackNpcTrigger, KillNpcTrigger, SpellNpcTrigger, PlayerRangeNpcTrigger, EscapeNpcTrigger] {
    }
    methods {
        ATTACK_NPC_TRIGGER_BLOCK_ATTACK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LegendsQuestSanTojalon::of(this).block_attack_npc(player, n);
        ATTACK_NPC_TRIGGER_ON_ATTACK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| LegendsQuestSanTojalon::of(this).on_attack_npc(player, n);
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LegendsQuestSanTojalon::of(this).block_kill_npc(player, n);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| LegendsQuestSanTojalon::of(this).on_kill_npc(player, n);
        SPELL_NPC_TRIGGER_BLOCK_SPELL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LegendsQuestSanTojalon::of(this).block_spell_npc(player, n);
        SPELL_NPC_TRIGGER_ON_SPELL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| LegendsQuestSanTojalon::of(this).on_spell_npc(player, n);
        PLAYER_RANGE_NPC_TRIGGER_BLOCK_PLAYER_RANGE_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LegendsQuestSanTojalon::of(this).block_player_range_npc(player, n);
        PLAYER_RANGE_NPC_TRIGGER_ON_PLAYER_RANGE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| LegendsQuestSanTojalon::of(this).on_player_range_npc(player, n);
        ESCAPE_NPC_TRIGGER_BLOCK_ESCAPE_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LegendsQuestSanTojalon::of(this).block_escape_npc(player, n);
        ESCAPE_NPC_TRIGGER_ON_ESCAPE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| LegendsQuestSanTojalon::of(this).on_escape_npc(player, n);
    }
}

impl LegendsQuestSanTojalon {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_attack_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::SAN_TOJALON.id() && !player.get_carried_items().has_catalog_id_2(ItemId::A_CHUNK_OF_CRYSTAL.id(), &Optional::of(&Some(false))) && !player.get_cache().has_key(&s("cavernous_opening"));
    }
    pub fn on_attack_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::SAN_TOJALON.id() && !player.get_carried_items().has_catalog_id_2(ItemId::A_CHUNK_OF_CRYSTAL.id(), &Optional::of(&Some(false))) && !player.get_cache().has_key(&s("cavernous_opening")) {
                self.attack_message(player, n).await;
            }
        })
    }
    pub fn attack_message<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::SAN_TOJALON.id() && !player.get_carried_items().has_catalog_id_2(ItemId::A_CHUNK_OF_CRYSTAL.id(), &Optional::of(&Some(false))) && !player.get_cache().has_key(&s("cavernous_opening")) {
                Functions::npcsay(player, n, &arr!([s("You have entered the Viyeldi caves and  your bravery must be tested.")])).await;
                n.set_chasing(player);
                Functions::npcsay(player, n, &arr!([s("Prepare yourself...San Tojalon will test your mettle.")])).await;
            }
        })
    }
    pub fn block_kill_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::SAN_TOJALON.id() && !player.get_cache().has_key(&s("cavernous_opening")) || n.get_id() == NpcId::SAN_TOJALON.id() && player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 8 && player.get_cache().has_key(&s("viyeldi_companions"));
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::SAN_TOJALON.id() && player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 8 && player.get_cache().has_key(&s("viyeldi_companions")) {
                n.remove();
                if player.get_cache().has_key(&s("viyeldi_companions")) && player.get_cache().get_int(&s("viyeldi_companions")) == 1 {
                    player.get_cache().set(&s("viyeldi_companions"), 2);
                }
                Functions::mes(&arr!([s("A nerve tingling scream echoes around you as you slay the dead Hero.")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("@yel@San Tojalon: Ahhhggggh")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("@yel@San Tojalon: Forever must I live in this torment till this beast is slain...")]));
                Functions::delay_1(2).await;
                Functions::delay().await;
                LegendsQuestNezikchened::demon_fight(player).await;
            }
            if n.get_id() == NpcId::SAN_TOJALON.id() && !player.get_cache().has_key(&s("cavernous_opening")) {
                if player.get_carried_items().has_catalog_id_2(ItemId::A_CHUNK_OF_CRYSTAL.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::A_RED_CRYSTAL.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::A_GLOWING_RED_CRYSTAL.id(), &Optional::of(&Some(false))) {
                    Functions::npcsay(player, n, &arr!([s("A fearsome foe you are, and bettered me once have you done already.")])).await;
                    player.message(&s("Your opponent is retreating"));
                    n.remove();
                } else {
                    Functions::npcsay(player, n, &arr!([s("You have proved yourself of the honour..")])).await;
                    player.reset_combat_event();
                    n.reset_combat_event();
                    player.message(&s("Your opponent is retreating"));
                    Functions::npcsay(player, n, &arr!([s("")])).await;
                    n.remove();
                    Functions::mes(&arr!([s("A piece of crystal forms in midair and falls to the floor.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("You place the crystal in your inventory.")]));
                    Functions::delay_1(2).await;
                    Functions::give(player, ItemId::A_CHUNK_OF_CRYSTAL.id(), 1);
                }
            }
        })
    }
    pub fn block_spell_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::SAN_TOJALON.id() && !player.get_carried_items().has_catalog_id_2(ItemId::A_CHUNK_OF_CRYSTAL.id(), &Optional::of(&Some(false))) && !player.get_cache().has_key(&s("cavernous_opening"));
    }
    pub fn on_spell_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::SAN_TOJALON.id() && !player.get_carried_items().has_catalog_id_2(ItemId::A_CHUNK_OF_CRYSTAL.id(), &Optional::of(&Some(false))) && !player.get_cache().has_key(&s("cavernous_opening")) {
                self.attack_message(player, n).await;
            }
        })
    }
    pub fn block_player_range_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::SAN_TOJALON.id() && !player.get_carried_items().has_catalog_id_2(ItemId::A_CHUNK_OF_CRYSTAL.id(), &Optional::of(&Some(false))) && !player.get_cache().has_key(&s("cavernous_opening"));
    }
    pub fn on_player_range_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::SAN_TOJALON.id() && !player.get_carried_items().has_catalog_id_2(ItemId::A_CHUNK_OF_CRYSTAL.id(), &Optional::of(&Some(false))) && !player.get_cache().has_key(&s("cavernous_opening")) {
                self.attack_message(player, n).await;
            }
        })
    }
    pub fn block_escape_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::SAN_TOJALON.id() && player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 8 && player.get_cache().has_key(&s("viyeldi_companions"));
    }
    pub fn on_escape_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::SAN_TOJALON.id() && player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 8 && player.get_cache().has_key(&s("viyeldi_companions")) {
                n.remove();
                Functions::mes(&arr!([s("As you try to make your escape,")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("the Viyeldi fighter is recalled by the demon...")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("@yel@Nezikchened : Ha, ha ha!")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("@yel@Nezikchened : Run then fetid worm...and never touch my totem again...")]));
                Functions::delay_1(2).await;
            }
        })
    }
}
