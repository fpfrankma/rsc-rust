// Translated from com.openrsc.server.plugins.authentic.npcs.tutorial.CombatInstructor by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub CombatInstructor(CombatInstructorFields): Obj, "com.openrsc.server.plugins.authentic.npcs.tutorial.CombatInstructor" [TalkNpcTrigger, KillNpcTrigger, AttackNpcTrigger, SpellNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| CombatInstructor::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| CombatInstructor::of(this).block_talk_npc(player, n);
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| CombatInstructor::of(this).block_kill_npc(player, n);
        ATTACK_NPC_TRIGGER_ON_ATTACK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, affectedmob| CombatInstructor::of(this).on_attack_npc(player, affectedmob);
        ATTACK_NPC_TRIGGER_BLOCK_ATTACK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| CombatInstructor::of(this).block_attack_npc(player, n);
        SPELL_NPC_TRIGGER_ON_SPELL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| CombatInstructor::of(this).on_spell_npc(player, n);
        SPELL_NPC_TRIGGER_BLOCK_SPELL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| CombatInstructor::of(this).block_spell_npc(player, n);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| CombatInstructor::of(this).on_kill_npc(player, n);
    }
}

impl CombatInstructor {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let mut n = n.clone();
            if !player.get_carried_items().has_catalog_id_2(ItemId::WOODEN_SHIELD.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::BRONZE_LONG_SWORD.id(), &Optional::of(&Some(false))) && player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) == 15 {
                Functions::npcsay(player, &n, &arr!([s("Aha a new recruit"), s("I'm here to teach you the basics of fighting"), s("First of all you need weapons")])).await;
                Functions::give(player, ItemId::WOODEN_SHIELD.id(), 1);
                Functions::give(player, ItemId::BRONZE_LONG_SWORD.id(), 1);
                Functions::mes(&arr!([s("The instructor gives you a sword and shield")]));
                Functions::delay_1(3).await;
                Functions::npcsay(player, &n, &arr!([s("look after these well"), s("These items will now have appeared in your inventory"), s("You can access them by selecting the bag icon in the menu bar"), s("which can be found in the top right hand corner of the screen"), s("To wield your weapon and shield left click on them within your inventory")])).await;
                Functions::npcsay(player, &n, &arr!([s("their box will go red to show you are wearing them")])).await;
                player.message(&s("When you have done this speak to the combat instructor again"));
                player.get_cache().set(&s("tutorial"), 16);
            } else if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) == 16 {
                if (!player.get_carried_items().has_catalog_id(ItemId::WOODEN_SHIELD.id()) || player.get_carried_items().get_equipment().has_equipped(ItemId::WOODEN_SHIELD.id())) && (!player.get_carried_items().has_catalog_id(ItemId::BRONZE_LONG_SWORD.id()) || player.get_carried_items().get_equipment().has_equipped(ItemId::BRONZE_LONG_SWORD.id())) {
                    Functions::npcsay(player, &n, &arr!([s("Today we're going to be killing giant rats")])).await;
                    let mut rat: Npc = Functions::ifnearvisnpc(player, NpcId::RAT_TUTORIAL.id(), 10);
                    if rat.is_null() {
                        Functions::npcsay(player, &n, &arr!([s("I'll just let out some rats for you")])).await;
                        player.message(&s("The combat instructor releases a rat"));
                        rat = Functions::addnpc(&player.get_world(), NpcId::RAT_TUTORIAL.id(), 231, 735);
                    } else {
                        Functions::npcsay(player, &rat, &arr!([s("squeek")])).await;
                        n = Functions::ifnearvisnpc(player, n.get_id(), 10);
                        Functions::npcsay(player, &n, &arr!([s("move your mouse over a rat you will see it is level 7"), s("You will see that it's level is written in green"), s("If it is green this means you have a strong chance of killing it"), s("creatures with their name in red should probably be avoided"), s("As this indicates they are tougher than you"), s("left click on the rat to attack it")])).await;
                    }
                } else {
                    Functions::npcsay(player, &n, &arr!([s("You need to wield your equipment"), s("You can access it by selecting the bag icon"), s("which can be found in the top right hand corner of the screen"), s("To wield your weapon and shield left click on them")])).await;
                    Functions::npcsay(player, &n, &arr!([s("their boxs will go red to show you are wearing them")])).await;
                    player.message(&s("When you have done this speak to the combat instructor again"));
                }
            } else if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) >= 20 {
                Functions::npcsay(player, &n, &arr!([s("Well done you're a born fighter"), s("As you kill things"), s("Your combat experience will go up"), s("this expereince will slowly cause you to get tougher"), s("eventually you will be able to take on stronger enemies"), s("Such as those found in dungeons"), s("Now contine to the building to the northeast")])).await;
                if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) < 25 {
                    player.get_cache().set(&s("tutorial"), 25);
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::COMBAT_INSTRUCTOR.id();
    }
    pub fn block_kill_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::RAT_TUTORIAL.id();
    }
    pub fn on_attack_npc<'a>(&'a self, player: &'a Player, affectedmob: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if !(!player.get_cache().has_key(&s("tutorial")) || !player.get_location().around_tutorial_rat_zone() || affectedmob.get_id() == NpcId::CHICKEN.id() || affectedmob.get_id() == NpcId::RAT_TUTORIAL.id() && player.get_cache().get_int(&s("tutorial")) == 16) {
                if player.get_cache().get_int(&s("tutorial")) < 16 {
                    Functions::mes(&arr!([s("Speak to the combat instructor before killing rats")]));
                    Functions::delay_1(3).await;
                } else {
                    Functions::mes(&arr!([s("That's enough rat killing for now")]));
                    Functions::delay_1(3).await;
                }
            }
        })
    }
    pub fn block_attack_npc(&self, player: &Player, n: &Npc) -> bool {
        if !player.get_cache().has_key(&s("tutorial")) || !player.get_location().around_tutorial_rat_zone() || n.get_id() == NpcId::CHICKEN.id() || n.get_id() == NpcId::RAT_TUTORIAL.id() && player.get_cache().get_int(&s("tutorial")) == 16 {
            return false;
        }
        return true;
    }
    pub fn on_spell_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            self.on_attack_npc(player, n).await;
        })
    }
    pub fn block_spell_npc(&self, player: &Player, n: &Npc) -> bool {
        return self.block_attack_npc(player, n);
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::RAT_TUTORIAL.id() {
                if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) == 16 {
                    Functions::mes(&arr!([s("Well done you've killed the rat")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Now speak to the combat instructor again")]));
                    Functions::delay_1(3).await;
                    player.get_cache().set(&s("tutorial"), 20);
                }
            }
        })
    }
}
