// Translated from com.openrsc.server.plugins.authentic.misc.SpiritTrees by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SpiritTrees(SpiritTreesFields): Obj, "com.openrsc.server.plugins.authentic.misc.SpiritTrees" [OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| SpiritTrees::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| SpiritTrees::of(this).on_op_loc(player, obj, command);
    }
}

impl SpiritTrees {
    #[allow(non_snake_case)]
    pub fn STRONGHOLD_SPIRIT_TREE() -> &'static Field<i32> {
        static_field!(i32 = 661)
    }
    #[allow(non_snake_case)]
    pub fn TREE_GNOME_VILLAGE_SPIRIT_TREE() -> &'static Field<i32> {
        static_field!(i32 = 390)
    }
    #[allow(non_snake_case)]
    pub fn YOUNG_SPIRIT_TREES() -> &'static Field<i32> {
        static_field!(i32 = 391)
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == SpiritTrees::YOUNG_SPIRIT_TREES().get() || obj.get_id() == SpiritTrees::TREE_GNOME_VILLAGE_SPIRIT_TREE().get() || obj.get_id() == SpiritTrees::STRONGHOLD_SPIRIT_TREE().get();
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == SpiritTrees::STRONGHOLD_SPIRIT_TREE().get() {
                if player.get_quest_stage(ServerConstantsQuests::GRAND_TREE) == -1 {
                    Functions::mes(&arr!([s("The tree talks in an old tired voice...")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("@yel@Spirit Tree: You friend of gnome people, you friend of mine")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("@yel@Spirit Tree: Would you like me to take you somewhere?")]));
                    Functions::delay_1(3).await;
                    let tree_menu: i32 = Functions::multi(player, &arr!([s("No thanks old tree"), s("Where can i go?")])).await;
                    if tree_menu == 0 {
                        Functions::say_3(player, &null(), &arr!([s("no thanks old tree")])).await;
                    } else if tree_menu == 1 {
                        Functions::say_3(player, &null(), &arr!([s("where can i go?")])).await;
                        Functions::mes(&arr!([s("The tree talks again..")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("@yel@Spirit Tree: You can travel to the trees")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("@yel@Spirit Tree: Which are related to myself")]));
                        Functions::delay_1(3).await;
                        let travel_menu: i32 = Functions::multi(player, &arr!([s("Battlefield of Khazard"), s("Forest north of Varrock"), s("the gnome tree village")])).await;
                        if travel_menu >= 0 && travel_menu <= 2 {
                            Functions::mes(&arr!([s("You place your hands on the dry tough bark of the spirit tree")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("and feel a surge of energy run through your veins")]));
                            Functions::delay_1(3).await;
                            self.break_plague_sample(player);
                            if travel_menu == 0 {
                                player.teleport_3(629, 629, false);
                            } else if travel_menu == 1 {
                                player.teleport_3(161, 453, false);
                            } else if travel_menu == 2 {
                                player.teleport_3(656, 694, false);
                            }
                        }
                    }
                } else {
                    player.message(&s("the tree doesn't feel like talking"));
                }
            } else if obj.get_id() == SpiritTrees::TREE_GNOME_VILLAGE_SPIRIT_TREE().get() {
                if player.get_quest_stage(ServerConstantsQuests::TREE_GNOME_VILLAGE) == -1 {
                    Functions::mes(&arr!([s("The tree talks in an old tired voice...")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("@yel@Spirit Tree: You friend of gnome people, you friend of mine")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("@yel@Spirit Tree: Would you like me to take you somewhere?")]));
                    Functions::delay_1(3).await;
                    let tree_menu: i32 = Functions::multi(player, &arr!([s("No thanks old tree"), s("Where can i go?")])).await;
                    if tree_menu == 0 {
                        Functions::say_3(player, &null(), &arr!([s("no thanks old tree")])).await;
                    } else if tree_menu == 1 {
                        Functions::say_3(player, &null(), &arr!([s("where can i go?")])).await;
                        Functions::mes(&arr!([s("The tree talks again..")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("@yel@Spirit Tree: You can travel to the trees")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("@yel@Spirit Tree: Which are related to myself")]));
                        Functions::delay_1(3).await;
                        let travel_menu: i32 = Functions::multi(player, &arr!([s("Battlefield of Khazard"), s("Forest north of Varrock"), s("the gnome stronghold")])).await;
                        if travel_menu >= 0 && travel_menu <= 2 {
                            Functions::mes(&arr!([s("You place your hands on the dry tough bark of the spirit tree")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("and feel a surge of energy run through your veins")]));
                            Functions::delay_1(3).await;
                            self.break_plague_sample(player);
                            if travel_menu == 0 {
                                player.teleport_3(629, 629, false);
                            } else if travel_menu == 1 {
                                player.teleport_3(161, 453, false);
                            } else if travel_menu == 2 {
                                player.teleport_3(703, 487, false);
                            }
                        }
                    }
                } else {
                    player.message(&s("The tree doesn't feel like talking"));
                }
            } else if obj.get_id() == SpiritTrees::YOUNG_SPIRIT_TREES().get() {
                if player.get_quest_stage(ServerConstantsQuests::TREE_GNOME_VILLAGE) == -1 {
                    player.message(&s("The young spirit tree talks.."));
                    Functions::mes(&arr!([s("@yel@Young Spirit Tree: Hello gnome friend")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("@yel@Young Spirit Tree: Would you like to travel to the home of the tree gnomes?")]));
                    Functions::delay_1(3).await;
                    let tree_menu: i32 = Functions::multi(player, &arr!([s("No thank you"), s("Yes please")])).await;
                    if tree_menu == 0 {
                        Functions::say_3(player, &null(), &arr!([s("No thank you")])).await;
                    } else if tree_menu == 1 {
                        Functions::say_3(player, &null(), &arr!([s("Yes please")])).await;
                        Functions::mes(&arr!([s("You place your hands on the dry tough bark of the spirit tree")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("and feel a surge of energy run through your veins")]));
                        Functions::delay_1(3).await;
                        self.break_plague_sample(player);
                        player.teleport_3(658, 695, false);
                    }
                } else {
                    player.message(&s("The tree doesn't feel like talking"));
                }
            }
        })
    }
    pub fn break_plague_sample(&self, player: &Player) {
        if player.get_carried_items().has_catalog_id(ItemId::PLAGUE_SAMPLE.id()) {
            player.message(&s("the plague sample is too delicate..."));
            player.message(&s("it disintegrates in the crossing"));
            while player.get_carried_items().get_inventory().count_id(ItemId::PLAGUE_SAMPLE.id()) > 0 {
                player.get_carried_items().remove(&Item::new(ItemId::PLAGUE_SAMPLE.id()));
            }
        }
    }
}
