// Translated from com.openrsc.server.plugins.authentic.misc.Necromancer by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Necromancer(NecromancerFields): Obj, "com.openrsc.server.plugins.authentic.misc.Necromancer" [AttackNpcTrigger, KillNpcTrigger, SpellNpcTrigger, TalkNpcTrigger, PlayerRangeNpcTrigger] {
        zombie_counter: i32,
    }
    methods {
        ATTACK_NPC_TRIGGER_ON_ATTACK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| Necromancer::of(this).on_attack_npc(player, npc);
        ATTACK_NPC_TRIGGER_BLOCK_ATTACK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| Necromancer::of(this).block_attack_npc(player, npc);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, necromancer| Necromancer::of(this).on_kill_npc(player, necromancer);
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| Necromancer::of(this).block_kill_npc(player, npc);
        SPELL_NPC_TRIGGER_ON_SPELL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| Necromancer::of(this).on_spell_npc(player, npc);
        SPELL_NPC_TRIGGER_BLOCK_SPELL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| Necromancer::of(this).block_spell_npc(player, npc);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| Necromancer::of(this).on_talk_npc(player, npc);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| Necromancer::of(this).block_talk_npc(player, npc);
        PLAYER_RANGE_NPC_TRIGGER_ON_PLAYER_RANGE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| Necromancer::of(this).on_player_range_npc(player, npc);
        PLAYER_RANGE_NPC_TRIGGER_BLOCK_PLAYER_RANGE_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| Necromancer::of(this).block_player_range_npc(player, npc);
    }
}

impl Necromancer {
    pub const MAX_ZOMBIE_COUNT: i32 = 7;
    pub const ZOMBIE_RADIUS: i32 = 10;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_attack_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            self.attack_necromancer(player, npc).await;
        })
    }
    pub fn block_attack_npc(&self, player: &Player, npc: &Npc) -> bool {
        return self.can_block(player, npc);
    }
    pub fn can_block(&self, player: &Player, npc: &Npc) -> bool {
        return self.is_necromancer(npc) && (self.can_spawn_zombie() || self.is_zombie_in_range(player));
    }
    pub fn is_necromancer(&self, npc: &Npc) -> bool {
        return npc.get_id() == NpcId::NECROMANCER.id();
    }
    pub fn is_zombie_in_range(&self, player: &Player) -> bool {
        for npc in player.get_view_area().get_npcs_in_view().each() {
            if self.is_zombie(&npc) && !npc.is_busy() && player.within_range_entity_int(&npc, Necromancer::ZOMBIE_RADIUS) {
                return true;
            }
        }
        return false;
    }
    pub fn is_zombie(&self, npc: &Npc) -> bool {
        return npc.get_id() == NpcId::ZOMBIE_INVOKED.id();
    }
    pub fn attack_necromancer<'a>(&'a self, player: &'a Player, necromancer: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if self.can_spawn_zombie() {
                self.f().zombie_counter.add(1);
                Functions::npcsay(player, necromancer, &arr!([s("I summon the undead to smite you down")])).await;
                let zombie: Npc = Functions::addnpc(&necromancer.get_world(), NpcId::ZOMBIE_INVOKED.id(), necromancer.get_x(), necromancer.get_y());
                Functions::delay_1(3).await;
                zombie.set_chasing(player);
            } else {
                let zombie: Npc = Functions::ifnearvisnpc(player, NpcId::ZOMBIE_INVOKED.id(), Necromancer::ZOMBIE_RADIUS);
                if zombie.is_null() {
                    return;
                }
                Functions::npcsay(player, &zombie, &arr!([s("Raargh")])).await;
                zombie.set_chasing(player);
            }
        })
    }
    pub fn can_spawn_zombie(&self) -> bool {
        return self.f().zombie_counter.get() < Necromancer::MAX_ZOMBIE_COUNT;
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, necromancer: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            self.f().zombie_counter.set(0);
            let zombie: Npc = Functions::addnpc(&player.get_world(), NpcId::ZOMBIE_INVOKED.id(), player.get_x(), player.get_y());
            zombie.start_combat(player);
        })
    }
    pub fn block_kill_npc(&self, player: &Player, npc: &Npc) -> bool {
        return self.is_necromancer(npc);
    }
    pub fn on_spell_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            self.attack_necromancer(player, npc).await;
        })
    }
    pub fn block_spell_npc(&self, player: &Player, npc: &Npc) -> bool {
        return self.can_block(player, npc);
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            player.player_server_message(MessageType::QUEST, &s("Invrigar the necromancer is not interested in talking"));
        })
    }
    pub fn block_talk_npc(&self, player: &Player, npc: &Npc) -> bool {
        return self.is_necromancer(npc);
    }
    pub fn on_player_range_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            self.attack_necromancer(player, npc).await;
        })
    }
    pub fn block_player_range_npc(&self, player: &Player, npc: &Npc) -> bool {
        return self.can_block(player, npc);
    }
}
