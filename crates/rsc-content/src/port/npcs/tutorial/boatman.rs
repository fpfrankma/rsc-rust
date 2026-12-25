// Translated from com.openrsc.server.plugins.authentic.npcs.tutorial.boatman by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Boatman(BoatmanFields): Obj, "com.openrsc.server.plugins.authentic.npcs.tutorial.boatman" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Boatman::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Boatman::of(this).block_talk_npc(player, n);
    }
}

impl Boatman {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Hello my job is to take you to the main game area"), s("It's only a short row"), s("I shall take you to the small town of Lumbridge"), s("In the kingdom of Misthalin")])).await;
            let menu: i32 = Functions::multi_3(player, n, &arr!([s("Ok I'm ready to go"), s("I'm not done here yet")])).await;
            if menu == 0 {
                Functions::npcsay(player, n, &arr!([s("Lets go then")])).await;
                player.message(&s("You have completed the tutorial"));
                player.teleport_3(120, 648, false);
                if player.get_cache().has_key(&s("tutorial")) {
                    player.get_cache().remove(&s("tutorial"));
                }
                Functions::delay_1(3).await;
                player.message(&s("The boat arrives in Lumbridge"));
                player.get_world().send_world_announcement(&cat!("New adventurer @gre@", player.get_username(), "@whi@ has arrived in lumbridge!"));
                ActionSender::send_player_on_tutorial(player);
                player.get_world().get_server().get_game_event_handler().add(&BoatmanDelayedEvent1::new(self, player, &player.get_world(), &null(), 15000, &s("TellAboutGlobalChat")));
            } else if menu == 1 {
                Functions::npcsay(player, n, &arr!([s("Ok come back when you are ready")])).await;
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::BOATMAN.id();
    }
}

class! {
    pub BoatmanDelayedEvent1(BoatmanDelayedEvent1Fields): DelayedEvent, "com.openrsc.server.plugins.authentic.npcs.tutorial.boatman$1" [] {
        outer: Boatman,
        c_player: Player,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| BoatmanDelayedEvent1::of(this).run();
    }
}

impl BoatmanDelayedEvent1 {
    pub fn new(outer: &Boatman, c_player: &Player, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.init(world, owner, delay_ms, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) {
        DelayedEvent::init(self, world, owner, delay_ms, descriptor);
    }
    pub fn run(&self) {
        self.f().c_player.get().get_social().message_player_off_tutorial_if_they_are_eligible_for_global_chat(&self.f().c_player.get());
        self.stop();
    }
}
