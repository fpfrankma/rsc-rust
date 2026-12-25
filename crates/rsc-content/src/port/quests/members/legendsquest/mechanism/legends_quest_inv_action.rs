// Translated from com.openrsc.server.plugins.authentic.quests.members.legendsquest.mechanism.LegendsQuestInvAction by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LegendsQuestInvAction(LegendsQuestInvActionFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.mechanism.LegendsQuestInvAction" [OpInvTrigger, UseInvTrigger] {
    }
    methods {
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| LegendsQuestInvAction::of(this).block_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| LegendsQuestInvAction::of(this).on_op_inv(player, inv_index, item, command);
        USE_INV_TRIGGER_BLOCK_USE_INV: fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool = |this, player, inv_index, item1, item2| LegendsQuestInvAction::of(this).block_use_inv(player, inv_index, item1, item2);
        USE_INV_TRIGGER_ON_USE_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()> = |this, player, inv_index, item1, item2| LegendsQuestInvAction::of(this).on_use_inv(player, inv_index, item1, item2);
    }
}

impl LegendsQuestInvAction {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return Functions::in_array_object_objects(&item.get_catalog_id().obj(), &arr!([ItemId::SCRIBBLED_NOTES.id().obj(), ItemId::SCRAWLED_NOTES.id().obj(), ItemId::SCATCHED_NOTES.id().obj(), ItemId::ROUGH_SKETCH_OF_A_BOWL.id().obj(), ItemId::SHAMANS_TOME.id().obj(), ItemId::BOOKING_OF_BINDING.id().obj(), ItemId::YOMMI_TREE_SEED.id().obj(), ItemId::GERMINATED_YOMMI_TREE_SEED.id().obj(), ItemId::A_RED_CRYSTAL.id().obj(), ItemId::HOLY_FORCE_SPELL.id().obj(), ItemId::GILDED_TOTEM_POLE.id().obj(), ItemId::GUJUO_POTION.id().obj()]));
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::GUJUO_POTION.id() {
                player.message(&s("Are you sure you want to drink this?"));
                let drink: i32 = Functions::multi(player, &arr!([s("Yes, I'm sure..."), s("No, I've had second thoughts...")])).await;
                if drink == 0 {
                    if player.get_carried_items().remove(&Item::new(ItemId::GUJUO_POTION.id())) == -1 {
                        return;
                    }
                    player.message(&s("You drink the potion..."));
                    Functions::give(player, ItemId::EMPTY_VIAL.id(), 1);
                    if !player.get_cache().has_key(&s("gujuo_potion")) {
                        player.get_cache().store(&s("gujuo_potion"), Some(true));
                    }
                    Functions::say_3(player, &null(), &arr!([s("Mmmm.....")])).await;
                    Functions::delay_1(2).await;
                    player.message(&s("It tastes sort of strange...like fried oranges..."));
                    Functions::say_3(player, &null(), &arr!([s(".....!.....")])).await;
                    Functions::delay_1(2).await;
                    player.message(&s("You feel somehow different..."));
                    Functions::delay_1(2).await;
                    Functions::say_3(player, &null(), &arr!([s("Let's just hope that this isn't a placibo!")])).await;
                } else if drink == 1 {
                    player.message(&s("You decide against drinking the potion..."));
                }
            } else if item.get_catalog_id() == ItemId::GILDED_TOTEM_POLE.id() {
                Functions::mes(&arr!([s("This totem pole is utterly awe inspiring.")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("Perhaps you should show it to Radimus Erkle...")]));
                Functions::delay_1(2).await;
            } else if item.get_catalog_id() == ItemId::HOLY_FORCE_SPELL.id() {
                let n: Npc = Functions::ifnearvisnpc(player, NpcId::ECHNED_ZEKIN.id(), 5);
                if !n.is_null() && player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 7 {
                    Functions::mes(&arr!([s("You thrust the Holy Force spell in front of the spirit.")]));
                    Functions::delay_1(3).await;
                    Functions::mes_2(&n, &arr!([s("A bright, holy light streams out from the paper spell.")]));
                    Functions::delay_1(2).await;
                    if player.get_cache().has_key(&s("already_cast_holy_spell")) {
                        Functions::npcsay(player, &n, &arr!([s("Argghhhhh...not again....!")])).await;
                    } else {
                        Functions::npcsay(player, &n, &arr!([s("Argghhhhh...noooooo!")])).await;
                        player.get_cache().store(&s("already_cast_holy_spell"), Some(true));
                    }
                    Functions::mes_2(&n, &arr!([s("The spirit lets out an unearthly, blood curdling scream...")]));
                    Functions::delay_1(2).await;
                    let former_npc_x: i32 = n.get_x();
                    let former_npc_y: i32 = n.get_y();
                    if !n.is_null() {
                        n.remove();
                    }
                    let second_nezikchened: Npc = Functions::addnpc_int_int_int_int_player(NpcId::NEZIKCHENED.id(), former_npc_x, former_npc_y, TimeUnit::SECONDS.to_millis(500) as i32, player);
                    if !second_nezikchened.is_null() {
                        Functions::mes_2(&second_nezikchened, &arr!([s("The spell seems to weaken the Demon.")]));
                        Functions::delay().await;
                        second_nezikchened.get_skills().set_level(Skill::DEFENSE().get().id().unwrap(), second_nezikchened.get_skills().get_level(Skill::DEFENSE().get().id().unwrap()) - 5);
                        if player.get_cache().has_key(&s("ran_from_2nd_nezi")) {
                            second_nezikchened.get_update_flags().set_chat_message(&ChatMessage::new_mob_string_mob(&second_nezikchened, &s("So you have returned and I am prepared for you now!"), player));
                        } else {
                            second_nezikchened.get_update_flags().set_chat_message(&ChatMessage::new_mob_string_mob(&second_nezikchened, &s("Now I am revealed to you Vacu, so shall ye perish."), player));
                        }
                        second_nezikchened.start_combat(player);
                        let new_pray: i32 = f64::ceil((player.get_skills().get_level(Skill::PRAYER().get().id().unwrap()) as f64) / 2.0) as i32;
                        if player.get_skills().get_level(Skill::PRAYER().get().id().unwrap()) - new_pray < 30 {
                            Functions::mes(&arr!([s("A sense of fear comes over you ")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("You feel a sense of loss...")]));
                            Functions::delay_1(2).await;
                        } else {
                            Functions::mes(&arr!([s("An intense sense of fear comes over you ")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("You feel a great sense of loss...")]));
                            Functions::delay_1(2).await;
                        }
                        player.get_skills().set_level(Skill::PRAYER().get().id().unwrap(), new_pray);
                        if player.get_cache().has_key(&s("ran_from_2nd_nezi")) {
                            Functions::delay_1(11).await;
                            Functions::mes(&arr!([s("The Demon takes out a dark dagger and throws it at you...")]));
                            Functions::delay_1(2).await;
                            if DataConversions::random(0, 1) == 1 {
                                Functions::mes(&arr!([s("The dagger hits you with an agonising blow...")]));
                                Functions::delay_1(2).await;
                                player.damage(14);
                            } else {
                                Functions::mes(&arr!([s("But you neatly manage to dodge the attack.")]));
                                Functions::delay().await;
                            }
                        }
                    }
                } else {
                    Functions::mes(&arr!([s("There is no suitable candidate to cast this spell on.")]));
                    Functions::delay().await;
                }
            } else if item.get_catalog_id() == ItemId::A_RED_CRYSTAL.id() {
                Functions::mes(&arr!([s("As the crystal touches your hands a voice inside of your head says..")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("@gre@Voice in head: Bring life to the dragons eye.")]));
                Functions::delay_1(2).await;
            } else if item.get_catalog_id() == ItemId::GERMINATED_YOMMI_TREE_SEED.id() {
                Functions::mes(&arr!([s("These seeds have been germinated in pure water...")]));
                Functions::delay_1(2).await;
                player.message(&s("They can be planted in fertile soil now..."));
            } else if item.get_catalog_id() == ItemId::YOMMI_TREE_SEED.id() {
                player.message(&s("These seeds need to be germinated in pure water..."));
            } else if item.get_catalog_id() == ItemId::BOOKING_OF_BINDING.id() {
                player.message(&s("You read the Book of Binding..."));
                let page: i32 = Functions::multi(player, &arr!([s("Arcana.."), s("Instructo..."), s("Defeati..."), s("Enchanto...")])).await;
                if page == 0 {
                    Functions::mes(&arr!([s("You read the section entitled Arcana...")]));
                    Functions::delay_1(2).await;
                    ActionSender::send_box(player, &s("Arcana...% % Use holy water to determine possesion, slight changes in appearance may be percieved when doused.% % Legendary Silverlight will help to defeat any demon by weakening it.% % Be wary of any demon, it may have special forms of attack. % % Use an Octagram shape to confine unearthly creatures of the underworld - the perfect geometry confuses them."), true);
                } else if page == 1 {
                    Functions::mes(&arr!([s("You read the section entitled Instructo...")]));
                    Functions::delay_1(2).await;
                    ActionSender::send_box(player, &s("Instructo...% % To make Holy water enchant small vials to contain the magic water.% % See later chapters for enchantment. Place sacred water into vial and equip as any other missile."), true);
                } else if page == 2 {
                    Functions::mes(&arr!([s("You read the section entitled Defeati...")]));
                    Functions::delay_1(2).await;
                    ActionSender::send_box(player, &s("Defeati...% %. Hold the book of binding open to the possesed letting the goodlight fall on them completely. Be prepared for as soon as the beast is released it will strike and strike hard."), true);
                } else if page == 3 {
                    Functions::mes(&arr!([s("You read the section entitled Enchanto...")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("This looks like an enchantment, it requires some magic and prayer to cast.")]));
                    Functions::delay_1(2).await;
                    player.message(&s("Would you like to try and cast this enchantment?"));
                    let opt: i32 = Functions::multi(player, &arr!([s("Yes, I'll try."), s("No, I don't think I'll bother.")])).await;
                    if opt == 0 || opt == 1 {
                        if Functions::get_current_level(player, Skill::PRAYER().get().id().unwrap()) < 10 {
                            player.message(&s("You need at least ten prayer points to cast this spell."));
                            return;
                        }
                        if Functions::get_current_level(player, Skill::MAGIC().get().id().unwrap()) < 10 {
                            player.message(&s("You need at least ten magic points to cast this spell."));
                            return;
                        }
                        if player.get_carried_items().has_catalog_id_2(ItemId::EMPTY_VIAL.id(), &Optional::of(&Some(false))) {
                            Functions::mes(&arr!([s("The spell is cast perfectly..")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("You enchant one of the empty vials.")]));
                            Functions::delay_1(3).await;
                            player.get_carried_items().remove(&Item::new(ItemId::EMPTY_VIAL.id()));
                            player.get_carried_items().get_inventory().add(&Item::new(ItemId::ENCHANTED_VIAL.id()));
                        } else {
                            player.message(&s("This spell looks as if it needs some other components."));
                        }
                    }
                }
            } else if Functions::in_array_object_objects(&item.get_catalog_id().obj(), &arr!([ItemId::SCRIBBLED_NOTES.id().obj(), ItemId::SCRAWLED_NOTES.id().obj(), ItemId::SCATCHED_NOTES.id().obj()])) {
                player.message(&s("You try your best to decode the writing, this is what you make out."));
                if item.get_catalog_id() == ItemId::SCRIBBLED_NOTES.id() {
                    ActionSender::send_box(player, &s("Daily notes of Ungadulu...% % Day 1...% % I have prepared the incantations and will invoke the spirits of my ancestors and pay them hommage. Though I feel a strange presence in these caves, it is with the heart of the lion that I fight my fears and mark the magical pentagram. % % Day 2... % % What have I done? My spirit is overthrown by a feeling of fear and evil, I am not myself these days and feel helpless and weak. % % From my teachings...                                                               "), true);
                } else if item.get_catalog_id() == ItemId::SCRAWLED_NOTES.id() {
                    ActionSender::send_box(player, &s("I fear that the spirit of an ancient one resides within me and uses me...I am too weak to cast the curse myself and fight the beast within.% % Day 3....% %...my last hope is that someone will read this and aid me...I am undone and I fear...."), true);
                } else if item.get_catalog_id() == ItemId::SCATCHED_NOTES.id() {
                    ActionSender::send_box(player, &s("Day 4 ...% % These days come so fleetingly, I have no idea how long I have been here now...% % Day 5... % %A wizened charm will release me, but never magic that would would harm..."), true);
                }
            } else if item.get_catalog_id() == ItemId::ROUGH_SKETCH_OF_A_BOWL.id() {
                Functions::mes(&arr!([s("You look at the rough sketch that Gujuo gave you.")]));
                Functions::delay_1(2).await;
                player.message(&s("It looks like a picture of a bowl..."));
            } else if item.get_catalog_id() == ItemId::SHAMANS_TOME.id() {
                Functions::mes(&arr!([s("You read the ancient shamans tome.")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("It is written in a strange sort of language but you manage a rough translation.")]));
                Functions::delay_1(6).await;
                ActionSender::send_box(player, &s("% % ...scattered are my hopes that I will ever be released from this flaming Octagram, it is the only thing which will contain this beast within.% %Although it's grip over me is weakened with magic, it is hopeless to know if a saviour would guess this. % % I am doomed..."), true);
            }
        })
    }
    pub fn block_use_inv(&self, player: &Player, inv_index: Option<i32>, item1: &Item, item2: &Item) -> bool {
        return Functions::compare_items_ids(item1, item2, ItemId::YOMMI_TREE_SEED.id(), ItemId::BLESSED_GOLDEN_BOWL_WITH_PURE_WATER.id());
    }
    pub fn on_use_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item1: &'a Item, item2: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::compare_items_ids(item1, item2, ItemId::YOMMI_TREE_SEED.id(), ItemId::BLESSED_GOLDEN_BOWL_WITH_PURE_WATER.id()) {
                {
                    let mut i: i32 = 0;
                    while i < player.get_carried_items().get_inventory().count_id(ItemId::YOMMI_TREE_SEED.id()) {
                        player.get_carried_items().remove(&Item::new(ItemId::YOMMI_TREE_SEED.id()));
                        Functions::give(player, ItemId::GERMINATED_YOMMI_TREE_SEED.id(), 1);
                        i += 1;
                    }
                }
                player.message(&s("You place the seeds in the pure sacred water..."));
                player.get_carried_items().remove(&Item::new(ItemId::BLESSED_GOLDEN_BOWL_WITH_PURE_WATER.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::BLESSED_GOLDEN_BOWL.id()));
                Functions::mes(&arr!([s("The pure water in the golden bowl has run out...")]));
                Functions::delay_1(2).await;
                player.message(&s("You start to see little shoots growing on the seeds."));
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 4 {
                    player.set_quest_stage(ServerConstantsQuests::LEGENDS_QUEST, 5);
                }
            }
        })
    }
}
