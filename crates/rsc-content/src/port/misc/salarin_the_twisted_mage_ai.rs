// Translated from com.openrsc.server.plugins.authentic.misc.SalarinTheTwistedMageAI by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SalarinTheTwistedMageAI(SalarinTheTwistedMageAIFields): Obj, "com.openrsc.server.plugins.authentic.misc.SalarinTheTwistedMageAI" [SpellNpcTrigger] {
    }
    methods {
        SPELL_NPC_TRIGGER_BLOCK_SPELL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| SalarinTheTwistedMageAI::of(this).block_spell_npc(player, n);
        SPELL_NPC_TRIGGER_ON_SPELL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| SalarinTheTwistedMageAI::of(this).on_spell_npc(player, n);
    }
}

impl SalarinTheTwistedMageAI {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_spell_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::SALARIN_THE_TWISTED.id() && (player.get_skills().get_level(Skill::ATTACK().get().id().unwrap()) > 2 || player.get_skills().get_level(Skill::STRENGTH().get().id().unwrap()) > 2);
    }
    pub fn on_spell_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::SALARIN_THE_TWISTED.id() && (player.get_skills().get_level(Skill::ATTACK().get().id().unwrap()) > 2 || player.get_skills().get_level(Skill::STRENGTH().get().id().unwrap()) > 2) {
                if !player.within_range_entity_int(n, 5) {
                    return;
                }
                n.get_update_flags().set_chat_message(&ChatMessage::new_mob_string_mob(n, &s("Amshalaraz Nithcosh dimarilo"), player));
                Functions::delay().await;
                player.message(&s("You suddenly feel much weaker"));
                let send_update: bool = player.get_client_limitations().f().supports_skill_update.get();
                player.get_skills().set_level_3(Skill::ATTACK().get().id().unwrap(), 0, send_update);
                player.get_skills().set_level_3(Skill::STRENGTH().get().id().unwrap(), 0, send_update);
                if !send_update {
                    player.get_skills().send_update_all();
                }
            }
        })
    }
}
