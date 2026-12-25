// Translated from com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.LegendsQuestViyeldi by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LegendsQuestViyeldi(LegendsQuestViyeldiFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.LegendsQuestViyeldi" [TalkNpcTrigger, TakeObjTrigger, AttackNpcTrigger, SpellNpcTrigger, PlayerRangeNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LegendsQuestViyeldi::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| LegendsQuestViyeldi::of(this).on_talk_npc(player, n);
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, i| LegendsQuestViyeldi::of(this).block_take_obj(player, i);
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, i| LegendsQuestViyeldi::of(this).on_take_obj(player, i);
        ATTACK_NPC_TRIGGER_BLOCK_ATTACK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LegendsQuestViyeldi::of(this).block_attack_npc(player, n);
        ATTACK_NPC_TRIGGER_ON_ATTACK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| LegendsQuestViyeldi::of(this).on_attack_npc(player, n);
        SPELL_NPC_TRIGGER_BLOCK_SPELL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LegendsQuestViyeldi::of(this).block_spell_npc(player, n);
        SPELL_NPC_TRIGGER_ON_SPELL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| LegendsQuestViyeldi::of(this).on_spell_npc(player, n);
        PLAYER_RANGE_NPC_TRIGGER_BLOCK_PLAYER_RANGE_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LegendsQuestViyeldi::of(this).block_player_range_npc(player, n);
        PLAYER_RANGE_NPC_TRIGGER_ON_PLAYER_RANGE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| LegendsQuestViyeldi::of(this).on_player_range_npc(player, n);
    }
}

impl LegendsQuestViyeldi {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::VIYELDI.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::VIYELDI.id() {
                match player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) {
                    7 => {
                        Functions::mes_2(n, &arr!([s("The headless, spirit of Viyeldi animates and walks towards you.")]));
                        Functions::delay_1(2).await;
                        if !player.get_cache().has_key(&s("killed_viyeldi")) {
                            Functions::mes_2(n, &arr!([s("And starts talking to you in a shrill, excited voice...")]));
                            Functions::delay_1(2).await;
                            Functions::npcsay(player, n, &arr!([s("Beware adventurer, lest thee loses they head in search of source."), s("Bravery has thee been tested and not found wanting..")])).await;
                            Functions::mes_2(n, &arr!([s("The spirit wavers slightly and then stands proud...")]));
                            Functions::delay_1(2).await;
                            Functions::npcsay(player, n, &arr!([s("But perilous danger waits for thee,"), s("Tojalon, Senay and Devere makes three,"), s("None hold malice but will test your might,"), s("Pray that you do not lose this fight,"), s("If however, you win this day,"), s("Take heart that see the source you may,"), s("Through dragons eye will you gain new heart,"), s("To see the source and then depart.")])).await;
                        } else {
                            player.message(&s("Viyeldi falls silent..."));
                            Functions::delay_1(11).await;
                            player.message(&s("...and the clothes slump to the floor."));
                            if !n.is_null() {
                                n.remove();
                            }
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn block_take_obj(&self, player: &Player, i: &GroundItem) -> bool {
        return i.get_id() == ItemId::A_BLUE_WIZARDS_HAT.id() && i.get_x() == 426 && i.get_y() == 3708;
    }
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, i: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            if i.get_id() == ItemId::A_BLUE_WIZARDS_HAT.id() && i.get_x() == 426 && i.get_y() == 3708 {
                player.teleport(i.get_x(), i.get_y());
                Functions::mes(&arr!([s("Your hand passes through the hat as if it wasn't there.")]));
                Functions::delay_1(2).await;
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) >= 8 {
                    return;
                }
                player.teleport(i.get_x(), i.get_y() - 1);
                Functions::mes(&arr!([s("Instantly the clothes begin to animate and then walk towards you.")]));
                Functions::delay_1(2).await;
                let mut n: Npc = Functions::ifnearvisnpc(player, NpcId::VIYELDI.id(), 3);
                if n.is_null() {
                    n = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::VIYELDI.id(), i.get_x(), i.get_y(), 60000);
                }
                if !n.is_null() {
                    n.initialize_talk_script(player);
                }
            }
        })
    }
    pub fn block_attack_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::VIYELDI.id();
    }
    pub fn on_attack_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::VIYELDI.id() {
                self.attack_viyeldi(player, n).await;
            }
        })
    }
    pub fn attack_viyeldi<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::VIYELDI.id() {
                if !player.get_carried_items().get_equipment().has_equipped(ItemId::DARK_DAGGER.id()) {
                    Functions::mes_2(n, &arr!([s("Your attack passes straight through Viyeldi.")]));
                    Functions::delay_1(2).await;
                    Functions::npcsay(player, n, &arr!([s("Take challenge with me is useless for I am impervious to your attack"), s("Take your fight to someone else, and maybe then get back on track.")])).await;
                } else {
                    player.get_carried_items().remove(&Item::new(ItemId::DARK_DAGGER.id()));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::GLOWING_DARK_DAGGER.id()));
                    Functions::mes_2(n, &arr!([s("You thrust the Dark Dagger at Viyeldi...")]));
                    Functions::delay_1(2).await;
                    Functions::npcsay(player, n, &arr!([s("So, you have fallen for the foul one's trick...")])).await;
                    Functions::mes_2(n, &arr!([s("You hit Viyeldi squarely with the Dagger .")]));
                    Functions::delay_1(2).await;
                    Functions::npcsay(player, n, &arr!([s("AhhhhhhhhHH! The Pain!")])).await;
                    Functions::mes_2(n, &arr!([s("You see a flash as something travels from Viyeldi into the dagger.")]));
                    Functions::delay_1(2).await;
                    Functions::mes_2(n, &arr!([s("The dagger seems to glow as Viyeldi crumpels to the floor.")]));
                    Functions::delay().await;
                    if !n.is_null() {
                        n.remove();
                    }
                    if !player.get_cache().has_key(&s("killed_viyeldi")) {
                        player.get_cache().store(&s("killed_viyeldi"), Some(true));
                    }
                }
            }
        })
    }
    pub fn block_spell_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::VIYELDI.id();
    }
    pub fn on_spell_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::VIYELDI.id() {
                self.attack_viyeldi(player, n).await;
            }
        })
    }
    pub fn block_player_range_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::VIYELDI.id();
    }
    pub fn on_player_range_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::VIYELDI.id() {
                self.attack_viyeldi(player, n).await;
            }
        })
    }
}
