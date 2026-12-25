// Translated from com.openrsc.server.plugins.authentic.misc.ChristmasCracker by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ChristmasCracker(ChristmasCrackerFields): Obj, "com.openrsc.server.plugins.authentic.misc.ChristmasCracker" [UsePlayerTrigger, UseNpcTrigger] {
    }
    methods {
        USE_PLAYER_TRIGGER_ON_USE_PLAYER: for<'b> fn(&'b Obj, &'b Player, &'b Player, &'b Item) -> Later<'b, ()> = |this, player, other_player, item| ChristmasCracker::of(this).on_use_player(player, other_player, item);
        USE_PLAYER_TRIGGER_BLOCK_USE_PLAYER: fn(&Obj, &Player, &Player, &Item) -> bool = |this, player, other_player, item| ChristmasCracker::of(this).block_use_player(player, other_player, item);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| ChristmasCracker::of(this).block_use_npc(player, npc, item);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, npc, item| ChristmasCracker::of(this).on_use_npc(player, npc, item);
    }
}

impl ChristmasCracker {
    #[allow(non_snake_case)]
    pub fn phatWeights() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([10, 15, 20, 23, 32, 28]))
    }
    #[allow(non_snake_case)]
    pub fn phatIds() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::PINK_PARTY_HAT.id(), ItemId::BLUE_PARTY_HAT.id(), ItemId::GREEN_PARTY_HAT.id(), ItemId::WHITE_PARTY_HAT.id(), ItemId::RED_PARTY_HAT.id(), ItemId::YELLOW_PARTY_HAT.id()]))
    }
    #[allow(non_snake_case)]
    pub fn prizeWeights() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([5, 6, 10, 11, 10, 12, 15, 17, 18, 24]))
    }
    #[allow(non_snake_case)]
    pub fn prizeIds() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::LAW_RUNE.id(), ItemId::BLACK_DAGGER.id(), ItemId::GOLD_RING.id(), ItemId::SILK.id(), ItemId::HOLY_SYMBOL_OF_SARADOMIN.id(), ItemId::IRON_ORE_CERTIFICATE.id(), ItemId::CHOCOLATE_SLICE.id(), ItemId::SPINACH_ROLL.id(), ItemId::SILVER.id(), ItemId::CHOCOLATE_BAR.id()]))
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
            if item.get_catalog_id() == ItemId::CHRISTMAS_CRACKER.id() {
                if !player.is_admin() && player.get_current_ip().equals_ignore_case(&other_player.get_current_ip()) {
                    player.message(&cat!(other_player.get_username(), " does not want to pull a cracker with you..."));
                    return;
                }
                player.face(other_player);
                Functions::thinkbubble(item);
                player.message(&s("You pull a christmas cracker"));
                other_player.message(&s("You pull a christmas cracker"));
                Functions::delay().await;
                if player.get_carried_items().remove(item) == -1 {
                    return;
                }
                let mut phat_id: i32 = 0;
                phat_id = Formulae::weighted_random_choice(&ChristmasCracker::phatIds().get(), &ChristmasCracker::phatWeights().get());
                let prize_id: i32 = Formulae::weighted_random_choice(&ChristmasCracker::prizeIds().get(), &ChristmasCracker::prizeWeights().get());
                let phat: Item = Item::new(phat_id);
                let prize: Item = Item::new(prize_id);
                if DataConversions::random(0, 1) == 1 {
                    other_player.message(&s("The person you pull the cracker with gets the prize"));
                    player.message(&s("You get the prize from the cracker"));
                    player.get_carried_items().get_inventory().add(&phat);
                    player.get_carried_items().get_inventory().add(&prize);
                } else {
                    player.message(&s("The person you pull the cracker with gets the prize"));
                    other_player.message(&s("You get the prize from the cracker"));
                    other_player.get_carried_items().get_inventory().add(&phat);
                    other_player.get_carried_items().get_inventory().add(&prize);
                }
            }
        })
    }
    pub fn block_use_player(&self, player: &Player, other_player: &Player, item: &Item) -> bool {
        return item.get_catalog_id() == ItemId::CHRISTMAS_CRACKER.id();
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return Functions::in_array(npc.get_id(), &Bankers::BANKERS().get()) && !item.get_noted() && item.get_catalog_id() == ItemId::CHRISTMAS_CRACKER.id();
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::CHRISTMAS_CRACKER.id() {
                player.message(&s("Nothing interesting happens"));
            }
        })
    }
}
