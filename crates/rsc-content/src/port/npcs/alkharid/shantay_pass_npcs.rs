// Translated from com.openrsc.server.plugins.authentic.npcs.alkharid.ShantayPassNpcs by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ShantayPassNpcs(ShantayPassNpcsFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.alkharid.ShantayPassNpcs" [OpLocTrigger, TakeObjTrigger] {
        shop: Shop,
        in_jail: bool,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| ShantayPassNpcs::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| ShantayPassNpcs::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| ShantayPassNpcs::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| ShantayPassNpcs::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| ShantayPassNpcs::of(this).get_shop();
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| ShantayPassNpcs::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| ShantayPassNpcs::of(this).on_op_loc(player, obj, command);
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, i| ShantayPassNpcs::of(this).block_take_obj(player, i);
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, i| ShantayPassNpcs::of(this).on_take_obj(player, i);
    }
}

impl ShantayPassNpcs {
    #[allow(non_snake_case)]
    pub fn BANK_CHEST() -> &'static Field<i32> {
        static_field!(i32 = 942)
    }
    #[allow(non_snake_case)]
    pub fn STONE_GATE() -> &'static Field<i32> {
        static_field!(i32 = 916)
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 10000, 120, 70, 3, &arr!([Item::new_int_int(ItemId::JUG_OF_WATER.id(), 15), Item::new_int_int(ItemId::BOWL_OF_WATER.id(), 15), Item::new_int_int(ItemId::BUCKET_OF_WATER.id(), 15), Item::new_int_int(ItemId::EMPTY_WATER_SKIN.id(), 15), Item::new_int_int(ItemId::FULL_WATER_SKIN.id(), 15), Item::new_int_int(ItemId::DESERT_ROBE.id(), 15), Item::new_int_int(ItemId::DESERT_SHIRT.id(), 15), Item::new_int_int(ItemId::DESERT_BOOTS.id(), 15), Item::new_int_int(ItemId::TINDERBOX.id(), 5), Item::new_int_int(ItemId::CHISEL.id(), 5), Item::new_int_int(ItemId::HAMMER.id(), 5), Item::new_int_int(ItemId::BRONZE_BAR.id(), 5), Item::new_int_int(ItemId::FEATHER.id(), 200), Item::new_int_int(ItemId::SHANTAY_DESERT_PASS.id(), 20), Item::new_int_int(ItemId::KNIFE.id(), 20)])));
        self.f().in_jail.set(false);
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if !player.get_world().get_server().get_config().f().member_world.get() && player.get_world().get_server().get_entity_handler().get_npc_def(n.get_id()).is_members() {
                return;
            }
            if n.get_id() == NpcId::SHANTAY_PASS_GUARD_STANDING.id() {
                Functions::npcsay(player, n, &arr!([s("Hello there!"), s("What can I do for you?")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("I'd like to go into the desert please."), s("Nothing thanks.")])).await;
                if menu == 0 {
                    Functions::npcsay(player, n, &arr!([s("Of course!")])).await;
                    if !player.get_carried_items().has_catalog_id_2(ItemId::SHANTAY_DESERT_PASS.id(), &Optional::of(&Some(false))) {
                        Functions::npcsay(player, n, &arr!([s("You'll need a Shantay pass to go through the gate into the desert."), s("See Shantay, he'll sell you one for a very reasonable price.")])).await;
                    } else {
                        let mut menus: i32 = 0;
                        if !player.get_carried_items().has_catalog_id_2(ItemId::A_FREE_SHANTAY_DISCLAIMER.id(), &Optional::of(&Some(false))) {
                            Functions::mes(&arr!([s("There is a large poster on the wall near the gateway. It reads..")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("@gre@The Desert is a VERY Dangerous place...do not enter if you are scared of dying.")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("@gre@Beware of high temperatures, sand storms, robbers, and slavers...")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("@gre@No responsibility is taken by Shantay ")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("@gre@If anything bad should happen to you in any circumstances whatsoever.")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("That seems pretty scary! Are you sure you want to go through?")]));
                            Functions::delay_1(3).await;
                            menus = Functions::multi(player, &arr!([s("Yeah, that poster doesn't scare me!"), s("No, I'm having serious second thoughts now.")])).await;
                        } else {
                            Functions::mes(&arr!([s("A poster on the wall says exactly the same as the disclaimer.")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("Are you sure you want to go through?")]));
                            Functions::delay_1(3).await;
                            menus = Functions::multi(player, &arr!([s("Yeah, I'm not scared!"), s("No, I'm having serious second thoughts now.")])).await;
                        }
                        if menus == 0 {
                            let npc: Npc = Functions::addnpc(&n.get_world(), NpcId::SHANTAY_PASS_GUARD_STANDING.id(), 63, 731);
                            player.get_world().get_server().get_game_event_handler().add(&ShantayPassNpcsSingleEvent1::new(self, player, &npc, &player.get_world(), &null(), 640 * 50, &s("Shantay Pass Talk Delay")));
                            Functions::delay_1(2).await;
                            Functions::npcsay(player, &npc, &arr!([s("Can I see your Shantay Desert Pass please.")])).await;
                            player.message(&s("You hand over a Shantay Pass."));
                            player.get_carried_items().remove(&Item::new(ItemId::SHANTAY_DESERT_PASS.id()));
                            Functions::say_3(player, &npc, &arr!([s("Sure, here you go!")])).await;
                            if !player.get_carried_items().has_catalog_id_2(ItemId::A_FREE_SHANTAY_DISCLAIMER.id(), &Optional::of(&Some(false))) {
                                Functions::npcsay(player, &npc, &arr!([s("Here, have a disclaimer..."), s("It means that Shantay isn't responsible if you die in the desert.")])).await;
                                player.message(&s("The guard gives you a disclaimer."));
                                Functions::give(player, ItemId::A_FREE_SHANTAY_DISCLAIMER.id(), 1);
                            }
                            player.message(&s("you go through the gate"));
                            player.teleport(62, 735);
                        } else if menus == 1 {
                            Functions::mes(&arr!([s("You decide that your visit to the desert can be postponed..")]));
                            Functions::delay_1(3).await;
                            player.message(&s("Perhaps indefinitely!"));
                        }
                    }
                } else if menu == 1 {
                    Functions::npcsay(player, n, &arr!([s("Ok then, have a nice day.")])).await;
                }
                return;
            }
            if n.get_id() == NpcId::SHANTAY_PASS_GUARD_MOVING.id() {
                Functions::npcsay(player, n, &arr!([s("Go talk to Shantay or one of his assistants."), s("I'm on duty and I don't have time to talk to the likes of you!")])).await;
                Functions::mes(&arr!([s("The guard seems quite bad tempered,")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("probably from having to wear heavy armour in this intense heat.")]));
                Functions::delay_1(3).await;
                return;
            }
            let mut is_shantay: bool = false;
            if n.get_id() == NpcId::SHANTAY.id() {
                is_shantay = true;
                if DataConversions::random(0, 25) == 0 {
                    let ground_item: GroundItem = GroundItem::new_6(&player.get_world(), ItemId::SCRUMPLED_PIECE_OF_PAPER.id(), n.get_x(), n.get_y(), 1, player);
                    player.get_world().register_item(&ground_item);
                }
                Functions::npcsay(player, n, &arr!([s("Hello Effendi, I am Shantay.")])).await;
                if !player.get_carried_items().has_catalog_id_2(ItemId::A_FREE_SHANTAY_DISCLAIMER.id(), &Optional::of(&Some(false))) {
                    Functions::npcsay(player, n, &arr!([s("I see you're new!"), s("Make sure you read the poster before going into the desert.")])).await;
                }
                if player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) == 0 {
                    Functions::npcsay(player, n, &arr!([s("There is a heartbroken Mother just past the gates and in the Desert."), s("Her name is Irena and she mourns her lost Daughter. Such a shame.")])).await;
                }
            } else if n.get_id() == NpcId::ASSISTANT.id() {
                Functions::npcsay(player, n, &arr!([s("Hello Effendi, I am a Shantay Pass Assistant.")])).await;
                if !player.get_carried_items().has_catalog_id_2(ItemId::A_FREE_SHANTAY_DISCLAIMER.id(), &Optional::of(&Some(false))) {
                    Functions::npcsay(player, n, &arr!([s("I see you're new!"), s("Make sure you read the poster before going into the desert.")])).await;
                }
            }
            let menu: i32 = Functions::multi_3(player, n, &arr!([s("What is this place?"), s("Can I see what you have to sell please?"), s("I must be going.")])).await;
            if menu == 0 {
                if self.f().in_jail.get() {
                    Functions::npcsay(player, n, &arr!([s("You should be in jail!"), s("Well, no doubt the authorities in Port Sarim know what they're doing."), s("But if you get into any more trouble, you'll be stuck back in jail.")])).await;
                    self.f().in_jail.set(false);
                    return;
                }
                Functions::npcsay(player, n, &arr!([s("This is the pass of Shantay.")])).await;
                if is_shantay {
                    Functions::npcsay(player, n, &arr!([s("I guard this area with my men."), s("I am responsible for keeping this pass open and repaired."), s("My men and I prevent outlaws from getting out of the desert."), s("And we stop the inexperienced from a dry death in the sands.")])).await;
                } else {
                    Functions::npcsay(player, n, &arr!([s("Mr Shantay guards this area with his men."), s("He is responsible for keeping this pass open and repaired."), s("He and his men prevent outlaws from getting out of the desert."), s("And he stops the inexperienced from a dry death in the sands.")])).await;
                }
                Functions::npcsay(player, n, &arr!([s("Which would you say you were?")])).await;
                let menu2: i32 = Functions::multi_3(player, n, &arr!([s("I am definitely an outlaw, prepare to die!"), s("I am a little inexperienced."), s("Er, neither, I'm an adventurer.")])).await;
                if menu2 == 0 {
                    Functions::npcsay(player, n, &arr!([s("Ha, very funny....."), player.get_text(&s("ShantayPassNpcsGuardsArrestThem"))])).await;
                    Functions::mes(&arr!([s("The guards arrest you and place you in the jail.")]));
                    Functions::delay_1(3).await;
                    if is_shantay {
                        player.teleport_3(67, 729, false);
                        player.get_cache().store(&s("shantay_jail"), Some(true));
                    }
                    Functions::npcsay(player, n, &arr!([s("You'll have to stay in there until you pay the fine of five gold pieces."), s("Do you want to pay now?")])).await;
                    self.f().in_jail.set(true);
                    let menu6: i32 = Functions::multi_3(player, n, &arr!([s("Yes, Ok."), s("No thanks, you're not having my money.")])).await;
                    if menu6 == 0 {
                        Functions::npcsay(player, n, &arr!([s("Good, I see that you have come to your senses.")])).await;
                        if player.get_carried_items().get_inventory().count_id(ItemId::COINS.id()) >= 5 {
                            Functions::mes(&arr!([s("You hand over five gold pieces to Shantay.")]));
                            Functions::delay_1(3).await;
                            Functions::npcsay(player, n, &arr!([s("Great Effendi, now please try to keep the peace.")])).await;
                            if is_shantay {
                                Functions::mes(&arr!([s("Shantay unlocks the door to the cell.")]));
                                Functions::delay_1(3).await;
                            } else {
                                Functions::mes(&arr!([s("The assistant unlocks the door to the cell.")]));
                                Functions::delay_1(3).await;
                            }
                            player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 5));
                            if player.get_cache().has_key(&s("shantay_jail")) {
                                player.get_cache().remove(&s("shantay_jail"));
                            }
                            self.f().in_jail.set(false);
                        } else {
                            Functions::npcsay(player, n, &arr!([s("You don't have that kind of cash on you I see."), s("But perhaps you have some in your bank?"), s("You can transfer some money from your bank and pay the fine."), s("or you will be sent to a maximum security prison in Port Sarim."), s("Which is it going to be?")])).await;
                            let menu8: i32 = Functions::multi_4(player, n, false, &arr!([s("I'll pay the fine."), s("I'm not paying the fine!")])).await;
                            if menu8 == 0 {
                                Functions::say_3(player, n, &arr!([s("I'll pay the fine.")])).await;
                                Functions::npcsay(player, n, &arr!([s("Ok then..., you'll need access to your bank.")])).await;
                                player.set_accessing_bank(true);
                                ActionSender::show_bank(player);
                                if player.get_cache().has_key(&s("shantay_jail")) {
                                    player.get_cache().remove(&s("shantay_jail"));
                                }
                                self.f().in_jail.set(false);
                            } else if menu8 == 1 {
                                Functions::say_3(player, n, &arr!([s("No thanks, you're not having my money.")])).await;
                                self.send_to_port_sarim(player, n, 1).await;
                            }
                        }
                    } else if menu6 == 1 {
                        Functions::npcsay(player, n, &arr!([s("You have a choice."), s("You can either pay five gold pieces or..."), s("You can be transported to a maximum security prison in Port Sarim."), s("Will you pay the five gold pieces?")])).await;
                        let menu7: i32 = Functions::multi_3(player, n, &arr!([s("Yes, Ok."), s("No, do your worst!")])).await;
                        if menu7 == 0 {
                            Functions::npcsay(player, n, &arr!([s("Good, I see that you have come to your senses.")])).await;
                            if player.get_carried_items().get_inventory().count_id(ItemId::COINS.id()) >= 5 {
                                Functions::mes(&arr!([s("You hand over five gold pieces to Shantay.")]));
                                Functions::delay_1(3).await;
                                Functions::npcsay(player, n, &arr!([s("Great Effendi, now please try to keep the peace.")])).await;
                                if is_shantay {
                                    Functions::mes(&arr!([s("Shantay unlocks the door to the cell.")]));
                                    Functions::delay_1(3).await;
                                } else {
                                    Functions::mes(&arr!([s("The assistant unlocks the door to the cell.")]));
                                    Functions::delay_1(3).await;
                                }
                                player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 5));
                                if player.get_cache().has_key(&s("shantay_jail")) {
                                    player.get_cache().remove(&s("shantay_jail"));
                                }
                                self.f().in_jail.set(false);
                            } else {
                                Functions::npcsay(player, n, &arr!([s("You don't have that kind of cash on you I see."), s("But perhaps you have some in your bank?"), s("You can transfer some money from your bank and pay the fine."), s("or you will be sent to a maximum security prison in Port Sarim."), s("Which is it going to be?")])).await;
                                let menu8: i32 = Functions::multi_4(player, n, false, &arr!([s("I'll pay the fine."), s("I'm not paying the fine!")])).await;
                                if menu8 == 0 {
                                    Functions::say_3(player, n, &arr!([s("I'll pay the fine.")])).await;
                                    Functions::npcsay(player, n, &arr!([s("Ok then..., you'll need access to your bank.")])).await;
                                    player.set_accessing_bank(true);
                                    ActionSender::show_bank(player);
                                    if player.get_cache().has_key(&s("shantay_jail")) {
                                        player.get_cache().remove(&s("shantay_jail"));
                                    }
                                    self.f().in_jail.set(false);
                                } else if menu8 == 1 {
                                    Functions::say_3(player, n, &arr!([s("No thanks, you're not having my money.")])).await;
                                    self.send_to_port_sarim(player, n, 1).await;
                                }
                            }
                        } else if menu7 == 1 {
                            self.send_to_port_sarim(player, n, 0).await;
                        }
                    }
                } else if menu2 == 1 {
                    Functions::npcsay(player, n, &arr!([s("Can I recommend that you purchase a full waterskin and a knife!"), s("These items will no doubt save your life..."), s("A waterskin will keep water from evaporating in the desert."), s("And a keen woodsman with a knife can extract the juice from a cactus."), s("Before you go into the desert, it's advisable to wear desert clothes."), s("It's very hot in the desert and you'll surely cook if you wear armour."), s("To  keep the pass open and bandit free, we charge a small toll of five gold pieces."), if is_shantay { s("You can buy a desert pass from me, just ask me the open the shop.") } else { s("You can buy a desert pass from me, just ask me to open the shop.") }, s("You can also use our free banking services by clicking on the chest.")])).await;
                    let menu5: i32 = Functions::multi_3(player, n, &arr!([s("Can I see what you have to sell please?"), s("I must be going.")])).await;
                    if menu5 == 0 {
                        Functions::npcsay(player, n, &arr!([s("Absolutely Effendi!")])).await;
                        player.set_accessing_shop(&self.f().shop.get());
                        ActionSender::show_shop(player, &self.f().shop.get());
                    } else if menu5 == 1 {
                        Functions::npcsay(player, n, &arr!([s(" So long...")])).await;
                    }
                } else if menu2 == 2 {
                    Functions::npcsay(player, n, &arr!([s("Great, I have just the thing for the desert adventurer."), s("I sell desert clothes which will keep you cool in the heat of the desert."), s("I also sell waterskins so that you won't die in the desert."), s("A waterskin and a knife help you survive from the juice of a cactus."), s("Use the chest to store your items, we'll take them to the bank."), s("It's hot in the desert, you'll bake in all that armour."), s("To keep the pass open we ask for 5 gold pieces."), s("and we give you a Shantay Pass, just ask to see what I sell to buy one.")])).await;
                    let menu3: i32 = Functions::multi_3(player, n, &arr!([s("Can I see what you have to sell please?"), s("I must be going."), s("Why do I have to pay to go into the desert?")])).await;
                    if menu3 == 0 {
                        Functions::npcsay(player, n, &arr!([s("Absolutely Effendi!")])).await;
                        player.set_accessing_shop(&self.f().shop.get());
                        ActionSender::show_shop(player, &self.f().shop.get());
                    } else if menu3 == 1 {
                        Functions::npcsay(player, n, &arr!([s("So long...")])).await;
                    } else if menu3 == 2 {
                        if is_shantay {
                            Functions::mes(&arr!([s("Shantay opens his arms wide as if too embrace you.")]));
                            Functions::delay_1(3).await;
                            Functions::npcsay(player, n, &arr!([s("Effendi, you insult me!"), s("I am not interested in making a profit from you!")])).await;
                        } else {
                            Functions::mes(&arr!([s("The Assistant opens his arms wide as if too embrace you.")]));
                            Functions::delay_1(3).await;
                            Functions::npcsay(player, n, &arr!([s("Effendi, you insult me!"), s("We are not interested in making a profit from you!")])).await;
                        }
                        Functions::npcsay(player, n, &arr!([s("I merely seek to cover my expenses in keeping this pass open."), s("There is repair work to carry out and also the mens wages to consider."), s("For the paltry sum of 5 Gold pieces, I think we offer a great service.")])).await;
                        let menu4: i32 = Functions::multi_3(player, n, &arr!([s("Can I see what you have to sell please?"), s("I must be going.")])).await;
                        if menu4 == 0 {
                        } else if menu4 == 1 {
                            Functions::npcsay(player, n, &arr!([s(" Absolutely Effendi!")])).await;
                            player.set_accessing_shop(&self.f().shop.get());
                            ActionSender::show_shop(player, &self.f().shop.get());
                        }
                    }
                }
            } else if menu == 1 {
                Functions::npcsay(player, n, &arr!([s("Absolutely Effendi!")])).await;
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            } else if menu == 2 {
                Functions::npcsay(player, n, &arr!([s("So long...")])).await;
            }
        })
    }
    pub fn send_to_port_sarim<'a>(&'a self, player: &'a Player, n: &'a Npc, path: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if path == 0 {
                Functions::npcsay(player, n, &arr!([s("You are to be transported to a maximum security prison in Port Sarim."), s("I hope you've learnt an important lesson from this.")])).await;
            } else if path == 1 {
                Functions::npcsay(player, n, &arr!([s("Very well, I grow tired of you, you'll be taken to a new jail in Port Sarim.")])).await;
            }
            player.teleport_3(281, 665, false);
            player.get_cache().remove(&s("shantay_jail"));
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::ASSISTANT.id() || n.get_id() == NpcId::SHANTAY.id() || n.get_id() == NpcId::SHANTAY_PASS_GUARD_MOVING.id() || n.get_id() == NpcId::SHANTAY_PASS_GUARD_STANDING.id();
    }
    pub fn get_shops(&self, world: &World) -> Array<Shop> {
        return arr!([self.f().shop.get()]);
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn get_shop(&self) -> Shop {
        return self.f().shop.get();
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        if obj.get_id() == ShantayPassNpcs::BANK_CHEST().get() || obj.get_id() == ShantayPassNpcs::STONE_GATE().get() && player.get_y() < 735 {
            return true;
        }
        return false;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if !player.get_world().get_server().get_config().f().member_world.get() {
                player.message(&s("you must be on a members' world to do that"));
                return;
            }
            if obj.get_id() == ShantayPassNpcs::BANK_CHEST().get() {
                if obj.get_x() == 58 && obj.get_y() == 731 {
                    Functions::mes(&arr!([s("This chest is used by Shantay and his men.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("They can put things in and out of storage for you.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("You open the bank.")]));
                    Functions::delay_1(2).await;
                } else {
                }
                if Functions::validatebankpin(player, &null()).await {
                    player.set_accessing_bank(true);
                    ActionSender::show_bank(player);
                }
            }
            if obj.get_id() == ShantayPassNpcs::STONE_GATE().get() && player.get_y() < 735 {
                if command.equals(&s("go through")) {
                    let mut menu: i32 = 0;
                    if !player.get_carried_items().has_catalog_id_2(ItemId::A_FREE_SHANTAY_DISCLAIMER.id(), &Optional::of(&Some(false))) {
                        Functions::mes(&arr!([s("There is a large poster on the wall near the gateway. It reads..")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("@gre@The Desert is a VERY Dangerous place...do not enter if you are scared of dying.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("@gre@Beware of high temperatures, sand storms, robbers, and slavers...")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("@gre@No responsibility is taken by Shantay ")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("@gre@If anything bad should happen to you in any circumstances whatsoever.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("That seems pretty scary! Are you sure you want to go through?")]));
                        Functions::delay_1(3).await;
                        menu = Functions::multi(player, &arr!([s("Yeah, that poster doesn't scare me!"), s("No, I'm having serious second thoughts now.")])).await;
                    } else {
                        Functions::mes(&arr!([s("A poster on the wall says exactly the same as the disclaimer.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("Are you sure you want to go through?")]));
                        Functions::delay_1(3).await;
                        menu = Functions::multi(player, &arr!([s("Yeah, I'm not scared!"), s("No, I'm having serious second thoughts now.")])).await;
                    }
                    let shantay_guard: Npc = Functions::ifnearvisnpc(player, NpcId::SHANTAY_PASS_GUARD_STANDING.id(), 5);
                    if menu == 0 {
                        if !player.get_carried_items().has_catalog_id_2(ItemId::SHANTAY_DESERT_PASS.id(), &Optional::of(&Some(false))) {
                            Functions::mes(&arr!([s("A guard stops you on your way out of the gate...")]));
                            Functions::delay_1(3).await;
                            if !shantay_guard.is_null() {
                                Functions::npcsay(player, &shantay_guard, &arr!([s("You need a Shantay pass to get through this gate."), s("See Shantay, he will sell you one for a very reasonable price.")])).await;
                            } else {
                                player.message(&s("Shantay guard seem to be busy at the moment."));
                            }
                        } else {
                            if !shantay_guard.is_null() {
                                Functions::npcsay(player, &shantay_guard, &arr!([s("Can I see your Shantay Desert Pass please.")])).await;
                                player.message(&s("You hand over a Shantay Pass."));
                                player.get_carried_items().remove(&Item::new(ItemId::SHANTAY_DESERT_PASS.id()));
                                Functions::say_3(player, &shantay_guard, &arr!([s("Sure, here you go!")])).await;
                                if !player.get_carried_items().has_catalog_id_2(ItemId::A_FREE_SHANTAY_DISCLAIMER.id(), &Optional::of(&Some(false))) {
                                    Functions::npcsay(player, &shantay_guard, &arr!([s("Here, have a disclaimer..."), s("It means that Shantay isn't responsible if you die in the desert.")])).await;
                                    player.message(&s("The guard gives you a disclaimer."));
                                    Functions::give(player, ItemId::A_FREE_SHANTAY_DISCLAIMER.id(), 1);
                                }
                                player.message(&s("you go through the gate"));
                                player.teleport(62, 735);
                            } else {
                                player.message(&s("Shantay guard seem to be busy at the moment."));
                            }
                        }
                    } else if menu == 1 {
                        Functions::mes(&arr!([s("You decide that your visit to the desert can be postponed..")]));
                        Functions::delay_1(3).await;
                        player.message(&s("Perhaps indefinitely!"));
                    }
                } else if command.equals(&s("look")) {
                    Functions::mes(&arr!([s("You look at the huge Stone Gate.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("On the gate is a large poster, it reads.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("@gre@The Desert is a VERY Dangerous place...do not enter if you are scared of dying.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("@gre@Beware of high temperatures, sand storms, robbers, and slavers...")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("@gre@No responsibility is taken by Shantay ")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("@gre@If anything bad should happen to you in any circumstances whatsoever.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Despite this warning lots of people seem to pass through the gate.")]));
                    Functions::delay_1(3).await;
                }
            }
        })
    }
    pub fn block_take_obj(&self, player: &Player, i: &GroundItem) -> bool {
        return i.get_id() == ItemId::A_FREE_SHANTAY_DISCLAIMER.id();
    }
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, i: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            if i.get_id() == ItemId::A_FREE_SHANTAY_DISCLAIMER.id() {
                player.message(&s("This looks very important indeed, would you like to read it now?"));
                Functions::give(player, ItemId::A_FREE_SHANTAY_DISCLAIMER.id(), 1);
                i.remove();
                let menu: i32 = Functions::multi(player, &arr!([s("Yes, I'll read it now!"), s("No thanks, it'll keep!")])).await;
                if menu == 0 {
                    ActionSender::send_box(player, &s("@red@*** Shantay Disclaimer***% %@gre@The Desert is a VERY Dangerous place.% %@red@Do not enter if you're scared of dying.% %@gre@Beware of high temperatures, sand storms, and slavers% %@red@No responsibility is taken by Shantay% %@gre@If anything bad happens to you under any circumstances."), true);
                } else if menu == 1 {
                    player.message(&s("You decide not to read the disclaimer."));
                }
            }
        })
    }
}

class! {
    pub ShantayPassNpcsSingleEvent1(ShantayPassNpcsSingleEvent1Fields): SingleEvent, "com.openrsc.server.plugins.authentic.npcs.alkharid.ShantayPassNpcs$1" [] {
        outer: ShantayPassNpcs,
        c_player: Player,
        c_npc: Npc,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| ShantayPassNpcsSingleEvent1::of(this).action();
    }
}

impl ShantayPassNpcsSingleEvent1 {
    pub fn new(outer: &ShantayPassNpcs, c_player: &Player, c_npc: &Npc, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_npc.set(c_npc.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        Functions::npc_yell(&self.f().c_player.get(), &self.f().c_npc.get(), &arr!([s("Right, time for dinner!")]));
        self.get_world().get_server().get_game_event_handler().add(&ShantayPassNpcsSingleEvent2::new(self, &self.f().c_npc.get(), &self.get_world(), &null(), 640 * 5, &s("Shantay Pass Guard Remove")));
    }
}

class! {
    pub ShantayPassNpcsSingleEvent2(ShantayPassNpcsSingleEvent2Fields): SingleEvent, "com.openrsc.server.plugins.authentic.npcs.alkharid.ShantayPassNpcs$1$1" [] {
        outer: ShantayPassNpcsSingleEvent1,
        c_npc: Npc,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| ShantayPassNpcsSingleEvent2::of(this).action();
    }
}

impl ShantayPassNpcsSingleEvent2 {
    pub fn new(outer: &ShantayPassNpcsSingleEvent1, c_npc: &Npc, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_npc.set(c_npc.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        self.f().c_npc.get().remove();
    }
}
