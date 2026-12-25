// Translated from com.openrsc.server.plugins.authentic.npcs.grandtree.Trainers by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Trainers(TrainersFields): Obj, "com.openrsc.server.plugins.authentic.npcs.grandtree.Trainers" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Trainers::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Trainers::of(this).on_talk_npc(player, n);
    }
}

impl Trainers {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return Functions::in_array_object_objects(&n.get_id().obj(), &arr!([NpcId::GNOME_TRAINER_ENTRANCE.id().obj(), NpcId::GNOME_TRAINER_STARTINGNET.id().obj(), NpcId::GNOME_TRAINER_PLATFORM.id().obj(), NpcId::GNOME_TRAINER_ENDINGNET.id().obj()]));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::GNOME_TRAINER_ENTRANCE.id() {
                Functions::say_3(player, n, &arr!([s("hello, what is this place?")])).await;
                Functions::npcsay(player, n, &arr!([s("this my friend, is where we train"), s("it improves our agility, an essential skill")])).await;
                Functions::say_3(player, n, &arr!([s("looks easy enough")])).await;
                Functions::npcsay(player, n, &arr!([s("if you complete the course..."), s("from the slippery log to the end"), s("your agilty will increase much faster.."), s(".. than repeating one obstical")])).await;
            } else if n.get_id() == NpcId::GNOME_TRAINER_STARTINGNET.id() {
                Functions::say_3(player, n, &arr!([s("hello")])).await;
                Functions::npcsay(player, n, &arr!([s("this isn't a granny's tea party"), s("let's see some sweat human"), s("go, go ,go ,go")])).await;
            } else if n.get_id() == NpcId::GNOME_TRAINER_PLATFORM.id() {
                Functions::say_3(player, n, &arr!([s("this is fun")])).await;
                Functions::npcsay(player, n, &arr!([s("this is training soldier"), s("if you want fun, go make some cocktails")])).await;
            } else if n.get_id() == NpcId::GNOME_TRAINER_ENDINGNET.id() {
                Functions::say_3(player, n, &arr!([s("hello")])).await;
                Functions::npcsay(player, n, &arr!([s("hi")])).await;
                Functions::say_3(player, n, &arr!([s("how are you?")])).await;
                Functions::npcsay(player, n, &arr!([s("im amazed by how much you humans chat"), s("the sign say's training area..."), s("..not pointless conversation area"), s("now move it soldier")])).await;
            }
        })
    }
}
