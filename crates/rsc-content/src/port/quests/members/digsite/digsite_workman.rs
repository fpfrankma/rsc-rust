// Translated from com.openrsc.server.plugins.authentic.quests.members.digsite.DigsiteWorkman by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DigsiteWorkman(DigsiteWorkmanFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.digsite.DigsiteWorkman" [TalkNpcTrigger, UseNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| DigsiteWorkman::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| DigsiteWorkman::of(this).on_talk_npc(player, n);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, n, item| DigsiteWorkman::of(this).block_use_npc(player, n, item);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, n, item| DigsiteWorkman::of(this).on_use_npc(player, n, item);
    }
}

impl DigsiteWorkman {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::WORKMAN.id() || n.get_id() == NpcId::WORKMAN_UNDERGROUND.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::WORKMAN.id() {
                match player.get_quest_stage(ServerConstantsQuests::DIGSITE) {
                    -1 => {
                        Functions::say_3(player, n, &arr!([s("Hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("Ah it's the great archaeologist!"), s("Congratulations on your discovery")])).await;
                    }
                    0 | 1 | 2 | 3 | 4 | 5 | 6 => {
                        Functions::say_3(player, n, &arr!([s("Hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("Good day, what can I do for you ?")])).await;
                        let menu: i32 = Functions::multi_3(player, n, &arr!([s("What do you do here ?"), s("I'm not sure..."), s("Can I dig around here ?")])).await;
                        if menu == 0 {
                            Functions::npcsay(player, n, &arr!([s("I am involved in various stages of the dig"), s("From the initial investigation to the installation of the mine shafts")])).await;
                            Functions::say_3(player, n, &arr!([s("Oh okay, thanks")])).await;
                        } else if menu == 1 {
                            Functions::npcsay(player, n, &arr!([s("Well, let me know when you are")])).await;
                        } else if menu == 2 {
                            Functions::npcsay(player, n, &arr!([s("You can only use the site you have the appropriate exam level for")])).await;
                            let sub_menu: i32 = Functions::multi_3(player, n, &arr!([s("Appropriate exam level ?"), s("I am already skilled in digging")])).await;
                            if sub_menu == 0 {
                                Functions::npcsay(player, n, &arr!([s("Yes, only persons with the correct certificate of earth sciences can dig here"), s("A level 1 certificate will let you dig in a level 1 site and so on...")])).await;
                                Functions::say_3(player, n, &arr!([s("Oh, okay I understand")])).await;
                            } else if sub_menu == 1 {
                                Functions::npcsay(player, n, &arr!([s("Well that's nice for you..."), s("You can't dig around here without a certificate though")])).await;
                            }
                        }
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::WORKMAN_UNDERGROUND.id() {
                Functions::say_3(player, n, &arr!([s("Hello")])).await;
                Functions::npcsay(player, n, &arr!([s("Well well..."), s("I have a visitor"), s("What are you doing here ?")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("I have been invited to research here"), s("I am not sure really"), s("I'm here to get rich rich rich!")])).await;
                if menu == 0 {
                    Functions::npcsay(player, n, &arr!([s("Indeed you must be someone special to be allowed down here...")])).await;
                    let opt1: i32 = Functions::multi_3(player, n, &arr!([s("Do you know where to find a specimen jar ?"), s("Do you know where to find a chest key")])).await;
                    if opt1 == 0 {
                        Functions::npcsay(player, n, &arr!([s("Hmmm, let me think..."), s("Nope, can't help you there i'm afraid")])).await;
                    } else if opt1 == 1 {
                        Functions::npcsay(player, n, &arr!([s("Yes I might have one...")])).await;
                        let opt2: i32 = Functions::multi_3(player, n, &arr!([s("I don't suppose I could use it ?"), s("Can I buy it from you ?"), s("Hey that's my key!")])).await;
                        if opt2 == 0 {
                            Functions::npcsay(player, n, &arr!([s("Aww, but I need it...")])).await;
                            let opt3: i32 = Functions::multi_3(player, n, &arr!([s("Please"), s("Can I buy it from you ?"), s("Hey that's my key!")])).await;
                            if opt3 == 0 {
                                Functions::npcsay(player, n, &arr!([s("I am not sure about this...")])).await;
                                let opt4: i32 = Functions::multi_3(player, n, &arr!([s("Aww...go on"), s("Can I buy it from you ?"), s("Hey that's my key!")])).await;
                                if opt4 == 0 {
                                    Functions::npcsay(player, n, &arr!([s("Hmmm...well I don't know")])).await;
                                    let opt5: i32 = Functions::multi_3(player, n, &arr!([s("Pretty please!"), s("Can I buy it from you ?"), s("Hey that's my key!")])).await;
                                    if opt5 == 0 {
                                        Functions::npcsay(player, n, &arr!([s("You are trying to change my mind")])).await;
                                        Functions::say_3(player, n, &arr!([s("Of course!")])).await;
                                        let opt6: i32 = Functions::multi_3(player, n, &arr!([s("Pretty please with sugar on top!"), s("Can I buy it from you ?"), s("Hey that's my key!")])).await;
                                        if opt6 == 0 {
                                            Functions::give(player, ItemId::DIGSITE_CHEST_KEY.id(), 1);
                                            Functions::npcsay(player, n, &arr!([s("All right, all right!"), s("Stop begging I can't stand it."), s("Here's the key...take care of it")])).await;
                                            Functions::say_3(player, n, &arr!([s("Thanks")])).await;
                                        } else if opt6 == 1 {
                                            self.can_i_buy_it(player, n).await;
                                        } else if opt6 == 2 {
                                            self.my_key(player, n).await;
                                        }
                                    } else if opt5 == 1 {
                                        self.can_i_buy_it(player, n).await;
                                    } else if opt5 == 2 {
                                        self.my_key(player, n).await;
                                    }
                                } else if opt4 == 1 {
                                    self.can_i_buy_it(player, n).await;
                                } else if opt4 == 2 {
                                    self.my_key(player, n).await;
                                }
                            } else if opt3 == 1 {
                                self.can_i_buy_it(player, n).await;
                            } else if opt3 == 2 {
                                self.my_key(player, n).await;
                            }
                        } else if opt2 == 1 {
                            self.can_i_buy_it(player, n).await;
                        } else if opt2 == 2 {
                            self.my_key(player, n).await;
                        }
                    }
                } else if menu == 1 {
                    Functions::npcsay(player, n, &arr!([s("A miner without a clue - how funny")])).await;
                } else if menu == 2 {
                    Functions::npcsay(player, n, &arr!([s("Oh, well don't forget that wealth and riches isn't everything...")])).await;
                }
            }
        })
    }
    pub fn can_i_buy_it<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Ooo no, I need it!")])).await;
        })
    }
    pub fn my_key<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("You don't think im going to fall for that do you ?"), s("Get lost!")])).await;
        })
    }
    pub fn block_use_npc(&self, player: &Player, n: &Npc, item: &Item) -> bool {
        return n.get_id() == NpcId::WORKMAN.id() && item.get_catalog_id() == ItemId::DIGSITE_SCROLL.id();
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, n: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::WORKMAN.id() && item.get_catalog_id() == ItemId::DIGSITE_SCROLL.id() {
                Functions::say_3(player, n, &arr!([s("Here, have a look at this...")])).await;
                Functions::npcsay(player, n, &arr!([s("I give permission...blah de blah etc...."), s("Okay that's all in order, you may use the mineshafts now"), s("I'll hang onto this scroll shall I ?")])).await;
                Functions::say_3(player, n, &arr!([s("Thanks")])).await;
                player.get_carried_items().remove(&Item::new(ItemId::DIGSITE_SCROLL.id()));
                if !player.get_cache().has_key(&s("digsite_winshaft")) && player.get_quest_stage(ServerConstantsQuests::DIGSITE) == 5 {
                    player.get_cache().store(&s("digsite_winshaft"), Some(true));
                }
            }
        })
    }
}
