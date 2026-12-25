// Translated from com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.LegendsQuestNezikchened by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LegendsQuestNezikchened(LegendsQuestNezikchenedFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.LegendsQuestNezikchened" [SpellNpcTrigger, EscapeNpcTrigger, KillNpcTrigger, PlayerRangeNpcTrigger, AttackNpcTrigger] {
    }
    methods {
        SPELL_NPC_TRIGGER_BLOCK_SPELL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LegendsQuestNezikchened::of(this).block_spell_npc(player, n);
        SPELL_NPC_TRIGGER_ON_SPELL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| LegendsQuestNezikchened::of(this).on_spell_npc(player, n);
        ESCAPE_NPC_TRIGGER_BLOCK_ESCAPE_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LegendsQuestNezikchened::of(this).block_escape_npc(player, n);
        ESCAPE_NPC_TRIGGER_ON_ESCAPE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| LegendsQuestNezikchened::of(this).on_escape_npc(player, n);
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LegendsQuestNezikchened::of(this).block_kill_npc(player, n);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| LegendsQuestNezikchened::of(this).on_kill_npc(player, n);
        PLAYER_RANGE_NPC_TRIGGER_BLOCK_PLAYER_RANGE_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LegendsQuestNezikchened::of(this).block_player_range_npc(player, n);
        PLAYER_RANGE_NPC_TRIGGER_ON_PLAYER_RANGE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| LegendsQuestNezikchened::of(this).on_player_range_npc(player, n);
        ATTACK_NPC_TRIGGER_ON_ATTACK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, affectedmob| LegendsQuestNezikchened::of(this).on_attack_npc(player, affectedmob);
        ATTACK_NPC_TRIGGER_BLOCK_ATTACK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LegendsQuestNezikchened::of(this).block_attack_npc(player, n);
    }
}

impl LegendsQuestNezikchened {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn summon_viyeldi_companions<'a>(player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let mut companion: Npc = null();
            if player.get_cache().has_key(&s("viyeldi_companions")) && player.get_cache().get_int(&s("viyeldi_companions")) == 1 {
                companion = Functions::addnpc_int_int_int_int_player(NpcId::SAN_TOJALON.id(), player.get_x(), player.get_y(), TimeUnit::SECONDS.to_millis(500) as i32, player);
            }
            if player.get_cache().has_key(&s("viyeldi_companions")) && player.get_cache().get_int(&s("viyeldi_companions")) == 2 {
                companion = Functions::addnpc_int_int_int_int_player(NpcId::IRVIG_SENAY.id(), player.get_x(), player.get_y(), TimeUnit::SECONDS.to_millis(500) as i32, player);
            }
            if player.get_cache().has_key(&s("viyeldi_companions")) && player.get_cache().get_int(&s("viyeldi_companions")) == 3 {
                companion = Functions::addnpc_int_int_int_int_player(NpcId::RANALPH_DEVERE.id(), player.get_x(), player.get_y(), TimeUnit::SECONDS.to_millis(500) as i32, player);
            }
            if player.get_cache().has_key(&s("viyeldi_companions")) && player.get_cache().get_int(&s("viyeldi_companions")) == 4 {
                companion = Functions::addnpc_int_int_int_int_player(NpcId::NEZIKCHENED.id(), player.get_x(), player.get_y(), TimeUnit::SECONDS.to_millis(500) as i32, player);
            }
            if !companion.is_null() {
                Functions::npcsay(player, &companion, &arr!([s("Corrupted are we now that Viyeldi is slain..")])).await;
                companion.start_combat(player);
                Functions::npcsay(player, &companion, &arr!([s("Bent to this demons will and forced to bring you pain...")])).await;
            }
        })
    }
    pub fn demon_fight<'a>(player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let third_nezikchened: Npc = Functions::addnpc_int_int_int_int_player(NpcId::NEZIKCHENED.id(), player.get_x(), player.get_y(), TimeUnit::SECONDS.to_millis(500) as i32, player);
            if !third_nezikchened.is_null() {
                Functions::delay().await;
                Functions::npcsay(player, &third_nezikchened, &arr!([s("Now you try to defile my sanctuary...I will teach thee!")])).await;
                if player.get_cache().has_key(&s("viyeldi_companions")) && player.get_cache().get_int(&s("viyeldi_companions")) <= 3 {
                    Functions::npcsay(player, &third_nezikchened, &arr!([s("You will pay for your disrespect by meeting some old friends...")])).await;
                    Functions::mes_2(&third_nezikchened, &arr!([s("The Demon starts chanting...")]));
                    Functions::delay_1(2).await;
                    Functions::mes_2(&third_nezikchened, &arr!([s("@yel@Nezikchened: Protectors of source, alive in death,")]));
                    Functions::delay_1(2).await;
                    Functions::mes_2(&third_nezikchened, &arr!([s("@yel@Nezikchened: do not rest while this Vacu draws breath!")]));
                    Functions::delay_1(2).await;
                    if !third_nezikchened.is_null() {
                        third_nezikchened.remove();
                        Functions::mes(&arr!([s("The demon is summoning the dead hero's from the Viyeldi caves !")]));
                        Functions::delay_1(2).await;
                        LegendsQuestNezikchened::summon_viyeldi_companions(player).await;
                    }
                } else if player.get_cache().has_key(&s("viyeldi_companions")) && player.get_cache().get_int(&s("viyeldi_companions")) == 4 {
                    Functions::mes_2(&third_nezikchened, &arr!([s("The Demon screams in rage...")]));
                    Functions::delay_1(2).await;
                    Functions::npcsay(player, &third_nezikchened, &arr!([s("Raarrrrghhhh!"), s("I'll kill you myself !")])).await;
                    third_nezikchened.start_combat(player);
                    player.message(&s("You feel a great sense of loss..."));
                    player.get_skills().set_level(Skill::PRAYER().get().id().unwrap(), f64::ceil((player.get_skills().get_level(Skill::PRAYER().get().id().unwrap()) as f64) / 4.0) as i32);
                    Functions::npcsay(player, &third_nezikchened, &arr!([s("Your faith will help you little here.")])).await;
                } else {
                    third_nezikchened.start_combat(player);
                }
            }
        })
    }
    pub fn block_spell_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::NEZIKCHENED.id() && !n.get_attribute_2(&s("spawnedFor"), &null::<Object>()).is_null() && !n.get_attribute::<Object>(&s("spawnedFor")).obj().equals(&player.obj());
    }
    pub fn on_spell_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::NEZIKCHENED.id() && !n.get_attribute_2(&s("spawnedFor"), &null::<Object>()).is_null() && !n.get_attribute::<Object>(&s("spawnedFor")).obj().equals(&player.obj()) {
                player.message(&s("Your attack passes through"));
                n.remove();
            }
        })
    }
    pub fn block_escape_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::NEZIKCHENED.id();
    }
    pub fn on_escape_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let mut n = n.clone();
            if n.get_id() == NpcId::NEZIKCHENED.id() {
                match player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) {
                    3 => {
                        Functions::npcsay(player, &n, &arr!([s("Run like the coward you are, I will return stronger than before.")])).await;
                        n.teleport(453, 3707);
                        Functions::npcsay(player, &n, &arr!([s("Next time we meet, your end will you greet!")])).await;
                        n.remove();
                    }
                    7 => {
                        if !player.get_cache().has_key(&s("ran_from_2nd_nezi")) {
                            player.get_cache().store(&s("ran_from_2nd_nezi"), Some(true));
                        }
                        n.get_update_flags().set_chat_message(&ChatMessage::new_mob_string_mob(&n, &s("Run for your life coward..."), player));
                        Functions::delay_1(3).await;
                        n.get_update_flags().set_chat_message(&ChatMessage::new_mob_string_mob(&n, &s("The next time you come, I will be ready for you!"), player));
                        Functions::delay_1(3).await;
                        n = Functions::changenpc(&n, NpcId::ECHNED_ZEKIN.id(), true);
                        if !n.is_null() {
                            Functions::delay_1(2).await;
                        }
                        n.remove();
                    }
                    8 => {
                        Functions::npcsay(player, &n, &arr!([s("Ha, ha ha!"), s("Yes, see how fast the little Vacu runs...!"), s("Trouble me not, or I will crush you like the worm you are.")])).await;
                        n.remove();
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn block_kill_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::NEZIKCHENED.id();
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::NEZIKCHENED.id() {
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 3 && player.get_location().is_inside_flame_wall() {
                    n.get_update_flags().set_chat_message(&ChatMessage::new_mob_string_mob(n, &s("Ha ha ha...I shall return for you when the time is right."), player));
                    Functions::delay_1(3).await;
                    Functions::npc_walk_from_player(player, n);
                    Functions::mes(&arr!([s("Your opponent is retreating")]));
                    Functions::delay().await;
                    if !n.is_null() {
                        n.remove();
                    }
                    Functions::mes(&arr!([s("The demon starts an incantation...")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("@yel@Nezikchened : But I will leave you with a taste of my power...")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("As he finishes the incantation a powerful bolt of energy strikes you.")]));
                    Functions::delay_1(2).await;
                    player.damage(7);
                    Functions::mes(&arr!([s("@yel@Nezikchened : Haha hah ha ha ha ha....")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("The demon explodes in a powerful burst of flame that scorches you.")]));
                    Functions::delay_1(2).await;
                    player.update_quest_stage(ServerConstantsQuests::LEGENDS_QUEST, 4);
                    let ungadulu: Npc = Functions::ifnearvisnpc(player, NpcId::UNGADULU.id(), 8);
                    if !ungadulu.is_null() {
                        ungadulu.initialize_talk_script(player);
                    }
                } else if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 7 && player.get_location().is_around_boulder_rock() {
                    player.update_quest_stage(ServerConstantsQuests::LEGENDS_QUEST, 8);
                    Functions::npcsay(player, n, &arr!([s("Arrrgghhhhh, foul Vacu!")])).await;
                    n.reset_combat_event();
                    Functions::mes(&arr!([s("Your opponent is retreating")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, n, &arr!([s("You would bite the hand that feeds you!"), s("Very well, I will ready myself for our next encounter...")])).await;
                    Functions::mes(&arr!([s("The Demon seems very angry now...")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("You deliver a final devastating blow to the demon, ")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("and it's unearthly frame crumbles into dust.")]));
                    Functions::delay_1(2).await;
                    if !n.is_null() {
                        n.remove();
                    }
                } else if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 8 && player.get_location().is_around_totem_pole() {
                    player.update_quest_stage(ServerConstantsQuests::LEGENDS_QUEST, 9);
                    if !n.is_null() {
                        n.remove();
                    }
                    Functions::mes(&arr!([s("You deliver the final killing blow to the foul demon.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("The Demon crumbles into a pile of ash.")]));
                    Functions::delay_1(2).await;
                    Functions::addobject(ItemId::ASHES.id(), 1, player.get_x(), player.get_y(), player);
                    Functions::mes(&arr!([s("@yel@Nezikchened: Arrrghhhh.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("@yel@Nezikchened: I am beaten by a mere mortal.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("@yel@Nezikchened: I will revenge myself upon you...")]));
                    Functions::delay_1(2).await;
                    Functions::say_3(player, &null(), &arr!([s("Yeah, yeah, yeah ! "), s("Heard it all before !")])).await;
                } else {
                    if !n.is_null() {
                        n.remove();
                    }
                }
            }
        })
    }
    pub fn block_player_range_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::NEZIKCHENED.id() && !n.get_attribute_2(&s("spawnedFor"), &null::<Object>()).is_null() && !n.get_attribute::<Object>(&s("spawnedFor")).obj().equals(&player.obj());
    }
    pub fn on_player_range_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::NEZIKCHENED.id() && !n.get_attribute_2(&s("spawnedFor"), &null::<Object>()).is_null() && !n.get_attribute::<Object>(&s("spawnedFor")).obj().equals(&player.obj()) {
                player.message(&s("Your attack passes through"));
                n.remove();
            }
        })
    }
    pub fn on_attack_npc<'a>(&'a self, player: &'a Player, affectedmob: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if affectedmob.get_id() == NpcId::NEZIKCHENED.id() {
                if !affectedmob.get_attribute_2(&s("spawnedFor"), &null::<Object>()).is_null() && !affectedmob.get_attribute::<Object>(&s("spawnedFor")).obj().equals(&player.obj()) || !Functions::at_quest_stages(player, ServerConstantsQuests::LEGENDS_QUEST, &arr!([3, 7, 8])) {
                    Functions::mes(&arr!([s("Your attack glides straight through the Demon.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("as if it wasn't really there.")]));
                    Functions::delay().await;
                    if !affectedmob.is_null() {
                        affectedmob.remove();
                    }
                }
            }
        })
    }
    pub fn block_attack_npc(&self, player: &Player, n: &Npc) -> bool {
        if n.get_id() == NpcId::NEZIKCHENED.id() {
            if !n.get_attribute_2(&s("spawnedFor"), &null::<Object>()).is_null() && !n.get_attribute::<Object>(&s("spawnedFor")).obj().equals(&player.obj()) || !Functions::at_quest_stages(player, ServerConstantsQuests::LEGENDS_QUEST, &arr!([3, 7, 8])) {
                return true;
            }
        }
        return false;
    }
}
