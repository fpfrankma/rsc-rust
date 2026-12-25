// Translated from com.openrsc.server.plugins.authentic.npcs.varrock.Apothecary by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Apothecary(ApothecaryFields): Obj, "com.openrsc.server.plugins.authentic.npcs.varrock.Apothecary" [TalkNpcTrigger] {
        potion_ids: Array<i32>,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| Apothecary::of(this).on_talk_npc(player, npc);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Apothecary::of(this).block_talk_npc(player, n);
    }
}

impl Apothecary {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().potion_ids.set(arr!([ItemId::FULL_ATTACK_POTION.id(), ItemId::TWO_ATTACK_POTION.id(), ItemId::ONE_ATTACK_POTION.id(), ItemId::FULL_CURE_POISON_POTION.id(), ItemId::TWO_CURE_POISON_POTION.id(), ItemId::ONE_CURE_POISON_POTION.id(), ItemId::FULL_STRENGTH_POTION.id(), ItemId::THREE_STRENGTH_POTION.id(), ItemId::TWO_STRENGTH_POTION.id(), ItemId::ONE_STRENGTH_POTION.id(), ItemId::FULL_STAT_RESTORATION_POTION.id(), ItemId::TWO_STAT_RESTORATION_POTION.id(), ItemId::ONE_STAT_RESTORATION_POTION.id(), ItemId::FULL_DEFENSE_POTION.id(), ItemId::TWO_DEFENSE_POTION.id(), ItemId::ONE_DEFENSE_POTION.id(), ItemId::FULL_RESTORE_PRAYER_POTION.id(), ItemId::TWO_RESTORE_PRAYER_POTION.id(), ItemId::ONE_RESTORE_PRAYER_POTION.id(), ItemId::FULL_SUPER_ATTACK_POTION.id(), ItemId::TWO_SUPER_ATTACK_POTION.id(), ItemId::ONE_SUPER_ATTACK_POTION.id(), ItemId::FULL_POISON_ANTIDOTE.id(), ItemId::TWO_POISON_ANTIDOTE.id(), ItemId::ONE_POISON_ANTIDOTE.id(), ItemId::FULL_FISHING_POTION.id(), ItemId::TWO_FISHING_POTION.id(), ItemId::ONE_FISHING_POTION.id(), ItemId::FULL_SUPER_STRENGTH_POTION.id(), ItemId::TWO_SUPER_STRENGTH_POTION.id(), ItemId::ONE_SUPER_STRENGTH_POTION.id(), ItemId::WEAPON_POISON.id(), ItemId::FULL_SUPER_DEFENSE_POTION.id(), ItemId::TWO_SUPER_DEFENSE_POTION.id(), ItemId::ONE_SUPER_DEFENSE_POTION.id(), ItemId::FULL_RANGING_POTION.id(), ItemId::TWO_RANGING_POTION.id(), ItemId::ONE_RANGING_POTION.id(), ItemId::FULL_POTION_OF_ZAMORAK.id(), ItemId::TWO_POTION_OF_ZAMORAK.id(), ItemId::ONE_POTION_OF_ZAMORAK.id(), ItemId::FULL_RUNECRAFT_POTION.id(), ItemId::TWO_RUNECRAFT_POTION.id(), ItemId::ONE_RUNECRAFT_POTION.id(), ItemId::FULL_SUPER_RUNECRAFT_POTION.id(), ItemId::TWO_SUPER_RUNECRAFT_POTION.id(), ItemId::ONE_SUPER_RUNECRAFT_POTION.id(), ItemId::FULL_MAGIC_POTION.id(), ItemId::TWO_MAGIC_POTION.id(), ItemId::ONE_MAGIC_POTION.id(), ItemId::FULL_POTION_OF_SARADOMIN.id(), ItemId::TWO_POTION_OF_SARADOMIN.id(), ItemId::ONE_POTION_OF_SARADOMIN.id()]));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_quest_stage(ServerConstantsQuests::ROMEO_N_JULIET) == 4 {
                Functions::say_3(player, npc, &arr!([s("Apothecary. Father Lawrence sent me"), s("I need some Cadava potion to help Romeo and Juliet")])).await;
                Functions::npcsay(player, npc, &arr!([s("Cadava potion. Its pretty nasty. And hard to make"), s("Wing of Rat, Tail of frog. Ear of snake and horn of dog"), s("I have all that, but I need some cadavaberries"), s("You will have to find them while I get the rest ready"), s("Bring them here when you have them. But be careful. They are nasty")])).await;
                player.update_quest_stage(ServerConstantsQuests::ROMEO_N_JULIET, 5);
                return;
            } else if player.get_quest_stage(ServerConstantsQuests::ROMEO_N_JULIET) == 5 {
                if !player.get_carried_items().has_catalog_id(ItemId::CADAVABERRIES.id()) {
                    Functions::npcsay(player, npc, &arr!([s("Keep searching for the berries"), s("They are needed for the potion")])).await;
                } else {
                    Functions::npcsay(player, npc, &arr!([s("Well done. You have the berries")])).await;
                    Functions::mes(&arr!([s("You hand over the berries")]));
                    Functions::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(ItemId::CADAVABERRIES.id()));
                    player.message(&s("Which the apothecary shakes up in vial of strange liquid"));
                    Functions::npcsay(player, npc, &arr!([s("Here is what you need")])).await;
                    player.message(&s("The apothecary gives you a Cadava potion"));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::CADAVA.id()));
                    player.update_quest_stage(ServerConstantsQuests::ROMEO_N_JULIET, 6);
                }
                return;
            }
            Functions::npcsay(player, npc, &arr!([s("I am the apothecary"), s("I have potions to brew. Do you need anything specific?")])).await;
            let options: List<Str> = List::<Str>::new();
            options.add(&s("Can you make a strength potion?"));
            options.add(&s("Do you know a potion to make hair fall out?"));
            options.add(&s("Have you got any good potions to give way?"));
            let option: i32 = Functions::multi_3(player, npc, &options.to_array()).await;
            if option == 0 {
                if Functions::ifheld_3(player, ItemId::COINS.id(), 5) && player.get_carried_items().has_catalog_id_2(ItemId::LIMPWURT_ROOT.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::RED_SPIDERS_EGGS.id(), &Optional::of(&Some(false))) {
                    Functions::say_3(player, npc, &arr!([s("I have the root and spiders eggs needed to make it")])).await;
                    Functions::npcsay(player, npc, &arr!([s("Well give me them and 5 gold and I'll make you your potion")])).await;
                    let sub_option: i32 = Functions::multi_3(player, npc, &arr!([s("Yes ok"), s("No thanks")])).await;
                    if sub_option == 0 {
                        let cointimes: i32 = player.get_carried_items().get_inventory().count_id(ItemId::COINS.id()) / 5;
                        let roottimes: i32 = player.get_carried_items().get_inventory().count_id(ItemId::LIMPWURT_ROOT.id());
                        let eggtimes: i32 = player.get_carried_items().get_inventory().count_id(ItemId::RED_SPIDERS_EGGS.id());
                        let mut repeat: i32 = i32::min(cointimes, roottimes);
                        repeat = i32::min(eggtimes, repeat);
                        repeat = 1;
                        Functions::startbatch(repeat);
                        self.batch_potion(player).await;
                    }
                } else {
                    Functions::npcsay(player, npc, &arr!([s("Yes. But the ingredients are a little hard to find"), s("If you ever get them I will make it for you. For a cost")])).await;
                    Functions::say_3(player, npc, &arr!([s("So what are the ingredients?")])).await;
                    Functions::npcsay(player, npc, &arr!([s("You'll need to find to find the eggs of the deadly red spider"), s("And a limpwurt root"), s("Oh and you'll have to pay me 5 coins")])).await;
                    Functions::say_3(player, npc, &arr!([s("Ok, I'll look out for them")])).await;
                }
            } else if option == 1 {
                Functions::npcsay(player, npc, &arr!([s("I do indeed. I gave it to my mother. That's why I now live alone")])).await;
            } else if option == 2 {
                if player.get_carried_items().has_catalog_id_2(ItemId::POTION.id(), &Optional::of(&Some(false))) {
                    Functions::npcsay(player, npc, &arr!([s("Only that spot cream. Hope you enjoy it"), s("Yes, ok. Try this potion")])).await;
                    Functions::give(player, ItemId::POTION.id(), 1);
                } else {
                    let chance: i32 = DataConversions::random(0, 2);
                    if chance < 2 {
                        Functions::npcsay(player, npc, &arr!([s("Yes, ok. Try this potion")])).await;
                        Functions::give(player, ItemId::POTION.id(), 1);
                    } else {
                        Functions::npcsay(player, npc, &arr!([s("Sorry, charity is not my strong point")])).await;
                    }
                }
            } else {
            }
        })
    }
    pub fn batch_potion<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_carried_items().get_inventory().count_id(ItemId::COINS.id()) < 5 {
                player.message(&s("You don't have enough coins"));
                return;
            }
            if player.get_carried_items().get_inventory().count_id(ItemId::LIMPWURT_ROOT.id()) < 1 || player.get_carried_items().get_inventory().count_id(ItemId::RED_SPIDERS_EGGS.id()) < 1 {
                player.message(&s("You don't have all the ingredients"));
                return;
            }
            player.message(&s("You give a limpwurt root some red spiders eggs and 5 coins to the apothecary"));
            player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 5));
            player.get_carried_items().remove(&Item::new(ItemId::LIMPWURT_ROOT.id()));
            player.get_carried_items().remove(&Item::new(ItemId::RED_SPIDERS_EGGS.id()));
            Functions::delay_1(3).await;
            player.message(&s("The Apothecary brews up a potion"));
            Functions::delay_1(4).await;
            player.message(&s("The Apothecary gives you a strength potion"));
            Functions::give(player, ItemId::FULL_STRENGTH_POTION.id(), 1);
            Functions::delay().await;
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                self.batch_potion(player).await;
            }
        })
    }
    pub fn empty_vials<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let cost_per_vial: i32 = 50;
            Functions::npcsay(player, npc, &arr!([cat!("Yes, but I'll have to charge you ", cost_per_vial, " gold per potion for proper disposal"), s("And I can only dispose of completed potions")])).await;
            let mut vials: i32 = 0;
            for potion in self.f().potion_ids.get().each() {
                vials += player.get_carried_items().get_inventory().count_id_2(potion, &Optional::<Option<bool>>::empty());
            }
            if vials <= 0 {
                return;
            }
            let cost: i32 = vials * cost_per_vial;
            let held_gp: i32 = player.get_carried_items().get_inventory().count_id(ItemId::COINS.id());
            Functions::npcsay(player, npc, &arr!([cat!("Since you're holding ", vials, " potions, that will cost ", cost, " gold")])).await;
            if held_gp >= cost {
                Functions::npcsay(player, npc, &arr!([s("Would you like me to empty your vials for you?")])).await;
                if Functions::multi_3(player, npc, &arr!([s("Yes please"), s("No thankyou")])).await == 0 {
                    for potion in self.f().potion_ids.get().each() {
                        if vials <= 0 {
                            break;
                        }
                        if player.get_carried_items().get_inventory().count_id(ItemId::COINS.id()) <= 0 {
                            return;
                        }
                        let noted_count: i32 = player.get_carried_items().get_inventory().count_id_2(potion, &Optional::of(&Some(true)));
                        let unnoted_count: i32 = player.get_carried_items().get_inventory().count_id_2(potion, &Optional::of(&Some(false)));
                        let total_removed: i32 = noted_count + unnoted_count;
                        if total_removed == 0 {
                            continue;
                        }
                        if noted_count > 0 {
                            player.get_carried_items().remove(&Item::new_3(potion, noted_count, true));
                        }
                        if unnoted_count > 0 {
                            for i in 0..unnoted_count {
                                player.get_carried_items().remove(&Item::new_3(potion, 1, false));
                            }
                        }
                        vials -= total_removed;
                        player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), total_removed * cost_per_vial));
                        player.get_carried_items().get_inventory().add(&Item::new_3(ItemId::EMPTY_VIAL.id(), total_removed, true));
                    }
                    Functions::mes(&arr!([s("You hand the potions and gold to the apothecary")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("He takes the potions and empties the contents into a large container")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("He hands you the newly-emptied vials")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, npc, &arr!([s("There you are")])).await;
                }
            } else {
                Functions::npcsay(player, npc, &arr!([s("Unfortunately, it looks like you don't have enough gold to cover the costs"), s("Feel free to come back when you have more gold or less potions")])).await;
            }
        })
    }
    pub fn fill_with_water<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let cost_per_vial: i32 = 50;
            Functions::npcsay(player, npc, &arr!([cat!("Yes, but I'll have to charge you ", cost_per_vial, " gold per vial to cover my water bill")])).await;
            let noted_count: i32 = player.get_carried_items().get_inventory().count_id_2(ItemId::EMPTY_VIAL.id(), &Optional::of(&Some(true)));
            let unnoted_count: i32 = player.get_carried_items().get_inventory().count_id_2(ItemId::EMPTY_VIAL.id(), &Optional::of(&Some(false)));
            let total_vials: i32 = noted_count + unnoted_count;
            if total_vials <= 0 {
                return;
            }
            let cost: i32 = total_vials * cost_per_vial;
            let held_gp: i32 = player.get_carried_items().get_inventory().count_id(ItemId::COINS.id());
            Functions::npcsay(player, npc, &arr!([cat!("Since you're holding ", total_vials, " vials, that will cost ", cost, " gold")])).await;
            if held_gp >= cost {
                Functions::npcsay(player, npc, &arr!([s("Would you like me to fill your vials for you?")])).await;
                if Functions::multi_3(player, npc, &arr!([s("Yes please"), s("No thank you")])).await == 0 {
                    if noted_count > 0 {
                        player.get_carried_items().remove(&Item::new_3(ItemId::EMPTY_VIAL.id(), noted_count, true));
                    }
                    if unnoted_count > 0 {
                        for i in 0..unnoted_count {
                            player.get_carried_items().remove(&Item::new_3(ItemId::EMPTY_VIAL.id(), 1, false));
                        }
                    }
                    player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), total_vials * cost_per_vial));
                    player.get_carried_items().get_inventory().add(&Item::new_3(ItemId::VIAL.id(), total_vials, true));
                    Functions::mes(&arr!([s("You hand the vials and gold to the apothecary")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("He takes the vials and fills them with water")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("He hands you the newly-filled vials")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, npc, &arr!([s("There you are")])).await;
                }
            } else {
                Functions::npcsay(player, npc, &arr!([s("Unfortunately, it looks like you don't have enough gold to cover the costs"), s("Feel free to come back when you have more gold or less vials")])).await;
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::APOTHECARY.id();
    }
}
