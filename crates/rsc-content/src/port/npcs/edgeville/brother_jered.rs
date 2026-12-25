// Translated from com.openrsc.server.plugins.authentic.npcs.edgeville.BrotherJered by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BrotherJered(BrotherJeredFields): Obj, "com.openrsc.server.plugins.authentic.npcs.edgeville.BrotherJered" [TalkNpcTrigger, UseNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| BrotherJered::of(this).on_talk_npc(player, npc);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| BrotherJered::of(this).block_talk_npc(player, npc);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, npc, item| BrotherJered::of(this).on_use_npc(player, npc, item);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| BrotherJered::of(this).block_use_npc(player, npc, item);
    }
}

impl BrotherJered {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let options: List<Str> = List::<Str>::new();
            options.add(&s("What can you do to help a bold adventurer like myself?"));
            options.add(&s("Praise be to Saradomin"));
            let option: i32 = RuneScript::multi(&options.to_array()).await;
            if option == 0 {
                if !player.get_carried_items().has_catalog_id_2(ItemId::UNBLESSED_HOLY_SYMBOL.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::UNSTRUNG_HOLY_SYMBOL_OF_SARADOMIN.id(), &Optional::of(&Some(false))) {
                    RuneScript::npcsay(&arr!([s("If you have a silver star"), s("Which is the holy symbol of Saradomin"), s("Then I can bless it"), s("Then if you are wearing it"), s("It will help you when you are praying")])).await;
                } else if player.get_carried_items().has_catalog_id_2(ItemId::UNBLESSED_HOLY_SYMBOL.id(), &Optional::of(&Some(false))) {
                    RuneScript::npcsay(&arr!([s("Well I can bless that star of Saradomin you have")])).await;
                    let sub_option: i32 = RuneScript::multi_2(false, &arr!([s("Yes Please"), s("No thankyou")])).await;
                    if sub_option == 0 {
                        player.get_carried_items().remove(&Item::new(ItemId::UNBLESSED_HOLY_SYMBOL.id()));
                        RuneScript::say(&arr!([s("Yes Please")])).await;
                        RuneScript::mes(&arr!([s("You give Jered the symbol")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::mes(&arr!([s("Jered closes his eyes and places his hand on the symbol")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::mes(&arr!([s("He softly chants")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::mes(&arr!([s("Jered passes you the holy symbol")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::give(ItemId::HOLY_SYMBOL_OF_SARADOMIN.id(), 1);
                    } else if sub_option == 1 {
                        RuneScript::say(&arr!([s("No Thankyou")])).await;
                    }
                } else if player.get_carried_items().has_catalog_id_2(ItemId::UNSTRUNG_HOLY_SYMBOL_OF_SARADOMIN.id(), &Optional::of(&Some(false))) {
                    RuneScript::npcsay(&arr!([s("Well if you put a string on that holy symbol"), s("I can bless it for you\"")])).await;
                }
            } else if option == 1 {
                RuneScript::npcsay(&arr!([s("Yes praise he who brings life to this world")])).await;
            } else {
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, npc: &Npc) -> bool {
        return npc.get_id() == NpcId::BROTHER_JERED.id();
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::CROWN_OF_THE_HERBALIST.id() {
                if !player.get_cache().has_key(&s("herbalistcrown")) {
                    RuneScript::npcsay(&arr!([s("I see you have an uncharged crown"), s("Capable of purifying herbs back into nature"), s("I will charge it for you")])).await;
                    player.get_cache().set(&s("herbalistcrown"), 0);
                } else {
                    RuneScript::npcsay(&arr!([s("Your crown already holds charges")])).await;
                }
            }
        })
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return npc.get_id() == NpcId::BROTHER_JERED.id() && item.get_catalog_id() == ItemId::CROWN_OF_THE_HERBALIST.id();
    }
    pub fn prayer_cape<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            RuneScript::npcsay(&arr!([s("Ah yes"), s("This cape shows devotion to Saradomin"), s("It is customarily given to those who are truly committed")])).await;
            if player.get_skills().get_max_stat(Skill::PRAYER().get().id().unwrap()) < 99 {
                return;
            }
            RuneScript::npcsay(&arr!([s("It looks like you might be worthy to be the next recipient")])).await;
            let mut choice: i32 = 1;
            while choice == 1 {
                choice = RuneScript::multi(&arr!([s("Wow, what an honor"), s("What can it do?")])).await;
                if choice == 1 {
                    RuneScript::npcsay(&arr!([s("By wearing this cape, you show your devotion to the gods"), s("Your prayers to the gods will endure longer"), s("Also, when you show your respect to the deceased..."), s("...you will receive additional favor from the gods")])).await;
                }
            }
            if choice == 0 {
                RuneScript::npcsay(&arr!([s("I will bestow upon you a similar cape to the one I wear"), s("All I ask in return is that you donate 99,000 coins to the monastery"), s("So that we may continue the good works of Saradomin"), s("What say you?")])).await;
                if RuneScript::multi(&arr!([s("Sounds fair enough"), s("No thankyou")])).await == 0 {
                    if RuneScript::ifheld(ItemId::COINS.id(), 99000) {
                        RuneScript::remove(ItemId::COINS.id(), 99000);
                        RuneScript::mes(&arr!([s("Brother Jered accepts your generous donation")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::mes(&arr!([s("And gives a cape exactly like the one he is wearing")]));
                        RuneScript::give(ItemId::PRAYER_CAPE.id(), 1);
                        RuneScript::delay_1(3).await;
                        RuneScript::npcsay(&arr!([s("May Saradomin's light illuminate your path")])).await;
                    } else {
                        RuneScript::say(&arr!([s("Except I don't have enough coins on me"), s("I'll have to come back later")])).await;
                        RuneScript::npcsay(&arr!([s("I will be here"), s("Gods be with you")])).await;
                    }
                }
            }
        })
    }
}
