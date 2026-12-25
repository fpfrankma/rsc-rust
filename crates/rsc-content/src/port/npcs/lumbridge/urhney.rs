// Translated from com.openrsc.server.plugins.authentic.npcs.lumbridge.Urhney by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Urhney(UrhneyFields): Obj, "com.openrsc.server.plugins.authentic.npcs.lumbridge.Urhney" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Urhney::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Urhney::of(this).block_talk_npc(player, n);
    }
}

impl Urhney {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Go away, I'm meditating")])).await;
            let options: List<Str> = List::<Str>::new();
            let sent_to_talk: Str = s("Father Aereck sent me to talk to you");
            let lost_amulet: Str = s("I've lost the amulet");
            let thats_friendly: Str = s("Well that's friendly");
            let repossess: Str = s("I've come to repossess your house");
            let mut army_of_obscurity: Str = s("Halloween event");
            let lost_boomstick: Str = s("I lost the Boomstick");
            if player.get_quest_stage(ServerConstantsQuests::THE_RESTLESS_GHOST) == 1 && !player.get_carried_items().has_catalog_id_2(ItemId::AMULET_OF_GHOSTSPEAK.id(), &Optional::<Option<bool>>::empty()) {
                options.add(&sent_to_talk);
            } else if player.get_quest_stage(ServerConstantsQuests::THE_RESTLESS_GHOST) >= 2 && !player.get_carried_items().has_catalog_id_2(ItemId::AMULET_OF_GHOSTSPEAK.id(), &Optional::<Option<bool>>::empty()) {
                options.add(&lost_amulet);
            }
            options.add(&thats_friendly);
            options.add(&repossess);
            let final_options: Array<Str> = Array::<Str>::new(options.size());
            let option: i32 = Functions::multi_3(player, n, &options.to_array_in(&final_options)).await;
            if option == -1 {
                return;
            } else if options.get(option).equals(&sent_to_talk) {
                self.before_amulet_dialog(player, n).await;
            } else if options.get(option).equals(&lost_amulet) {
                Functions::mes(&arr!([s("Father Urhney sighs")]));
                Functions::delay_1(3).await;
                Functions::npcsay(player, n, &arr!([s("How careless can you get"), s("Those things aren't easy to come by you know"), s("It's a good job I've got a spare")])).await;
                Functions::give(player, ItemId::AMULET_OF_GHOSTSPEAK.id(), 1);
                Functions::mes(&arr!([s("Father Urhney hands you an amulet")]));
                Functions::delay_1(3).await;
                Functions::npcsay(player, n, &arr!([s("Be more careful this time")])).await;
                Functions::say_3(player, n, &arr!([s("Ok I'll try to be")])).await;
            } else if options.get(option).equals(&thats_friendly) {
                Functions::npcsay(player, n, &arr!([s("I said go away!")])).await;
                Functions::say_3(player, n, &arr!([s("Ok, ok")])).await;
            } else if options.get(option).equals(&repossess) {
                self.repossess_dialog(player, n).await;
            } else {
                if options.get(option).equals(&lost_boomstick) {
                }
            }
        })
    }
    pub fn repossess_dialog<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Under what grounds?")])).await;
            let option: i32 = Functions::multi_3(player, n, &arr!([s("Repeated failure on mortgage payments"), s("I don't know, I just wanted this house")])).await;
            if option == 0 {
                Functions::npcsay(player, n, &arr!([s("I don't have a mortgage"), s("I built this house myself")])).await;
                Functions::say_3(player, n, &arr!([s("Sorry I must have got the wrong address"), s("All the houses look the same around here")])).await;
            } else if option == 1 {
                Functions::npcsay(player, n, &arr!([s("Oh go away and stop wasting my time")])).await;
            }
        })
    }
    pub fn before_amulet_dialog<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("I suppose I'd better talk to you then"), s("What problems has he got himself into this time?")])).await;
            let option: i32 = Functions::multi_3(player, n, &arr!([s("He's got a ghost haunting his graveyard"), s("You mean he gets himself into lots of problems?")])).await;
            if option == 0 {
                Functions::npcsay(player, n, &arr!([s("Oh the silly fool"), s("I leave town for just five months"), s("and already he can't manage"), s("Sigh"), s("Well I can't go back and exorcise it"), s("I vowed not to leave this place"), s("Until I had done a full two years of prayer and meditation"), s("Tell you what I can do though"), s("Take this amulet")])).await;
                Functions::mes(&arr!([s("Father Urhney hands you an amulet")]));
                Functions::delay_1(3).await;
                Functions::give(player, ItemId::AMULET_OF_GHOSTSPEAK.id(), 1);
                Functions::npcsay(player, n, &arr!([s("It is an amulet of Ghostspeak"), s("So called because when you wear it you can speak to ghosts"), s("A lot of ghosts are doomed to be ghosts"), s("Because they have left some task uncompleted"), s("Maybe if you know what this task is"), s("You can get rid of the ghost"), s("I'm not making any guarantees mind you"), s("But it is the best I can do right now")])).await;
                Functions::say_3(player, n, &arr!([s("Thank you, I'll give it a try")])).await;
                player.update_quest_stage(ServerConstantsQuests::THE_RESTLESS_GHOST, 2);
            } else if option == 1 {
                Functions::npcsay(player, n, &arr!([s("Yeah. For example when we were trainee priests"), s("He kept on getting stuck up bell ropes"), s("Anyway I don't have time for chitchat"), s("What's his problem this time?")])).await;
                Functions::say_3(player, n, &arr!([s("He's got a ghost haunting his graveyard")])).await;
                Functions::npcsay(player, n, &arr!([s("Oh the silly fool"), s("I leave town for just five months"), s("and already he can't manage"), s("Sigh"), s("Well I can't go back and exorcise it"), s("I vowed not to leave this place"), s("Until I had done a full two years of prayer and meditation"), s("Tell you what I can do though"), s("Take this amulet")])).await;
                Functions::mes(&arr!([s("Father Urhney hands you an amulet")]));
                Functions::delay_1(3).await;
                Functions::give(player, ItemId::AMULET_OF_GHOSTSPEAK.id(), 1);
                Functions::npcsay(player, n, &arr!([s("It is an amulet of Ghostspeak"), s("So called because when you wear it you can speak to ghosts"), s("A lot of ghosts are doomed to be ghosts"), s("Because they have left some task uncompleted"), s("Maybe if you know what this task is"), s("You can get rid of the ghost"), s("I'm not making any guarantees mind you"), s("But it is the best I can do right now")])).await;
                Functions::say_3(player, n, &arr!([s("Thank you, I'll give it a try")])).await;
                player.update_quest_stage(ServerConstantsQuests::THE_RESTLESS_GHOST, 2);
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::URHNEY.id();
    }
}
