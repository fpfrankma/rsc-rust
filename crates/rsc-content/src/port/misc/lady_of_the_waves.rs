// Translated from com.openrsc.server.plugins.authentic.misc.LadyOfTheWaves by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LadyOfTheWaves(LadyOfTheWavesFields): Obj, "com.openrsc.server.plugins.authentic.misc.LadyOfTheWaves" [OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| LadyOfTheWaves::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| LadyOfTheWaves::of(this).on_op_loc(player, obj, command);
    }
}

impl LadyOfTheWaves {
    pub const SHIP_LADY_OF_THE_WAVES_FRONT: i32 = 780;
    pub const SHIP_LADY_OF_THE_WAVES_BACK: i32 = 781;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == LadyOfTheWaves::SHIP_LADY_OF_THE_WAVES_FRONT || obj.get_id() == LadyOfTheWaves::SHIP_LADY_OF_THE_WAVES_BACK;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == LadyOfTheWaves::SHIP_LADY_OF_THE_WAVES_FRONT || obj.get_id() == LadyOfTheWaves::SHIP_LADY_OF_THE_WAVES_BACK {
                player.message(&s("This ship looks like it might take you somewhere."));
                player.message(&s("The captain shouts down,"));
                player.message(&s("@yel@Captain: Where would you like to go?"));
                let menu: i32 = Functions::multi(player, &arr!([s("Khazard Port"), s("Port Sarim"), s("No where thanks!")])).await;
                if menu == 0 {
                    self.sail(player, menu).await;
                } else if menu == 1 {
                    self.sail(player, menu).await;
                } else if menu == 2 {
                    Functions::say_3(player, &null(), &arr!([s("No where thanks!")])).await;
                    player.message(&s("@yel@Captain: Ok, come back if you change your mind."));
                }
            }
        })
    }
    pub fn sail<'a>(&'a self, player: &'a Player, option: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_carried_items().has_catalog_id_2(ItemId::SHIP_TICKET.id(), &Optional::of(&Some(false))) {
                player.get_carried_items().remove(&Item::new(ItemId::SHIP_TICKET.id()));
                Functions::mes(&arr!([s("@yel@Captain: Thanks for the ticket, let's set sail!")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("You board the ship and it sails off.")]));
                Functions::delay_1(2).await;
                if option == 0 {
                    player.teleport(545, 703);
                    player.message(&s("Before you know it, you're in Khazard Port."));
                } else if option == 1 {
                    player.teleport(269, 640);
                    player.message(&s("Before you know it, you're in Port Sarim."));
                }
            } else {
                Functions::mes(&arr!([s("The captain shakes his head.")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("@yel@Captain: Sorry Bwana, but you need a ticket!")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("@yel@Captain: You can get one in Shilo Village ")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("@yel@Captain: Just above the fishing shop. ")]));
                Functions::delay_1(2).await;
            }
        })
    }
}
