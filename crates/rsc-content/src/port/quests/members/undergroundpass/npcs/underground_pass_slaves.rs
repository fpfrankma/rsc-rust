// Translated from com.openrsc.server.plugins.authentic.quests.members.undergroundpass.npcs.UndergroundPassSlaves by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub UndergroundPassSlaves(UndergroundPassSlavesFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.undergroundpass.npcs.UndergroundPassSlaves" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| UndergroundPassSlaves::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| UndergroundPassSlaves::of(this).on_talk_npc(player, n);
    }
}

impl UndergroundPassSlaves {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return Functions::in_array_object_objects(&n.get_id().obj(), &arr!([NpcId::SLAVE_1.id().obj(), NpcId::SLAVE_2.id().obj(), NpcId::SLAVE_3.id().obj(), NpcId::SLAVE_4.id().obj(), NpcId::SLAVE_5.id().obj(), NpcId::SLAVE_6.id().obj(), NpcId::SLAVE_7.id().obj()]));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::in_array_object_objects(&n.get_id().obj(), &arr!([NpcId::SLAVE_1.id().obj(), NpcId::SLAVE_2.id().obj(), NpcId::SLAVE_3.id().obj(), NpcId::SLAVE_4.id().obj(), NpcId::SLAVE_5.id().obj(), NpcId::SLAVE_6.id().obj(), NpcId::SLAVE_7.id().obj()])) {
                player.message(&s("the man seems to be in a weak state of mind"));
                match NpcId::get_by_id(Some(n.get_id())).checked() {
                    NpcId::SLAVE_1 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("Eating me...they keep eating me!"), s("Eating me from the inside. Please stop  them eating me"), s("... I can feel them wriggling around inside me right now"), s("... please  stop them!")])).await;
                        n.start_combat(player);
                    }
                    NpcId::SLAVE_2 => {
                        Functions::say_3(player, n, &arr!([s("hi")])).await;
                        Functions::npcsay(player, n, &arr!([s("Blood, blood... never enough blood to go round"), s("When I lift up my arm like this,it all pours back into my body"), s("I hope it remembers to go back inside my arm"), s("And don't even ask me about my legs.."), s("how much blood are they going to need?"), s("Blood is important"), s("We must offer it to Zamorak every day as proof of our devotion"), s("I just hope I don't run out.")])).await;
                        player.message(&s("the prisoner has clearly been here too long"));
                    }
                    NpcId::SLAVE_3 => {
                        Functions::say_3(player, n, &arr!([s("hello, are you ok?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Oh yes, you're a fine one. Nice red cheeks, shiny hair"), s("Let's see now, some potatoes, some cabbage,"), s("maybe half a clove of garlic"), s("...yes  I think you'd  make a fine soup"), s("You don't mind do you?")])).await;
                        Functions::say_3(player, n, &arr!([s("actually i do")])).await;
                        Functions::npcsay(player, n, &arr!([s("You're welcome to have some with me of course.")])).await;
                        n.start_combat(player);
                    }
                    NpcId::SLAVE_4 => {
                        Functions::say_3(player, n, &arr!([s("hi")])).await;
                        Functions::npcsay(player, n, &arr!([s("Mwaarrr fnnntchh. Gbpp dng sktd delp?")])).await;
                        Functions::say_3(player, n, &arr!([s("pardon?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Kjp lar falut: Gbpp dng sktd delp?")])).await;
                        Functions::say_3(player, n, &arr!([s("sorry, i dont under..")])).await;
                        Functions::npcsay(player, n, &arr!([s("Mwaarrr fnnntchh. Gbpp dng sktd delp?"), s("GBPP DNG SKTD DELP! GBPP DNG SKTD DELP!")])).await;
                        n.start_combat(player);
                    }
                    NpcId::SLAVE_5 => {
                        Functions::say_3(player, n, &arr!([s("hi")])).await;
                        Functions::npcsay(player, n, &arr!([s("Kill the villagers, burn them all- every last one"), s("I want nothing to survive: nothing but the sweet smell of burning flesh")])).await;
                        Functions::say_3(player, n, &arr!([s("you're ill")])).await;
                        Functions::npcsay(player, n, &arr!([s("What's that - you've never smelt it before"), s("Well, let's just say that it's an acquired taste")])).await;
                        n.start_combat(player);
                    }
                    NpcId::SLAVE_6 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("Danger, everywhere danger! But not from man nor beast-"), s("no this is the danger that is inside you."), s("Bring it out, nurture it, cherish it"), s("Stroke it like you would stroke a wounded bird-"), s("then strangle it before it takes hold of your very being"), s("Don't say I didn't warn you")])).await;
                    }
                    NpcId::SLAVE_7 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("What's that...is that a dagger I see before me?"), s("Why should I bear the slings and arrows of outrageous fortune"), s("for what is a man but this quintessence of dust?"), s("And so I say goodnight sweet prince. The rest is silence.")])).await;
                    }
                    _ => {
                    }
                }
            }
        })
    }
}
