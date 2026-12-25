// Translated from com.openrsc.server.plugins.authentic.minigames.fishingtrawler.TrawlerCatch by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub TrawlerCatch(TrawlerCatchFields): Obj, "com.openrsc.server.plugins.authentic.minigames.fishingtrawler.TrawlerCatch" [OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| TrawlerCatch::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| TrawlerCatch::of(this).on_op_loc(player, obj, command);
    }
}

impl TrawlerCatch {
    pub const TRAWLER_CATCH: i32 = 1106;
    #[allow(non_snake_case)]
    pub fn JUNK_ITEMS() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::OLD_BOOT.id(), ItemId::DAMAGED_ARMOUR_1.id(), ItemId::DAMAGED_ARMOUR_2.id(), ItemId::RUSTY_SWORD.id(), ItemId::BROKEN_ARROW.id(), ItemId::BUTTONS.id(), ItemId::BROKEN_STAFF.id(), ItemId::VASE.id(), ItemId::CERAMIC_REMAINS.id(), ItemId::BROKEN_GLASS_DIGSITE_LVL_2.id(), ItemId::EDIBLE_SEAWEED.id(), ItemId::OYSTER.id()]))
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == TrawlerCatch::TRAWLER_CATCH;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == TrawlerCatch::TRAWLER_CATCH {
                Functions::mes(&arr!([s("you search the smelly net")]));
                Functions::delay_1(3).await;
                Functions::thinkbubble(&Item::new(ItemId::NET.id()));
                if player.get_cache().has_key(&s("fishing_trawler_reward")) {
                    player.message(&s("you find..."));
                    let mut fish_caught: i32 = player.get_cache().get_int(&s("fishing_trawler_reward"));
                    if player.get_carried_items().get_equipment().has_equipped(ItemId::FISHING_CAPE.id()) {
                        fish_caught = ((fish_caught as f64) * (1.5)) as i32;
                    }
                    let mut is_fish_roll: bool = false;
                    {
                        let mut fish_given: i32 = 0;
                        while fish_given < fish_caught {
                            is_fish_roll = DataConversions::random(0, 1) == 1;
                            if is_fish_roll {
                                if self.catch_fish(81, player.get_skills().get_level(Skill::FISHING().get().id().unwrap())) {
                                    Functions::mes(&arr!([s("..a manta ray!")]));
                                    Functions::delay_1(2).await;
                                    Functions::give(player, ItemId::RAW_MANTA_RAY.id(), 1);
                                    player.inc_exp(Skill::FISHING().get().id().unwrap(), 460, false);
                                } else if self.catch_fish(79, player.get_skills().get_level(Skill::FISHING().get().id().unwrap())) {
                                    Functions::mes(&arr!([s("..a sea turtle!")]));
                                    Functions::delay_1(2).await;
                                    Functions::give(player, ItemId::RAW_SEA_TURTLE.id(), 1);
                                    player.inc_exp(Skill::FISHING().get().id().unwrap(), 380, false);
                                } else if self.catch_fish(76, player.get_skills().get_level(Skill::FISHING().get().id().unwrap())) {
                                    Functions::mes(&arr!([s("..a shark!")]));
                                    Functions::delay_1(2).await;
                                    Functions::give(player, ItemId::RAW_SHARK.id(), 1);
                                    player.inc_exp(Skill::FISHING().get().id().unwrap(), 440, false);
                                } else if self.catch_fish(50, player.get_skills().get_level(Skill::FISHING().get().id().unwrap())) {
                                    Functions::mes(&arr!([s("..a sword fish")]));
                                    Functions::delay_1(2).await;
                                    Functions::give(player, ItemId::RAW_SWORDFISH.id(), 1);
                                    player.inc_exp(Skill::FISHING().get().id().unwrap(), 400, false);
                                } else if self.catch_fish(40, player.get_skills().get_level(Skill::FISHING().get().id().unwrap())) {
                                    Functions::mes(&arr!([s("..a lobster")]));
                                    Functions::delay_1(2).await;
                                    Functions::give(player, ItemId::RAW_LOBSTER.id(), 1);
                                    player.inc_exp(Skill::FISHING().get().id().unwrap(), 360, false);
                                } else if self.catch_fish(30, player.get_skills().get_level(Skill::FISHING().get().id().unwrap())) {
                                    Functions::mes(&arr!([s("..some tuna")]));
                                    Functions::delay_1(2).await;
                                    Functions::give(player, ItemId::RAW_TUNA.id(), 1);
                                    player.inc_exp(Skill::FISHING().get().id().unwrap(), 320, false);
                                } else if self.catch_fish(15, player.get_skills().get_level(Skill::FISHING().get().id().unwrap())) {
                                    Functions::mes(&arr!([s("..some anchovies")]));
                                    Functions::delay_1(2).await;
                                    Functions::give(player, ItemId::RAW_ANCHOVIES.id(), 1);
                                    player.inc_exp(Skill::FISHING().get().id().unwrap(), 160, false);
                                } else if self.catch_fish(5, player.get_skills().get_level(Skill::FISHING().get().id().unwrap())) {
                                    Functions::mes(&arr!([s("..a sardine")]));
                                    Functions::delay_1(2).await;
                                    Functions::give(player, ItemId::RAW_SARDINE.id(), 1);
                                    player.inc_exp(Skill::FISHING().get().id().unwrap(), 80, false);
                                } else {
                                    Functions::mes(&arr!([s("..some shrimp")]));
                                    Functions::delay_1(2).await;
                                    Functions::give(player, ItemId::RAW_SHRIMP.id(), 1);
                                    player.inc_exp(Skill::FISHING().get().id().unwrap(), 40, false);
                                }
                            } else {
                                let random_junk_item: i32 = TrawlerCatch::JUNK_ITEMS().get().at(DataConversions::random(0, TrawlerCatch::JUNK_ITEMS().get().len() - 1));
                                if random_junk_item == ItemId::EDIBLE_SEAWEED.id() {
                                    Functions::mes(&arr!([s("..some seaweed")]));
                                    Functions::delay_1(2).await;
                                    Functions::give(player, ItemId::EDIBLE_SEAWEED.id(), 1);
                                    player.inc_exp(Skill::FISHING().get().id().unwrap(), 20, false);
                                } else if random_junk_item == ItemId::OYSTER.id() {
                                    Functions::mes(&arr!([s("..an oyster!")]));
                                    Functions::delay_1(2).await;
                                    Functions::give(player, ItemId::OYSTER.id(), 1);
                                    player.inc_exp(Skill::FISHING().get().id().unwrap(), 40, false);
                                } else {
                                    if random_junk_item == ItemId::BROKEN_GLASS_DIGSITE_LVL_2.id() || random_junk_item == ItemId::BUTTONS.id() || random_junk_item == ItemId::DAMAGED_ARMOUR_1.id() || random_junk_item == ItemId::DAMAGED_ARMOUR_2.id() || random_junk_item == ItemId::CERAMIC_REMAINS.id() {
                                        Functions::mes(&arr!([cat!("..some ", player.get_world().get_server().get_entity_handler().get_item_def(random_junk_item).get_name())]));
                                        Functions::delay_1(2).await;
                                    } else if random_junk_item == ItemId::OLD_BOOT.id() {
                                        Functions::mes(&arr!([cat!("..an ", player.get_world().get_server().get_entity_handler().get_item_def(random_junk_item).get_name())]));
                                        Functions::delay_1(2).await;
                                    } else {
                                        Functions::mes(&arr!([cat!("..a ", player.get_world().get_server().get_entity_handler().get_item_def(random_junk_item).get_name())]));
                                        Functions::delay_1(2).await;
                                    }
                                    Functions::give(player, random_junk_item, 1);
                                    player.inc_exp(Skill::FISHING().get().id().unwrap(), 5, false);
                                }
                            }
                            player.get_cache().set(&s("fishing_trawler_reward"), fish_caught - (fish_given + 1));
                            fish_given += 1;
                        }
                    }
                    player.get_cache().remove(&s("fishing_trawler_reward"));
                    player.message(&s("that's the lot"));
                } else {
                    player.message(&s("the smelly net is empty"));
                }
            }
        })
    }
    pub fn catch_fish(&self, level_req: i32, level: i32) -> bool {
        return Formulae::calc_gathering_successful_legacy_3(level_req, level, 18);
    }
}
