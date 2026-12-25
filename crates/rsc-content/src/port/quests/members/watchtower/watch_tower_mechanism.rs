// Translated from com.openrsc.server.plugins.authentic.quests.members.watchtower.WatchTowerMechanism by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WatchTowerMechanism(WatchTowerMechanismFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.watchtower.WatchTowerMechanism" [UseLocTrigger, UseInvTrigger, UseNpcTrigger, TakeObjTrigger] {
    }
    methods {
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| WatchTowerMechanism::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| WatchTowerMechanism::of(this).on_use_loc(player, obj, item);
        USE_INV_TRIGGER_BLOCK_USE_INV: fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool = |this, player, inv_index, item1, item2| WatchTowerMechanism::of(this).block_use_inv(player, inv_index, item1, item2);
        USE_INV_TRIGGER_ON_USE_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()> = |this, player, inv_index, item1, item2| WatchTowerMechanism::of(this).on_use_inv(player, inv_index, item1, item2);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| WatchTowerMechanism::of(this).block_use_npc(player, npc, item);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, npc, item| WatchTowerMechanism::of(this).on_use_npc(player, npc, item);
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, i| WatchTowerMechanism::of(this).block_take_obj(player, i);
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, i| WatchTowerMechanism::of(this).on_take_obj(player, i);
    }
}

impl WatchTowerMechanism {
    pub const TOBAN_CHEST_OPEN: i32 = 979;
    pub const TOBAN_CHEST_CLOSED: i32 = 978;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == WatchTowerMechanism::TOBAN_CHEST_CLOSED && item.get_catalog_id() == ItemId::KEY.id();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == WatchTowerMechanism::TOBAN_CHEST_CLOSED && item.get_catalog_id() == ItemId::KEY.id() {
                Functions::open_chest_3(obj, 2000, WatchTowerMechanism::TOBAN_CHEST_OPEN);
                if player.get_carried_items().has_catalog_id_2(ItemId::STOLEN_GOLD.id(), &Optional::<Option<bool>>::empty()) {
                    Functions::mes(&arr!([s("You have already got the stolen gold")]));
                    Functions::delay_1(3).await;
                } else {
                    player.message(&s("You find a stash of gold inside"));
                    Functions::mes(&arr!([s("You take the gold")]));
                    Functions::delay_1(3).await;
                    Functions::give(player, ItemId::STOLEN_GOLD.id(), 1);
                }
                player.message(&s("The chest springs shut"));
            }
        })
    }
    pub fn block_use_inv(&self, player: &Player, inv_index: Option<i32>, item1: &Item, item2: &Item) -> bool {
        return (item1.get_catalog_id() == ItemId::OGRE_RELIC_PART_BODY.id() || item1.get_catalog_id() == ItemId::OGRE_RELIC_PART_BASE.id() || item1.get_catalog_id() == ItemId::OGRE_RELIC_PART_HEAD.id()) && (item2.get_catalog_id() == ItemId::OGRE_RELIC_PART_BODY.id() || item2.get_catalog_id() == ItemId::OGRE_RELIC_PART_BASE.id() || item2.get_catalog_id() == ItemId::OGRE_RELIC_PART_HEAD.id()) || Functions::compare_items_ids(item1, item2, ItemId::BAT_BONES.id(), ItemId::VIAL.id());
    }
    pub fn on_use_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item1: &'a Item, item2: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if (item1.get_catalog_id() == ItemId::OGRE_RELIC_PART_BODY.id() || item1.get_catalog_id() == ItemId::OGRE_RELIC_PART_BASE.id() || item1.get_catalog_id() == ItemId::OGRE_RELIC_PART_HEAD.id()) && (item2.get_catalog_id() == ItemId::OGRE_RELIC_PART_BODY.id() || item2.get_catalog_id() == ItemId::OGRE_RELIC_PART_BASE.id() || item2.get_catalog_id() == ItemId::OGRE_RELIC_PART_HEAD.id()) {
                player.message(&s("I think these fit together, but I can't seem to make it fit"));
                player.message(&s("I am going to need someone with more experience to help me with this"));
            } else if Functions::compare_items_ids(item1, item2, ItemId::BAT_BONES.id(), ItemId::VIAL.id()) {
                player.message(&s("The bat bones are to bulky to fit in the vial"));
            }
        })
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return npc.get_id() == NpcId::WATCHTOWER_WIZARD.id() && item.get_catalog_id() != ItemId::FINGERNAILS.id() || npc.get_id() == NpcId::CITY_GUARD.id() && item.get_catalog_id() == ItemId::DEATH_RUNE.id() || npc.get_id() == NpcId::OGRE_GUARD_CAVE_ENTRANCE.id() && item.get_catalog_id() == ItemId::NIGHTSHADE.id();
    }
    pub fn has_all_crystals(&self, player: &Player) -> bool {
        return player.get_carried_items().has_catalog_id_2(ItemId::POWERING_CRYSTAL1.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::POWERING_CRYSTAL2.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::POWERING_CRYSTAL3.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::POWERING_CRYSTAL4.id(), &Optional::of(&Some(false)));
    }
    pub fn last_crystal_chat<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([s("This is the last one")])).await;
            Functions::npcsay(player, n, &arr!([s("Magnificent!"), s("At last you've brought all the crystals"), s("Now the shield generator can be activated again"), s("And once again Yanille will be safe"), s("From the threat of the ogres"), s("Throw the lever to activate the system...")])).await;
            if player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == 9 {
                player.update_quest_stage(ServerConstantsQuests::WATCHTOWER, 10);
            }
        })
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::WATCHTOWER_WIZARD.id() {
                match ItemId::get_by_id(Some(item.get_catalog_id())).checked() {
                    ItemId::POWERING_CRYSTAL1 => {
                        if player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == 10 || player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == -1 {
                            Functions::npcsay(player, npc, &arr!([s("More crystals ?"), s("I don't need any more now...")])).await;
                            return;
                        }
                        Functions::say_3(player, npc, &arr!([s("Wizard, look what I have found")])).await;
                        Functions::npcsay(player, npc, &arr!([s("Well done! well done!"), s("That's a crystal found!"), s("You are clever"), s("Hold onto it until you have all four...")])).await;
                        if self.has_all_crystals(player) {
                            self.last_crystal_chat(player, npc).await;
                        } else {
                            Functions::npcsay(player, npc, &arr!([s("Keep searching for the others"), s("If you've dropped any..."), s("Then you will need to go back to where you got it from")])).await;
                        }
                    }
                    ItemId::POWERING_CRYSTAL2 => {
                        if player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == 10 || player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == -1 {
                            Functions::npcsay(player, npc, &arr!([s("More crystals ?"), s("I don't need any more now...")])).await;
                            return;
                        }
                        Functions::say_3(player, npc, &arr!([s("Wizard, I have another crystal")])).await;
                        Functions::npcsay(player, npc, &arr!([s("Superb!"), s("Keep up the good work"), s("Hold onto it until you have all four...")])).await;
                        if self.has_all_crystals(player) {
                            self.last_crystal_chat(player, npc).await;
                        } else {
                            Functions::npcsay(player, npc, &arr!([s("Keep searching for the others"), s("If you've dropped any..."), s("Then you will need to go back to where you got it from")])).await;
                        }
                    }
                    ItemId::POWERING_CRYSTAL3 => {
                        if player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == 10 || player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == -1 {
                            Functions::npcsay(player, npc, &arr!([s("More crystals ?"), s("I don't need any more now...")])).await;
                            return;
                        }
                        Functions::say_3(player, npc, &arr!([s("Wizard, here is another crystal")])).await;
                        Functions::npcsay(player, npc, &arr!([s("I must say i'm impressed"), s("May Saradomin speed you in finding them all"), s("Hold onto it until you have all four...")])).await;
                        if self.has_all_crystals(player) {
                            self.last_crystal_chat(player, npc).await;
                        } else {
                            Functions::npcsay(player, npc, &arr!([s("Keep searching for the others"), s("If you've dropped any..."), s("Then you will need to go back to where you got it from")])).await;
                        }
                    }
                    ItemId::POWERING_CRYSTAL4 => {
                        if player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == 10 || player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == -1 {
                            Functions::npcsay(player, npc, &arr!([s("More crystals ?"), s("I don't need any more now...")])).await;
                            return;
                        }
                        Functions::npcsay(player, npc, &arr!([s("Well done! Well done!")])).await;
                        if self.has_all_crystals(player) {
                            self.last_crystal_chat(player, npc).await;
                        } else {
                            Functions::npcsay(player, npc, &arr!([s("Keep searching for the others"), s("If you've dropped any..."), s("Then you will need to go back to where you got it from")])).await;
                            if !player.get_cache().has_key(&s("crystal_rock")) {
                                player.get_cache().store(&s("crystal_rock"), Some(true));
                            }
                        }
                    }
                    ItemId::OGRE_RELIC_PART_BODY => {
                        Functions::say_3(player, npc, &arr!([s("I had this given to me")])).await;
                        if player.get_cache().has_key(&s("wizard_relic_part_1")) || player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == 10 || player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == -1 {
                            Functions::npcsay(player, npc, &arr!([s("I already have that part...")])).await;
                        } else {
                            player.get_carried_items().remove(&Item::new(ItemId::OGRE_RELIC_PART_BODY.id()));
                            Functions::npcsay(player, npc, &arr!([s("It's part of an ogre relic")])).await;
                            player.get_cache().store(&s("wizard_relic_part_1"), Some(true));
                            self.relic_parts(player, npc).await;
                        }
                    }
                    ItemId::OGRE_RELIC_PART_BASE => {
                        Functions::say_3(player, npc, &arr!([s("I got given this by an ogre")])).await;
                        if player.get_cache().has_key(&s("wizard_relic_part_2")) || player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == 10 || player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == -1 {
                            Functions::npcsay(player, npc, &arr!([s("I already have that part...")])).await;
                        } else {
                            player.get_carried_items().remove(&Item::new(ItemId::OGRE_RELIC_PART_BASE.id()));
                            Functions::npcsay(player, npc, &arr!([s("Good good,a part of an ogre relic")])).await;
                            player.get_cache().store(&s("wizard_relic_part_2"), Some(true));
                            self.relic_parts(player, npc).await;
                        }
                    }
                    ItemId::OGRE_RELIC_PART_HEAD => {
                        Functions::say_3(player, npc, &arr!([s("An ogre gave me this")])).await;
                        if player.get_cache().has_key(&s("wizard_relic_part_3")) || player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == 10 || player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == -1 {
                            Functions::npcsay(player, npc, &arr!([s("I already have that part...")])).await;
                        } else {
                            player.get_carried_items().remove(&Item::new(ItemId::OGRE_RELIC_PART_HEAD.id()));
                            Functions::npcsay(player, npc, &arr!([s("Ah, it's part of an old ogre statue")])).await;
                            player.get_cache().store(&s("wizard_relic_part_3"), Some(true));
                            self.relic_parts(player, npc).await;
                        }
                    }
                    ItemId::OGRE_RELIC => {
                        Functions::say_3(player, npc, &arr!([s("What is this ?")])).await;
                        Functions::npcsay(player, npc, &arr!([s("It is the ogre statue I finished for you...")])).await;
                    }
                    ItemId::VIAL => {
                        Functions::npcsay(player, npc, &arr!([s("Oh lovely, fresh water...thanks!")])).await;
                        player.get_carried_items().remove(&Item::new(ItemId::VIAL.id()));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::EMPTY_VIAL.id()));
                    }
                    ItemId::SKAVID_MAP => {
                        player.message(&s("You give the map to the wizard"));
                        Functions::npcsay(player, npc, &arr!([s("Well well! a map!"), s("Indeed this shows the paths into the skavid caves"), s("I suggest you search these now...")])).await;
                    }
                    ItemId::UNFINISHED_OGRE_POTION => {
                        Functions::npcsay(player, npc, &arr!([s("No no, the potion is not complete yet...")])).await;
                    }
                    ItemId::OGRE_POTION => {
                        if player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == -1 {
                            Functions::npcsay(player, npc, &arr!([s("Another potion ?"), s("Ooo no, I don't think so..."), s("I can't let you use this anymore, it is just too dangerous"), s("I'd better take it from you before you injure yourself")])).await;
                            player.get_carried_items().remove(&Item::new(ItemId::OGRE_POTION.id()));
                            return;
                        }
                        Functions::say_3(player, npc, &arr!([s("Yes I have made the potion")])).await;
                        Functions::npcsay(player, npc, &arr!([s("That's great news, let me infuse it with magic...")])).await;
                        player.message(&s("The wizard mutters strange words over the liquid"));
                        player.get_carried_items().remove(&Item::new(ItemId::OGRE_POTION.id()));
                        Functions::give(player, ItemId::MAGIC_OGRE_POTION.id(), 1);
                        Functions::npcsay(player, npc, &arr!([s("Here it is, a dangerous substance"), s("I must remind you that this potion can only be used"), s("If your magic ability is high enough")])).await;
                        if player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == 7 {
                            player.update_quest_stage(ServerConstantsQuests::WATCHTOWER, 8);
                        }
                    }
                    ItemId::MAGIC_OGRE_POTION => {
                        Functions::npcsay(player, npc, &arr!([s("Yes that is the potion I enchanted for you"), s("Go and use it now...")])).await;
                    }
                    ItemId::ARMOUR | ItemId::WATCH_TOWER_EYE_PATCH | ItemId::ROBE | ItemId::DAGGER | ItemId::GOBLIN_ARMOUR | ItemId::EYE_PATCH | ItemId::IRON_DAGGER | ItemId::WIZARDS_ROBE => {
                        if player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) != 1 {
                            player.message(&s("The wizard has no need for more evidence"));
                            return;
                        }
                        if item.get_catalog_id() == ItemId::EYE_PATCH.id() {
                            Functions::say_3(player, npc, &arr!([s("I found this eye patch")])).await;
                        } else if item.get_catalog_id() == ItemId::GOBLIN_ARMOUR.id() {
                            Functions::say_3(player, npc, &arr!([s("Have a look at this goblin armour")])).await;
                        } else if item.get_catalog_id() == ItemId::IRON_DAGGER.id() {
                            Functions::say_3(player, npc, &arr!([s("I found a dagger")])).await;
                        } else if item.get_catalog_id() == ItemId::WIZARDS_ROBE.id() {
                            Functions::say_3(player, npc, &arr!([s("I have this robe")])).await;
                        }
                        Functions::npcsay(player, npc, &arr!([s("Let me see..."), s("No, sorry this is not evidence"), s("You need to keep searching im afraid")])).await;
                    }
                    _ => {
                        player.message(&s("Nothing interesting happens"));
                    }
                }
            } else if npc.get_id() == NpcId::CITY_GUARD.id() && item.get_catalog_id() == ItemId::DEATH_RUNE.id() {
                if player.get_cache().has_key(&s("city_guard_riddle")) && player.get_cache().get_boolean(&s("city_guard_riddle")).unwrap() || player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == -1 {
                    player.message(&s("The guard is not listening to you"));
                } else {
                    player.get_carried_items().remove(&Item::new(ItemId::DEATH_RUNE.id()));
                    Functions::give(player, ItemId::SKAVID_MAP.id(), 1);
                    if player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == 3 {
                        player.update_quest_stage(ServerConstantsQuests::WATCHTOWER, 4);
                    }
                    player.get_cache().store(&s("city_guard_riddle"), Some(true));
                    Functions::say_3(player, npc, &arr!([s("I worked it out!")])).await;
                    Functions::npcsay(player, npc, &arr!([s("Well well.. the imp has done it!"), s("Thanks for the rune"), s("This is what you be needing...")])).await;
                    player.message(&s("The guard gives you a map"));
                }
            } else if npc.get_id() == NpcId::OGRE_GUARD_CAVE_ENTRANCE.id() && item.get_catalog_id() == ItemId::NIGHTSHADE.id() {
                if player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) >= 0 && player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) < 5 || player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == -1 {
                    player.message(&s("The guard is occupied at the moment"));
                } else {
                    player.player_server_message(MessageType::QUEST, &s("You give the guard some nightshade"));
                    player.get_carried_items().remove(&Item::new(ItemId::NIGHTSHADE.id()));
                    Functions::npcsay(player, npc, &arr!([s("What is this!!!"), s("Arrrrgh! I cannot stand this plant!"), s("Ahhh, it burns! it burns!!!")])).await;
                    player.message(&s("You run past the guard while he's busy..."));
                    player.teleport(647, 3644);
                }
            }
        })
    }
    pub fn relic_parts<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_cache().has_key(&s("wizard_relic_part_1")) && player.get_cache().has_key(&s("wizard_relic_part_2")) && player.get_cache().has_key(&s("wizard_relic_part_3")) {
                Functions::npcsay(player, n, &arr!([s("Excellent! that seems to be all the pieces"), s("Now I can assemble it..."), s("Hmm, yes it is as I thought..."), s("A statue symbolising an ogre warrior of old"), s("Well, if you ever wanted to make friends with an ogre"), s("Then this is the item to have!")])).await;
                player.message(&s("The wizard gives you a complete statue"));
                Functions::give(player, ItemId::OGRE_RELIC.id(), 1);
                if player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == 2 {
                    player.update_quest_stage(ServerConstantsQuests::WATCHTOWER, 3);
                }
            } else {
                Functions::npcsay(player, n, &arr!([s("There may be more parts to find..."), s("I'll keep this for later")])).await;
            }
        })
    }
    pub fn block_take_obj(&self, player: &Player, i: &GroundItem) -> bool {
        return Functions::in_array_object_objects(&i.get_id().obj(), &arr!([ItemId::SHAMAN_ROBE.id().obj(), ItemId::POWERING_CRYSTAL1.id().obj(), ItemId::POWERING_CRYSTAL2.id().obj(), ItemId::POWERING_CRYSTAL3.id().obj(), ItemId::POWERING_CRYSTAL4.id().obj()]));
    }
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, i: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            if i.get_id() == ItemId::SHAMAN_ROBE.id() {
                player.message(&s("You take the robe"));
                Functions::give(player, ItemId::SHAMAN_ROBE.id(), 1);
                i.remove();
                if player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == 5 {
                    player.update_quest_stage(ServerConstantsQuests::WATCHTOWER, 6);
                }
            } else if i.get_id() == ItemId::POWERING_CRYSTAL1.id() || i.get_id() == ItemId::POWERING_CRYSTAL2.id() || i.get_id() == ItemId::POWERING_CRYSTAL3.id() || i.get_id() == ItemId::POWERING_CRYSTAL4.id() {
                if player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == -1 || i.get_location().is_in_watchtower_pedestal() {
                    Functions::mes(&arr!([s("You try and take the crystal but its stuck solid!")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("You feel magic power coursing through the crystal...")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("The force renews your magic level")]));
                    Functions::delay_1(3).await;
                    let max_magic: i32 = Functions::get_max_level(player, Skill::MAGIC().get().id().unwrap());
                    let send_update: bool = player.get_client_limitations().f().supports_skill_update.get();
                    if Functions::get_current_level(player, Skill::MAGIC().get().id().unwrap()) < max_magic {
                        player.get_skills().set_level_3(Skill::MAGIC().get().id().unwrap(), max_magic, send_update);
                        if !send_update {
                            player.get_skills().send_update_all();
                        }
                    }
                } else {
                    player.message(&s("You take the crystal"));
                    Functions::give(player, i.get_id(), 1);
                    i.remove();
                }
            }
        })
    }
}
