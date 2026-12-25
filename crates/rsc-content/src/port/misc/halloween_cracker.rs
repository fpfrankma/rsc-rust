// Translated from com.openrsc.server.plugins.authentic.misc.HalloweenCracker by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub HalloweenCracker(HalloweenCrackerFields): Obj, "com.openrsc.server.plugins.authentic.misc.HalloweenCracker" [UsePlayerTrigger, UseNpcTrigger] {
    }
    methods {
        USE_PLAYER_TRIGGER_ON_USE_PLAYER: for<'b> fn(&'b Obj, &'b Player, &'b Player, &'b Item) -> Later<'b, ()> = |this, player, other_player, item| HalloweenCracker::of(this).on_use_player(player, other_player, item);
        USE_PLAYER_TRIGGER_BLOCK_USE_PLAYER: fn(&Obj, &Player, &Player, &Item) -> bool = |this, player, other_player, item| HalloweenCracker::of(this).block_use_player(player, other_player, item);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| HalloweenCracker::of(this).block_use_npc(player, npc, item);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, npc, item| HalloweenCracker::of(this).on_use_npc(player, npc, item);
    }
}

impl HalloweenCracker {
    #[allow(non_snake_case)]
    pub fn holidayWeights() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([9, 10, 8, 5, 9, 10, 8, 5, 25, 25, 25, 22, 21, 22, 26, 26]))
    }
    #[allow(non_snake_case)]
    pub fn holidayIds() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::WHITE_UNICORN_MASK.id(), ItemId::BLOOD_UNICORN_MASK.id(), ItemId::BLACK_UNICORN_MASK.id(), ItemId::PINK_UNICORN_MASK.id(), ItemId::WHITE_WOLF_MASK.id(), ItemId::BLOOD_WOLF_MASK.id(), ItemId::BLACK_WOLF_MASK.id(), ItemId::PINK_WOLF_MASK.id(), ItemId::GREEN_HALLOWEEN_MASK.id(), ItemId::RED_HALLOWEEN_MASK.id(), ItemId::BLUE_HALLOWEEN_MASK.id(), ItemId::BLACK_HALLOWEEN_MASK.id(), ItemId::PURPLE_HALLOWEEN_MASK.id(), ItemId::PINK_HALLOWEEN_MASK.id(), ItemId::FOX_MASK.id(), ItemId::PESTILENCE_MASK.id()]))
    }
    #[allow(non_snake_case)]
    pub fn prizeWeights() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([48, 48, 12, 12, 20, 48]))
    }
    #[allow(non_snake_case)]
    pub fn prizeIds() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::PUMPKIN.id(), ItemId::CHOCOLATE_BAR.id(), ItemId::ROBE_OF_ZAMORAK_TOP.id(), ItemId::ROBE_OF_ZAMORAK_BOTTOM.id(), ItemId::UNHOLY_SYMBOL_OF_ZAMORAK.id(), ItemId::NOTHING_REROLL4.id()]))
    }
    #[allow(non_snake_case)]
    pub fn trickWeights() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([48, 52, 52, 52, 52]))
    }
    #[allow(non_snake_case)]
    pub fn trickIds() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::COAL.id(), ItemId::COOKING_APPLE.id(), ItemId::ROTTEN_APPLES.id(), ItemId::BURNT_SHARK.id(), ItemId::WORM_CRUNCHIES.id()]))
    }
    #[allow(non_snake_case)]
    pub fn blackPrizeWeights() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]))
    }
    #[allow(non_snake_case)]
    pub fn blackPrizeIds() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::BLACK_PLATE_MAIL_BODY.id(), ItemId::LARGE_BLACK_HELMET.id(), ItemId::BLACK_PLATE_MAIL_LEGS.id(), ItemId::BLACK_PLATE_MAIL_TOP.id(), ItemId::BLACK_DAGGER.id(), ItemId::BLACK_SHORT_SWORD.id(), ItemId::BLACK_LONG_SWORD.id(), ItemId::BLACK_2_HANDED_SWORD.id(), ItemId::BLACK_SCIMITAR.id(), ItemId::BLACK_AXE.id(), ItemId::BLACK_BATTLE_AXE.id(), ItemId::BLACK_MACE.id(), ItemId::BLACK_CHAIN_MAIL_BODY.id(), ItemId::BLACK_SQUARE_SHIELD.id(), ItemId::BLACK_KITE_SHIELD.id(), ItemId::BLACK_PLATED_SKIRT.id(), ItemId::MEDIUM_BLACK_HELMET.id(), ItemId::BLACK_THROWING_KNIFE.id()]))
    }
    #[allow(non_snake_case)]
    pub fn runePrizeWeights() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 6, 6, 2]))
    }
    #[allow(non_snake_case)]
    pub fn runePrizeIds() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::RUNE_LONG_SWORD.id(), ItemId::RUNE_2_HANDED_SWORD.id(), ItemId::RUNE_BATTLE_AXE.id(), ItemId::RUNE_MACE.id(), ItemId::LARGE_RUNE_HELMET.id(), ItemId::RUNE_DAGGER.id(), ItemId::RUNE_SHORT_SWORD.id(), ItemId::RUNE_SCIMITAR.id(), ItemId::MEDIUM_RUNE_HELMET.id(), ItemId::RUNE_CHAIN_MAIL_BODY.id(), ItemId::RUNE_PLATE_MAIL_BODY.id(), ItemId::RUNE_PLATE_MAIL_LEGS.id(), ItemId::RUNE_SQUARE_SHIELD.id(), ItemId::RUNE_KITE_SHIELD.id(), ItemId::RUNE_AXE.id(), ItemId::RUNE_SKIRT.id(), ItemId::RUNE_PLATE_MAIL_TOP.id(), ItemId::RUNE_ARROWS.id(), ItemId::RUNE_THROWING_DART.id(), ItemId::RUNE_THROWING_KNIFE.id(), ItemId::RUNE_SPEAR.id(), ItemId::RUNE_PICKAXE.id(), ItemId::DRAGON_AXE.id(), ItemId::DRAGON_SWORD.id(), ItemId::DRAGON_MEDIUM_HELMET.id()]))
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_use_player<'a>(&'a self, player: &'a Player, other_player: &'a Player, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::HALLOWEEN_CRACKER.id() {
                if !player.is_admin() && player.get_current_ip().equals_ignore_case(&other_player.get_current_ip()) {
                    player.message(&cat!(other_player.get_username(), " does not want to pull a cracker with you..."));
                    return;
                }
                player.get_update_flags().set_chat_message(&ChatMessage::new_mob_string_mob(player, &s("Trick or treat?"), &null()));
                player.face(other_player);
                other_player.face(player);
                if player.get_carried_items().remove(item) == -1 {
                    return;
                }
                Functions::delay().await;
                Functions::thinkbubble(item);
                player.message(&cat!("You pull the cracker with ", other_player.get_username(), "..."));
                other_player.message(&cat!(player.get_username(), " is pulling a cracker with you..."));
                Functions::delay().await;
                let holiday_id: i32 = Formulae::weighted_random_choice(&HalloweenCracker::holidayIds().get(), &HalloweenCracker::holidayWeights().get());
                let prize_id: i32 = self.get_prize_id(player);
                let mask: Item = Item::new(holiday_id);
                let prize: Item = Item::new(prize_id);
                if DataConversions::random(0, 1) == 1 {
                    player.message(&cat!("Out comes a ", mask.get_def(&player.get_world()).get_name().to_lower_case(), "!"));
                    other_player.message(&cat!("You got the ", prize.get_def(&player.get_world()).get_name().to_lower_case(), "!"));
                    player.message(&cat!(other_player.get_username(), " got the ", prize.get_def(&player.get_world()).get_name().to_lower_case(), "!"));
                    player.get_carried_items().get_inventory().add(&mask);
                    other_player.get_carried_items().get_inventory().add(&prize);
                } else {
                    other_player.message(&cat!("Out comes a ", mask.get_def(&player.get_world()).get_name().to_lower_case(), "!"));
                    other_player.message(&cat!(player.get_username(), " got the ", prize.get_def(&player.get_world()).get_name().to_lower_case(), "!"));
                    player.message(&cat!("You got a ", prize.get_def(&player.get_world()).get_name().to_lower_case(), "!"));
                    other_player.get_carried_items().get_inventory().add(&mask);
                    player.get_carried_items().get_inventory().add(&prize);
                }
            }
        })
    }
    pub fn get_prize_id(&self, player: &Player) -> i32 {
        let mut prize_id: i32 = Formulae::weighted_random_choice(&HalloweenCracker::prizeIds().get(), &HalloweenCracker::prizeWeights().get());
        if prize_id == ItemId::NOTHING_REROLL.id() {
            prize_id = Formulae::calculate_gem_drop(player);
        } else if prize_id == ItemId::NOTHING_REROLL2.id() {
            prize_id = Formulae::weighted_random_choice(&HalloweenCracker::runePrizeIds().get(), &HalloweenCracker::runePrizeWeights().get());
        } else if prize_id == ItemId::NOTHING_REROLL3.id() {
            prize_id = Formulae::weighted_random_choice(&HalloweenCracker::blackPrizeIds().get(), &HalloweenCracker::blackPrizeWeights().get());
        } else if prize_id == ItemId::NOTHING_REROLL4.id() {
            prize_id = Formulae::weighted_random_choice(&HalloweenCracker::trickIds().get(), &HalloweenCracker::trickWeights().get());
        }
        if prize_id == ItemId::NOTHING.id() {
            prize_id = ItemId::FEATHER.id();
        }
        return prize_id;
    }
    pub fn block_use_player(&self, player: &Player, other_player: &Player, item: &Item) -> bool {
        return item.get_catalog_id() == ItemId::HALLOWEEN_CRACKER.id();
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return Functions::in_array(npc.get_id(), &Bankers::BANKERS().get()) && !item.get_noted() && item.get_catalog_id() == ItemId::HALLOWEEN_CRACKER.id();
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::HALLOWEEN_CRACKER.id() {
                player.message(&s("Nothing interesting happens"));
            }
        })
    }
}
