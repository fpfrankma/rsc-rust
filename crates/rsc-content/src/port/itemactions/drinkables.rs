// Translated from com.openrsc.server.plugins.authentic.itemactions.Drinkables by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Drinkables(DrinkablesFields): Obj, "com.openrsc.server.plugins.authentic.itemactions.Drinkables" [OpInvTrigger] {
    }
    methods {
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| Drinkables::of(this).block_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| Drinkables::of(this).on_op_inv(player, inv_index, item, command);
    }
}

impl Drinkables {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return command.equals_ignore_case(&s("drink")) && !Functions::in_array(item.get_catalog_id(), &RunecraftPotion::runecraftPotions().get());
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            let mut item = item.clone();
            if item.get_item_status().get_noted() {
                return;
            }
            item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(item.get_catalog_id(), &Optional::of(&Some(false))));
            let id: i32 = item.get_catalog_id();
            if id == ItemId::BRANDY.id() || id == ItemId::VODKA.id() || id == ItemId::GIN.id() || id == ItemId::WHISKY.id() {
                Drinkables::handle_spirits(player, &item);
            } else if id == ItemId::HALF_COCKTAIL_GLASS.id() || id == ItemId::FULL_COCKTAIL_GLASS.id() || id == ItemId::ODD_LOOKING_COCKTAIL.id() {
                Drinkables::handle_cocktail(player, &item);
            } else if id == ItemId::FRUIT_BLAST.id() || id == ItemId::BLURBERRY_BARMAN_FRUIT_BLAST.id() || id == ItemId::PINEAPPLE_PUNCH.id() || id == ItemId::BLURBERRY_BARMAN_PINEAPPLE_PUNCH.id() {
                Drinkables::handle_fruit_cocktail(player, &item);
            } else if id == ItemId::BLURBERRY_SPECIAL.id() || id == ItemId::BLURBERRY_BARMAN_BLURBERRY_SPECIAL.id() || id == ItemId::WIZARD_BLIZZARD.id() || id == ItemId::BLURBERRY_BARMAN_WIZARD_BLIZZARD.id() || id == ItemId::SGG.id() || id == ItemId::BLURBERRY_BARMAN_SGG.id() || id == ItemId::CHOCOLATE_SATURDAY.id() || id == ItemId::BLURBERRY_BARMAN_CHOCOLATE_SATURDAY.id() || id == ItemId::DRUNK_DRAGON.id() || id == ItemId::BLURBERRY_BARMAN_DRUNK_DRAGON.id() {
                Drinkables::handle_special_cocktail(player, &item);
            } else if id == ItemId::BAD_OR_UNFERMENTED_WINE.id() {
                if 1289 < ItemId::CHEESE.id() {
                    return;
                }
                Drinkables::handle_bad_wine(player, &item).await;
            } else if id == ItemId::HALF_FULL_WINE_JUG.id() || id == ItemId::WINE.id() {
                Drinkables::handle_wine(player, &item);
            } else if id == ItemId::CHOCOLATY_MILK.id() {
                Drinkables::handle_chocolaty_milk(player, &item);
            } else if id == ItemId::CUP_OF_TEA.id() {
                Drinkables::handle_tea(player, &item);
            } else if id == ItemId::BEER.id() {
                Drinkables::handle_beer(player, &item);
            } else if id == ItemId::GREENMANS_ALE.id() {
                Drinkables::handle_greenmans_ale(player, &item).await;
            } else if id == ItemId::WIZARDS_MIND_BOMB.id() {
                Drinkables::handle_wizards_mind_bomb(player, &item).await;
            } else if id == ItemId::DWARVEN_STOUT.id() {
                Drinkables::handle_dwarven_stout(player, &item).await;
            } else if id == ItemId::ASGARNIAN_ALE.id() {
                Drinkables::handle_asgarnian_ale(player, &item).await;
            } else if id == ItemId::DRAGON_BITTER.id() {
                Drinkables::handle_dragon_bitter(player, &item).await;
            } else if id == ItemId::GROG.id() {
                Drinkables::handle_grog(player, &item).await;
            } else if id == ItemId::POISON_CHALICE.id() {
                Drinkables::handle_poison_chalice(player, &item);
            } else if id == ItemId::FULL_STRENGTH_POTION.id() {
                self.use_normal_potion(player, &item, Skill::STRENGTH().get().id().unwrap(), 10, 3, ItemId::THREE_STRENGTH_POTION.id(), 3).await;
            } else if id == ItemId::THREE_STRENGTH_POTION.id() {
                self.use_normal_potion(player, &item, Skill::STRENGTH().get().id().unwrap(), 10, 3, ItemId::TWO_STRENGTH_POTION.id(), 2).await;
            } else if id == ItemId::TWO_STRENGTH_POTION.id() {
                self.use_normal_potion(player, &item, Skill::STRENGTH().get().id().unwrap(), 10, 3, ItemId::ONE_STRENGTH_POTION.id(), 1).await;
            } else if id == ItemId::ONE_STRENGTH_POTION.id() {
                self.use_normal_potion(player, &item, Skill::STRENGTH().get().id().unwrap(), 10, 3, ItemId::EMPTY_VIAL.id(), 0).await;
            } else if id == ItemId::FULL_ATTACK_POTION.id() {
                self.use_normal_potion(player, &item, Skill::ATTACK().get().id().unwrap(), 10, 3, ItemId::TWO_ATTACK_POTION.id(), 2).await;
            } else if id == ItemId::TWO_ATTACK_POTION.id() {
                self.use_normal_potion(player, &item, Skill::ATTACK().get().id().unwrap(), 10, 3, ItemId::ONE_ATTACK_POTION.id(), 1).await;
            } else if id == ItemId::ONE_ATTACK_POTION.id() {
                self.use_normal_potion(player, &item, Skill::ATTACK().get().id().unwrap(), 10, 3, ItemId::EMPTY_VIAL.id(), 0).await;
            } else if id == ItemId::FULL_STAT_RESTORATION_POTION.id() {
                Drinkables::use_stat_restore_potion(player, &item, ItemId::TWO_STAT_RESTORATION_POTION.id(), 2).await;
            } else if id == ItemId::TWO_STAT_RESTORATION_POTION.id() {
                Drinkables::use_stat_restore_potion(player, &item, ItemId::ONE_STAT_RESTORATION_POTION.id(), 1).await;
            } else if id == ItemId::ONE_STAT_RESTORATION_POTION.id() {
                Drinkables::use_stat_restore_potion(player, &item, ItemId::EMPTY_VIAL.id(), 0).await;
            } else if id == ItemId::FULL_DEFENSE_POTION.id() {
                self.use_normal_potion(player, &item, Skill::DEFENSE().get().id().unwrap(), 10, 3, ItemId::TWO_DEFENSE_POTION.id(), 2).await;
            } else if id == ItemId::TWO_DEFENSE_POTION.id() {
                self.use_normal_potion(player, &item, Skill::DEFENSE().get().id().unwrap(), 10, 3, ItemId::ONE_DEFENSE_POTION.id(), 1).await;
            } else if id == ItemId::ONE_DEFENSE_POTION.id() {
                self.use_normal_potion(player, &item, Skill::DEFENSE().get().id().unwrap(), 10, 3, ItemId::EMPTY_VIAL.id(), 0).await;
            } else if id == ItemId::FULL_RESTORE_PRAYER_POTION.id() {
                Drinkables::use_prayer_potion(player, &item, ItemId::TWO_RESTORE_PRAYER_POTION.id(), 2).await;
            } else if id == ItemId::TWO_RESTORE_PRAYER_POTION.id() {
                Drinkables::use_prayer_potion(player, &item, ItemId::ONE_RESTORE_PRAYER_POTION.id(), 1).await;
            } else if id == ItemId::ONE_RESTORE_PRAYER_POTION.id() {
                Drinkables::use_prayer_potion(player, &item, ItemId::EMPTY_VIAL.id(), 0).await;
            } else if id == ItemId::FULL_SUPER_ATTACK_POTION.id() {
                self.use_normal_potion(player, &item, Skill::ATTACK().get().id().unwrap(), 15, 5, ItemId::TWO_SUPER_ATTACK_POTION.id(), 2).await;
            } else if id == ItemId::TWO_SUPER_ATTACK_POTION.id() {
                self.use_normal_potion(player, &item, Skill::ATTACK().get().id().unwrap(), 15, 5, ItemId::ONE_SUPER_ATTACK_POTION.id(), 1).await;
            } else if id == ItemId::ONE_SUPER_ATTACK_POTION.id() {
                self.use_normal_potion(player, &item, Skill::ATTACK().get().id().unwrap(), 15, 5, ItemId::EMPTY_VIAL.id(), 0).await;
            } else if id == ItemId::FULL_FISHING_POTION.id() {
                self.use_fishing_potion(player, &item, ItemId::TWO_FISHING_POTION.id(), 2).await;
            } else if id == ItemId::TWO_FISHING_POTION.id() {
                self.use_fishing_potion(player, &item, ItemId::ONE_FISHING_POTION.id(), 1).await;
            } else if id == ItemId::ONE_FISHING_POTION.id() {
                self.use_fishing_potion(player, &item, ItemId::EMPTY_VIAL.id(), 0).await;
            } else if id == ItemId::FULL_SUPER_STRENGTH_POTION.id() {
                self.use_normal_potion(player, &item, Skill::STRENGTH().get().id().unwrap(), 15, 5, ItemId::TWO_SUPER_STRENGTH_POTION.id(), 2).await;
            } else if id == ItemId::TWO_SUPER_STRENGTH_POTION.id() {
                self.use_normal_potion(player, &item, Skill::STRENGTH().get().id().unwrap(), 15, 5, ItemId::ONE_SUPER_STRENGTH_POTION.id(), 1).await;
            } else if id == ItemId::ONE_SUPER_STRENGTH_POTION.id() {
                self.use_normal_potion(player, &item, Skill::STRENGTH().get().id().unwrap(), 15, 5, ItemId::EMPTY_VIAL.id(), 0).await;
            } else if id == ItemId::FULL_SUPER_DEFENSE_POTION.id() {
                self.use_normal_potion(player, &item, Skill::DEFENSE().get().id().unwrap(), 15, 5, ItemId::TWO_SUPER_DEFENSE_POTION.id(), 2).await;
            } else if id == ItemId::TWO_SUPER_DEFENSE_POTION.id() {
                self.use_normal_potion(player, &item, Skill::DEFENSE().get().id().unwrap(), 15, 5, ItemId::ONE_SUPER_DEFENSE_POTION.id(), 1).await;
            } else if id == ItemId::ONE_SUPER_DEFENSE_POTION.id() {
                self.use_normal_potion(player, &item, Skill::DEFENSE().get().id().unwrap(), 15, 5, ItemId::EMPTY_VIAL.id(), 0).await;
            } else if id == ItemId::FULL_RANGING_POTION.id() {
                self.use_normal_potion(player, &item, Skill::RANGED().get().id().unwrap(), 10, 3, ItemId::TWO_RANGING_POTION.id(), 2).await;
            } else if id == ItemId::TWO_RANGING_POTION.id() {
                self.use_normal_potion(player, &item, Skill::RANGED().get().id().unwrap(), 10, 3, ItemId::ONE_RANGING_POTION.id(), 1).await;
            } else if id == ItemId::ONE_RANGING_POTION.id() {
                self.use_normal_potion(player, &item, Skill::RANGED().get().id().unwrap(), 10, 3, ItemId::EMPTY_VIAL.id(), 0).await;
            } else if id == ItemId::FULL_CURE_POISON_POTION.id() {
                self.use_cure_potion(player, &item, ItemId::TWO_CURE_POISON_POTION.id(), 2).await;
            } else if id == ItemId::TWO_CURE_POISON_POTION.id() {
                self.use_cure_potion(player, &item, ItemId::ONE_CURE_POISON_POTION.id(), 1).await;
            } else if id == ItemId::ONE_CURE_POISON_POTION.id() {
                self.use_cure_potion(player, &item, ItemId::EMPTY_VIAL.id(), 0).await;
            } else if id == ItemId::FULL_POISON_ANTIDOTE.id() {
                self.use_poison_antidote_potion(player, &item, ItemId::TWO_POISON_ANTIDOTE.id(), 2).await;
            } else if id == ItemId::TWO_POISON_ANTIDOTE.id() {
                self.use_poison_antidote_potion(player, &item, ItemId::ONE_POISON_ANTIDOTE.id(), 1).await;
            } else if id == ItemId::ONE_POISON_ANTIDOTE.id() {
                self.use_poison_antidote_potion(player, &item, ItemId::EMPTY_VIAL.id(), 0).await;
            } else if id == ItemId::FULL_POTION_OF_ZAMORAK.id() {
                self.use_zamorak_potion(player, &item, ItemId::TWO_POTION_OF_ZAMORAK.id(), 2).await;
            } else if id == ItemId::TWO_POTION_OF_ZAMORAK.id() {
                self.use_zamorak_potion(player, &item, ItemId::ONE_POTION_OF_ZAMORAK.id(), 1).await;
            } else if id == ItemId::ONE_POTION_OF_ZAMORAK.id() {
                self.use_zamorak_potion(player, &item, ItemId::EMPTY_VIAL.id(), 0).await;
            } else {
                let magic_skills: Array<Skill> = player.get_skills().get_magic_skills();
                let magic_stat: Array<i32> = Array::<i32>::new(magic_skills.len());
                {
                    let mut i: i32 = 0;
                    while i < magic_skills.len() {
                        magic_stat.set(i, magic_skills.at(i).id().unwrap());
                        i += 1;
                    }
                }
                if id == ItemId::FULL_MAGIC_POTION.id() {
                    self.use_normal_potion_player_item_ints_ints_ints_int_int(player, &item, &magic_stat, &IntStream::of(&magic_stat).map(|x: i32| 10).to_array(), &IntStream::of(&magic_stat).map(|x: i32| 3).to_array(), ItemId::TWO_MAGIC_POTION.id(), 2).await;
                } else if id == ItemId::TWO_MAGIC_POTION.id() {
                    self.use_normal_potion_player_item_ints_ints_ints_int_int(player, &item, &magic_stat, &IntStream::of(&magic_stat).map(|x: i32| 10).to_array(), &IntStream::of(&magic_stat).map(|x: i32| 3).to_array(), ItemId::ONE_MAGIC_POTION.id(), 1).await;
                } else if id == ItemId::ONE_MAGIC_POTION.id() {
                    self.use_normal_potion_player_item_ints_ints_ints_int_int(player, &item, &magic_stat, &IntStream::of(&magic_stat).map(|x: i32| 10).to_array(), &IntStream::of(&magic_stat).map(|x: i32| 3).to_array(), ItemId::EMPTY_VIAL.id(), 0).await;
                } else if id == ItemId::FULL_SUPER_RANGING_POTION.id() {
                    self.use_normal_potion(player, &item, Skill::RANGED().get().id().unwrap(), 15, 5, ItemId::TWO_SUPER_RANGING_POTION.id(), 2).await;
                } else if id == ItemId::TWO_SUPER_RANGING_POTION.id() {
                    self.use_normal_potion(player, &item, Skill::RANGED().get().id().unwrap(), 15, 5, ItemId::ONE_SUPER_RANGING_POTION.id(), 1).await;
                } else if id == ItemId::ONE_SUPER_RANGING_POTION.id() {
                    self.use_normal_potion(player, &item, Skill::RANGED().get().id().unwrap(), 15, 5, ItemId::EMPTY_VIAL.id(), 0).await;
                } else if id == ItemId::FULL_SUPER_MAGIC_POTION.id() {
                    self.use_normal_potion_player_item_ints_ints_ints_int_int(player, &item, &magic_stat, &IntStream::of(&magic_stat).map(|x: i32| 15).to_array(), &IntStream::of(&magic_stat).map(|x: i32| 5).to_array(), ItemId::TWO_SUPER_MAGIC_POTION.id(), 2).await;
                } else if id == ItemId::TWO_SUPER_MAGIC_POTION.id() {
                    self.use_normal_potion_player_item_ints_ints_ints_int_int(player, &item, &magic_stat, &IntStream::of(&magic_stat).map(|x: i32| 15).to_array(), &IntStream::of(&magic_stat).map(|x: i32| 5).to_array(), ItemId::ONE_SUPER_MAGIC_POTION.id(), 1).await;
                } else if id == ItemId::ONE_SUPER_MAGIC_POTION.id() {
                    self.use_normal_potion_player_item_ints_ints_ints_int_int(player, &item, &magic_stat, &IntStream::of(&magic_stat).map(|x: i32| 15).to_array(), &IntStream::of(&magic_stat).map(|x: i32| 5).to_array(), ItemId::EMPTY_VIAL.id(), 0).await;
                } else {
                    player.message(&s("Nothing interesting happens"));
                }
            }
        })
    }
    pub fn try_give_beer_glass(player: &Player) {
        if 1289 < ItemId::BEER_GLASS.id() || player.get_client_limitations().f().max_item_id.get() < ItemId::BEER_GLASS.id() {
            return;
        }
        Functions::give(player, ItemId::BEER_GLASS.id(), 1);
    }
    pub fn use_fishing_potion<'a>(&'a self, player: &'a Player, item: &'a Item, new_item: i32, left: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let affected_stat: i32 = Skill::FISHING().get().id().unwrap();
            if player.get_carried_items().remove(item) == -1 {
                return;
            }
            player.message(&cat!("You drink some of your ", item.get_def(&player.get_world()).get_name().to_lower_case()));
            player.get_carried_items().get_inventory().add(&Item::new(new_item));
            Functions::addstat(player, Skill::FISHING().get().id().unwrap(), 3, 0);
            Functions::delay_1(2).await;
            if left <= 0 {
                player.message(&s("You have finished your potion"));
            } else {
                player.message(&cat!("You have ", left, " doses of potion left"));
            }
        })
    }
    pub fn use_cure_potion<'a>(&'a self, player: &'a Player, item: &'a Item, new_item: i32, doses_left: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_carried_items().remove(item) == -1 {
                return;
            }
            player.message(&cat!("You drink some of your ", item.get_def(&player.get_world()).get_name().to_lower_case()));
            player.get_carried_items().get_inventory().add(&Item::new(new_item));
            player.cure();
            player.set_cure_poison_protection();
            Functions::delay_1(2).await;
            if doses_left <= 0 {
                player.message(&s("You have finished your potion"));
            } else {
                player.message(&cat!("You have ", doses_left, " doses of potion left"));
            }
        })
    }
    pub fn use_poison_antidote_potion<'a>(&'a self, player: &'a Player, item: &'a Item, new_item: i32, doses_left: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_carried_items().remove(item) == -1 {
                return;
            }
            player.message(&cat!("You drink some of your ", item.get_def(&player.get_world()).get_name().to_lower_case(), " potion"));
            player.get_carried_items().get_inventory().add(&Item::new(new_item));
            player.cure();
            player.set_antidote_protection();
            Functions::delay_1(2).await;
            if doses_left <= 0 {
                player.message(&s("You have finished your potion"));
            } else {
                player.message(&cat!("You have ", doses_left, " doses of potion left"));
            }
        })
    }
    pub fn use_normal_potion_player_item_ints_ints_ints_int_int<'a>(&'a self, player: &'a Player, item: &'a Item, affected_stats: &'a Array<i32>, percentage_increases: &'a Array<i32>, modifiers: &'a Array<i32>, new_item: i32, left: i32) -> Later<'a, ()> {
        Box::pin(async move {
            for affected_stat in affected_stats.each() {
            }
            if player.get_carried_items().remove(item) == -1 {
                return;
            }
            player.message(&cat!("You drink some of your ", item.get_def(&player.get_world()).get_name().to_lower_case()));
            {
                let mut i: i32 = 0;
                while i < affected_stats.len() {
                    Functions::addstat(player, affected_stats.at(i), modifiers.at(i), percentage_increases.at(i));
                    i += 1;
                }
            }
            player.get_carried_items().get_inventory().add(&Item::new(new_item));
            Functions::delay_1(2).await;
            if left <= 0 {
                player.message(&s("You have finished your potion"));
            } else {
                player.message(&cat!("You have ", left, " dose", if left == 1 { s("") } else { s("s") }, " of potion left"));
            }
        })
    }
    pub fn use_normal_potion<'a>(&'a self, player: &'a Player, item: &'a Item, affected_stat: i32, percentage_increase: i32, modifier: i32, new_item: i32, left: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let mut skill_name: Str = null();
            if affected_stat == Skill::RANGED().get().id().unwrap() {
                skill_name = s("ranging");
            } else {
                skill_name = player.get_world().get_server().get_constants().get_skills().get_skill_name(affected_stat).to_lower_case();
            }
            if player.get_carried_items().remove(item) == -1 {
                return;
            }
            player.message(&Str::format(&s("You drink some of your %s potion"), &arr!([skill_name.obj()])));
            Functions::addstat(player, affected_stat, modifier, percentage_increase);
            player.get_carried_items().get_inventory().add(&Item::new(new_item));
            Functions::delay_1(2).await;
            if left <= 0 {
                player.message(&s("You have finished your potion"));
            } else {
                player.message(&cat!("You have ", left, " dose", if left == 1 { s("") } else { s("s") }, " of potion left"));
            }
        })
    }
    pub fn use_zamorak_potion<'a>(&'a self, player: &'a Player, item: &'a Item, new_item: i32, left: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let boost_stats: Array<i32> = arr!([Skill::ATTACK().get().id().unwrap(), Skill::STRENGTH().get().id().unwrap()]);
            for affected_stat in boost_stats.each() {
            }
            if player.get_carried_items().remove(item) == -1 {
                return;
            }
            player.message(&s("You drink some of the foul liquid"));
            player.get_carried_items().get_inventory().add(&Item::new(new_item));
            let is_last_dose: bool = item.get_catalog_id() == ItemId::ONE_POTION_OF_ZAMORAK.id();
            let common_affected_stats: Array<i32> = arr!([Skill::ATTACK().get().id().unwrap(), Skill::DEFENSE().get().id().unwrap(), Skill::STRENGTH().get().id().unwrap(), Skill::HITS().get().id().unwrap()]);
            let prayer_skills: Array<Skill> = player.get_skills().get_prayer_skills();
            let prayer_stats: Array<i32> = Array::<i32>::new(prayer_skills.len());
            {
                let mut i: i32 = 0;
                while i < prayer_skills.len() {
                    prayer_stats.set(i, prayer_skills.at(i).id().unwrap());
                    i += 1;
                }
            }
            let affected_stats: Array<i32> = Functions::concat(&common_affected_stats, &prayer_stats);
            let percentage_increase: Array<i32> = Functions::concat(&arr!([20, -10, 12, -10]), &IntStream::of(&prayer_stats).map(|x: i32| 10).to_array());
            let mut modifier: Array<i32> = null();
            if is_last_dose {
                modifier = Functions::concat(&arr!([2, -2, 2, 0]), &IntStream::of(&prayer_stats).map(|x: i32| 0).to_array());
            } else {
                modifier = Functions::concat(&arr!([4, -4, 2, 0]), &IntStream::of(&prayer_stats).map(|x: i32| 0).to_array());
            }
            {
                let mut i: i32 = 0;
                while i < affected_stats.len() {
                    let is_boost: bool = percentage_increase.at(i) >= 0;
                    if is_boost {
                        Functions::addstat(player, affected_stats.at(i), modifier.at(i), percentage_increase.at(i));
                    } else {
                        Functions::substat(player, affected_stats.at(i), -modifier.at(i), -percentage_increase.at(i));
                    }
                    i += 1;
                }
            }
            Functions::delay_1(2).await;
            if left <= 0 {
                player.message(&s("You have finished your potion"));
            } else {
                player.message(&cat!("You have ", left, " dose", if left == 1 { s("") } else { s("s") }, " of potion left"));
            }
        })
    }
    pub fn use_prayer_potion<'a>(player: &'a Player, item: &'a Item, new_item: i32, left: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_carried_items().remove(item) == -1 {
                return;
            }
            player.message(&cat!("You drink some of your ", item.get_def(&player.get_world()).get_name().to_lower_case()));
            player.get_carried_items().get_inventory().add(&Item::new(new_item));
            let prayer_skills: Array<Skill> = player.get_skills().get_prayer_skills();
            for prayer_stat in prayer_skills.each() {
                Functions::healstat(player, prayer_stat.id().unwrap(), 7, 25);
            }
            Functions::delay_1(2).await;
            if left <= 0 {
                player.message(&s("You have finished your potion"));
            } else {
                player.message(&cat!("You have ", left, " dose", if left == 1 { s("") } else { s("s") }, " of potion left"));
            }
        })
    }
    pub fn use_stat_restore_potion<'a>(player: &'a Player, item: &'a Item, new_item: i32, left: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_carried_items().remove(item) == -1 {
                return;
            }
            player.message(&cat!("You drink some of your ", item.get_def(&player.get_world()).get_name().to_lower_case()));
            player.get_carried_items().get_inventory().add(&Item::new(new_item));
            let affected_stats: Array<i32> = arr!([Skill::ATTACK().get().id().unwrap(), Skill::DEFENSE().get().id().unwrap(), Skill::STRENGTH().get().id().unwrap()]);
            {
                let mut i: i32 = 0;
                while i < affected_stats.len() {
                    Functions::healstat(player, affected_stats.at(i), 10, 30);
                    i += 1;
                }
            }
            Functions::delay_1(2).await;
            if left <= 0 {
                player.message(&s("You have finished your potion"));
            } else {
                player.message(&cat!("You have ", left, " dose", if left == 1 { s("") } else { s("s") }, " of potion left"));
            }
        })
    }
    pub fn handle_spirits(player: &Player, item: &Item) {
        if player.get_carried_items().remove(item) == -1 {
            return;
        }
        Functions::mes(&arr!([cat!("You drink the ", item.get_def(&player.get_world()).get_name().to_lower_case())]));
        Functions::mes(&arr!([s("You feel slightly reinvigorated")]));
        Functions::mes(&arr!([s("And slightly dizzy too")]));
        if item.get_catalog_id() == ItemId::WHISKY.id() {
            Functions::substat(player, Skill::ATTACK().get().id().unwrap(), 6, 0);
        } else {
            Functions::substat(player, Skill::ATTACK().get().id().unwrap(), 3, 0);
        }
        Functions::addstat(player, Skill::STRENGTH().get().id().unwrap(), 5, 0);
        Functions::healstat(player, Skill::HITS().get().id().unwrap(), 4, 0);
    }
    pub fn handle_cocktail(player: &Player, item: &Item) {
        if player.get_carried_items().remove(item) == -1 {
            return;
        }
        Functions::substat(player, Skill::ATTACK().get().id().unwrap(), 3, 0);
        Functions::substat(player, Skill::DEFENSE().get().id().unwrap(), 1, 0);
        Functions::substat(player, Skill::STRENGTH().get().id().unwrap(), 4, 0);
        Functions::mes(&arr!([s("You drink the cocktail")]));
        Functions::mes(&arr!([s("It tastes awful..yuck")]));
        player.get_carried_items().get_inventory().add(&Item::new(ItemId::COCKTAIL_GLASS.id()));
        Functions::reset_gnome_bartending(player);
    }
    pub fn handle_fruit_cocktail(player: &Player, item: &Item) {
        if player.get_carried_items().remove(item) == -1 {
            return;
        }
        if item.get_catalog_id() == ItemId::PINEAPPLE_PUNCH.id() {
            Functions::healstat(player, Skill::HITS().get().id().unwrap(), 9, 0);
        } else {
            Functions::healstat(player, Skill::HITS().get().id().unwrap(), 8, 0);
        }
        Functions::mes(&arr!([s("You drink the cocktail")]));
        Functions::mes(&arr!([s("yum ..it tastes great")]));
        Functions::mes(&arr!([s("You feel reinvigorated")]));
        Functions::give(player, ItemId::COCKTAIL_GLASS.id(), 1);
    }
    pub fn handle_special_cocktail(player: &Player, item: &Item) {
        if player.get_carried_items().remove(item) == -1 {
            return;
        }
        Functions::healstat(player, Skill::HITS().get().id().unwrap(), 5, 0);
        Functions::substat(player, Skill::ATTACK().get().id().unwrap(), 1, 3);
        Functions::addstat(player, Skill::STRENGTH().get().id().unwrap(), 1, 6);
        Functions::mes(&arr!([s("You drink the cocktail")]));
        Functions::mes(&arr!([s("yum ..it tastes great")]));
        Functions::mes(&arr!([s("although you feel slightly dizzy")]));
        Functions::give(player, ItemId::COCKTAIL_GLASS.id(), 1);
    }
    pub fn handle_bad_wine<'a>(player: &'a Player, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_carried_items().remove(item) == -1 {
                return;
            }
            player.message(&s("You drink the bad wine"));
            Functions::thinkbubble(item);
            Functions::give(player, ItemId::JUG.id(), 1);
            Functions::substat(player, Skill::ATTACK().get().id().unwrap(), 3, 0);
            Functions::delay_1(2).await;
            player.message(&s("You start to feel sick"));
        })
    }
    pub fn handle_wine(player: &Player, item: &Item) {
        if player.get_carried_items().remove(item) == -1 {
            return;
        }
        Functions::thinkbubble(item);
        Functions::mes(&arr!([s("You drink the wine")]));
        Functions::mes(&arr!([s("It makes you feel a bit dizzy")]));
        let two_dose_wine: bool = 1289 < ItemId::CHEESE.id();
        let rand: i32 = DataConversions::random(0, 25000);
        let is_full_wine: bool = item.get_catalog_id() == ItemId::WINE.id();
        if is_full_wine && (two_dose_wine || rand == 0) {
            Functions::give(player, ItemId::HALF_FULL_WINE_JUG.id(), 1);
        } else {
            Functions::give(player, ItemId::JUG.id(), 1);
        }
        let heal_amount: i32 = if !is_full_wine || two_dose_wine { 5 } else { 11 };
        let lower_amount: i32 = if !is_full_wine || two_dose_wine { 1 } else { 3 };
        Functions::healstat(player, Skill::HITS().get().id().unwrap(), heal_amount, 0);
        Functions::substat(player, Skill::ATTACK().get().id().unwrap(), lower_amount, 0);
    }
    pub fn handle_chocolaty_milk(player: &Player, item: &Item) {
        if player.get_carried_items().remove(item) == -1 {
            return;
        }
        Functions::thinkbubble(item);
        player.message(&s("You drink the chocolaty milk"));
        Functions::give(player, ItemId::BUCKET.id(), 1);
        Functions::healstat(player, Skill::HITS().get().id().unwrap(), 4, 0);
    }
    pub fn handle_tea(player: &Player, item: &Item) {
        if player.get_carried_items().remove(item) == -1 {
            return;
        }
        Functions::thinkbubble(item);
        player.message(&s("You drink the cup of tea"));
        Functions::healstat(player, Skill::HITS().get().id().unwrap(), 2, 2);
        Functions::addstat(player, Skill::ATTACK().get().id().unwrap(), 2, 2);
    }
    pub fn handle_beer(player: &Player, item: &Item) {
        if player.get_carried_items().remove(item) == -1 {
            return;
        }
        Functions::thinkbubble(item);
        Functions::mes(&arr!([s("You drink the beer")]));
        Functions::mes(&arr!([s("You feel slightly reinvigorated")]));
        Functions::mes(&arr!([s("And slightly dizzy too")]));
        Drinkables::try_give_beer_glass(player);
        Functions::substat(player, Skill::ATTACK().get().id().unwrap(), 1, 5);
        Functions::addstat(player, Skill::STRENGTH().get().id().unwrap(), 2, 0);
        Functions::healstat(player, Skill::HITS().get().id().unwrap(), 1, 0);
    }
    pub fn handle_greenmans_ale<'a>(player: &'a Player, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_carried_items().remove(item) == -1 {
                return;
            }
            Functions::thinkbubble(item);
            Functions::mes(&arr!([s("You drink the greenmans ale")]));
            Drinkables::try_give_beer_glass(player);
            Functions::delay_1(2).await;
            Functions::mes(&arr!([s("It has a strange taste")]));
            Functions::substat(player, Skill::ATTACK().get().id().unwrap(), 0, 5);
            Functions::substat(player, Skill::DEFENSE().get().id().unwrap(), 0, 5);
            Functions::addstat(player, Skill::HERBLAW().get().id().unwrap(), 1, 0);
            Functions::healstat(player, Skill::HITS().get().id().unwrap(), 1, 0);
        })
    }
    pub fn handle_wizards_mind_bomb<'a>(player: &'a Player, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_carried_items().remove(item) == -1 {
                return;
            }
            Functions::thinkbubble(item);
            Functions::mes(&arr!([s("you drink the Wizard's Mind Bomb")]));
            Drinkables::try_give_beer_glass(player);
            Functions::delay_1(2).await;
            Functions::mes(&arr!([s("You feel very strange")]));
            Functions::substat(player, Skill::ATTACK().get().id().unwrap(), 0, 5);
            Functions::substat(player, Skill::DEFENSE().get().id().unwrap(), 0, 5);
            Functions::substat(player, Skill::STRENGTH().get().id().unwrap(), 0, 5);
            let magic_skills: Array<Skill> = player.get_skills().get_magic_skills();
            for magic_stat in magic_skills.each() {
                Functions::addstat(player, magic_stat.id().unwrap(), 2, 2);
            }
            Functions::healstat(player, Skill::HITS().get().id().unwrap(), 1, 0);
        })
    }
    pub fn handle_dwarven_stout<'a>(player: &'a Player, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_carried_items().remove(item) == -1 {
                return;
            }
            Functions::thinkbubble(item);
            Functions::mes(&arr!([s("You drink the Dwarven Stout")]));
            Functions::mes(&arr!([s("It tastes foul")]));
            Drinkables::try_give_beer_glass(player);
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("It tastes pretty strong too")]));
            Functions::substat(player, Skill::ATTACK().get().id().unwrap(), 0, 5);
            Functions::substat(player, Skill::DEFENSE().get().id().unwrap(), 0, 5);
            Functions::substat(player, Skill::STRENGTH().get().id().unwrap(), 0, 5);
            Functions::addstat(player, Skill::SMITHING().get().id().unwrap(), 1, 0);
            Functions::addstat(player, Skill::MINING().get().id().unwrap(), 1, 0);
            Functions::healstat(player, Skill::HITS().get().id().unwrap(), 1, 0);
        })
    }
    pub fn handle_asgarnian_ale<'a>(player: &'a Player, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_carried_items().remove(item) == -1 {
                return;
            }
            Functions::mes(&arr!([s("You drink the Ale")]));
            Functions::thinkbubble(item);
            Drinkables::try_give_beer_glass(player);
            Functions::delay_1(2).await;
            Functions::mes(&arr!([s("You feel slightly reinvigorated")]));
            Functions::mes(&arr!([s("And slightly dizzy too")]));
            Functions::substat(player, Skill::ATTACK().get().id().unwrap(), 1, 5);
            Functions::addstat(player, Skill::STRENGTH().get().id().unwrap(), 2, 0);
            Functions::healstat(player, Skill::HITS().get().id().unwrap(), 1, 0);
        })
    }
    pub fn handle_dragon_bitter<'a>(player: &'a Player, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_carried_items().remove(item) == -1 {
                return;
            }
            Functions::mes(&arr!([s("You drink the Dragon bitter")]));
            Drinkables::try_give_beer_glass(player);
            Functions::thinkbubble(item);
            Functions::delay_1(2).await;
            Functions::mes(&arr!([s("You feel slightly reinvigorated")]));
            Functions::mes(&arr!([s("And slightly dizzy too")]));
            Functions::substat(player, Skill::ATTACK().get().id().unwrap(), 1, 5);
            Functions::addstat(player, Skill::STRENGTH().get().id().unwrap(), 2, 0);
            Functions::healstat(player, Skill::HITS().get().id().unwrap(), 1, 0);
        })
    }
    pub fn handle_grog<'a>(player: &'a Player, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_carried_items().remove(item) == -1 {
                return;
            }
            Functions::mes(&arr!([s("You drink the Grog")]));
            Functions::thinkbubble(item);
            Drinkables::try_give_beer_glass(player);
            Functions::delay_1(2).await;
            Functions::mes(&arr!([s("You feel slightly reinvigorated")]));
            Functions::mes(&arr!([s("And slightly dizzy too")]));
            Functions::substat(player, Skill::ATTACK().get().id().unwrap(), 6, 0);
            Functions::addstat(player, Skill::STRENGTH().get().id().unwrap(), 3, 0);
            Functions::healstat(player, Skill::HITS().get().id().unwrap(), 3, 0);
        })
    }
    pub fn handle_poison_chalice(player: &Player, item: &Item) {
        if player.get_carried_items().remove(item) == -1 {
            return;
        }
        let chance: i32 = DataConversions::random(0, 5);
        let needs: i32 = 0;
        match chance {
            0 => {
                Functions::substat(player, Skill::HITS().get().id().unwrap(), if DataConversions::random(0, 1) == 0 { 1 } else { 3 }, 0);
                player.message(&s("That tasted a bit dodgy. You feel a bit ill"));
            }
            1 => {
                Functions::healstat(player, Skill::HITS().get().id().unwrap(), 0, 5);
                player.message(&s("It heals some health"));
            }
            2 => {
                Functions::addstat(player, Skill::CRAFTING().get().id().unwrap(), 1, 0);
                Functions::substat(player, Skill::ATTACK().get().id().unwrap(), 1, 0);
                Functions::substat(player, Skill::DEFENSE().get().id().unwrap(), 1, 0);
                player.message(&s("You feel a little strange"));
            }
            3 => {
                Functions::healstat(player, Skill::HITS().get().id().unwrap(), 0, 15);
                Functions::addstat(player, Skill::THIEVING().get().id().unwrap(), 1, 0);
                player.message(&s("You feel a lot better"));
            }
            4 => {
                Functions::healstat(player, Skill::HITS().get().id().unwrap(), 0, 30);
                Functions::addstat(player, Skill::ATTACK().get().id().unwrap(), 4, 0);
                Functions::addstat(player, Skill::STRENGTH().get().id().unwrap(), 4, 0);
                Functions::addstat(player, Skill::DEFENSE().get().id().unwrap(), 4, 0);
                player.message(&s("Wow that was an amazing!! You feel really invigorated"));
            }
            5 => {
                player.message(&s("It has a slight taste of apricot"));
            }
            _ => {}
        }
    }
}
