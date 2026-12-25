// Translated from com.openrsc.server.plugins.authentic.npcs.shilo.JungleForester by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub JungleForester(JungleForesterFields): Obj, "com.openrsc.server.plugins.authentic.npcs.shilo.JungleForester" [TalkNpcTrigger, UseNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| JungleForester::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| JungleForester::of(this).on_talk_npc(player, n);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, n, item| JungleForester::of(this).block_use_npc(player, n, item);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, n, item| JungleForester::of(this).on_use_npc(player, n, item);
    }
}

impl JungleForester {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::JUNGLE_FORESTER.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::JUNGLE_FORESTER.id() {
                match player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) {
                    0 => {
                        self.default_jungle_forester_dialogue(player, n, -1).await;
                    }
                    1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | -1 => {
                        self.legends_quest_jungle_forester_dialogue(player, n, -1).await;
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn legends_quest_jungle_forester_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::JUNGLE_FORESTER.id() {
                if c_id == -1 {
                    match player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) {
                        1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | -1 => {
                            Functions::npcsay(player, n, &arr!([s("Hello friend, you're a long way from civilisation!")])).await;
                            let opt: i32 = Functions::multi_3(player, n, &arr!([s("How do I get into the Kharazi jungle?"), s("What do you do here?"), s("Have you seen any natives in the jungle?")])).await;
                            if opt == 0 {
                                self.legends_quest_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPCLegendsQuest::KHARAZI_JUNGLE).await;
                            } else if opt == 1 {
                                self.legends_quest_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPCLegendsQuest::WHAT_DO_YOU_DO_HERE).await;
                            } else if opt == 2 {
                                self.legends_quest_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPCLegendsQuest::NATIVES_IN_THE_JUNGLE).await;
                            }
                        }
                        _ => {}
                    }
                }
                match c_id {
                    JungleForesterJungleForesterNPCLegendsQuest::WHAT_DO_YOU_DO_HERE => {
                        Functions::npcsay(player, n, &arr!([s("I'm a forester, and I specialise in exotic woods. "), s("I've not managed to penetrate the Kharazi jungle very far,"), s("but I have found some interesting specimens of trees."), s("If you do happen to get into the Kharazi jungle, do come and let me know."), s("I'd love to be able to safely navigate my own way in and out.")])).await;
                        let menu: i32 = Functions::multi_3(player, n, &arr!([s("How do I get into the Kharazi jungle?"), s("Have you seen any natives in the jungle?"), s("Ok thanks")])).await;
                        if menu == 0 {
                            self.legends_quest_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPCLegendsQuest::KHARAZI_JUNGLE).await;
                        } else if menu == 1 {
                            self.legends_quest_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPCLegendsQuest::NATIVES_IN_THE_JUNGLE).await;
                        } else if menu == 2 {
                            self.legends_quest_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPCLegendsQuest::OK_THANKS).await;
                        }
                    }
                    JungleForesterJungleForesterNPCLegendsQuest::NATIVES_IN_THE_JUNGLE => {
                        Functions::npcsay(player, n, &arr!([s("Well, I've heard some funny sounds..."), s("And I think I've seen a native...but I'm not sure"), s("They generally don't like to be seen I guess..."), s("But I found an item that you might be interested in."), s("You swing it above your head and it makes a strange sound,"), s("it seems to attract their attention.")])).await;
                        let opt: i32 = Functions::multi_3(player, n, &arr!([s("Can I have the item please?"), s("How do I get into the jungle?"), s("Ok thanks")])).await;
                        if opt == 0 {
                            Functions::npcsay(player, n, &arr!([s("Well, I wish I could give it to you."), s("However, I have grown fond of it."), s("And it may help me incase I get lost in the jungle.")])).await;
                            let opt3: i32 = Functions::multi_3(player, n, &arr!([s("Will you trade something for it?"), s("Ok thanks")])).await;
                            if opt3 == 0 {
                                Functions::npcsay(player, n, &arr!([s("Well, if you have something interesting, let me have a look at it"), s("and I'll offer you something in return..."), s("OK, I have to go now, but it's been nice talking with you.")])).await;
                            } else if opt3 == 1 {
                                self.legends_quest_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPCLegendsQuest::OK_THANKS).await;
                            }
                        } else if opt == 1 {
                            self.legends_quest_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPCLegendsQuest::KHARAZI_JUNGLE).await;
                        } else if opt == 2 {
                            self.legends_quest_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPCLegendsQuest::OK_THANKS).await;
                        }
                    }
                    JungleForesterJungleForesterNPCLegendsQuest::KHARAZI_JUNGLE => {
                        Functions::npcsay(player, n, &arr!([s("Well, I've not managed it yet, "), s("But I heard that someone managed to find a way in.."), s("But they only just managed to to escape the jungle with their lives."), s("Apparently he was on a mission to map the area."), s("How foolish is that?")])).await;
                        let option: i32 = Functions::multi_3(player, n, &arr!([s("Well, in fact I plan to map that area myself."), s("Are you calling me foolish?"), s("What do you do here?"), s("Have you seen any natives in the jungle?"), s("Ok thanks")])).await;
                        if option == 0 {
                            Functions::mes(&arr!([s("The forester looks very interested..")]));
                            Functions::delay_1(2).await;
                            Functions::npcsay(player, n, &arr!([s("Oh, well, that sounds quite good actually..."), s("Sorry if I sounded rude before, it just didn't seem like a good idea to me."), s("I guess I just wouldn't want to do it myself."), s("But a map of that area would certainly be a big task."), s("And it would certainly be very useful...")])).await;
                            Functions::mes(&arr!([s("The forester looks very thoughtfull")]));
                            Functions::delay().await;
                            Functions::npcsay(player, n, &arr!([s("Hey, if you manage to complete it, be sure to let me take a look!"), s("Well, best of luck with it, I'm sure you're going to need it.")])).await;
                            let opt2: i32 = Functions::multi_3(player, n, &arr!([s("Do you have any other tips about the Kharazi jungle?"), s("Have you seen any natives in the jungle?"), s("Ok thanks")])).await;
                            if opt2 == 0 {
                                Functions::npcsay(player, n, &arr!([s("Not really, but I would say be careful, it's a dangerous place."), s("And good luck.")])).await;
                            } else if opt2 == 1 {
                                self.legends_quest_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPCLegendsQuest::NATIVES_IN_THE_JUNGLE).await;
                            } else if opt2 == 2 {
                                self.legends_quest_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPCLegendsQuest::OK_THANKS).await;
                            }
                        } else if option == 1 {
                            Functions::npcsay(player, n, &arr!([s("No, of course not..."), s("Sorry, I have to be on myway...")])).await;
                        } else if option == 2 {
                            self.legends_quest_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPCLegendsQuest::WHAT_DO_YOU_DO_HERE).await;
                        } else if option == 3 {
                            self.legends_quest_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPCLegendsQuest::NATIVES_IN_THE_JUNGLE).await;
                        } else if option == 4 {
                            self.legends_quest_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPCLegendsQuest::OK_THANKS).await;
                        }
                    }
                    JungleForesterJungleForesterNPCLegendsQuest::MAKE_A_COPY => {
                        Functions::npcsay(player, n, &arr!([s("Many thanks friend.")])).await;
                        Functions::mes(&arr!([s("The Jungle Forester takes out some parchment and some charcoal.")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("He studiously renders another copy of your map.")]));
                        Functions::delay_1(2).await;
                        Functions::npcsay(player, n, &arr!([s("Many thanks friend.")])).await;
                        Functions::mes(&arr!([s("He takes out a strange looking object and hands it to you.")]));
                        Functions::delay_1(2).await;
                        Functions::npcsay(player, n, &arr!([s("Here, I won't be needing this any longer, and it may help you."), s("Whenever I've used it before, it attracted the attention of jungle natives.")])).await;
                        Functions::give(player, ItemId::BULL_ROARER.id(), 1);
                    }
                    JungleForesterJungleForesterNPCLegendsQuest::OK_THANKS => {
                        Functions::npcsay(player, n, &arr!([s("You're welcome!"), s("See you around...")])).await;
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn default_jungle_forester_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::JUNGLE_FORESTER.id() {
                if c_id == -1 {
                    Functions::npcsay(player, n, &arr!([s("Hello friend, you're a long way from civilisation!")])).await;
                    let menu: i32 = Functions::multi_3(player, n, &arr!([s("What do you do here?"), s("How do I get into the jungle?"), s("Who are you?")])).await;
                    if menu == 0 {
                        self.default_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPC::WHAT_DO_YOU_DO_HERE).await;
                    } else if menu == 1 {
                        self.default_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPC::KHARAZI_JUNGLE).await;
                    } else if menu == 2 {
                        self.default_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPC::WHO_ARE_YOU).await;
                    }
                }
                match c_id {
                    JungleForesterJungleForesterNPC::WHAT_DO_YOU_DO_HERE => {
                        Functions::npcsay(player, n, &arr!([s("I'm a forester, and I specialise in exotic woods. "), s("I've not managed to penetrate the Kharazi jungle very far,"), s("but I have found some interesting specimens of trees."), s("If you do happen to get into the Kharazi jungle, do come and let me know."), s("I'd love to be able to safely navigate my own way in and out.")])).await;
                        let menu: i32 = Functions::multi_3(player, n, &arr!([s("Who are you?"), s("How do I get into the Kharazi jungle?"), s("Ok thanks")])).await;
                        if menu == 0 {
                            self.default_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPC::WHO_ARE_YOU).await;
                        } else if menu == 1 {
                            self.default_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPC::KHARAZI_JUNGLE).await;
                        } else if menu == 2 {
                            self.default_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPC::OK_THANKS).await;
                        }
                    }
                    JungleForesterJungleForesterNPC::WHO_ARE_YOU => {
                        Functions::npcsay(player, n, &arr!([s("I'm a jungle forester,"), s("Names mean little in this part of the world.")])).await;
                        let sub_menu: i32 = Functions::multi_3(player, n, &arr!([s("What do you do here?"), s("How do I get into the Kharazi jungle?")])).await;
                        if sub_menu == 0 {
                            self.default_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPC::WHAT_DO_YOU_DO_HERE).await;
                        } else if sub_menu == 1 {
                            self.default_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPC::KHARAZI_JUNGLE).await;
                        }
                    }
                    JungleForesterJungleForesterNPC::KHARAZI_JUNGLE => {
                        Functions::npcsay(player, n, &arr!([s("Well, I've not managed it yet, "), s("But I heard that someone managed to find a way in.."), s("But they only just managed to to escape the jungle with their lives."), s("Apparently he was on a mission to map the area."), s("How foolish is that?")])).await;
                        let sub_menu2: i32 = Functions::multi_4(player, n, false, &arr!([s("So someone managed to get into the Kharazi Jungle?"), s("What do you do here?"), s("Ok thanks")])).await;
                        if sub_menu2 == 0 {
                            Functions::say_3(player, n, &arr!([s("So someone managed to get into the Jungle?")])).await;
                            Functions::npcsay(player, n, &arr!([s("Yes, he said he was from some place...near the Barbarian outpost."), s("Mentioned something about a legend ?"), s("It meant nothing to me though.")])).await;
                            let sub_menu3: i32 = Functions::multi_4(player, n, false, &arr!([s("How do I get into the jungle?"), s("What do you do here?"), s("Ok thanks")])).await;
                            if sub_menu3 == 0 {
                                Functions::say_3(player, n, &arr!([s("How do I get into the Kharazi jungle?")])).await;
                                self.default_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPC::KHARAZI_JUNGLE).await;
                            } else if sub_menu3 == 1 {
                                Functions::say_3(player, n, &arr!([s("What do you do here?")])).await;
                                self.default_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPC::WHAT_DO_YOU_DO_HERE).await;
                            } else if sub_menu3 == 2 {
                                Functions::say_3(player, n, &arr!([s("Ok thanks")])).await;
                                self.default_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPC::OK_THANKS).await;
                            }
                        } else if sub_menu2 == 1 {
                            Functions::say_3(player, n, &arr!([s("What do you do here?")])).await;
                            self.default_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPC::WHAT_DO_YOU_DO_HERE).await;
                        } else if sub_menu2 == 2 {
                            Functions::say_3(player, n, &arr!([s("Ok thanks")])).await;
                            self.default_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPC::OK_THANKS).await;
                        }
                    }
                    JungleForesterJungleForesterNPC::OK_THANKS => {
                        Functions::npcsay(player, n, &arr!([s("You're welcome!"), s("See you around...")])).await;
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn block_use_npc(&self, player: &Player, n: &Npc, item: &Item) -> bool {
        return n.get_id() == NpcId::JUNGLE_FORESTER.id() && item.get_catalog_id() == ItemId::RADIMUS_SCROLLS_COMPLETE.id();
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, n: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::JUNGLE_FORESTER.id() && item.get_catalog_id() == ItemId::RADIMUS_SCROLLS_COMPLETE.id() {
                player.message(&s("You show the completed map of Kharazi Jungle to the Forester."));
                if player.get_carried_items().has_catalog_id_2(ItemId::BULL_ROARER.id(), &Optional::<Option<bool>>::empty()) {
                    Functions::npcsay(player, n, &arr!([s("It's a great map, thanks for letting me take a copy!"), s("It has helped me out a number of times now.")])).await;
                    return;
                }
                Functions::npcsay(player, n, &arr!([s("*Gasp*")])).await;
                player.message(&s("The jungle forester looks speechless."));
                Functions::npcsay(player, n, &arr!([s("This is very impressive!"), s("I'm amazed, it's just great!"), s("Do you mind if I make a copy of it, and I'll give you an item in return.")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("Yes, go ahead make a copy!"), s("What will you give me in return?"), s("Sorry, I must complete my quest.")])).await;
                if menu == 0 {
                    self.legends_quest_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPCLegendsQuest::MAKE_A_COPY).await;
                } else if menu == 1 {
                    Functions::npcsay(player, n, &arr!([s("Well, I can offer you this?")])).await;
                    Functions::mes(&arr!([s("The Jungle Forester takes out a strange looking object.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("It looks like a wooden pole, with string attached to one end.")]));
                    Functions::delay_1(2).await;
                    player.message(&s("And at the other end of the string is shaped piece of wood."));
                    Functions::npcsay(player, n, &arr!([s("If you swing this above your head, it makes a strange sound."), s("I noticed that it attracts the attention of the natives."), s("Is it a deal? Can I make a copy of your map?")])).await;
                    let opt: i32 = Functions::multi_3(player, n, &arr!([s("Yes, go ahead make a copy!"), s("Sorry, I must complete my quest.")])).await;
                    if opt == 0 {
                        self.legends_quest_jungle_forester_dialogue(player, n, JungleForesterJungleForesterNPCLegendsQuest::MAKE_A_COPY).await;
                    } else if opt == 1 {
                        Functions::npcsay(player, n, &arr!([s("Very well friend, I understand, I must be on my way as well.")])).await;
                        player.message(&s("The Jungle Forester seems a bit annoyed...and wanders off."));
                    }
                } else if menu == 2 {
                    Functions::npcsay(player, n, &arr!([s("Very well friend, I understand, I must be on my way as well.")])).await;
                    player.message(&s("The Jungle Forester seems a bit annoyed...and wanders off."));
                }
            }
        })
    }
}

class! {
    pub JungleForesterJungleForesterNPCLegendsQuest(JungleForesterJungleForesterNPCLegendsQuestFields): Obj, "com.openrsc.server.plugins.authentic.npcs.shilo.JungleForester$JungleForesterNPC_LegendsQuest" [] {
        outer: JungleForester,
    }
    methods {
    }
}

impl JungleForesterJungleForesterNPCLegendsQuest {
    pub const WHAT_DO_YOU_DO_HERE: i32 = 0;
    pub const WHO_ARE_YOU: i32 = 1;
    pub const KHARAZI_JUNGLE: i32 = 2;
    pub const NATIVES_IN_THE_JUNGLE: i32 = 3;
    pub const MAKE_A_COPY: i32 = 4;
    pub const OK_THANKS: i32 = 5;
    pub fn new(outer: &JungleForester) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}

class! {
    pub JungleForesterJungleForesterNPC(JungleForesterJungleForesterNPCFields): Obj, "com.openrsc.server.plugins.authentic.npcs.shilo.JungleForester$JungleForesterNPC" [] {
        outer: JungleForester,
    }
    methods {
    }
}

impl JungleForesterJungleForesterNPC {
    pub const WHAT_DO_YOU_DO_HERE: i32 = 0;
    pub const WHO_ARE_YOU: i32 = 1;
    pub const KHARAZI_JUNGLE: i32 = 2;
    pub const OK_THANKS: i32 = 3;
    pub fn new(outer: &JungleForester) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
