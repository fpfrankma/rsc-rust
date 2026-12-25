// Translated from com.openrsc.server.plugins.authentic.npcs.dwarvenmine.Thordur by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Thordur(ThordurFields): Obj, "com.openrsc.server.plugins.authentic.npcs.dwarvenmine.Thordur" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Thordur::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Thordur::of(this).block_talk_npc(player, n);
    }
}

impl Thordur {
    pub const WANTED_SAY_HI: i32 = 0;
    pub const WHO_ARE_YOU: i32 = 1;
    pub const LIKE_IT_HERE: i32 = 2;
    pub const WHAT_DO_YOU_DO: i32 = 3;
    pub const NICE_TO_MEET_YOU: i32 = 4;
    pub const PRISON_BAD_PLAYERS: i32 = 5;
    pub const CAN_I_VISIT: i32 = 6;
    pub const HAVE_TO_GO: i32 = 7;
    pub const CAN_I_BUY_IT: i32 = 8;
    pub const BE_RIGHT_BACK: i32 = 9;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([s("Hello")])).await;
            Functions::npcsay(player, n, &arr!([s("Hello adventurer"), s("What brings you to this place?")])).await;
            let opts: i32 = Functions::multi_3(player, n, &arr!([s("I just wanted to come by and say Hi"), s("Who are you?"), s("Do you like it here?")])).await;
            if opts == 0 {
                self.thordur_dialogue(player, n, Thordur::WANTED_SAY_HI).await;
            } else if opts == 1 {
                self.thordur_dialogue(player, n, Thordur::WHO_ARE_YOU).await;
            } else if opts == 2 {
                self.thordur_dialogue(player, n, Thordur::LIKE_IT_HERE).await;
            }
        })
    }
    pub fn thordur_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            match c_id {
                Thordur::WANTED_SAY_HI => {
                    Functions::npcsay(player, n, &arr!([s("Well hello there")])).await;
                }
                Thordur::WHO_ARE_YOU => {
                    Functions::npcsay(player, n, &arr!([s("I am Thordur though names don't mean much")])).await;
                    let opts: i32 = Functions::multi_3(player, n, &arr!([s("So what do you do"), s("Do you like it here?"), s("Nice to meet you")])).await;
                    if opts == 0 {
                        self.thordur_dialogue(player, n, Thordur::WHAT_DO_YOU_DO).await;
                    } else if opts == 1 {
                        self.thordur_dialogue(player, n, Thordur::LIKE_IT_HERE).await;
                    } else if opts == 2 {
                        self.thordur_dialogue(player, n, Thordur::NICE_TO_MEET_YOU).await;
                    }
                }
                Thordur::LIKE_IT_HERE => {
                    Functions::npcsay(player, n, &arr!([s("Yes, its nice and quiet"), s("I get visitors once in a while"), s("this place is home to me")])).await;
                    let opts1: i32 = Functions::multi_3(player, n, &arr!([s("Visitors? what do you do?"), s("Nice to meet you")])).await;
                    if opts1 == 0 {
                        self.thordur_dialogue(player, n, Thordur::WHAT_DO_YOU_DO).await;
                    } else if opts1 == 1 {
                        self.thordur_dialogue(player, n, Thordur::NICE_TO_MEET_YOU).await;
                    }
                }
                Thordur::WHAT_DO_YOU_DO => {
                    Functions::npcsay(player, n, &arr!([s("I run a tourist attraction called the Black Hole")])).await;
                    let opts2: i32 = Functions::multi_3(player, n, &arr!([s("Oooh fancy, tell me more"), s("You mean like the prison where bad players are sent?"), s("Sounds good, how can I visit it?")])).await;
                    if opts2 == 0 {
                        Functions::npcsay(player, n, &arr!([s("Well back in the day players tried"), s("to play unfairly and get advantage over other"), s("players, so moderators would trap them in the void space,"), s("often refered as the Black Hole")])).await;
                        self.thordur_dialogue(player, n, Thordur::PRISON_BAD_PLAYERS).await;
                    } else if opts2 == 1 {
                        self.thordur_dialogue(player, n, Thordur::PRISON_BAD_PLAYERS).await;
                    } else if opts2 == 2 {
                        self.thordur_dialogue(player, n, Thordur::CAN_I_VISIT).await;
                    }
                }
                Thordur::NICE_TO_MEET_YOU => {
                    Functions::npcsay(player, n, &arr!([s("Nice to meet you too")])).await;
                }
                Thordur::PRISON_BAD_PLAYERS => {
                    Functions::npcsay(player, n, &arr!([s("The prison used to be an old style of prisoning players"), s("who abused the rules"), s("Nowadays they use other methods"), s("My place allows players experience the void, allowing them"), s("to make it back here")])).await;
                    let opts3: i32 = Functions::multi_3(player, n, &arr!([s("I see, so can I visit the Black Hole"), s("I have to go")])).await;
                    if opts3 == 0 {
                        self.thordur_dialogue(player, n, Thordur::CAN_I_VISIT).await;
                    } else if opts3 == 1 {
                        self.thordur_dialogue(player, n, Thordur::HAVE_TO_GO).await;
                    }
                }
                Thordur::CAN_I_VISIT => {
                    Functions::npcsay(player, n, &arr!([s("You will need a special disk that allows you to get there"), s("and when you want to come back just spin it")])).await;
                    let opts4: i32 = Functions::multi_3(player, n, &arr!([s("So about this disk, can I buy it?"), s("I'll be right back")])).await;
                    if opts4 == 0 {
                        self.thordur_dialogue(player, n, Thordur::CAN_I_BUY_IT).await;
                    } else if opts4 == 1 {
                        self.thordur_dialogue(player, n, Thordur::BE_RIGHT_BACK).await;
                    }
                }
                Thordur::HAVE_TO_GO => {
                    Functions::npcsay(player, n, &arr!([s("Ok, have a nice day")])).await;
                }
                Thordur::CAN_I_BUY_IT => {
                    Functions::npcsay(player, n, &arr!([s("I sell the disks for 10 coins"), s("Would you like to buy one?")])).await;
                    let opts5: i32 = Functions::multi_3(player, n, &arr!([s("Yes please"), s("No thankyou")])).await;
                    if opts5 == 0 {
                        if !Functions::ifheld_3(player, ItemId::COINS.id(), 10) {
                            Functions::say_3(player, n, &arr!([s("Oh dear I don't actually seem to have enough money")])).await;
                        } else {
                            player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 10));
                            Functions::give(player, ItemId::DISK_OF_RETURNING.id(), 1);
                            player.message(&s("Thordur hands you a special disk"));
                            Functions::delay_1(2).await;
                            Functions::say_3(player, n, &arr!([s("Thank you")])).await;
                            Functions::npcsay(player, n, &arr!([s("If you ever happen to lose the disk whilst being in the Black Hole,"), s("the magical pool on the other side will allow you"), s("to safely return here")])).await;
                        }
                    } else if opts5 == 1 {
                    }
                }
                Thordur::BE_RIGHT_BACK => {
                    Functions::npcsay(player, n, &arr!([s("Ok")])).await;
                }
                _ => {}
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::THORDUR.id();
    }
}
