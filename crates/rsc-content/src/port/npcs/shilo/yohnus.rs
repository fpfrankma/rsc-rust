// Translated from com.openrsc.server.plugins.authentic.npcs.shilo.Yohnus by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Yohnus(YohnusFields): Obj, "com.openrsc.server.plugins.authentic.npcs.shilo.Yohnus" [TalkNpcTrigger, OpBoundTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Yohnus::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Yohnus::of(this).block_talk_npc(player, n);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| Yohnus::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| Yohnus::of(this).on_op_bound(player, obj, click);
    }
}

impl Yohnus {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::YOHNUS.id() {
                Functions::say_3(player, n, &arr!([s("Hello")])).await;
                Functions::npcsay(player, n, &arr!([s("Hello Bwana, can I help you in anyway?")])).await;
                self.yohnus_chat(player, n).await;
            }
        })
    }
    pub fn fast_yohnus(&self, player: &Player) -> bool {
        if player.get_iron_man() == IronmanMode::Ultimate.id() {
            if Functions::ifheld_3(player, ItemId::COINS.id(), 20) {
                player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 20));
                return true;
            }
        }
        if player.get_bank().count_id(ItemId::COINS.id()) >= 20 {
            player.get_bank().remove_3(ItemId::COINS.id(), 20, false);
            return true;
        }
        return false;
    }
    pub fn yohnus_chat<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let fast_pay_config: bool = false;
            let is_ultimate: bool = player.get_iron_man() == IronmanMode::Ultimate.id();
            let options: List<Str> = List::<Str>::new();
            options.add(&s("Use Furnace - 20 Gold"));
            options.add(&s("No thanks!"));
            if fast_pay_config {
                if is_ultimate {
                    options.add(&s("Take from Inventory Until Logout"));
                } else {
                    options.add(&s("Take from Bank Until Logout"));
                }
            }
            let final_options: Array<Str> = Array::<Str>::new(options.size());
            let menu: i32 = Functions::multi_4(player, n, false, &options.to_array_in(&final_options)).await;
            if menu == 0 {
                if Functions::ifheld_3(player, ItemId::COINS.id(), 20) {
                    player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 20));
                    Functions::npcsay(player, n, &arr!([s("Thanks Bwana!"), s("Enjoy the facilities!")])).await;
                    player.teleport(400, 844);
                    player.message(&s("You're shown into the Blacksmiths where you can see a furnace"));
                } else {
                    Functions::npcsay(player, n, &arr!([s("Sorry Bwana, it seems that you are short of funds.")])).await;
                }
            } else if menu == 1 {
                Functions::say_3(player, n, &arr!([s("No thanks!")])).await;
                Functions::npcsay(player, n, &arr!([s("Very well Bwana, have a nice day.")])).await;
            } else if fast_pay_config && menu == 2 {
                Functions::say_3(player, n, &arr!([cat!("Sure, you can just take it from my ", if is_ultimate { s("inventory") } else { s("bank") })])).await;
                if self.fast_yohnus(player) {
                    Functions::npcsay(player, n, &arr!([s("Thanks Bwana!"), s("Enjoy the facilities!")])).await;
                    player.teleport(400, 844);
                    player.set_attribute(&s("fast_yohnus"), &Object::from(true));
                } else {
                    Functions::npcsay(player, n, &arr!([s("Sorry Bwana"), cat!("You don't have enough coins in your ", if is_ultimate { s("inventory") } else { s("bank") })])).await;
                    player.set_attribute(&s("fast_yohnus"), &Object::from(false));
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::YOHNUS.id();
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return obj.get_id() == 165;
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 165 {
                if player.get_y() <= 844 {
                    player.teleport(400, 845);
                    return;
                }
                let fast_pay_config: bool = false;
                let fast_pay: bool = player.get_attribute_2(&s("fast_yohnus"), &Some(false)).unwrap();
                if fast_pay_config && fast_pay {
                    let is_ultimate: bool = player.get_iron_man() == IronmanMode::Ultimate.id();
                    if self.fast_yohnus(player) {
                        player.message(&cat!("Yohnus takes 20 coins from your ", if is_ultimate { s("inventory") } else { s("bank") }, " and shows you inside"));
                        player.teleport(400, 844);
                    } else {
                        player.message(&cat!("You don't have enough coins in your ", if is_ultimate { s("inventory") } else { s("bank") }));
                        player.set_attribute(&s("fast_yohnus"), &Object::from(false));
                    }
                    return;
                }
                let yohnus: Npc = Functions::ifnearvisnpc(player, NpcId::YOHNUS.id(), 5);
                if !yohnus.is_null() {
                    Functions::npcsay(player, &yohnus, &arr!([s("Sorry but the blacksmiths is closed."), s("But I can let you use the furnace at the cost"), s("of 20 gold pieces.")])).await;
                    self.yohnus_chat(player, &yohnus).await;
                }
            }
        })
    }
}
