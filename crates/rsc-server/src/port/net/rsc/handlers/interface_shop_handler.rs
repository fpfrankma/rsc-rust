// Translated from com.openrsc.server.net.rsc.handlers.InterfaceShopHandler by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub InterfaceShopHandler(InterfaceShopHandlerFields): Obj, "com.openrsc.server.net.rsc.handlers.InterfaceShopHandler" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| InterfaceShopHandler::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl InterfaceShopHandler {
    pub fn process_abstractstruct_player(&self, payload: &IncomingShopStruct, player: &Player) {
        if player.in_combat() {
            return;
        }
        if player.is_busy() {
            player.reset_shop();
            return;
        }
        let packet_id: OpcodeIn = payload.get_opcode().cast::<OpcodeIn>();
        let shop: Shop = player.get_shop();
        if shop.is_null() {
            player.set_suspicious_player(true, &s("shop is null"));
            player.reset_shop();
            return;
        }
        let close_shop: OpcodeIn = OpcodeIn::SHOP_CLOSE;
        let buy_item: OpcodeIn = OpcodeIn::SHOP_BUY;
        let sell_item: OpcodeIn = OpcodeIn::SHOP_SELL;
        if packet_id == close_shop {
            player.reset_shop();
            return;
        }
        let catalog_id: i32 = payload.f().catalog_id.get();
        let shop_amount: i32 = payload.f().stock_amount.get();
        let mut amount: i32 = payload.f().amount.get();
        if amount <= 0 {
            return;
        }
        if amount > 1 {
            amount = 1;
        }
        let def: ItemDefinition = player.get_world().get_server().get_entity_handler().get_item_def(catalog_id);
        if def.is_null() {
            return;
        }
        if def.is_members_only() && !player.get_config().f().member_world.get() {
            player.send_member_error_message();
            return;
        }
        if player.get_world().get_player_long(DataConversions::username_to_hash(&player.get_username())).is_null() {
            return;
        }
        if packet_id == buy_item {
            self.buy_shop_item(player, &shop, &def, catalog_id, amount);
        } else if packet_id == sell_item {
            self.sell_shop_item(player, &shop, &def, catalog_id, amount);
        }
    }
    pub fn buy_shop_item(&self, player: &Player, shop: &Shop, def: &ItemDefinition, catalog_id: i32, amount: i32) {
        let mut amount = amount;
        let original_amount: i32 = amount;
        let shop_stock: i32 = shop.get_item_count(catalog_id);
        amount = i32::min(amount, shop_stock);
        if amount <= 0 {
            return;
        }
        let mut total_bought: i32 = 0;
        let mut total_money_spent: i32 = 0;
        let mut expected_money_spent: i32 = 0;
        let temp_item: Item = Item::new(catalog_id);
        let mut receipt_message: Str = null();
        let mut buy_price: i32 = 0;
        if temp_item.get_def(&player.get_world()).is_stackable() || temp_item.get_noted() {
            total_money_spent = 0;
            total_bought = 0;
            expected_money_spent = 0;
            {
                let mut i: i32 = 0;
                while i < amount {
                    if self.check_purchase_validity(player, shop, def, catalog_id, i, total_money_spent, i) {
                        break;
                    }
                    let result2: Result<Flow<()>, Throwable> = attempt(|| {
                        buy_price = shop.get_item_buy_price(player, catalog_id, def.get_default_price(), i);
                        expected_money_spent += buy_price;
                        total_money_spent += buy_price;
                        Flow::Next
                    });
                    match result2 {
                        Ok(Flow::Next) => {}
                        Ok(_) => unreachable!(),
                        Err(thrown) => {
                            if thrown.is_a("PriceMismatchException") {
                                let pme = thrown;
                                expected_money_spent += pme.get_desired_price();
                                total_money_spent += pme.get_effective_price();
                            } else { throw(thrown) }
                        }
                    }
                    total_bought += 1;
                    i += 1;
                }
            }
            if total_bought > 0 {
                shop.remove_shop_item(&Item::new_int_int(catalog_id, total_bought));
                player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), total_money_spent));
                player.get_carried_items().get_inventory().add(&Item::new_int_int(catalog_id, total_bought));
                if expected_money_spent != total_money_spent {
                    let is_retro_price: bool = false;
                    receipt_message = cat!("Due to ", if is_retro_price { s("retro") } else { s("modern") }, " prices you spent ", total_money_spent, " coins");
                } else {
                    receipt_message = cat!("You spent ", total_money_spent, " coins");
                }
                if player.get_show_receipts() {
                    player.player_server_message(MessageType::QUEST, &receipt_message);
                }
            }
        } else {
            amount = i32::min(amount, player.get_carried_items().get_inventory().get_free_slots());
            if amount <= 0 {
                if original_amount > amount {
                    player.message(&s("You can't hold the objects you are trying to buy!"));
                }
                return;
            }
            {
                let mut i: i32 = 0;
                while i < amount {
                    if self.check_purchase_validity(player, shop, def, catalog_id, total_bought, total_money_spent, 1) {
                        break;
                    }
                    let result4: Result<Flow<()>, Throwable> = attempt(|| {
                        buy_price = shop.get_item_buy_price(player, catalog_id, def.get_default_price(), total_bought);
                        expected_money_spent += buy_price;
                        total_money_spent += buy_price;
                        Flow::Next
                    });
                    match result4 {
                        Ok(Flow::Next) => {}
                        Ok(_) => unreachable!(),
                        Err(thrown) => {
                            if thrown.is_a("PriceMismatchException") {
                                let pme = thrown;
                                expected_money_spent += pme.get_desired_price();
                                total_money_spent += pme.get_effective_price();
                            } else { throw(thrown) }
                        }
                    }
                    total_bought += 1;
                    player.get_carried_items().get_inventory().add(&Item::new_int_int(catalog_id, 1));
                    i += 1;
                }
            }
            if total_bought > 0 {
                shop.remove_shop_item(&Item::new_int_int(catalog_id, total_bought));
            }
            if total_money_spent > 0 {
                player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), total_money_spent));
                if expected_money_spent != total_money_spent {
                    let is_retro_price: bool = false;
                    receipt_message = cat!("Due to ", if is_retro_price { s("retro") } else { s("modern") }, " prices you spent ", total_money_spent, " coins");
                } else {
                    receipt_message = cat!("You spent ", total_money_spent, " coins");
                }
                if player.get_show_receipts() {
                    player.player_server_message(MessageType::QUEST, &receipt_message);
                }
            }
        }
        if total_bought <= 0 && total_money_spent <= 0 {
            return;
        }
        if original_amount > total_bought && total_bought < shop_stock {
            player.message(&s("You can't hold the objects you are trying to buy!"));
        }
        player.play_sound(&s("coins"));
    }
    pub fn check_purchase_validity(&self, player: &Player, shop: &Shop, def: &ItemDefinition, catalog_id: i32, total_bought: i32, total_money_spent: i32, buying_now: i32) -> bool {
        if shop.get_item_count(catalog_id) - total_bought < 0 {
            player.message(&s("The shop has ran out of stock"));
            return true;
        }
        let is_world_retro_price: bool = false;
        let is_player_retro_price: bool = true;
        let price: i32 = shop.calc_item_buy_price(catalog_id, def.get_default_price(), total_bought, is_world_retro_price);
        if player.get_carried_items().get_inventory().count_id(ItemId::COINS.id()) - total_money_spent < price {
            player.message(&s("You don't have enough coins"));
            if is_player_retro_price != is_world_retro_price {
                player.message(&cat!("The actual cost is ", price, " coins"));
            }
            return true;
        }
        if !player.get_carried_items().get_inventory().can_hold_2(catalog_id, buying_now) {
            player.message(&s("You can't hold the objects you are trying to buy!"));
            return true;
        }
        return false;
    }
    pub fn sell_shop_item(&self, player: &Player, shop: &Shop, def: &ItemDefinition, catalog_id: i32, amount: i32) {
        let mut amount = amount;
        let is_open_pk: bool = false;
        if def.is_untradable() || !shop.should_stock(catalog_id) || is_open_pk {
            player.message(&s("This object can't be sold in shops"));
            return;
        }
        if !shop.can_hold_item(&Item::new(catalog_id)) {
            player.message(&s("The shop is currently full!"));
            return;
        }
        let original_amount: i32 = amount;
        let mut total_money: i32 = 0;
        let mut total_sold: i32 = 0;
        amount = i32::min(i32::min(original_amount, player.get_carried_items().get_inventory().count_id_2(catalog_id, &Optional::<Option<bool>>::empty())), (32767 as i32) - (-32768 as i32) - shop.current_stock(&Item::new(catalog_id)));
        if amount <= 0 {
            player.message(&s("You don't have that many items"));
            return;
        }
        let temp_item: Item = Item::new(catalog_id);
        let mut receipt_message: Str = null();
        let mut sell_price: i32 = 0;
        let mut sell_amount: i32 = 0;
        let mut expected_sell: i32 = 0;
        temp_item.get_item_status().set_noted(player.get_carried_items().get_inventory().count_id_2(catalog_id, &Optional::of(&Some(true))) > 0);
        if temp_item.get_def(&player.get_world()).is_stackable() || temp_item.get_noted() {
            let to_sell: Item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(catalog_id, &Optional::of(&Some(temp_item.get_noted()))));
            if to_sell.is_null() {
                player.message(&s("You don't have that many items"));
                return;
            }
            amount = i32::min(amount, to_sell.get_amount());
            {
                let mut i: i32 = 1;
                while i <= amount {
                    let result2: Result<Flow<()>, Throwable> = attempt(|| {
                        sell_price = shop.get_item_sell_price(player, catalog_id, def.get_default_price(), i);
                        expected_sell += sell_price;
                        sell_amount += sell_price;
                        Flow::Next
                    });
                    match result2 {
                        Ok(Flow::Next) => {}
                        Ok(_) => unreachable!(),
                        Err(thrown) => {
                            if thrown.is_a("PriceMismatchException") {
                                let pme = thrown;
                                expected_sell += pme.get_desired_price();
                                sell_amount += pme.get_effective_price();
                            } else { throw(thrown) }
                        }
                    }
                    i += 1;
                }
            }
            total_money += sell_amount;
            total_sold += amount;
            shop.add_shop_item(&Item::new_int_int(catalog_id, amount));
            player.get_carried_items().remove(&Item::new_4(to_sell.get_catalog_id(), amount, to_sell.get_noted(), to_sell.get_item_id()));
            if sell_amount > 0 {
                player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::COINS.id(), sell_amount));
            }
            if total_money > 0 {
                if expected_sell != total_money {
                    let is_retro_price: bool = false;
                    receipt_message = cat!("Due to ", if is_retro_price { s("retro") } else { s("modern") }, " prices you got ", total_money, " coins");
                } else {
                    receipt_message = cat!("You got ", total_money, " coins");
                }
                if player.get_show_receipts() {
                    player.player_server_message(MessageType::QUEST, &receipt_message);
                }
            }
        } else {
            {
                let mut i: i32 = 0;
                while i < amount {
                    let to_sell: Item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(catalog_id, &Optional::of(&Some(false))));
                    if to_sell.is_null() {
                        player.message(&s("You don't have that many items"));
                        return;
                    }
                    player.get_carried_items().remove(&Item::new_4(to_sell.get_catalog_id(), 1, to_sell.get_noted(), to_sell.get_item_id()));
                    let result4: Result<Flow<()>, Throwable> = attempt(|| {
                        sell_price = shop.get_item_sell_price(player, catalog_id, def.get_default_price(), 1);
                        expected_sell += sell_price;
                        sell_amount = sell_price;
                        Flow::Next
                    });
                    match result4 {
                        Ok(Flow::Next) => {}
                        Ok(_) => unreachable!(),
                        Err(thrown) => {
                            if thrown.is_a("PriceMismatchException") {
                                let pme = thrown;
                                expected_sell += pme.get_desired_price();
                                sell_amount = pme.get_effective_price();
                            } else { throw(thrown) }
                        }
                    }
                    total_money += sell_amount;
                    total_sold += 1;
                    if sell_amount > 0 {
                        player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::COINS.id(), sell_amount));
                    }
                    shop.add_shop_item(&Item::new_int_int(catalog_id, 1));
                    i += 1;
                }
            }
            if total_money > 0 {
                if expected_sell != total_money {
                    let is_retro_price: bool = false;
                    receipt_message = cat!("Due to ", if is_retro_price { s("retro") } else { s("modern") }, " prices you got ", total_money, " coins");
                } else {
                    receipt_message = cat!("You got ", total_money, " coins");
                }
                if player.get_show_receipts() {
                    player.player_server_message(MessageType::QUEST, &receipt_message);
                }
            }
        }
        if original_amount > total_sold {
            player.message(&s("You don't have that many items"));
        }
        player.play_sound(&s("coins"));
    }
}
