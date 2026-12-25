// Translated from com.openrsc.server.plugins.authentic.npcs.tutorial.ControlsGuide by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ControlsGuide(ControlsGuideFields): Obj, "com.openrsc.server.plugins.authentic.npcs.tutorial.ControlsGuide" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| ControlsGuide::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| ControlsGuide::of(this).block_talk_npc(player, n);
    }
}

impl ControlsGuide {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Hello I'm here to tell you more about the game's controls"), s("Most of your options and character information"), s("can be accesed by the menus in the top right corner of the screen"), s("moving your mouse over the map icon"), s("which is the second icon from the right"), s("gives you a view of the area you are in"), s("clicking on this map is an effective way of walking around"), s("though if the route is blocked, for example by a closed door"), s("then your character won't move"), s("Also notice the compass on the map which may be of help to you")])).await;
            Functions::say_3(player, n, &arr!([s("Thankyou for your help")])).await;
            Functions::npcsay(player, n, &arr!([s("Now carry on to speak to the combat instructor")])).await;
            if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) < 15 {
                player.get_cache().set(&s("tutorial"), 15);
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::CONTROLS_GUIDE.id();
    }
}
