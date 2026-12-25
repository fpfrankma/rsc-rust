// Translated from com.openrsc.server.plugins.authentic.npcs.karamja.BoatFromKaramja by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BoatFromKaramja(BoatFromKaramjaFields): Obj, "com.openrsc.server.plugins.authentic.npcs.karamja.BoatFromKaramja" [TalkNpcTrigger, OpLocTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| BoatFromKaramja::of(this).on_talk_npc(player, n);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| BoatFromKaramja::of(this).on_op_loc(player, obj, command);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| BoatFromKaramja::of(this).block_talk_npc(player, n);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, arg2, arg0, arg1| BoatFromKaramja::of(this).block_op_loc(arg2, arg0, arg1);
    }
}

impl BoatFromKaramja {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let option: i32 = Functions::multi_3(player, n, &arr!([s("Can I board this ship?"), s("Does Karamja have any unusual customs then?")])).await;
            if option == 0 {
                self.talk_to_officer(player, n).await;
            } else if option == 1 {
                Functions::npcsay(player, n, &arr!([s("I'm not that sort of customs officer")])).await;
            }
        })
    }
    pub fn talk_to_officer<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("You need to be searched before you can board")])).await;
            let sub_opt: i32 = Functions::multi_3(player, n, &arr!([s("Why?"), s("Search away I have nothing to hide"), s("You're not putting your hands on my things")])).await;
            if sub_opt == 0 {
                Functions::npcsay(player, n, &arr!([s("Because Asgarnia has banned the import of intoxicating spirits")])).await;
            } else if sub_opt == 1 {
                if player.get_carried_items().has_catalog_id_2(ItemId::KARAMJA_RUM.id(), &Optional::of(&Some(false))) {
                    Functions::npcsay(player, n, &arr!([s("Aha trying to smuggle rum are we?")])).await;
                    Functions::mes(&arr!([s("The customs officer confiscates your rum")]));
                    Functions::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(ItemId::KARAMJA_RUM.id()));
                } else {
                    Functions::npcsay(player, n, &arr!([s("Well you've got some odd stuff, but it's all legal"), s("Now you need to pay a boarding charge of 30 gold")])).await;
                    let pay_opt: i32 = Functions::multi_4(player, n, false, &arr!([s("Ok"), s("Oh, I'll not bother then")])).await;
                    if pay_opt == 0 {
                        if player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 30)) != -1 {
                            Functions::say_3(player, n, &arr!([s("Ok")])).await;
                            Functions::mes(&arr!([s("You pay 30 gold")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("You board the ship")]));
                            Functions::delay_1(3).await;
                            Functions::teleport(player, 269, 648);
                            player.message(&s("The ship arrives at Port Sarim"));
                        } else {
                            Functions::say_3(player, n, &arr!([s("Oh dear I don't seem to have enough money")])).await;
                        }
                    } else if pay_opt == 1 {
                        Functions::say_3(player, n, &arr!([s("Oh I'll not bother then")])).await;
                    }
                }
            } else if sub_opt == 2 {
                Functions::npcsay(player, n, &arr!([s("You're not getting on this ship then")])).await;
            }
        })
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 161 || obj.get_id() == 162 || obj.get_id() == 163 {
                if command.equals(&s("board")) {
                    if player.get_y() != 713 {
                        return;
                    }
                    let officer: Npc = Functions::ifnearvisnpc(player, NpcId::CUSTOMS_OFFICER.id(), 4);
                    if !officer.is_null() {
                        self.talk_to_officer(player, &officer).await;
                    } else {
                        player.message(&s("I need to speak to the customs officer before boarding the ship."));
                    }
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::CUSTOMS_OFFICER.id();
    }
    pub fn block_op_loc(&self, arg2: &Player, arg0: &GameObject, arg1: &Str) -> bool {
        return arg0.get_id() == 161 && arg0.get_location().obj().equals(&Point::location(326, 710).obj()) || arg0.get_id() == 163 && arg0.get_location().obj().equals(&Point::location(319, 710).obj()) || arg0.get_id() == 162 && arg0.get_location().obj().equals(&Point::location(324, 710).obj());
    }
}
