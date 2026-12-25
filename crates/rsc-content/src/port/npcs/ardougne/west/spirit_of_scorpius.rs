// Translated from com.openrsc.server.plugins.authentic.npcs.ardougne.west.SpiritOfScorpius by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SpiritOfScorpius(SpiritOfScorpiusFields): Obj, "com.openrsc.server.plugins.authentic.npcs.ardougne.west.SpiritOfScorpius" [TalkNpcTrigger, UseNpcTrigger, OpLocTrigger] {
        grave_of_scorpius: i32,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| SpiritOfScorpius::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| SpiritOfScorpius::of(this).on_talk_npc(player, n);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, npc, item| SpiritOfScorpius::of(this).on_use_npc(player, npc, item);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| SpiritOfScorpius::of(this).block_use_npc(player, npc, item);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| SpiritOfScorpius::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| SpiritOfScorpius::of(this).on_op_loc(player, obj, command);
    }
}

impl SpiritOfScorpius {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().grave_of_scorpius.set(941);
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::SPIRIT_OF_SCORPIUS.id() || n.get_id() == NpcId::GHOST_SCORPIUS.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::SPIRIT_OF_SCORPIUS.id() {
                if player.get_quest_stage(ServerConstantsQuests::OBSERVATORY_QUEST) != -1 {
                    Functions::npcsay(player, n, &arr!([s("How dare you disturb me!")])).await;
                } else {
                    if player.get_cache().has_key(&s("scorpius_mould")) {
                        let mut option: i32 = 0;
                        option = Functions::multi_4(player, n, false, &arr!([s("I have come to seek a blessing"), s("I need another unholy symbol mould"), s("I have come to kill you")])).await;
                        if option == 0 {
                            Functions::say_3(player, n, &arr!([s("I have come to seek a blessing")])).await;
                            if player.get_carried_items().has_catalog_id_2(ItemId::UNHOLY_SYMBOL_OF_ZAMORAK.id(), &Optional::of(&Some(false))) {
                                Functions::npcsay(player, n, &arr!([s("I see you have the unholy symbol of our Lord"), s("It is blessed with the Lord Zamorak's power"), s("Come to me when your faith weakens")])).await;
                            } else if player.get_carried_items().has_catalog_id_2(ItemId::UNBLESSED_UNHOLY_SYMBOL_OF_ZAMORAK.id(), &Optional::of(&Some(false))) {
                                Functions::npcsay(player, n, &arr!([s("I see you have the unholy symbol of our Lord"), s("I will bless it for you")])).await;
                                player.message(&s("The ghost mutters in a strange voice"));
                                player.get_carried_items().remove(&Item::new(ItemId::UNBLESSED_UNHOLY_SYMBOL_OF_ZAMORAK.id()));
                                player.get_carried_items().get_inventory().add(&Item::new(ItemId::UNHOLY_SYMBOL_OF_ZAMORAK.id()));
                                Functions::mes(&arr!([s("The unholy symbol throbs with power")]));
                                Functions::delay_1(3).await;
                                Functions::npcsay(player, n, &arr!([s("The symbol of our lord has been blessed with power!"), s("My master calls...")])).await;
                            } else {
                                Functions::npcsay(player, n, &arr!([s("No blessings will be given to those"), s("Who have no symbol of our Lord's love!")])).await;
                            }
                        } else if option == 1 {
                            Functions::say_3(player, n, &arr!([s("I need another mould for the unholy symbol")])).await;
                            if player.get_carried_items().has_catalog_id_2(ItemId::UNHOLY_SYMBOL_MOULD.id(), &Optional::of(&Some(false))) {
                                Functions::npcsay(player, n, &arr!([s("One you already have, another is not needed"), s("Leave me be!")])).await;
                            } else {
                                Functions::npcsay(player, n, &arr!([s("To lose an object is easy to replace"), s("To lose the affections of our lord is impossible to forgive...")])).await;
                                player.message(&s("The ghost hands you another mould"));
                                Functions::give(player, ItemId::UNHOLY_SYMBOL_MOULD.id(), 1);
                            }
                        } else if option == 2 {
                            Functions::say_3(player, n, &arr!([s("I have come to kill you")])).await;
                            Functions::npcsay(player, n, &arr!([s("The might of mortals to me is as the dust is to the sea!")])).await;
                        } else if option == 3 {
                            Functions::say_3(player, n, &arr!([s("About mould drops")])).await;
                            if !player.get_cache().has_key(&s("want_unholy_symbol_drops")) {
                                player.get_cache().store(&s("want_unholy_symbol_drops"), Some(true));
                            }
                            let want_drops: bool = player.get_cache().get_boolean(&s("want_unholy_symbol_drops")).unwrap();
                            let words: Str = if want_drops { s("are") } else { s("are not") };
                            Functions::npcsay(player, n, &arr!([cat!("I see you ", words, " seeking the unholy symbol."), s("Do you wish to change your mind?")])).await;
                            let option2: i32 = Functions::multi_3(player, n, &arr!([s("Yes"), s("No")])).await;
                            if option2 == 0 {
                                player.get_cache().store(&s("want_unholy_symbol_drops"), Some(!want_drops));
                                Functions::npcsay(player, n, &arr!([s("Very well")])).await;
                            } else {
                                Functions::npcsay(player, n, &arr!([s("How dare you disturb me!")])).await;
                            }
                        }
                        return;
                    }
                    let menu: i32 = Functions::multi_3(player, n, &arr!([s("I seek your wisdom"), s("I have come to kill you")])).await;
                    if menu == 0 {
                        Functions::npcsay(player, n, &arr!([s("Indeed, I feel you have beheld the far places in the heavens"), s("My Lord instructs me to help you"), s("Here is a mould to make a token for our Lord"), s("A mould for the unholy symbol of Zamorak")])).await;
                        player.message(&s("The ghost gives you a casting mould"));
                        Functions::give(player, ItemId::UNHOLY_SYMBOL_MOULD.id(), 1);
                        if !player.get_cache().has_key(&s("scorpius_mould")) {
                            player.get_cache().store(&s("scorpius_mould"), Some(true));
                        }
                    } else if menu == 1 {
                        Functions::npcsay(player, n, &arr!([s("The might of mortals to me is as the dust is to the sea!")])).await;
                    }
                }
            } else if n.get_id() == NpcId::GHOST_SCORPIUS.id() {
                Functions::npcsay(player, n, &arr!([s("We are waiting for you")])).await;
                n.start_combat(player);
            }
        })
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::CROWN_OF_THE_OCCULT.id() {
                if !player.get_cache().has_key(&s("occultcrown")) {
                    Functions::npcsay(player, npc, &arr!([s("I see you have an uncharged crown"), s("Capable of cremating bones to the underground"), s("I will charge it for you")])).await;
                    player.get_cache().set(&s("occultcrown"), 0);
                } else {
                    Functions::npcsay(player, npc, &arr!([s("Your crown already holds charges")])).await;
                }
            }
        })
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return npc.get_id() == NpcId::SPIRIT_OF_SCORPIUS.id() && item.get_catalog_id() == ItemId::CROWN_OF_THE_OCCULT.id();
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == self.f().grave_of_scorpius.get();
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == self.f().grave_of_scorpius.get() {
                player.message(&s("Here lies Scorpius:"));
                player.message(&s("Only those who have seen beyond the stars"));
                player.message(&s("may seek his counsel"));
            }
        })
    }
}
