// Translated from com.openrsc.server.plugins.authentic.quests.members.shilovillage.ShiloVillageUtils by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ShiloVillageUtils(ShiloVillageUtilsFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.shilovillage.ShiloVillageUtils" [DropObjTrigger, OpInvTrigger, UseInvTrigger, TakeObjTrigger] {
    }
    methods {
        DROP_OBJ_TRIGGER_BLOCK_DROP_OBJ: fn(&Obj, &Player, Option<i32>, &Item, Option<bool>) -> bool = |this, player, inv_index, item, from_inventory| ShiloVillageUtils::of(this).block_drop_obj(player, inv_index, item, from_inventory);
        DROP_OBJ_TRIGGER_ON_DROP_OBJ: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, Option<bool>) -> Later<'b, ()> = |this, player, inv_index, item, from_inventory| ShiloVillageUtils::of(this).on_drop_obj(player, inv_index, item, from_inventory);
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| ShiloVillageUtils::of(this).block_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| ShiloVillageUtils::of(this).on_op_inv(player, inv_index, item, command);
        USE_INV_TRIGGER_BLOCK_USE_INV: fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool = |this, player, inv_index, item1, item2| ShiloVillageUtils::of(this).block_use_inv(player, inv_index, item1, item2);
        USE_INV_TRIGGER_ON_USE_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()> = |this, player, inv_index, item1, item2| ShiloVillageUtils::of(this).on_use_inv(player, inv_index, item1, item2);
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, i| ShiloVillageUtils::of(this).block_take_obj(player, i);
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, i| ShiloVillageUtils::of(this).on_take_obj(player, i);
    }
}

impl ShiloVillageUtils {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn bumpy_dirt_holder<'a>(player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("Do you want to try to crawl through the fissure?"));
            if player.get_cache().has_key(&s("SV_DIG_ROPE")) {
                player.message(&s("You see that a rope is attached nearby"));
            }
            let menu: i32 = Functions::multi(player, &arr!([s("Yes, I'll give it a go!"), s("No thanks, it looks a bit dark!")])).await;
            if menu == 0 {
                player.message(&s("You start to contort your body..."));
                Functions::mes(&arr!([s("With some dificulty you manage to push your body")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("through the small crack in the rock.")]));
                Functions::delay_1(3).await;
                if !player.get_cache().has_key(&s("SV_DIG_ROPE")) {
                    Functions::mes(&arr!([s("As you squeeze out of the hole...")]));
                    Functions::delay_1(3).await;
                    player.message(&s("you realise that there is a huge drop underneath you"));
                    player.message(&s("You begin falling...."));
                    player.teleport(380, 3692);
                    Functions::delay().await;
                    Functions::say_3(player, &null(), &arr!([s("Ahhhhh!")])).await;
                    player.damage(1);
                    player.message(&s("Your body is battered as you hit the cavern walls."));
                    Functions::say_3(player, &null(), &arr!([s("Ooooff!")])).await;
                    player.damage(1);
                    Functions::delay().await;
                    player.teleport(352, 3650);
                    player.damage(((Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) as f64) * 0.2 + 10.0) as i32);
                    Functions::mes(&arr!([s("You hit the floor and it knocks the wind out of you!")]));
                    Functions::delay_1(3).await;
                    Functions::say_3(player, &null(), &arr!([s("Ugghhhh!!")])).await;
                } else {
                    Functions::mes(&arr!([s("You squeeze through the fissure in the granite")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("And once through, you cleverly use the rope to slowly lower")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("yourself to the floor.")]));
                    Functions::delay_1(3).await;
                    Functions::say_3(player, &null(), &arr!([s("Yay!")])).await;
                    player.teleport(352, 3650);
                }
                player.inc_exp(Skill::AGILITY().get().id().unwrap(), 30, true);
                if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == 2 {
                    player.update_quest_stage(ServerConstantsQuests::SHILO_VILLAGE, 3);
                }
            } else if menu == 1 {
                player.message(&s("You think better of attempting to squeeze your body into the fissure."));
                Functions::say_3(player, &null(), &arr!([s("It looked very dangerous, and dark..."), s("scarey!")])).await;
            }
        })
    }
    pub fn succeed(player: &Player, req: i32) -> bool {
        let mut level_difference: i32 = Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) - req;
        let percent: i32 = Functions::random(1, 100);
        if level_difference < 0 {
            return true;
        }
        if level_difference >= 15 {
            level_difference = 80;
        }
        if level_difference >= 20 {
            level_difference = 90;
        } else {
            level_difference = 30 + level_difference;
        }
        return percent <= level_difference;
    }
    pub fn drop_zadimus_corpse<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("You feel an uneartly compunction to bury this corpse!")]));
            Functions::delay_1(3).await;
            if player.get_location().in_bounds(445, 749, 449, 753) {
                Functions::mes(&arr!([s("You hear an unearthly moaning sound as you see")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("an apparition materialises right in front of you.")]));
                Functions::delay_1(3).await;
                let zadimus: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::ZADIMUS.id(), player.get_x(), player.get_y(), TimeUnit::SECONDS.to_millis(60) as i32);
                Functions::delay().await;
                if !zadimus.is_null() {
                    Functions::npcsay(player, &zadimus, &arr!([s("You have released me from my torture, and now I shall aid you")])).await;
                    Functions::delay().await;
                    Functions::npcsay(player, &zadimus, &arr!([s("You seek to dispell the one who tortured and killed me")])).await;
                    Functions::delay().await;
                    Functions::npcsay(player, &zadimus, &arr!([s("Remember this...")])).await;
                    Functions::delay().await;
                    Functions::npcsay(player, &zadimus, &arr!([s("'I am the key, but only kin may approach her.'")])).await;
                    Functions::mes(&arr!([s("The apparition disapears into the ground where you buried the corpse.")]));
                    Functions::delay_1(3).await;
                    zadimus.remove();
                    Functions::mes(&arr!([s("You see the ground in front of you shake ")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("as a shard of bone forces its way to the surface.")]));
                    Functions::delay_1(3).await;
                    player.message(&s("You take the bone shard and place it in your inventory."));
                    player.get_carried_items().remove(&Item::new(ItemId::ZADIMUS_CORPSE.id()));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::BONE_SHARD.id()));
                    if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == 3 {
                        player.set_quest_stage(ServerConstantsQuests::SHILO_VILLAGE, 4);
                    }
                }
            } else {
                Functions::mes(&arr!([s("You hear a ghostly wailing sound coming from the corpse")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("and a whispering voice says,")]));
                Functions::delay_1(3).await;
                player.message(&s("'@yel@Zadimus: Let me rest in a sacred place and assist you I will'"));
            }
        })
    }
    pub fn block_drop_obj(&self, player: &Player, inv_index: Option<i32>, item: &Item, from_inventory: Option<bool>) -> bool {
        return Functions::in_array_object_objects(&item.get_catalog_id().obj(), &arr!([ItemId::STONE_PLAQUE.id().obj(), ItemId::CRUMPLED_SCROLL.id().obj(), ItemId::TATTERED_SCROLL.id().obj(), ItemId::ZADIMUS_CORPSE.id().obj(), ItemId::BONE_KEY.id().obj(), ItemId::BONE_BEADS.id().obj(), ItemId::BONE_SHARD.id().obj(), ItemId::LOCATING_CRYSTAL.id().obj(), ItemId::BERVIRIUS_TOMB_NOTES.id().obj(), ItemId::SWORD_POMMEL.id().obj(), ItemId::RASHILIYA_CORPSE.id().obj(), ItemId::BEADS_OF_THE_DEAD.id().obj()]));
    }
    pub fn on_drop_obj<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, from_inventory: Option<bool>) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::RASHILIYA_CORPSE.id() {
                Functions::mes(&arr!([s("The remains of Rashiliyia look quite delicate.")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("You sense that a spirit needs to be put to rest.")]));
                Functions::delay_1(3).await;
                player.message(&s("Are you sure that you want to drop the remains ?"));
                let menu: i32 = Functions::multi(player, &arr!([s("Yes, I am sure."), s("No, I'll keep hold of the remains.")])).await;
                if menu == 0 {
                    if player.get_cache().has_key(&s("dolmen_zombie")) {
                        player.get_cache().remove(&s("dolmen_zombie"));
                    }
                    if player.get_cache().has_key(&s("dolmen_skeleton")) {
                        player.get_cache().remove(&s("dolmen_skeleton"));
                    }
                    if player.get_cache().has_key(&s("dolmen_ghost")) {
                        player.get_cache().remove(&s("dolmen_ghost"));
                    }
                    player.get_carried_items().remove(&Item::new(ItemId::RASHILIYA_CORPSE.id()));
                    Functions::mes(&arr!([s("You drop Rashiliyias remains on the ground.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("The bones turn to dust and forms into the shape of a human figure.")]));
                    Functions::delay_1(3).await;
                    let rash: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::RASHILIYIA.id(), player.get_x(), player.get_y(), TimeUnit::SECONDS.to_millis(30) as i32);
                    Functions::mes(&arr!([s("The figure turns to you and you hear a cackling, croaky voice on the air.")]));
                    Functions::delay_1(3).await;
                    if !rash.is_null() {
                        Functions::npcsay(player, &rash, &arr!([s("Many thanks for releasing me!"), s("Please excuse me, I must attend to my plans!")])).await;
                        rash.remove();
                    }
                    player.message(&s("The figure turns and soars away quickly disapearing into the distance."));
                } else if menu == 1 {
                    player.message(&s("You decide to keep hold of Rashiliyias remains."));
                }
            } else if item.get_catalog_id() == ItemId::BEADS_OF_THE_DEAD.id() {
                Functions::mes(&arr!([s("Are you sure you want to drop the Beads of the Dead?")]));
                Functions::delay_1(3).await;
                player.message(&s("It looks very rare and unique."));
                let menu: i32 = Functions::multi(player, &arr!([s("Yes, I'm sure."), s("Nope, I've had second thoughts.")])).await;
                if menu == 0 {
                    Functions::mes(&arr!([s("As the necklace hits the floor, it disintigrates")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("into a puff of white powder.")]));
                    Functions::delay_1(3).await;
                    player.message(&s("and you start to wonder if it ever really existed?"));
                    player.get_carried_items().remove(&Item::new(ItemId::BEADS_OF_THE_DEAD.id()));
                } else if menu == 1 {
                    player.message(&s("You decide not to drop the Beads of the Dead."));
                }
            } else if item.get_catalog_id() == ItemId::BONE_BEADS.id() {
                Functions::mes(&arr!([s("As the beads hit the floor, they disintegrate into")]));
                Functions::delay_1(3).await;
                player.message(&s("puffs of white powder."));
                player.get_carried_items().remove(&Item::new(ItemId::BONE_BEADS.id()));
            } else if item.get_catalog_id() == ItemId::BERVIRIUS_TOMB_NOTES.id() {
                player.message(&s("As you drop the delicate scrolls onto the floor, they"));
                player.message(&s("disintegrate immediately."));
                if !player.get_cache().has_key(&s("dropped_writing")) {
                    player.get_cache().store(&s("dropped_writing"), Some(true));
                }
                player.get_carried_items().remove(&Item::new(ItemId::BERVIRIUS_TOMB_NOTES.id()));
            } else if item.get_catalog_id() == ItemId::LOCATING_CRYSTAL.id() {
                player.message(&s("Are you sure you want to drop this crystal?"));
                player.message(&s("It looks very delicate and it may break."));
                let menu: i32 = Functions::multi(player, &arr!([s("Yes, I am sure."), s("No, I've reconsidered, I'll keep it!")])).await;
                if menu == 0 {
                    Functions::mes(&arr!([s("As you drop the cystal, it hits a rock and explodes.")]));
                    Functions::delay_1(3).await;
                    player.message(&s("You are lascerated by shards of glass."));
                    player.damage(10);
                    player.get_carried_items().remove(&Item::new(ItemId::LOCATING_CRYSTAL.id()));
                } else if menu == 1 {
                    player.message(&s("You decide to keep the Locating Crystal "));
                    player.message(&s("tucked into your inventory safe and sound."));
                }
            } else if item.get_catalog_id() == ItemId::SWORD_POMMEL.id() {
                Functions::mes(&arr!([s("You drop the sword pommel on the floor.")]));
                Functions::delay_1(3).await;
                player.message(&s("It turns to dust as soon as it hits the ground."));
                player.get_carried_items().remove(&Item::new(ItemId::SWORD_POMMEL.id()));
            } else if item.get_catalog_id() == ItemId::BONE_KEY.id() {
                player.message(&s("This looks quite valuable."));
                player.message(&s("As you go to throw the item away"));
                player.message(&s("Zadimus' words come to you again."));
                player.message(&s("@yel@'I am the key, but only kin may approach her'"));
            } else if item.get_catalog_id() == ItemId::BONE_SHARD.id() {
                player.message(&s("You cannot bring yourself to drop this item."));
                player.message(&s("You remember the words that Zadimus said when he appeared"));
                player.message(&s("in front of you."));
                player.message(&s("@yel@'I am the key, but only kin may approach her."));
            } else if item.get_catalog_id() == ItemId::CRUMPLED_SCROLL.id() {
                player.message(&s("This looks quite important, are you sure you want to drop it?"));
                let menu: i32 = Functions::multi(player, &arr!([s("Yes, I'm sure."), s("No, I think I'll keep it.")])).await;
                if menu == 0 {
                    player.message(&s("As you drop the item, it gets carried off by the wind."));
                    player.message(&s("never to be seen again."));
                    player.get_carried_items().remove(&Item::new(ItemId::CRUMPLED_SCROLL.id()));
                } else if menu == 1 {
                    player.message(&s("You decide against throwing the item away."));
                }
            } else if item.get_catalog_id() == ItemId::TATTERED_SCROLL.id() {
                player.message(&s("This looks quite important, are you sure you want to drop it?"));
                let menu: i32 = Functions::multi(player, &arr!([s("Yes, I'm sure."), s("No, I think I'll keep it.")])).await;
                if menu == 0 {
                    player.message(&s("You decide to throw the item away."));
                    player.message(&s("As you drop the item, it falls down a narrow crevice."));
                    player.message(&s("never to be seen again."));
                    player.get_carried_items().remove(&Item::new(ItemId::TATTERED_SCROLL.id()));
                } else if menu == 1 {
                    player.message(&s("You decide against throwing the item away."));
                }
            } else if item.get_catalog_id() == ItemId::ZADIMUS_CORPSE.id() {
                self.drop_zadimus_corpse(player).await;
            } else if item.get_catalog_id() == ItemId::STONE_PLAQUE.id() {
                player.message(&s("This looks quite important, are you sure you want to drop it?"));
                let menu: i32 = Functions::multi(player, &arr!([s("Yes, I'm sure."), s("No, I think I'll keep it.")])).await;
                if menu == 0 {
                    player.message(&s("As you drop the item, it bounces into a stream."));
                    player.message(&s("never to be seen again."));
                    player.get_carried_items().remove(&Item::new(ItemId::STONE_PLAQUE.id()));
                } else if menu == 1 {
                    player.message(&s("You decide against throwing the item away."));
                }
            }
        })
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return Functions::in_array_object_objects(&item.get_catalog_id().obj(), &arr!([ItemId::ZADIMUS_CORPSE.id().obj(), ItemId::CRUMPLED_SCROLL.id().obj(), ItemId::TATTERED_SCROLL.id().obj(), ItemId::STONE_PLAQUE.id().obj(), ItemId::BONE_SHARD.id().obj(), ItemId::BERVIRIUS_TOMB_NOTES.id().obj(), ItemId::LOCATING_CRYSTAL.id().obj(), ItemId::BONE_KEY.id().obj(), ItemId::RASHILIYA_CORPSE.id().obj()]));
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::RASHILIYA_CORPSE.id() {
                player.message(&s("Nothing interesting happens"));
            } else if item.get_catalog_id() == ItemId::BONE_KEY.id() {
                player.message(&s("The key is intricately carved out of bone."));
            } else if item.get_catalog_id() == ItemId::LOCATING_CRYSTAL.id() {
                Functions::mes(&arr!([s("You feel the crystal trying to draw upon your spiritual energy.")]));
                Functions::delay_1(3).await;
                player.message(&s("Do you want to let it."));
                let menu: i32 = Functions::multi(player, &arr!([s("Yes, that seems fine."), s("No, it sounds a bit dangerous.")])).await;
                if menu == 0 {
                    if Functions::get_current_level(player, Skill::PRAYER().get().id().unwrap()) < 10 {
                        player.message(&s("You have no spiritual energy that the crystal can draw from."));
                        Functions::delay_1(2).await;
                        player.message(&s("You need to have at least 10 prayer points for it to work."));
                        return;
                    }
                    let object_x: i32 = 351;
                    if object_x - player.get_x() <= 5 && object_x - player.get_x() >= -5 {
                        player.message(&s("The crystal blazes brilliantly."));
                        player.get_skills().subtract_level(Skill::PRAYER().get().id().unwrap(), 1);
                    } else if object_x - player.get_x() <= 7 && object_x - player.get_x() >= -7 {
                        player.message(&s("@yel@The crystal is very bright."));
                        player.get_skills().subtract_level(Skill::PRAYER().get().id().unwrap(), 1);
                    } else if object_x - player.get_x() <= 10 && object_x - player.get_x() >= -10 {
                        player.message(&s("@red@The crystal glows brightly"));
                        player.get_skills().subtract_level(Skill::PRAYER().get().id().unwrap(), 1);
                    } else if object_x - player.get_x() <= 20 && object_x - player.get_x() >= -20 {
                        player.message(&s("The crystal glows feintly"));
                        player.get_skills().subtract_level(Skill::PRAYER().get().id().unwrap(), 1);
                    } else {
                        player.message(&s("Nothing seems different about the Crystal."));
                        player.get_skills().subtract_level(Skill::PRAYER().get().id().unwrap(), 2);
                    }
                } else if menu == 1 {
                    player.message(&s("You decide not to allow the crystal to draw spiritual energy from your body."));
                }
            } else if item.get_catalog_id() == ItemId::BERVIRIUS_TOMB_NOTES.id() {
                player.message(&s("This scroll is a collection of writings.."));
                Functions::delay_1(2).await;
                player.message(&s("Some of them are just scraps of papyrus with what looks like random scribblings."));
                Functions::delay_1(2).await;
                player.message(&s("Which would you like to read?"));
                Functions::delay_1(2).await;
                let menu: i32 = Functions::multi(player, &arr!([s("Tattered Yellow papyrus"), s("Decayed White papyrus"), s("Crusty Orange papyrus")])).await;
                if menu >= 0 && !player.get_cache().has_key(&s("read_tomb_notes")) {
                    player.get_cache().store(&s("read_tomb_notes"), Some(true));
                }
                if menu == 0 {
                    ActionSender::send_box(player, &s("...and rest like your mother who is silent in the peace of her tomb far to the North of Ah Za Rhoon. Near the sea, and under the hills deep in the underground to watch all of nature from the darkness of her final resting place."), false);
                } else if menu == 1 {
                    ActionSender::send_box(player, &s("...Rashiliyia did so love objects of beauty. Her tomb was adnorned with crystals that glowed brightly when near to each other."), false);
                } else if menu == 2 {
                    ActionSender::send_box(player, &s("...the sphere is activated when power of a spiritual nature is expended upon it, this can be very draining on the body..."), false);
                }
            } else if item.get_catalog_id() == ItemId::BONE_SHARD.id() {
                player.message(&s("The words of Zadimus come back to you."));
                player.message(&s("@yel@'I am the key, but only kin may approach her.'"));
            } else if item.get_catalog_id() == ItemId::ZADIMUS_CORPSE.id() {
                self.drop_zadimus_corpse(player).await;
            } else if item.get_catalog_id() == ItemId::CRUMPLED_SCROLL.id() {
                Functions::mes(&arr!([s("This looks like part of a scroll about Rashiliyia")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Would you like to read it?")]));
                Functions::delay_1(3).await;
                let menu: i32 = Functions::multi(player, &arr!([s("Yes please!"), s("No thanks.")])).await;
                if menu == 0 {
                    ActionSender::send_box(player, &s("Rashiliyia's rage went unchecked.% %She killed without mercy for revenge of her sons life.% %Like a spectre through the night she entered houses and one by one quietly strangled life from the occupants.% %It is said that only a handful survived, protected by necklace wards to keep the Witch Queen at bay."), true);
                } else if menu == 1 {
                    player.message(&s("You decide to leave the scroll well alone."));
                }
            } else if item.get_catalog_id() == ItemId::TATTERED_SCROLL.id() {
                Functions::mes(&arr!([s("This looks like part of a scroll about someone called Berverius..")]));
                Functions::delay_1(3).await;
                player.message(&s("Would you like to read it?"));
                let menu: i32 = Functions::multi(player, &arr!([s("Yes please."), s("No thanks.")])).await;
                if menu == 0 {
                    ActionSender::send_box(player, &s("Bervirius, song of King Danthalas, was killed in battle.% %His devout Mother Rashiliyia was so heartbroken that she% swore fealty to Zamorak if he would return her son to her.% %Bervirius returned as an undead creature and terrorized the King and Queen. Many guards died fighting the Undead Berverious, eventually the undead Bervirius was set on fire and soon only the bones remained.% %His remains were taken far to the South, and then towards the setting sun to a tomb that is surrounded by and level with the sea. The only remedy for containing the spirits of witches and undead."), true);
                } else if menu == 1 {
                    player.message(&s("You decide not to open the scroll but instead put it carefully back into your inventory."));
                }
            } else if item.get_catalog_id() == ItemId::STONE_PLAQUE.id() {
                Functions::mes(&arr!([s("The markings are very intricate. It's a very strange language.")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("The meaning of it evades you though.")]));
                Functions::delay_1(3).await;
            }
        })
    }
    pub fn block_use_inv(&self, player: &Player, inv_index: Option<i32>, item1: &Item, item2: &Item) -> bool {
        return Functions::compare_items_ids(item1, item2, ItemId::CHISEL.id(), ItemId::SWORD_POMMEL.id()) || Functions::compare_items_ids(item1, item2, ItemId::BONE_BEADS.id(), ItemId::BRONZE_WIRE.id()) || Functions::compare_items_ids(item1, item2, ItemId::CHISEL.id(), ItemId::BONE_SHARD.id());
    }
    pub fn on_use_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item1: &'a Item, item2: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::compare_items_ids(item1, item2, ItemId::BONE_BEADS.id(), ItemId::BRONZE_WIRE.id()) {
                if Functions::get_current_level(player, Skill::CRAFTING().get().id().unwrap()) < 20 {
                    player.message(&s("You need a level of 20 Crafting to craft this."));
                    return;
                }
                Functions::mes(&arr!([s("You successfully craft the beads and Bronze Wire ")]));
                Functions::delay_1(3).await;
                player.message(&s("into a necklace which you name, 'Beads of the dead'"));
                player.get_carried_items().remove(&Item::new(ItemId::BRONZE_WIRE.id()));
                player.get_carried_items().remove(&Item::new(ItemId::BONE_BEADS.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::BEADS_OF_THE_DEAD.id()));
            } else if Functions::compare_items_ids(item1, item2, ItemId::CHISEL.id(), ItemId::BONE_SHARD.id()) {
                if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == -1 {
                    player.message(&s("You're not quite sure what to make with this."));
                    return;
                }
                if player.get_cache().has_key(&s("can_chisel_bone")) {
                    if Functions::get_current_level(player, Skill::CRAFTING().get().id().unwrap()) < 20 {
                        player.message(&s("You need a level of 20 Crafting to craft this."));
                        return;
                    }
                    Functions::mes(&arr!([s("Remembering Zadimus' words and the strange bone lock,")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("you start to craft the bone.")]));
                    Functions::delay_1(3).await;
                    player.message(&s("You succesfully make a key out of the bone shard."));
                    player.get_carried_items().remove(&Item::new(ItemId::BONE_SHARD.id()));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::BONE_KEY.id()));
                    player.inc_exp(Skill::CRAFTING().get().id().unwrap(), 35, true);
                } else {
                    Functions::mes(&arr!([s("You're not quite sure what to make with this.")]));
                    Functions::delay_1(3).await;
                    player.message(&s("Perhaps it will come to you as you discover more about Rashiliyia?"));
                }
            } else if Functions::compare_items_ids(item1, item2, ItemId::CHISEL.id(), ItemId::SWORD_POMMEL.id()) {
                if Functions::get_current_level(player, Skill::CRAFTING().get().id().unwrap()) < 20 {
                    player.message(&s("You need a level of 20 Crafting to craft this."));
                    return;
                }
                Functions::mes(&arr!([s("You prepare the ivory pommel and the chisel to start crafting...")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("You successfully craft some of the ivory into beads.")]));
                Functions::delay_1(3).await;
                player.message(&s("They may look good as part of a necklace."));
                player.inc_exp(Skill::CRAFTING().get().id().unwrap(), 35, true);
                player.get_carried_items().remove(&Item::new(ItemId::SWORD_POMMEL.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::BONE_BEADS.id()));
            }
        })
    }
    pub fn block_take_obj(&self, player: &Player, i: &GroundItem) -> bool {
        return i.get_id() == ItemId::COINS.id() && i.get_x() == 358 && i.get_y() == 3626;
    }
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, i: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            if i.get_id() == ItemId::COINS.id() && i.get_x() == 358 && i.get_y() == 3626 {
                if player.get_cache().has_key(&s("coins_shilo_cave")) {
                    i.remove();
                    Functions::give(player, ItemId::COINS.id(), 10);
                    player.message(&s("The coins turn to dust in your hand..."));
                } else {
                    Functions::mes(&arr!([s("As soon as you touch the coins...")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("You hear the grinding sound of bones")]));
                    Functions::delay_1(3).await;
                    player.message(&s("against stone as you see skeletons and "));
                    Functions::delay_1(2).await;
                    player.message(&s("Zombies rising up out of the ground."));
                    Functions::addnpc_world_int_int_int_int(&player.get_world(), 40, player.get_x() - 1, player.get_y() + 1, 60000);
                    Functions::addnpc_world_int_int_int_int(&player.get_world(), 40, player.get_x() - 1, player.get_y() - 1, 60000);
                    Functions::addnpc_world_int_int_int_int(&player.get_world(), 542, player.get_x() + 2, player.get_y() + 1, 60000);
                    Functions::addnpc_world_int_int_int_int(&player.get_world(), 542, player.get_x() + 1, player.get_y() - 1, 60000);
                    player.message(&s("The coins turn to dust in your hands."));
                    player.get_cache().store(&s("coins_shilo_cave"), Some(true));
                }
            }
        })
    }
}
