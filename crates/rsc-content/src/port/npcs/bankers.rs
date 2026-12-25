// Translated from com.openrsc.server.plugins.authentic.npcs.Bankers by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Bankers(BankersFields): Obj, "com.openrsc.server.plugins.authentic.npcs.Bankers" [TalkNpcTrigger, OpNpcTrigger, UseNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| Bankers::of(this).block_talk_npc(player, npc);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| Bankers::of(this).on_talk_npc(player, npc);
        OP_NPC_TRIGGER_ON_OP_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Str) -> Later<'b, ()> = |this, player, n, command| Bankers::of(this).on_op_npc(player, n, command);
        OP_NPC_TRIGGER_BLOCK_OP_NPC: fn(&Obj, &Player, &Npc, &Str) -> bool = |this, player, n, command| Bankers::of(this).block_op_npc(player, n, command);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| Bankers::of(this).block_use_npc(player, npc, item);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, npc, item| Bankers::of(this).on_use_npc(player, npc, item);
    }
}

impl Bankers {
    #[allow(non_snake_case)]
    pub fn BANKERS() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([NpcId::BANKER.id(), NpcId::FAIRY_BANKER.id(), NpcId::BANKER_ALKHARID.id(), NpcId::GNOME_BANKER.id(), NpcId::JUNGLE_BANKER.id()]))
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, npc: &Npc) -> bool {
        if Functions::in_array(npc.get_id(), &Bankers::BANKERS().get()) {
            return true;
        }
        return false;
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::GNOME_BANKER.id() {
                Functions::say_3(player, npc, &arr!([s("hello")])).await;
                Functions::npcsay(player, npc, &arr!([player.get_text(&s("BankersGnomeBankerGoodDay"))])).await;
            } else {
                Functions::npcsay(player, npc, &arr!([cat!("Good day", if npc.get_id() == NpcId::JUNGLE_BANKER.id() { s(" Bwana") } else { s("") }, ", how may I help you?")])).await;
            }
            let mut menu: i32 = 0;
            if player.get_bank_pin_option() {
                menu = Functions::multi_3(player, npc, &arr!([s("I'd like to access my bank account please"), s("What is this place?"), s("I'd like to inquire about bank pins")])).await;
            } else {
                menu = Functions::multi_3(player, npc, &arr!([s("I'd like to access my bank account please"), s("What is this place?")])).await;
            }
            if menu == 0 {
                if !npc.get_location().is_in_bank(64) {
                    npc.walk_to_respawn();
                    return;
                }
                if Functions::validatebankpin(player, npc).await {
                    if npc.get_id() == NpcId::GNOME_BANKER.id() {
                        Functions::npcsay(player, npc, &arr!([player.get_text(&s("BankersGnomeBankerAbsolutely"))])).await;
                    } else {
                        Functions::npcsay(player, npc, &arr!([player.get_text(&s("BankersRegularCertainly"))])).await;
                    }
                    if player.get_client_limitations().f().supports_item_bank.get() {
                        player.set_accessing_bank(true);
                        ActionSender::show_bank(player);
                    } else {
                        self.show_coin_bank(player, npc).await;
                    }
                }
            } else if menu == 1 {
                if npc.get_id() == NpcId::GNOME_BANKER.id() {
                    Functions::npcsay(player, npc, &arr!([s("well it's the tree gnome bank off course"), s("a lot of custom passes through here"), s("so a bank is essential in encouraging visitors")])).await;
                } else {
                    let is_bank_of_varrock: bool = false;
                    if is_bank_of_varrock {
                        Functions::npcsay(player, npc, &arr!([s("This is the bank of Varrock")])).await;
                    } else {
                        Functions::npcsay(player, npc, &arr!([s("This is a branch of the bank of Runescape"), s("We have branches in many towns")])).await;
                    }
                    let options: List<Str> = List::<Str>::new();
                    options.add(&s("And what do you do?"));
                    if !is_bank_of_varrock {
                        options.add(&s("Didn't you used to be called the bank of Varrock"));
                    }
                    let final_options: Array<Str> = Array::<Str>::new(options.size());
                    let branch_menu: i32 = Functions::multi_4(player, npc, false, &options.to_array_in(&final_options)).await;
                    if branch_menu == 0 {
                        Functions::say_3(player, npc, &arr!([s("And what do you do?")])).await;
                        if player.get_client_limitations().f().supports_item_bank.get() {
                            Functions::npcsay(player, npc, &arr!([s("We will look after your items and money for you"), s("So leave your valuables with us if you want to keep them safe")])).await;
                        } else {
                            Functions::npcsay(player, npc, &arr!([s("We will look after your money for you"), s("So leave your valuable with us if you want to keep it safe")])).await;
                        }
                    } else if branch_menu == 1 && !is_bank_of_varrock {
                        Functions::say_3(player, npc, &arr!([s("Didn't you used to be called the bank of Varrock?")])).await;
                        Functions::npcsay(player, npc, &arr!([s("Yes we did, but people kept on coming into our branches outside of varrock"), s("And telling us our signs were wrong"), s("As if we didn't know what town we were in or something!")])).await;
                    }
                }
            } else if menu == 2 && player.get_bank_pin_option() {
                let mut bank_pin_menu: i32 = 0;
                if player.get_bank_pin_opt_in() {
                    bank_pin_menu = Functions::multi(player, &arr!([s("Set a bank pin"), s("Change bank pin"), s("Delete bank pin")])).await;
                } else {
                    bank_pin_menu = Functions::multi(player, &arr!([s("Set a bank pin"), s("Change bank pin"), s("Delete bank pin"), s("Can you please never mention bank pins to me again?")])).await;
                }
                if bank_pin_menu == 0 {
                    Functions::npcsay(player, npc, &arr!([s("ok but i have to warn you that this is going to be pretty annoying.")])).await;
                    Functions::setbankpin(player, npc).await;
                } else if bank_pin_menu == 1 {
                    Functions::changebankpin(player, npc).await;
                } else if bank_pin_menu == 2 {
                    Functions::removebankpin(player, npc).await;
                } else if bank_pin_menu == 3 && !player.get_bank_pin_opt_in() {
                    if Functions::bankpinoptout(player, npc, true).await {
                        player.player_server_message(MessageType::QUEST, &s("You have successfully opted out of even THE MENTION of a bank pin."));
                    }
                }
            } else {
            }
        })
    }
    pub fn on_op_npc<'a>(&'a self, player: &'a Player, n: &'a Npc, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::in_array(n.get_id(), &Bankers::BANKERS().get()) {
                let banker: Npc = player.get_world().get_npc_5(n.get_id(), player.get_x() - 2, player.get_x() + 2, player.get_y() - 2, player.get_y() + 2);
                if banker.is_null() {
                    return;
                }
            }
        })
    }
    pub fn block_op_npc(&self, player: &Player, n: &Npc, command: &Str) -> bool {
        if Functions::in_array(n.get_id(), &Bankers::BANKERS().get()) && command.equals_ignore_case(&s("Bank")) {
            return true;
        }
        if Functions::in_array(n.get_id(), &Bankers::BANKERS().get()) && command.equals_ignore_case(&s("Collect")) {
            return true;
        }
        return false;
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return Functions::in_array(npc.get_id(), &Bankers::BANKERS().get()) && item.get_noted() || Functions::in_array(npc.get_id(), &Bankers::BANKERS().get()) && item.get_def(&player.get_world()).get_name().to_lower_case().contains(&s("key"));
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_noted() {
                Functions::npcsay(player, npc, &arr!([s("Is that a Shantay pass?")])).await;
                Functions::npcsay(player, npc, &arr!([s("What do you want me to do with this?")])).await;
                Functions::say_3(player, npc, &arr!([s("Yeah it is, but look at the back.")])).await;
                Functions::delay_1(1).await;
                player.player_server_message(MessageType::QUEST, &s("The Banker flips the paper over to examine the other side."));
                Functions::delay_1(4).await;
                Functions::npcsay(player, npc, &arr!([Str::format(&s("Ohhh, it's %d noted %s"), &arr!([item.get_amount().obj(), item.get_def(&player.get_world()).get_name().obj()]))])).await;
                Functions::npcsay(player, npc, &arr!([s("I can take these from you.")])).await;
                Functions::say_3(player, npc, &arr!([s("Thankyou")])).await;
                if player.get_bank().can_hold(item) {
                    if player.get_carried_items().remove(item) > -1 {
                        if player.get_bank().add_2(item, false) {
                            player.player_server_message(MessageType::QUEST, &cat!("The ", item.get_amount(), " ", item.get_def(&player.get_world()).get_name(), Str::format(&s(" %s added to your bank"), &arr!([if item.get_amount() == 1 { s("is").obj() } else { s("are").obj() }]))));
                        } else {
                            Functions::npcsay(player, npc, &arr!([s("...")])).await;
                            Functions::npcsay(player, npc, &arr!([s("actually nevermind. idk what happened but i can't do it right now.")])).await;
                            Functions::say_3(player, npc, &arr!([s("ok i understand. can I have my stuff back?")])).await;
                            Functions::npcsay(player, npc, &arr!([s("of course")])).await;
                            player.get_carried_items().get_inventory().add(item);
                        }
                    }
                } else {
                    Functions::npcsay(player, npc, &arr!([s("actually nevermind. Sorry, but you just don't have room for this right now.")])).await;
                    Functions::delay_1(1).await;
                    player.player_server_message(MessageType::QUEST, &s("Your bank seems to be too full to deposit these notes at this time."));
                }
            } else if item.get_def(&player.get_world()).get_name().to_lower_case().contains(&s("key")) && player.get_bank_pin_opt_out() {
                if !npc.get_def().get_name().to_lower_case().contains(&s("gundai")) {
                    player.player_server_message(MessageType::QUEST, &s("There is a twinkle in the banker's eye"));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, npc, &arr!([s("Ah, you want to re-enable bank pins!")])).await;
                    Functions::npcsay(player, npc, &arr!([s("I knew you had good common sense!")])).await;
                    Functions::npcsay(player, npc, &arr!([s("We're very glad at the Bank of Runescape to offer this enhanced security feature to you.")])).await;
                }
                player.get_cache().remove(&s("bankpin_optout"));
                if !player.get_bank_pin_opt_out() {
                    player.player_server_message(MessageType::QUEST, &s("You can now talk to the banker about bank pins again!"));
                } else {
                    player.player_server_message(MessageType::QUEST, &s("Something went wrong opting-in to bankpins."));
                    player.player_server_message(MessageType::QUEST, &s("Please try opting-in again."));
                }
            } else {
            }
        })
    }
    pub fn quick_feature<'a>(&'a self, npc: &'a Npc, player: &'a Player, auction: bool) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::validatebankpin(player, npc).await {
                if auction {
                    player.get_world().get_market().add_player_collect_items_task(player);
                } else {
                    player.set_accessing_bank(true);
                    ActionSender::show_bank(player);
                }
            }
        })
    }
    pub fn show_coin_bank<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let transaction_type: i32 = self.transaction_menu(player, npc).await;
            let mut can_do_transaction: bool = true;
            if transaction_type == 0 {
                let max_bank: i32 = player.get_bank().count_id(ItemId::COINS.id());
                if max_bank > 0 {
                    player.message(&s("How much would you like to withdraw?"));
                } else {
                    can_do_transaction = false;
                    player.message(&s("There are no coins in your bank"));
                    Functions::delay_1(2).await;
                }
            } else if transaction_type == 1 {
                let max_held: i32 = player.get_carried_items().get_inventory().count_id(ItemId::COINS.id());
                if max_held > 0 {
                    player.message(&s("How much would you like to deposit?"));
                } else {
                    can_do_transaction = false;
                    player.message(&s("You do not have coins in your inventory"));
                    Functions::delay_1(2).await;
                }
            }
            let mut amount_choice: i32 = 0;
            let mut requested_amount: i32 = 0;
            if transaction_type != 2 && can_do_transaction {
                amount_choice = self.amount_menu(player, npc, transaction_type).await;
                if amount_choice < 0 {
                    return;
                }
                let possible_amounts: Array<i32> = arr!([1, 10, 50, 250, 2500]);
                requested_amount = possible_amounts.at(amount_choice);
            }
            match transaction_type {
                0 => {
                    self.withdraw(player, npc, requested_amount).await;
                }
                1 => {
                    self.deposit(player, npc, requested_amount).await;
                }
                2 => {
                    self.balance(player, npc).await;
                }
                _ => {}
            }
        })
    }
    pub fn transaction_menu<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, i32> {
        Box::pin(async move {
            let options: List<Str> = List::<Str>::new();
            Collections::add_all(&options, &arr!([s("I'd like to withdraw some gold"), s("I'd like to deposit some gold"), s("I'd like to see my banks balance")]));
            let final_options: Array<Str> = Array::<Str>::new(options.size());
            return Functions::multi(player, &options.to_array_in(&final_options)).await;
        })
    }
    pub fn amount_menu<'a>(&'a self, player: &'a Player, npc: &'a Npc, transaction_type: i32) -> Later<'a, i32> {
        Box::pin(async move {
            if transaction_type == -1 {
                return -1;
            }
            let options: List<Str> = List::<Str>::new();
            Collections::add_all(&options, &arr!([s("1 gp")]));
            match transaction_type {
                0 => {
                    let max_bank: i32 = player.get_bank().count_id(ItemId::COINS.id());
                    if max_bank >= 10 {
                        Collections::add_all(&options, &arr!([s("10 gp")]));
                    }
                    if max_bank >= 50 {
                        Collections::add_all(&options, &arr!([s("50 gp")]));
                    }
                    if max_bank >= 250 {
                        Collections::add_all(&options, &arr!([s("250 gp")]));
                    }
                    if max_bank >= 2500 {
                        Collections::add_all(&options, &arr!([s("2500 gp")]));
                    }
                }
                1 => {
                    let max_held: i32 = player.get_carried_items().get_inventory().count_id(ItemId::COINS.id());
                    if max_held >= 10 {
                        Collections::add_all(&options, &arr!([s("10 gp")]));
                    }
                    if max_held >= 50 {
                        Collections::add_all(&options, &arr!([s("50 gp")]));
                    }
                    if max_held >= 250 {
                        Collections::add_all(&options, &arr!([s("250 gp")]));
                    }
                    if max_held >= 2500 {
                        Collections::add_all(&options, &arr!([s("2500 gp")]));
                    }
                }
                _ => {}
            }
            let final_options: Array<Str> = Array::<Str>::new(options.size());
            let selection: i32 = Functions::multi(player, &options.to_array_in(&final_options)).await;
            return if selection >= 0 && selection < final_options.len() { selection } else { -1 };
        })
    }
    pub fn withdraw<'a>(&'a self, player: &'a Player, npc: &'a Npc, amount: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if amount > 0 {
                if player.get_bank().count_id(ItemId::COINS.id()) >= amount {
                    player.get_bank().remove_3(ItemId::COINS.id(), amount, false);
                    Functions::give(player, ItemId::COINS.id(), amount);
                } else {
                    player.message(&s("Sorry you don't have enough balance to complete the transaction"));
                }
            }
            self.ask_another_transaction(player, npc).await;
        })
    }
    pub fn deposit<'a>(&'a self, player: &'a Player, npc: &'a Npc, amount: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if amount > 0 {
                if Functions::ifheld_3(player, ItemId::COINS.id(), amount) {
                    if player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), amount)) != -1 {
                        player.get_bank().add(&Item::new_int_int(ItemId::COINS.id(), amount));
                    }
                } else {
                    player.message(&s("Sorry you don't have enough gold to complete the transaction"));
                }
            }
            self.ask_another_transaction(player, npc).await;
        })
    }
    pub fn balance<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&cat!("Your current balance is: ", player.get_bank().count_id(ItemId::COINS.id()), " gp"));
            self.ask_another_transaction(player, npc).await;
        })
    }
    pub fn ask_another_transaction<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("Do you want to perform another transaction?"));
            let response: i32 = Functions::multi(player, &arr!([s("Yes"), s("No")])).await;
            if response == 0 {
                self.show_coin_bank(player, npc).await;
            }
        })
    }
}
