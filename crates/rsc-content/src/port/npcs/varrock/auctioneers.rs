// Translated from com.openrsc.server.plugins.authentic.npcs.varrock.Auctioneers by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Auctioneers(AuctioneersFields): Obj, "com.openrsc.server.plugins.authentic.npcs.varrock.Auctioneers" [TalkNpcTrigger, OpNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| Auctioneers::of(this).block_talk_npc(player, npc);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| Auctioneers::of(this).on_talk_npc(player, npc);
        OP_NPC_TRIGGER_BLOCK_OP_NPC: fn(&Obj, &Player, &Npc, &Str) -> bool = |this, player, n, command| Auctioneers::of(this).block_op_npc(player, n, command);
        OP_NPC_TRIGGER_ON_OP_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Str) -> Later<'b, ()> = |this, player, n, command| Auctioneers::of(this).on_op_npc(player, n, command);
    }
}

impl Auctioneers {
    #[allow(non_snake_case)]
    pub fn AUCTIONEER() -> &'static Field<i32> {
        static_field!(i32 = NpcId::AUCTIONEER.id())
    }
    #[allow(non_snake_case)]
    pub fn AUCTION_CLERK() -> &'static Field<i32> {
        static_field!(i32 = NpcId::AUCTION_CLERK.id())
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, npc: &Npc) -> bool {
        if npc.get_id() == Auctioneers::AUCTIONEER().get() {
            return true;
        }
        if npc.get_id() == Auctioneers::AUCTION_CLERK().get() {
            return true;
        }
        return false;
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, npc, &arr!([s("Hello")])).await;
            let mut menu: i32 = 0;
            if npc.get_id() == Auctioneers::AUCTION_CLERK().get() {
                menu = Functions::multi_3(player, npc, &arr!([s("I'd like to browse the auction house"), s("Can you teleport me to Varrock Centre")])).await;
            } else {
                menu = Functions::multi_3(player, npc, &arr!([s("I'd like to browse the auction house")])).await;
            }
            if menu == 0 {
                if player.get_total_level() < 100 {
                    Functions::npcsay(player, npc, &arr!([s("Sorry, you don't seem trustworthy enough yet.")])).await;
                    Functions::delay().await;
                    Functions::mes(&arr!([s("You must have over 100 total skill to use the auction house.")]));
                    return;
                }
                if Functions::validatebankpin(player, npc).await {
                    Functions::npcsay(player, npc, &arr!([cat!("Certainly ", if player.is_male() { s("Sir") } else { s("Miss") })])).await;
                    player.set_attribute(&s("auctionhouse"), &Object::from(true));
                    ActionSender::send_open_auction_house(player);
                }
            } else if menu == 1 {
                Functions::npcsay(player, npc, &arr!([cat!("Yes of course ", if player.is_male() { s("Sir") } else { s("Miss") }), s("the costs is 1,000 coins")])).await;
                let t_menu: i32 = Functions::multi_3(player, npc, &arr!([s("Teleport me"), s("I'll stay here")])).await;
                if t_menu == 0 {
                    if Functions::ifheld_3(player, ItemId::COINS.id(), 1000) {
                        player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 1000));
                        player.teleport(133, 508);
                    } else {
                        player.message(&s("You don't seem to have enough coins"));
                    }
                }
            }
        })
    }
    pub fn block_op_npc(&self, player: &Player, n: &Npc, command: &Str) -> bool {
        if n.get_id() == Auctioneers::AUCTIONEER().get() && command.equals_ignore_case(&s("Auction")) {
            return true;
        }
        if n.get_id() == Auctioneers::AUCTION_CLERK().get() && (command.equals_ignore_case(&s("Teleport")) || command.equals_ignore_case(&s("Auction"))) {
            return true;
        }
        return false;
    }
    pub fn on_op_npc<'a>(&'a self, player: &'a Player, n: &'a Npc, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_total_level() < 100 {
                player.message(&s("You must have over 100 total skill to use the auction house."));
                return;
            }
            if n.get_id() == Auctioneers::AUCTIONEER().get() {
                let auctioneer: Npc = player.get_world().get_npc_5(Auctioneers::AUCTIONEER().get(), player.get_x() - 2, player.get_x() + 2, player.get_y() - 2, player.get_y() + 2);
                if auctioneer.is_null() {
                    return;
                }
                if command.equals_ignore_case(&s("Auction")) {
                    if Functions::validatebankpin(player, n).await {
                        player.message(&cat!("Welcome to the auction house ", if player.is_male() { s("Sir") } else { s("Miss") }, "!"));
                        player.set_attribute(&s("auctionhouse"), &Object::from(true));
                        ActionSender::send_open_auction_house(player);
                    }
                }
            } else if n.get_id() == Auctioneers::AUCTION_CLERK().get() {
                let auction_clerk: Npc = player.get_world().get_npc_5(Auctioneers::AUCTION_CLERK().get(), player.get_x() - 2, player.get_x() + 2, player.get_y() - 2, player.get_y() + 2);
                if auction_clerk.is_null() {
                    return;
                }
                if command.equals_ignore_case(&s("Auction")) {
                    if Functions::validatebankpin(player, n).await {
                        player.message(&cat!("Welcome to the auction house ", if player.is_male() { s("Sir") } else { s("Miss") }, "!"));
                        player.set_attribute(&s("auctionhouse"), &Object::from(true));
                        ActionSender::send_open_auction_house(player);
                    }
                } else if command.equals_ignore_case(&s("Teleport")) {
                    let interaction: NpcInteraction = NpcInteraction::NPC_TALK_TO;
                    NpcInteraction::set_interactions(n, player, interaction);
                    Functions::mes_2(n, &arr!([s("Would you like to be teleport to Varrock centre for 1000 gold?")]));
                    Functions::delay_1(2).await;
                    let yes_or_no: i32 = Functions::multi(player, &arr!([s("Yes please!"), s("No thanks.")])).await;
                    if yes_or_no == 0 {
                        if Functions::ifheld_3(player, ItemId::COINS.id(), 1000) {
                            player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 1000));
                            player.teleport(133, 508);
                            player.message(&s("You have been teleported to the Varrock Centre"));
                        } else {
                            player.message(&s("You don't seem to have enough coins"));
                        }
                    } else if yes_or_no == 1 {
                        player.message(&s("You decide to stay where you are located."));
                    }
                }
            }
        })
    }
}
