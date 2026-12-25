// Translated from com.openrsc.server.plugins.authentic.npcs.draynor.Ned by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Ned(NedFields): Obj, "com.openrsc.server.plugins.authentic.npcs.draynor.Ned" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Ned::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Ned::of(this).on_talk_npc(player, n);
    }
}

impl Ned {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::NED.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Why hello there, me friends call me Ned"), s("I was a man of the sea, but its past me now"), s("Could I be making or selling you some Rope?")])).await;
            let mut menu: Array<Str> = arr!([s("Yes, I would like some Rope"), s("No thanks Ned, I don't need any")]);
            if player.get_quest_stage(ServerConstantsQuests::DRAGON_SLAYER) == 2 && !player.get_cache().has_key(&s("ned_hired")) {
                if player.get_quest_stage(ServerConstantsQuests::PRINCE_ALI_RESCUE) == 2 {
                    menu = arr!([s("You're a sailor? Could you take me to the Isle of Crandor"), s("Yes, I would like some Rope"), s("Ned, could you make other things from wool?"), s("No thanks Ned, I don't need any")]);
                    let choice: i32 = Functions::multi_3(player, n, &menu).await;
                    self.make_choice(player, n, choice).await;
                } else {
                    menu = arr!([s("You're a sailor? Could you take me to the Isle of Crandor"), s("Yes, I would like some Rope"), s("No thanks Ned, I don't need any")]);
                    let choice: i32 = Functions::multi_3(player, n, &menu).await;
                    if choice >= 2 {
                        self.make_choice(player, n, 3).await;
                    } else {
                        self.make_choice(player, n, choice).await;
                    }
                }
            } else if player.get_quest_stage(ServerConstantsQuests::PRINCE_ALI_RESCUE) == 2 {
                menu = arr!([s("Yes, I would like some Rope"), s("Ned, could you make other things from wool?"), s("No thanks Ned, I don't need any")]);
                let choice: i32 = Functions::multi_3(player, n, &menu).await;
                if choice >= 0 {
                    self.make_choice(player, n, choice + 1).await;
                }
            } else {
                let choice: i32 = Functions::multi_3(player, n, &menu).await;
                if choice == 0 {
                    self.make_choice(player, n, 1).await;
                } else if choice == 1 {
                    self.make_choice(player, n, 3).await;
                }
            }
        })
    }
    pub fn make_choice<'a>(&'a self, player: &'a Player, n: &'a Npc, option: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if option == 0 {
                Functions::npcsay(player, n, &arr!([s("Well I was a sailor"), s("I've not been able to get work at sea these days though"), s("They say I am too old")])).await;
                Functions::mes(&arr!([s("There is a wistfull look in Ned's eyes")]));
                Functions::delay_1(3).await;
                Functions::npcsay(player, n, &arr!([s("I miss those days"), s("If you could get me a ship I would take you anywhere")])).await;
                if player.get_cache().has_key(&s("ship_fixed")) {
                    Functions::say_3(player, n, &arr!([s("As it happens I do have a ship ready to sail")])).await;
                    Functions::npcsay(player, n, &arr!([s("That'd be grand, where is it")])).await;
                    Functions::say_3(player, n, &arr!([s("It's called the Lumbridge Lady and it's docked in Port Sarim")])).await;
                    Functions::npcsay(player, n, &arr!([s("I'll go right over there and check her out then"), s("See you over there")])).await;
                    player.get_cache().store(&s("ned_hired"), Some(true));
                } else {
                    Functions::say_3(player, n, &arr!([s("I will work on finding a sea worthy ship then")])).await;
                }
            } else if option == 1 {
                Functions::npcsay(player, n, &arr!([s("Well, I can sell you some rope for 15 coins"), s("Or I can be making you some if you gets me 4 balls of wool"), s("I strands them together I does, makes em strong")])).await;
                let mut choice: i32 = 0;
                if !Functions::ifheld_3(player, ItemId::BALL_OF_WOOL.id(), 4) {
                    choice = Functions::multi_4(player, n, false, &arr!([s("Okay, please sell me some Rope"), s("Thats a little more than I want to pay"), s("I will go and get some wool")])).await;
                } else {
                    choice = Functions::multi_4(player, n, false, &arr!([s("Okay, please sell me some Rope"), s("Thats a little more than I want to pay"), s("I have some balls of wool. could you make me some Rope?")])).await;
                }
                if choice == 0 {
                    if player.get_carried_items().get_inventory().count_id(ItemId::COINS.id()) < 15 {
                        player.message(&s("You Don't have enough coins to buy any rope!"));
                    } else {
                        Functions::say_3(player, n, &arr!([s("Okay, please sell me some Rope")])).await;
                        player.message(&s("You hand Ned 15 coins"));
                        Functions::npcsay(player, n, &arr!([s("There you go, finest rope in Runescape")])).await;
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::ROPE.id()));
                        player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 15));
                        player.message(&s("Ned gives you a coil of rope"));
                    }
                } else if choice == 1 {
                    Functions::say_3(player, n, &arr!([s("Thats a little more than I want to pay")])).await;
                    Functions::npcsay(player, n, &arr!([s("Well, if you ever need rope. thats the price. sorry"), s("An old sailor needs money for a little drop o rum.")])).await;
                } else if choice == 2 {
                    if !Functions::ifheld_3(player, ItemId::BALL_OF_WOOL.id(), 4) {
                        Functions::say_3(player, n, &arr!([s("I will go and get some wool")])).await;
                        Functions::npcsay(player, n, &arr!([s("Aye, you do that"), s("Remember, it takes 4 balls of wool to make strong rope")])).await;
                    } else {
                        Functions::say_3(player, n, &arr!([s("I have some balls of wool. could you make me some Rope?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Sure I can.")])).await;
                        for i in 0..4 {
                            player.get_carried_items().remove(&Item::new(ItemId::BALL_OF_WOOL.id()));
                        }
                        player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::ROPE.id(), 1));
                    }
                }
            } else if option == 2 {
                Functions::npcsay(player, n, &arr!([s("I am sure I can. What are you thinking of?")])).await;
                let wool_menu: i32 = Functions::multi_3(player, n, &arr!([s("Could you knit me a sweater?"), s("How about some sort of a wig?"), s("Could you repair the arrow holes in the back of my shirt?")])).await;
                if wool_menu == 0 {
                    Functions::npcsay(player, n, &arr!([s("Do I look like a member of a sewing circle?"), s("Be off wi' you, I have fought monsters that would turn your hair blue"), s("I don't need to be laughed at just 'cos I am getting a bit old")])).await;
                } else if wool_menu == 1 {
                    Functions::npcsay(player, n, &arr!([s("Well... Thats an interesting thought"), s("yes, I think I could do something"), s("Give me 3 balls of wool and I might be able to do it")])).await;
                    if player.get_carried_items().get_inventory().count_id(ItemId::BALL_OF_WOOL.id()) >= 3 {
                        let choice: i32 = Functions::multi_3(player, n, &arr!([s("I have that now. Please, make me a wig"), s("I will come back when I need you to make me one")])).await;
                        if choice == 0 {
                            Functions::npcsay(player, n, &arr!([s("Okay, I will have a go.")])).await;
                            Functions::mes(&arr!([s("You hand Ned 3 balls of wool")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("Ned works with the wool. His hands move with a speed you couldn't imagine")]));
                            Functions::delay_1(3).await;
                            for i in 0..3 {
                                player.get_carried_items().remove(&Item::new(ItemId::BALL_OF_WOOL.id()));
                            }
                            Functions::npcsay(player, n, &arr!([s("Here you go, hows that for a quick effort? Not bad I think!")])).await;
                            player.message(&s("Ned gives you a pretty good wig"));
                            Functions::give(player, ItemId::WOOL_WIG.id(), 1);
                            Functions::say_3(player, n, &arr!([s("Thanks Ned, theres more to you than meets the eye")])).await;
                        } else if choice == 1 {
                            Functions::npcsay(player, n, &arr!([s("Well, it sounds like a challenge"), s("come to me if you need one")])).await;
                        }
                    } else {
                        Functions::say_3(player, n, &arr!([s("great, I will get some. I think a wig would be useful")])).await;
                    }
                } else if wool_menu == 2 {
                    Functions::npcsay(player, n, &arr!([s("Ah yes, its a tough world these days"), s("Theres a few brave enough to attack from 10 metres away")])).await;
                    player.message(&s("Ned pulls out a needle and attacks your shirt"));
                    Functions::npcsay(player, n, &arr!([s("There you go, good as new")])).await;
                    Functions::say_3(player, n, &arr!([s("Thanks Ned, maybe next time they will attack me face to face")])).await;
                }
            } else if option == 3 {
                Functions::npcsay(player, n, &arr!([s("Well, old Neddy is always here if you do"), s("Tell your friends, I can always be using the business")])).await;
            }
        })
    }
}
