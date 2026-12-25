// Translated from com.openrsc.server.plugins.authentic.npcs.varrock.Tramp by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Tramp(TrampFields): Obj, "com.openrsc.server.plugins.authentic.npcs.varrock.Tramp" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| Tramp::of(this).block_talk_npc(player, npc);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Tramp::of(this).on_talk_npc(player, n);
    }
}

impl Tramp {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, npc: &Npc) -> bool {
        return npc.get_id() == NpcId::TRAMP.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Spare some change guv?")])).await;
            let options: List<Str> = List::<Str>::new();
            options.add(&s("Sorry I haven't got any"));
            options.add(&s("Go get a job"));
            options.add(&s("Ok here you go"));
            options.add(&s("Is there anything down this alleyway?"));
            let menu: i32 = Functions::multi_3(player, n, &options.to_array()).await;
            if menu == 0 {
                Functions::npcsay(player, n, &arr!([s("Thanks anyway")])).await;
            } else if menu == 1 {
                Functions::npcsay(player, n, &arr!([s("You startin?")])).await;
            } else if menu == 2 {
                player.get_carried_items().remove(&Item::new(ItemId::COINS.id()));
                Functions::npcsay(player, n, &arr!([s("Thankyou, thats great")])).await;
                let sub_menu: i32 = Functions::multi_3(player, n, &arr!([s("No problem"), s("So don't I get some sort of quest hint or something now")])).await;
                if sub_menu == 1 {
                    Functions::npcsay(player, n, &arr!([s("No that's not why I'm asking for money"), s("I just need to eat")])).await;
                }
            } else if menu == 3 {
                Functions::npcsay(player, n, &arr!([s("Yes, there is actually"), s("A notorious gang of thieves and hoodlums"), s("Called the blackarm gang")])).await;
                let sub_menu: i32 = Functions::multi_3(player, n, &arr!([s("Thanks for the warning"), s("Do you think they would let me join?")])).await;
                if sub_menu == 0 {
                    Functions::npcsay(player, n, &arr!([s("Don't worry about it")])).await;
                } else if sub_menu == 1 {
                    if ShieldOfArrav::is_black_arm_gang(player) {
                        Functions::npcsay(player, n, &arr!([s("I was under the impression you were already a member")])).await;
                    } else if ShieldOfArrav::is_phoenix_gang(player) {
                        Functions::npcsay(player, n, &arr!([s("No"), s("You're a collaborator with the phoenix gang"), s("There's no way they'll let you join")])).await;
                        let phoen_menu: i32 = Functions::multi_3(player, n, &arr!([s("How did you know I was in the phoenix gang?"), s("Any ideas how I could get in there then?")])).await;
                        if phoen_menu == 0 {
                            Functions::npcsay(player, n, &arr!([s("I spend a lot of time on the streets"), s("And you hear those sorta things sometimes")])).await;
                        } else if phoen_menu == 1 {
                            Functions::npcsay(player, n, &arr!([s("Hmm I dunno"), s("Your best bet would probably be to get someone else"), s("Someone who isn't a member of the phoenix gang"), s("To Infiltrate the ranks of the black arm gang"), s("If you find someone"), s("Tell em to come to me first")])).await;
                            let find_menu: i32 = Functions::multi_3(player, n, &arr!([s("Ok good plan"), s("Like who?")])).await;
                            if find_menu == 1 {
                                Functions::npcsay(player, n, &arr!([s("There's plenty of other adventurers about"), s("Besides yourself"), s("I'm sure if you asked one of them nicely"), s("They would help you")])).await;
                            }
                        }
                    } else {
                        Functions::npcsay(player, n, &arr!([s("You never know"), s("You'll find a lady down there called Katrine"), s("Speak to her"), s("But don't upset her, she's pretty dangerous")])).await;
                        player.get_cache().store(&s("spoken_tramp"), Some(true));
                    }
                }
            } else {
            }
        })
    }
}
