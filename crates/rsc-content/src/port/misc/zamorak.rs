// Translated from com.openrsc.server.plugins.authentic.misc.Zamorak by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Zamorak(ZamorakFields): Obj, "com.openrsc.server.plugins.authentic.misc.Zamorak" [TalkNpcTrigger, TakeObjTrigger, AttackNpcTrigger, PlayerRangeNpcTrigger, SpellNpcTrigger] {
    }
    methods {
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, owner, item| Zamorak::of(this).on_take_obj(owner, item);
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, item| Zamorak::of(this).block_take_obj(player, item);
        ATTACK_NPC_TRIGGER_BLOCK_ATTACK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Zamorak::of(this).block_attack_npc(player, n);
        ATTACK_NPC_TRIGGER_ON_ATTACK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, zamorak| Zamorak::of(this).on_attack_npc(player, zamorak);
        SPELL_NPC_TRIGGER_BLOCK_SPELL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Zamorak::of(this).block_spell_npc(player, n);
        SPELL_NPC_TRIGGER_ON_SPELL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, zamorak| Zamorak::of(this).on_spell_npc(player, zamorak);
        PLAYER_RANGE_NPC_TRIGGER_BLOCK_PLAYER_RANGE_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Zamorak::of(this).block_player_range_npc(player, n);
        PLAYER_RANGE_NPC_TRIGGER_ON_PLAYER_RANGE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, zamorak| Zamorak::of(this).on_player_range_npc(player, zamorak);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Zamorak::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Zamorak::of(this).on_talk_npc(player, n);
    }
}

impl Zamorak {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_take_obj<'a>(&'a self, owner: &'a Player, item: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            let zam: Npc = Functions::ifnearvisnpc_player_int_ints(owner, 7, &arr!([NpcId::MONK_OF_ZAMORAK.id(), NpcId::MONK_OF_ZAMORAK_MACE.id()]));
            if !zam.is_null() && !zam.in_combat() {
                let interaction: NpcInteraction = NpcInteraction::NPC_TALK_TO;
                NpcInteraction::set_interactions(&zam, owner, interaction);
                self.apply_curse(owner, &zam).await;
            } else {
                owner.ground_item_take(item);
            }
        })
    }
    pub fn block_take_obj(&self, player: &Player, item: &GroundItem) -> bool {
        return item.get_id() == ItemId::WINE_OF_ZAMORAK.id() && item.get_x() == 333 && item.get_y() == 434;
    }
    pub fn block_attack_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::MONK_OF_ZAMORAK.id() || n.get_id() == NpcId::MONK_OF_ZAMORAK_MACE.id();
    }
    pub fn on_attack_npc<'a>(&'a self, player: &'a Player, zamorak: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if zamorak.get_id() == NpcId::MONK_OF_ZAMORAK.id() || zamorak.get_id() == NpcId::MONK_OF_ZAMORAK_MACE.id() {
                self.apply_curse(player, zamorak).await;
            }
        })
    }
    pub fn block_spell_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::MONK_OF_ZAMORAK.id() || n.get_id() == NpcId::MONK_OF_ZAMORAK_MACE.id();
    }
    pub fn on_spell_npc<'a>(&'a self, player: &'a Player, zamorak: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if zamorak.get_id() == NpcId::MONK_OF_ZAMORAK.id() || zamorak.get_id() == NpcId::MONK_OF_ZAMORAK_MACE.id() {
                self.apply_curse(player, zamorak).await;
            }
        })
    }
    pub fn block_player_range_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::MONK_OF_ZAMORAK.id() || n.get_id() == NpcId::MONK_OF_ZAMORAK_MACE.id();
    }
    pub fn on_player_range_npc<'a>(&'a self, player: &'a Player, zamorak: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if zamorak.get_id() == NpcId::MONK_OF_ZAMORAK.id() || zamorak.get_id() == NpcId::MONK_OF_ZAMORAK_MACE.id() {
                self.apply_curse(player, zamorak).await;
            }
        })
    }
    pub fn apply_curse<'a>(&'a self, player: &'a Player, zam: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            zam.get_update_flags().set_chat_message(&ChatMessage::new_mob_string_mob(zam, &s("A curse be upon you"), player));
            Functions::delay_1(4).await;
            player.message(&s("You feel slightly weakened"));
            let dmg: i32 = f64::ceil(((player.get_skills().get_max_stat(Skill::HITS().get().id().unwrap()) + 20) as f64) * 0.05) as i32;
            player.damage(dmg);
            let stats: Array<i32> = arr!([Skill::ATTACK().get().id().unwrap(), Skill::DEFENSE().get().id().unwrap(), Skill::STRENGTH().get().id().unwrap()]);
            let send_update: bool = player.get_client_limitations().f().supports_skill_update.get();
            for affected_stat in stats.each() {
                let lower_by: i32 = f64::ceil(((player.get_skills().get_max_stat(affected_stat) + 20) as f64) * 0.05) as i32;
                let new_stat: i32 = i32::max(0, player.get_skills().get_level(affected_stat) - lower_by);
                player.get_skills().set_level_3(affected_stat, new_stat, send_update);
            }
            if !send_update {
                player.get_skills().send_update_all();
            }
            Functions::delay().await;
            zam.set_chasing(player);
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::MONK_OF_ZAMORAK.id() || n.get_id() == NpcId::MONK_OF_ZAMORAK_MACE.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::MONK_OF_ZAMORAK.id() || n.get_id() == NpcId::MONK_OF_ZAMORAK_MACE.id() {
                if n.get_id() == NpcId::MONK_OF_ZAMORAK.id() {
                    Functions::npcsay(player, n, &arr!([s("Save your speech for the altar")])).await;
                } else {
                    Functions::npcsay(player, n, &arr!([s("Who are you to dare speak to the servants of Zamorak ?")])).await;
                }
                n.set_chasing(player);
            }
        })
    }
}
