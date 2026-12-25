// Translated from com.openrsc.server.plugins.authentic.misc.MagicalPoolCustom by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub MagicalPoolCustom(MagicalPoolCustomFields): Obj, "com.openrsc.server.plugins.authentic.misc.MagicalPoolCustom" [OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| MagicalPoolCustom::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| MagicalPoolCustom::of(this).on_op_loc(player, obj, command);
    }
}

impl MagicalPoolCustom {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return false;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 1155 {
                if !player.can_use_pool() {
                    player.message(&cat!("You have just died, you must wait for ", player.seconds_untill_pool(), " seconds before using this pool again"));
                    return;
                }
                while System::current_time_millis() - player.get_last_moved() < 10000 && player.get_location().in_wilderness() {
                    player.message(&s("You must stand still for 10 seconds before using portal"));
                    return;
                }
                while System::current_time_millis() - player.get_combat_timer() < 10000 && player.get_location().in_wilderness() {
                    player.message(&s("You must be out of combat for 10 seconds before using portal"));
                    return;
                }
                let option: i32 = Functions::multi(player, &arr!([s("Edgeville"), s("Varrock"), s("Lumbridge"), s("Castle (dangerous)"), s("Graveyard (dangerous)"), s("Hobgoblins (dangerous)"), s("Altar (dangerous)"), s("Dragon Maze (dangerous)"), s("Mage Arena (dangerous)"), s("Rune rocks (dangerous)"), s("Dragons (dangerous)"), s("Seers"), s("Further underground mage arena")])).await;
                if option == 0 {
                    player.teleport(218, 456);
                } else if option == 1 {
                    player.teleport(111, 505);
                } else if option == 2 {
                    player.teleport(120, 648);
                } else if option == 3 {
                    player.teleport(272, 354);
                } else if option == 4 {
                    player.teleport(187, 297);
                } else if option == 5 {
                    player.teleport(218, 271);
                } else if option == 6 {
                    player.teleport(316, 199);
                } else if option == 7 {
                    player.teleport(271, 195);
                } else if option == 8 {
                    player.teleport(224, 110);
                } else if option == 9 {
                    player.teleport(264, 148);
                } else if option == 10 {
                    player.teleport(143, 173);
                } else if option == 11 {
                    player.teleport(505, 456);
                } else if option == 12 {
                    if player.get_cache().has_key(&s("mage_arena")) && player.get_cache().get_int(&s("mage_arena")) >= 2 {
                        Functions::teleport(player, 471, 3385);
                        player.message(&s("you are teleported further under ground"));
                    } else {
                        Functions::mes(&arr!([s("you step into the pool")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("you wet your boots")]));
                        Functions::delay_1(2).await;
                    }
                }
            }
            if obj.get_id() == 1166 {
                Functions::mes(&arr!([s("you step into the sparkling water")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("you feel energy rush through your veins")]));
                Functions::delay_1(2).await;
                Functions::teleport(player, 447, 3373);
                player.message(&s("you are teleported to kolodions cave"));
            }
        })
    }
}
