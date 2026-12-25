// Translated from com.openrsc.server.plugins.authentic.minigames.mage_arena.Gundai by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Gundai(GundaiFields): Obj, "com.openrsc.server.plugins.authentic.minigames.mage_arena.Gundai" [TalkNpcTrigger, OpNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Gundai::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Gundai::of(this).block_talk_npc(player, n);
        OP_NPC_TRIGGER_ON_OP_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Str) -> Later<'b, ()> = |this, player, n, command| Gundai::of(this).on_op_npc(player, n, command);
        OP_NPC_TRIGGER_BLOCK_OP_NPC: fn(&Obj, &Player, &Npc, &Str) -> bool = |this, player, n, command| Gundai::of(this).block_op_npc(player, n, command);
    }
}

impl Gundai {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([s("hello, what are you doing out here?")])).await;
            Functions::npcsay(player, n, &arr!([s("why i'm a banker, the only one around these dangerous parts")])).await;
            let options: List<Str> = List::<Str>::new();
            let option_bank: Str = s("cool, I'd like to access my bank account please");
            options.add(&option_bank);
            let option_pin: Str = s("I'd like to inquire about bank pins");
            if player.get_bank_pin_option() {
                options.add(&option_pin);
            }
            let option_collect: Str = s("I'd like to collect my items from auction");
            let option_goodbye: Str = s("Well, now i know");
            options.add(&option_goodbye);
            let final_options: Array<Str> = Array::<Str>::new(options.size());
            let option: i32 = Functions::multi_3(player, n, &options.to_array_in(&final_options)).await;
            if option == -1 {
                return;
            }
            if options.get(option).equals_ignore_case(&option_bank) {
                if !n.get_location().is_in_bank(64) {
                    n.walk_to_respawn();
                    return;
                }
                if Functions::validatebankpin(player, n).await {
                    Functions::npcsay(player, n, &arr!([s("no problem")])).await;
                    player.set_accessing_bank(true);
                    ActionSender::show_bank(player);
                }
            } else if options.get(option).equals_ignore_case(&option_pin) {
                let mut menu: i32 = 0;
                if player.get_bank_pin_opt_in() {
                    menu = Functions::multi(player, &arr!([s("Set a bank pin"), s("Change bank pin"), s("Delete bank pin")])).await;
                } else {
                    menu = Functions::multi(player, &arr!([s("Set a bank pin"), s("Change bank pin"), s("Delete bank pin"), s("Can you please never mention bank pins to me again?")])).await;
                }
                if menu == 0 {
                    Functions::npcsay(player, n, &arr!([s("ok but i have to warn you that this is going to be pretty annoying.")])).await;
                    Functions::setbankpin(player, n).await;
                } else if menu == 1 {
                    Functions::changebankpin(player, n).await;
                } else if menu == 2 {
                    Functions::removebankpin(player, n).await;
                } else if menu == 3 && !player.get_bank_pin_opt_in() {
                    if Functions::bankpinoptout(player, n, false).await {
                        player.player_server_message(MessageType::QUEST, &s("You have successfully opted out of even THE MENTION of a bank pin."));
                    }
                }
            } else if options.get(option).equals_ignore_case(&option_collect) {
                if Functions::validatebankpin(player, n).await {
                    player.get_world().get_market().add_player_collect_items_task(player);
                }
            } else if options.get(option).equals_ignore_case(&option_goodbye) {
                Functions::npcsay(player, n, &arr!([s("knowledge is power my friend")])).await;
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::GUNDAI.id();
    }
    pub fn on_op_npc<'a>(&'a self, player: &'a Player, n: &'a Npc, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::GUNDAI.id() {
                let banker: Npc = player.get_world().get_npc_5(n.get_id(), player.get_x() - 2, player.get_x() + 2, player.get_y() - 2, player.get_y() + 2);
                if banker.is_null() {
                    return;
                }
                if command.equals_ignore_case(&s("Bank")) {
                    self.quick_feature(n, player, false).await;
                } else {
                }
            }
        })
    }
    pub fn block_op_npc(&self, player: &Player, n: &Npc, command: &Str) -> bool {
        if n.get_id() == NpcId::GUNDAI.id() && command.equals_ignore_case(&s("Bank")) {
            return true;
        }
        return false;
    }
    pub fn quick_feature<'a>(&'a self, npc: &'a Npc, player: &'a Player, auction: bool) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::validatebankpin(player, npc).await {
                player.set_accessing_bank(true);
                ActionSender::show_bank(player);
            }
        })
    }
}
