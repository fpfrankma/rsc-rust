// Translated from com.openrsc.server.plugins.authentic.npcs.ardougne.west.Citizens by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Citizens(CitizensFields): Obj, "com.openrsc.server.plugins.authentic.npcs.ardougne.west.Citizens" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| Citizens::of(this).on_talk_npc(player, npc);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Citizens::of(this).block_talk_npc(player, n);
    }
}

impl Citizens {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let mut menu: i32 = 0;
            let mut citizen: Npc = null();
            match NpcId::get_by_id(Some(npc.get_id())).checked() {
                NpcId::CITIZEN_TIRED => {
                    Functions::say_3(player, npc, &arr!([s("good day")])).await;
                    Functions::npcsay(player, npc, &arr!([s("We don't have good days here anymore"), s("Curse King Tyras")])).await;
                    menu = Functions::multi_3(player, npc, &arr!([s("Oh ok bad day then"), s("Why what has he done?"), s("I'm looking for a woman called Elena")])).await;
                    if menu == 0 {
                    } else if menu == 1 {
                        Functions::npcsay(player, npc, &arr!([s("His army curses are city with this plague"), s("Then wanders off again"), s("leaving us to clear up the pieces")])).await;
                    } else if menu == 2 {
                        Functions::npcsay(player, npc, &arr!([s("Not heard of her")])).await;
                    }
                }
                NpcId::CITIZEN_FRIGHTENED => {
                    Functions::say_3(player, npc, &arr!([s("good day")])).await;
                    Functions::npcsay(player, npc, &arr!([s("an outsider!"), s("Can you get me out of this hell hole?")])).await;
                    Functions::say_3(player, npc, &arr!([s("Sorry that is not what I am here to do")])).await;
                }
                NpcId::CITIZEN_FRUSTRATED => {
                    Functions::say_3(player, npc, &arr!([s("Hello how's it going")])).await;
                    Functions::npcsay(player, npc, &arr!([s("Bah Those mourners they're meant to be helping us"), s("but I think they're doing more harm here than good"), s("They won't even let me send a letter out to my family")])).await;
                    menu = Functions::multi_3(player, npc, &arr!([s("Have you seen a lady called Elena around here?"), s("You should stand up to them more")])).await;
                    if menu == 0 {
                        Functions::npcsay(player, npc, &arr!([s("Yes I've seen her"), s("Very helpful person"), s("Not for the last few days though"), s("I thought maybe she'd gone home")])).await;
                    } else if menu == 1 {
                        Functions::npcsay(player, npc, &arr!([s("Oh I'm not one to cause a fuss")])).await;
                    }
                }
                NpcId::CITIZEN_ANGRY => {
                    Functions::say_3(player, npc, &arr!([s("Hello there")])).await;
                    Functions::npcsay(player, npc, &arr!([s("Go away"), s("People from the outside shut us in like animals"), s("I have nothing to say to you")])).await;
                }
                NpcId::CITIZEN_DISILLUSIONED => {
                    Functions::say_3(player, npc, &arr!([s("Hello, how's it going?")])).await;
                    Functions::npcsay(player, npc, &arr!([s("Life is tough")])).await;
                    menu = Functions::multi_3(player, npc, &arr!([s("Yes living in a plague city must be hard"), s("I'm sorry to hear that"), s("I'm looking for a lady called Elena")])).await;
                    if menu == 0 {
                        Functions::npcsay(player, npc, &arr!([s("Plague?"), s("pah that's no excuse for the treatment we've received"), s("Its obvious pretty quickly if someone has the plague"), s("I'm thinking about making a break for it"), s("I'm perfectly healthy"), s("Not gonna infect anyone")])).await;
                    } else if menu == 1 {
                        Functions::npcsay(player, npc, &arr!([s("Well aint much either you or me can do about it")])).await;
                    } else if menu == 2 {
                        Functions::npcsay(player, npc, &arr!([s("I've not heard of her"), s("Old Jethick knows lots of people"), s("Maybe he'll no where you can find her")])).await;
                    }
                }
                NpcId::RECRUITER => {
                    Functions::npcsay(player, npc, &arr!([s("Citizens of West Ardougne"), s("who will join the Royal army of Ardougne?"), s("It is a very noble cause"), s("Fight alongside king Tyras"), s("Crusading in the darklands of the west")])).await;
                    let mut treason: bool = false;
                    citizen = Functions::ifnearvisnpc(player, NpcId::CITIZEN_TIRED.id(), 10);
                    if !citizen.is_null() {
                        Functions::npcsay(player, &citizen, &arr!([s("Go away - we don't support your army")])).await;
                        treason = true;
                    }
                    citizen = Functions::ifnearvisnpc(player, NpcId::CITIZEN_FRUSTRATED.id(), 10);
                    if !citizen.is_null() {
                        Functions::npcsay(player, &citizen, &arr!([s("Plaguebringer!")])).await;
                        treason = true;
                    }
                    citizen = Functions::ifnearvisnpc(player, NpcId::CITIZEN_ANGRY.id(), 10);
                    if !citizen.is_null() {
                        Functions::npcsay(player, &citizen, &arr!([s("King Tyras is scum")])).await;
                        treason = true;
                    }
                    if treason {
                        Functions::npcsay(player, npc, &arr!([s("Tyras will be informed of these words of treason")])).await;
                        Functions::delay().await;
                        Functions::mes(&arr!([s("Someone throws a tomato at the recruiter")]));
                        Functions::delay_1(3).await;
                        player.get_world().register_item(&GroundItem::new_6(&player.get_world(), ItemId::TOMATO.id(), DataConversions::random(npc.get_x() - 1, npc.get_x() + 1), DataConversions::random(npc.get_y() - 1, npc.get_y() + 1), 1, player));
                    }
                }
                _ => {}
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return Functions::in_array_object_objects(&n.get_id().obj(), &arr!([NpcId::CITIZEN_TIRED.id().obj(), NpcId::CITIZEN_FRIGHTENED.id().obj(), NpcId::CITIZEN_FRUSTRATED.id().obj(), NpcId::CITIZEN_ANGRY.id().obj(), NpcId::CITIZEN_DISILLUSIONED.id().obj(), NpcId::RECRUITER.id().obj()]));
    }
}
