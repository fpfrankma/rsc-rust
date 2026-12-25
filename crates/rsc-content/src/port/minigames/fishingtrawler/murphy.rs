// Translated from com.openrsc.server.plugins.authentic.minigames.fishingtrawler.Murphy by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Murphy(MurphyFields): Obj, "com.openrsc.server.plugins.authentic.minigames.fishingtrawler.Murphy" [MiniGameInterface, TalkNpcTrigger] {
    }
    methods {
        MINI_GAME_INTERFACE_GET_MINI_GAME_ID: fn(&Obj) -> i32 = |this| Murphy::of(this).get_mini_game_id();
        MINI_GAME_INTERFACE_GET_MINI_GAME_NAME: fn(&Obj) -> Str = |this| Murphy::of(this).get_mini_game_name();
        MINI_GAME_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| Murphy::of(this).is_members();
        MINI_GAME_INTERFACE_HANDLE_REWARD: fn(&Obj, &Player) = |this, player| Murphy::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Murphy::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Murphy::of(this).on_talk_npc(player, n);
    }
}

impl Murphy {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_mini_game_id(&self) -> i32 {
        return Minigames::FISHING_TRAWLER;
    }
    pub fn get_mini_game_name(&self) -> Str {
        return s("Fishing Trawler (members)");
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward(&self, player: &Player) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::MURPHY_LAND.id() || n.get_id() == NpcId::MURPHY_BOAT.id() || n.get_id() == NpcId::MURPHY_UNRELEASED.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::MURPHY_LAND.id() {
                if !player.get_cache().has_key(&s("fishingtrawler")) {
                    Functions::say_3(player, n, &arr!([s("good day to you sir")])).await;
                    Functions::npcsay(player, n, &arr!([s("well hello my brave adventurer")])).await;
                    Functions::say_3(player, n, &arr!([s("what are you up to?")])).await;
                    Functions::npcsay(player, n, &arr!([s("getting ready to go fishing of course"), s("there's no time to waste"), s("i've got all the supplies i need from the shop at the end of the pier"), s("they sell good rope, although their bailing buckets aren't too effective")])).await;
                    self.show_start_option(player, n, true, true, true).await;
                } else {
                    Functions::say_3(player, n, &arr!([s("hello again murphy")])).await;
                    Functions::npcsay(player, n, &arr!([s("good day to you land lover")])).await;
                    if player.get_cache().has_key(&s("fishing_trawler_reward")) {
                        Functions::npcsay(player, n, &arr!([s("It looks like your net is full from last trip")])).await;
                        return;
                    }
                    Functions::npcsay(player, n, &arr!([s("fancy hitting the high seas again?")])).await;
                    let option: i32 = Functions::multi_3(player, n, &arr!([s("no thanks, i still feel ill from last time"), s("yes, lets do it")])).await;
                    if option == 0 {
                        Functions::npcsay(player, n, &arr!([s("hah..softy")])).await;
                    } else if option == 1 {
                        self.lets_go(player, n).await;
                    }
                }
            } else if n.get_id() == NpcId::MURPHY_BOAT.id() {
                self.onship(n, player).await;
            } else if n.get_id() == NpcId::MURPHY_UNRELEASED.id() {
            }
        })
    }
    pub fn show_start_option<'a>(&'a self, player: &'a Player, n: &'a Npc, show_option_fish: bool, show_option_not_safe: bool, show_option_help: bool) -> Later<'a, ()> {
        Box::pin(async move {
            let options: List<Str> = List::<Str>::new();
            if show_option_fish {
                options.add(&s("what fish do you catch?"));
            }
            if show_option_not_safe {
                options.add(&s("your boat doesn't look too safe"));
            }
            if show_option_help {
                options.add(&s("could i help?"));
            }
            let final_options: Array<Str> = Array::<Str>::new(options.size());
            let option: i32 = Functions::multi_3(player, n, &options.to_array_in(&final_options)).await;
            if option == 2 {
                if show_option_help {
                    self.chat_option_help(player, n).await;
                }
            } else if option == 1 {
                if show_option_fish {
                    if show_option_not_safe {
                        self.chat_option_not_safe(player, n).await;
                    } else if show_option_help {
                        self.chat_option_help(player, n).await;
                    }
                } else if show_option_not_safe {
                    if show_option_help {
                        self.chat_option_help(player, n).await;
                    }
                }
            } else if option == 0 {
                if show_option_fish {
                    self.chat_option_fish(player, n).await;
                } else if show_option_not_safe {
                    self.chat_option_not_safe(player, n).await;
                } else if show_option_help {
                    self.chat_option_help(player, n).await;
                }
            }
        })
    }
    pub fn chat_option_fish<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, npc, &arr!([s("i get all sorts, anything that lies on the sea bed"), s("you never know what you're going to get until..."), s("...you pull up the net")])).await;
            self.show_start_option(player, npc, false, true, true).await;
        })
    }
    pub fn chat_option_not_safe<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, npc, &arr!([s("that's because it's not, the dawn thing's full of holes")])).await;
            Functions::say_3(player, npc, &arr!([s("oh, so i suppose you can't go out for a while")])).await;
            Functions::npcsay(player, npc, &arr!([s("oh no, i don't let a few holes stop an experienced sailor like me"), s("i could sail these seas in a barrel"), s("i'll be going out soon enough")])).await;
            self.show_start_option(player, npc, true, false, true).await;
        })
    }
    pub fn chat_option_help<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, npc, &arr!([s("well of course you can"), s("i'll warn you though, the seas are merciless"), s("and with out fishing experience you won't catch much")])).await;
            Functions::mes(&arr!([s("you need a fishing level of 15 or above to catch any fish on the trawler")]));
            Functions::delay_1(3).await;
            Functions::npcsay(player, npc, &arr!([s("on occasions the net rip's, so you'll need some rope to repair it")])).await;
            Functions::say_3(player, npc, &arr!([s("rope...ok")])).await;
            Functions::npcsay(player, npc, &arr!([s("there's also a slight problem with leaks")])).await;
            Functions::say_3(player, npc, &arr!([s("leaks!")])).await;
            Functions::npcsay(player, npc, &arr!([s("nothing some swamp paste won't fix")])).await;
            Functions::say_3(player, npc, &arr!([s("swamp paste?")])).await;
            Functions::npcsay(player, npc, &arr!([s("oh, and one more thing..."), s("..i hope you're a good swimmer")])).await;
            let gooption: i32 = Functions::multi_3(player, npc, &arr!([s("actually, i think i'll leave it"), s("i'll be fine, lets go"), s("what's swamp paste?")])).await;
            match gooption {
                0 => {
                    Functions::npcsay(player, npc, &arr!([s("bloomin' land lover's")])).await;
                }
                1 => {
                    self.lets_go(player, npc).await;
                }
                2 => {
                    Functions::npcsay(player, npc, &arr!([s("swamp tar mixed with flour..."), s("...which is then heated over a fire")])).await;
                    Functions::say_3(player, npc, &arr!([s("where can i find swamp tar?")])).await;
                    Functions::npcsay(player, npc, &arr!([s("unfortunately the only supply of swamp tar is in the swamps below lumbridge")])).await;
                }
                _ => {}
            }
        })
    }
    pub fn lets_go<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("would you like to sail east or west?")])).await;
            let choice: i32 = Functions::multi_4(player, n, false, &arr!([s("east please"), s("west please")])).await;
            let mut instance: FishingTrawler = null();
            if choice == 0 || choice == 1 {
                if choice == 0 {
                    instance = player.get_world().get_fishing_trawler_trawlerboat(FishingTrawlerTrawlerBoat::EAST);
                } else if choice == 1 {
                    instance = player.get_world().get_fishing_trawler_trawlerboat(FishingTrawlerTrawlerBoat::WEST);
                }
                if !instance.is_null() && instance.is_available() {
                    Functions::npcsay(player, n, &arr!([s("good stuff, jump aboard"), s("ok m hearty, keep your eys pealed"), s("i need you to clog up those holes quick time")])).await;
                    Functions::say_3(player, n, &arr!([s("i'm ready and waiting")])).await;
                    if !player.get_cache().has_key(&s("fishingtrawler")) {
                        player.get_cache().store(&s("fishingtrawler"), Some(true));
                    }
                    instance.add_player(player);
                } else {
                    Functions::npcsay(player, n, &arr!([s("sorry m hearty it appeears the boat is in the middle of a game")])).await;
                    player.message(&s("The boat should be available in a couple of minutes"));
                }
            }
        })
    }
    pub fn onship<'a>(&'a self, n: &'a Npc, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("whoooahh sailor")])).await;
            let mut option: i32 = Functions::multi_3(player, n, &arr!([s("i've had enough,  take me back"), s("how you doing murphy?")])).await;
            if option == 0 {
                Functions::npcsay(player, n, &arr!([s("haa .. the soft land lovers lost there see legs have they?")])).await;
                Functions::say_3(player, n, &arr!([s("something like that")])).await;
                Functions::npcsay(player, n, &arr!([s("we're too far out now, it'd be dangerous")])).await;
                option = Functions::multi_4(player, n, false, &arr!([s("I insist murphy, take me back"), s("Ok then murphy, just keep us afloat")])).await;
                if option == 0 {
                    Functions::say_3(player, n, &arr!([s("i insist murphy, take me back")])).await;
                    Functions::npcsay(player, n, &arr!([s("ok, ok, i'll try, but don't say i didn't warn you")])).await;
                    Functions::mes(&arr!([s("murphy sharply turns the large ship")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("the boats gone under")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("you're lost at sea!")]));
                    Functions::delay_1(3).await;
                    if !player.get_world().get_fishing_trawler(player).is_null() {
                        player.get_world().get_fishing_trawler(player).quit_player(player);
                    } else {
                        player.teleport_3(302, 759, false);
                        ActionSender::hide_fishing_trawler_interface(player);
                    }
                } else if option == 1 {
                    Functions::say_3(player, n, &arr!([s("ok then murphy, just keep us afloat")])).await;
                    Functions::npcsay(player, n, &arr!([s("that's the attitude sailor")])).await;
                }
            }
            if option == 1 {
                let rnd: i32 = DataConversions::random(0, 2);
                if rnd == 0 {
                    Functions::npcsay(player, n, &arr!([s("don't bail..it's a waste of time"), s("just fill those holes")])).await;
                } else if rnd == 1 {
                    Functions::npcsay(player, n, &arr!([s("it's a fierce sea today traveller"), s("you best hold on tight")])).await;
                } else if rnd == 2 {
                    Functions::npcsay(player, n, &arr!([s("get those fishey's")])).await;
                }
            }
        })
    }
}
