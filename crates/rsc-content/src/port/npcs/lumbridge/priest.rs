// Translated from com.openrsc.server.plugins.authentic.npcs.lumbridge.Priest by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Priest(PriestFields): Obj, "com.openrsc.server.plugins.authentic.npcs.lumbridge.Priest" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Priest::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Priest::of(this).block_talk_npc(player, n);
    }
}

impl Priest {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_quest_stage(ServerConstantsQuests::THE_RESTLESS_GHOST) == 1 {
                Functions::npcsay(player, n, &arr!([s("Have you got rid of the ghost yet?")])).await;
                Functions::say_3(player, n, &arr!([s("I can't find father Urhney at the moment")])).await;
                Functions::npcsay(player, n, &arr!([s("Well to get to the swamp he is in"), s("you need to go round the back of the castle"), s("The swamp is on the otherside of the fence to the south"), s("You'll have to go through the wood to the west to get round the fence"), s("Then you'll have to go right into the eastern depths of the swamp")])).await;
                return;
            }
            if player.get_quest_stage(ServerConstantsQuests::THE_RESTLESS_GHOST) >= 2 {
                Functions::npcsay(player, n, &arr!([s("Have you got rid of the ghost yet?")])).await;
                if player.get_quest_stage(ServerConstantsQuests::THE_RESTLESS_GHOST) == 2 {
                    Functions::say_3(player, n, &arr!([s("I had a talk with father Urhney"), s("He has given me this funny amulet to talk to the ghost with")])).await;
                    Functions::npcsay(player, n, &arr!([s("I always wondered what that amulet was"), s("Well I hope it's useful. Tell me if you get rid of the ghost")])).await;
                } else if player.get_quest_stage(ServerConstantsQuests::THE_RESTLESS_GHOST) == 3 && !player.get_carried_items().has_catalog_id_2(ItemId::QUEST_SKULL.id(), &Optional::of(&Some(false))) {
                    Functions::say_3(player, n, &arr!([s("I've found out that the ghost's corpse has lost its skull"), s("If I can find the skull the ghost will go")])).await;
                    Functions::npcsay(player, n, &arr!([s("That would explain it"), s("Well I haven't seen any skulls")])).await;
                    Functions::say_3(player, n, &arr!([s("Yes I think a warlock has stolen it")])).await;
                    Functions::npcsay(player, n, &arr!([s("I hate warlocks"), s("Ah well good luck")])).await;
                } else if player.get_quest_stage(ServerConstantsQuests::THE_RESTLESS_GHOST) == 3 && player.get_carried_items().has_catalog_id_2(ItemId::QUEST_SKULL.id(), &Optional::of(&Some(false))) {
                    Functions::say_3(player, n, &arr!([s("I've finally found the ghost's skull")])).await;
                    Functions::npcsay(player, n, &arr!([s("Great. Put it in the ghost's coffin and see what happens!")])).await;
                }
                return;
            }
            Functions::npcsay(player, n, &arr!([s("Welcome to the church of holy Saradomin")])).await;
            let options: List<Str> = List::<Str>::new();
            options.add(&s("Who's Saradomin?"));
            options.add(&s("Nice place you've got here"));
            if player.get_quest_stage(ServerConstantsQuests::THE_RESTLESS_GHOST) <= 0 {
                options.add(&s("I'm looking for a quest"));
            }
            let final_options: Array<Str> = Array::<Str>::new(options.size());
            let mut option: i32 = Functions::multi_3(player, n, &options.to_array_in(&final_options)).await;
            if option == 0 {
                Functions::npcsay(player, n, &arr!([s("Surely you have heard of the God, Saradomin?"), s("He who creates the forces of goodness and purity in this world?"), s("I cannot believe your ignorance!"), s("This is the God with more followers than any other!"), s("At least in these parts!"), s("He who along with his brothers Guthix and Zamorak created this world")])).await;
                option = Functions::multi_3(player, n, &arr!([s("Oh that Saradomin"), s("Oh sorry I'm not from this world")])).await;
                if option == 0 {
                    Functions::npcsay(player, n, &arr!([s("There is only one Saradomin")])).await;
                } else if option == 1 {
                    Functions::npcsay(player, n, &arr!([s("That's strange"), s("I thought things not from this world were all slime and tenticles")])).await;
                    option = Functions::multi_3(player, n, &arr!([s("You don't understand. This is a computer game"), s("I am - do you like my disguise?")])).await;
                    if option == 0 {
                        Functions::npcsay(player, n, &arr!([s("I beg your pardon?")])).await;
                        Functions::say_3(player, n, &arr!([s("Never mind")])).await;
                    } else if option == 1 {
                        Functions::npcsay(player, n, &arr!([s("Aargh begone foul creature from another dimension")])).await;
                        Functions::say_3(player, n, &arr!([s("Ok, Ok, It was a joke")])).await;
                    }
                }
            } else if option == 1 {
                Functions::npcsay(player, n, &arr!([s("It is, isn't it?"), s("It was built 230 years ago")])).await;
            } else if option == 2 && player.get_quest_stage(ServerConstantsQuests::THE_RESTLESS_GHOST) <= 0 {
                if player.get_quest_stage(ServerConstantsQuests::THE_RESTLESS_GHOST) == 0 {
                    Functions::npcsay(player, n, &arr!([s("That's lucky, I need someone to do a quest for me")])).await;
                    Functions::say_3(player, n, &arr!([s("Ok I'll help")])).await;
                    Functions::npcsay(player, n, &arr!([s("Ok the problem is, there is a ghost in the church graveyard"), s("I would like you to get rid of it"), s("If you need any help"), s("My friend father Urhney is an expert on ghosts"), s("I believe he is currently living as a hermit"), s("He has a little shack somewhere in the swamps south of here"), s("I'm sure if you told him that I sent you he'd be willing to help"), s("My name is father Aereck by the way"), s("Be careful going through the swamps"), s("I have heard they can be quite dangerous")])).await;
                    player.update_quest_stage(ServerConstantsQuests::THE_RESTLESS_GHOST, 1);
                } else {
                    Functions::npcsay(player, n, &arr!([s("Sorry I only had the one quest")])).await;
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::PRIEST.id();
    }
}
