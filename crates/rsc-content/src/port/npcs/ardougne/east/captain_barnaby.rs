// Translated from com.openrsc.server.plugins.authentic.npcs.ardougne.east.CaptainBarnaby by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub CaptainBarnaby(CaptainBarnabyFields): Obj, "com.openrsc.server.plugins.authentic.npcs.ardougne.east.CaptainBarnaby" [OpLocTrigger, TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| CaptainBarnaby::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| CaptainBarnaby::of(this).block_talk_npc(player, n);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| CaptainBarnaby::of(this).on_op_loc(player, obj, command);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, arg2, arg0, arg1| CaptainBarnaby::of(this).block_op_loc(arg2, arg0, arg1);
    }
}

impl CaptainBarnaby {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Do you want to go on a trip to Karamja?"), s("The trip will cost you 30 gold")])).await;
            let mut menu: Array<Str> = arr!([s("I'd rather go to Crandor Isle"), s("Yes please"), s("No thankyou")]);
            if player.get_quest_stage(ServerConstantsQuests::DRAGON_SLAYER) == -1 || player.get_cache().has_key(&s("ned_hired")) {
                menu = arr!([s("Yes please"), s("No thankyou")]);
                let choice: i32 = Functions::multi_3(player, n, &menu).await;
                if choice >= 0 {
                    self.travel(player, n, choice + 1).await;
                }
            } else {
                let choice: i32 = Functions::multi_3(player, n, &menu).await;
                self.travel(player, n, choice).await;
            }
        })
    }
    pub fn travel<'a>(&'a self, player: &'a Player, n: &'a Npc, option: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if option == 0 {
                Functions::npcsay(player, n, &arr!([s("No I need to stay alive"), s("I have a wife and family to support")])).await;
            } else if option == 1 {
                if player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 30)) > -1 {
                    Functions::mes(&arr!([s("You pay 30 gold")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("You board the ship")]));
                    Functions::delay_1(3).await;
                    player.teleport_3(467, 651, false);
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("The ship arrives at Karamja")]));
                    Functions::delay_1(3).await;
                } else {
                    Functions::say_3(player, n, &arr!([s("Oh dear I don't seem to have enough money")])).await;
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::CAPTAIN_BARNABY.id();
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 157 {
                if command.equals(&s("board")) {
                    if player.get_y() != 616 {
                        return;
                    }
                    let captain: Npc = Functions::ifnearvisnpc(player, NpcId::CAPTAIN_BARNABY.id(), 5);
                    if !captain.is_null() {
                        captain.initialize_talk_script(player);
                    } else {
                        player.message(&s("I need to speak to the captain before boarding the ship."));
                    }
                }
            }
        })
    }
    pub fn block_op_loc(&self, arg2: &Player, arg0: &GameObject, arg1: &Str) -> bool {
        return arg0.get_id() == 157 && arg0.get_location().obj().equals(&Point::location(536, 617).obj()) || arg0.get_id() == 155 && arg0.get_location().obj().equals(&Point::location(531, 617).obj());
    }
}
