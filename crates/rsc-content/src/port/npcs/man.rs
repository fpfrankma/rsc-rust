// Translated from com.openrsc.server.plugins.authentic.npcs.Man by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Man(ManFields): Obj, "com.openrsc.server.plugins.authentic.npcs.Man" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Man::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Man::of(this).on_talk_npc(player, n);
    }
}

impl Man {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return Functions::in_array_object_objects(&n.get_id().obj(), &arr!([NpcId::MAN.id().obj(), NpcId::MAN_ALKHARID.id().obj(), NpcId::MAN_ARDOUGNE.id().obj(), NpcId::FARMER.id().obj(), NpcId::FARMER_ARDOUGNE.id().obj(), NpcId::THIEF.id().obj(), NpcId::THIEF_BLANKET.id().obj(), NpcId::HEAD_THIEF.id().obj(), NpcId::ROGUE.id().obj(), NpcId::ALKHARID_WARRIOR.id().obj()]));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let selected: i32 = DataConversions::get_random().below(20);
            let auto_choose: bool = DataConversions::get_random().next_boolean();
            let mut menu_options: Array<Str> = null();
            Functions::say_3(player, n, &arr!([s("Hello"), s("How's it going?")])).await;
            if selected == 0 {
                Functions::npcsay(player, n, &arr!([s("Get out of my way"), s("I'm in a hurry")])).await;
            } else if selected == 1 {
                player.message(&s("The man ignores you"));
            } else if selected == 2 {
                Functions::npcsay(player, n, &arr!([s("Not too bad")])).await;
            } else if selected == 3 {
                Functions::npcsay(player, n, &arr!([s("Very well, thank you")])).await;
            } else if selected == 4 {
                Functions::npcsay(player, n, &arr!([s("Have this flier")])).await;
                Functions::give(player, ItemId::FLIER.id(), 1);
            } else if selected == 5 {
                Functions::npcsay(player, n, &arr!([s("I'm a little worried"), s("I've heard there's lots of people going about,"), s("killing citizens at random")])).await;
            } else if selected == 6 {
                Functions::npcsay(player, n, &arr!([s("I'm fine"), s("How are you?")])).await;
                Functions::say_3(player, n, &arr!([s("Very well, thank you")])).await;
            } else if selected == 7 {
                Functions::npcsay(player, n, &arr!([s("Hello")])).await;
            } else if selected == 8 {
                Functions::npcsay(player, n, &arr!([s("Who are you?")])).await;
                Functions::say_3(player, n, &arr!([s("I am a bold adventurer")])).await;
                Functions::npcsay(player, n, &arr!([s("A very noble profession")])).await;
            } else if selected == 9 {
                Functions::npcsay(player, n, &arr!([s("Not too bad"), s("I'm a little worried about the increase in Goblins these days")])).await;
                Functions::say_3(player, n, &arr!([s("Don't worry. I'll kill them")])).await;
            } else if selected == 10 {
                Functions::npcsay(player, n, &arr!([s("Hello"), s("Nice weather we've been having")])).await;
            } else if selected == 11 {
                Functions::npcsay(player, n, &arr!([s("No, I don't want to buy anything")])).await;
            } else if selected == 12 {
                Functions::npcsay(player, n, &arr!([s("Do I know you?")])).await;
                Functions::say_3(player, n, &arr!([s("No, I was just wondering if you had anything interesting to say")])).await;
            } else if selected == 13 {
                Functions::npcsay(player, n, &arr!([s("How can I help you?")])).await;
                menu_options = arr!([s("Do you wish to trade?"), s("I'm in search of a quest"), s("I'm in search of enemies to kill")]);
                let mut option: i32 = 0;
                if auto_choose {
                    option = DataConversions::get_random().below(menu_options.len());
                } else {
                    option = Functions::multi_4(player, n, false, &menu_options).await;
                }
                if option == 0 {
                    Functions::say_3(player, n, &arr!([s("Do you wish to trade?")])).await;
                    Functions::npcsay(player, n, &arr!([s("No, I have nothing I wish to get rid of"), s("If you want to do some trading,"), s("there are plenty of shops and market stalls around though")])).await;
                } else if option == 1 {
                    Functions::say_3(player, n, &arr!([s("I'm in search of a quest")])).await;
                    Functions::npcsay(player, n, &arr!([s("I'm sorry I can't help you there")])).await;
                } else if option == 2 {
                    Functions::say_3(player, n, &arr!([s("I'm in search of enemies to kill")])).await;
                    Functions::npcsay(player, n, &arr!([s("I've heard there are many fearsome creatures under the ground")])).await;
                }
            } else if selected == 14 {
                Functions::npcsay(player, n, &arr!([s("Are you asking for a fight?")])).await;
                n.start_combat(player);
            } else if selected == 15 {
                Functions::npcsay(player, n, &arr!([s("That is classified information")])).await;
            } else if selected == 16 {
                Functions::npcsay(player, n, &arr!([s("No, I don't have any spare change")])).await;
            } else if selected == 17 {
                Functions::npcsay(player, n, &arr!([s("None of your business")])).await;
            } else if selected == 18 {
                Functions::npcsay(player, n, &arr!([s("I think we need a new king"), s("The one we've got isn't very good")])).await;
            } else if selected == 19 {
                Functions::npcsay(player, n, &arr!([s("Yo wassup!")])).await;
            }
        })
    }
}
