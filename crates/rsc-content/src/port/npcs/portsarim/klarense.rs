// Translated from com.openrsc.server.plugins.authentic.npcs.portsarim.Klarense by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Klarense(KlarenseFields): Obj, "com.openrsc.server.plugins.authentic.npcs.portsarim.Klarense" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Klarense::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Klarense::of(this).block_talk_npc(player, n);
    }
}

impl Klarense {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if !player.get_cache().has_key(&s("owns_ship")) {
                self.default_dialogue(player, n).await;
            } else {
                self.owns_ship_dialogue(player, n).await;
            }
        })
    }
    pub fn owns_ship_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let choice: i32 = Functions::multi_3(player, n, &arr!([s("So would you like to sail this ship to Crandor Isle for me?"), s("So what needs fixing on this ship?"), s("What are you going to do now you don't have a ship?")])).await;
            if choice == 0 {
                Functions::npcsay(player, n, &arr!([s("No not me, I'm frightened of dragons")])).await;
            } else if choice == 1 {
                Functions::npcsay(player, n, &arr!([s("Well the big gaping hole in the hold is the main problem")])).await;
                Functions::npcsay(player, n, &arr!([s("you'll need a few planks")])).await;
                Functions::npcsay(player, n, &arr!([s("Hammered in with steel nails")])).await;
            } else if choice == 2 {
                Functions::npcsay(player, n, &arr!([s("Oh I'll be fine")])).await;
                Functions::npcsay(player, n, &arr!([s("I've got work as Port Sarim's first life guard")])).await;
            }
        })
    }
    pub fn default_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("You're interested in a trip on the Lumbridge Lady are you?")])).await;
            Functions::npcsay(player, n, &arr!([s("I admit she looks fine, but she isn't seaworthy right now")])).await;
            let mut menu: Array<Str> = arr!([s("Do you know when she will be seaworthy"), s("Ah well, nevermind")]);
            if player.get_quest_stage(ServerConstantsQuests::DRAGON_SLAYER) == 2 {
                menu = arr!([s("Do you know when she will be seaworthy"), s("Would you take me to Crandor Isle when it's ready?"), s("I don't suppose I could buy it"), s("Ah well, nevermind")]);
                let choice: i32 = Functions::multi_4(player, n, false, &menu).await;
                if choice == 0 {
                    Functions::say_3(player, n, &arr!([s("Do you know when she will be seaworthy?")])).await;
                } else if choice == 1 {
                    Functions::say_3(player, n, &arr!([s("Would you take me to Crandor Isle when it's ready?")])).await;
                } else if choice == 2 {
                    Functions::say_3(player, n, &arr!([s("I don't suppose I could buy it")])).await;
                } else if choice == 3 {
                    Functions::say_3(player, n, &arr!([s("Ah well never mind")])).await;
                }
                self.travel(player, n, choice).await;
            } else {
                let choice: i32 = Functions::multi_4(player, n, false, &menu).await;
                if choice == 0 {
                    Functions::say_3(player, n, &arr!([s("Do you know when she will be seaworthy?")])).await;
                    self.travel(player, n, choice).await;
                } else if choice == 1 {
                    Functions::say_3(player, n, &arr!([s("Ah well never mind")])).await;
                }
            }
        })
    }
    pub fn travel<'a>(&'a self, player: &'a Player, n: &'a Npc, option: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if option == 0 {
                Functions::npcsay(player, n, &arr!([s("No not really"), s("Port Sarim's shipbuilders aren't very efficient"), s("So it could be quite a while")])).await;
            } else if option == 1 {
                Functions::npcsay(player, n, &arr!([s("Well even if I knew how to get there"), s("I wouldn't like to risk it"), s("Especially after to goin to all the effort of fixing the old girl up")])).await;
            } else if option == 2 {
                Functions::npcsay(player, n, &arr!([s("I guess you could"), s("I'm sure the work needed to do on it wouldn't be too expensive"), s("How does 2000 gold sound for a price?")])).await;
                let choice: i32 = Functions::multi_3(player, n, &arr!([s("Yep sounds good"), s("I'm not paying that much for a broken boat")])).await;
                if choice == 0 {
                    if player.get_carried_items().get_inventory().count_id(ItemId::COINS.id()) >= 2000 {
                        Functions::npcsay(player, n, &arr!([s("Ok she's all yours")])).await;
                        player.get_cache().store(&s("owns_ship"), Some(true));
                        player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 2000));
                    } else {
                        Functions::say_3(player, n, &arr!([s("Except I don't have that much money on me")])).await;
                    }
                } else if choice == 1 {
                    Functions::npcsay(player, n, &arr!([s("That's Ok, I didn't particularly want to sell anyway")])).await;
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::KLARENSE.id();
    }
}
