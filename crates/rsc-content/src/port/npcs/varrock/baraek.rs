// Translated from com.openrsc.server.plugins.authentic.npcs.varrock.Baraek by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Baraek(BaraekFields): Obj, "com.openrsc.server.plugins.authentic.npcs.varrock.Baraek" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Baraek::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Baraek::of(this).block_talk_npc(player, n);
    }
}

impl Baraek {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let mut menu: i32 = 0;
            let has_fur: bool = player.get_carried_items().has_catalog_id(ItemId::FUR.id());
            let has_wolf_fur: bool = player.get_carried_items().has_catalog_id(ItemId::GREY_WOLF_FUR.id());
            let options: List<Str> = List::<Str>::new();
            let mut start: i32 = 0;
            let mut skip: i32 = 0;
            skip = -1;
            start = 0;
            if self.can_get_info_gang(player) {
                options.add(&s("Can you tell me where I can find the phoenix gang?"));
            } else {
                start = 1;
            }
            options.add(&s("Can you sell me some furs?"));
            options.add(&s("Hello. I am in search of a quest"));
            if has_fur {
                options.add(&s("Would you like to buy my fur?"));
            }
            if has_wolf_fur && player.get_world().get_server().get_config().f().member_world.get() {
                if !has_fur {
                    skip = start + 2;
                }
                options.add(&s("Would you like to buy my grey wolf fur?"));
                options.set(options.index_of(&s("Hello. I am in search of a quest")), &s("Hello I am in search of a quest"));
            }
            let final_options: Array<Str> = Array::<Str>::new(options.size());
            menu = Functions::multi_4(player, n, false, &options.to_array_in(&final_options)).await;
            if menu >= 0 {
                menu += start;
                if menu == skip {
                    menu += 1;
                }
                self.baraek_dialogue(player, n, menu).await;
            }
        })
    }
    pub fn baraek_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, chosen_option: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let mut bargained: bool = false;
            if chosen_option == 0 {
                Functions::say_3(player, n, &arr!([s("Can you tell me where I can find the phoenix gang?")])).await;
                Functions::npcsay(player, n, &arr!([s("Sh Sh, not so loud"), s("You don't want to get me in trouble")])).await;
                Functions::say_3(player, n, &arr!([s("So do you know where they are?")])).await;
                Functions::npcsay(player, n, &arr!([s("I may do"), s("Though I don't want to get into trouble for revealing their hideout"), s("Now if I was say 20 gold coins richer"), s("I may happen to be more inclined to take that sort of risk")])).await;
                let sub_menu: i32 = Functions::multi_3(player, n, &arr!([s("Okay have 20 gold coins"), s("No I don't like things like bribery"), s("Yes I'd like to be 20 gold coins richer too")])).await;
                if sub_menu == 0 {
                    if !Functions::ifheld_3(player, ItemId::COINS.id(), 20) {
                        Functions::say_3(player, n, &arr!([s("Oops. I don't have 20 coins. Silly me.")])).await;
                    } else {
                        player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 20));
                        Functions::npcsay(player, n, &arr!([s("Cheers"), s("Ok to get to the gang hideout"), s("After entering Varrock through the south gate"), s("If you take the first turning east"), s("Somewhere along there is an alleyway to the south"), s("The door at the end of there is the entrance to the phoenix gang"), s("They're operating there under the name of the VTAM corporation"), s("Be careful"), s("The phoenix gang ain't the types to be messed with")])).await;
                        Functions::say_3(player, n, &arr!([s("Thanks")])).await;
                        if player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) == 2 {
                            player.update_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV, 3);
                        }
                    }
                } else if sub_menu == 1 {
                    Functions::npcsay(player, n, &arr!([s("Heh, if you wanna deal with the phoenix gang"), s("They're involved in much worse than a bit of bribery")])).await;
                } else if sub_menu == 2 {
                }
            } else if chosen_option == 1 {
                Functions::say_3(player, n, &arr!([s("Can you sell me some furs?")])).await;
                Functions::npcsay(player, n, &arr!([s("Yeah sure they're 20 gold coins a piece")])).await;
                let mut can_haggle: bool = true;
                let fur_options: List<Str> = List::<Str>::new();
                fur_options.add(&s("Yeah, okay here you go"));
                fur_options.add(&s("20 gold coins thats an outrage"));
                let final_fur_options: Array<Str> = Array::<Str>::new(fur_options.size());
                let opts: i32 = Functions::multi_4(player, n, false, &fur_options.to_array_in(&final_fur_options)).await;
                if opts == 0 {
                    if !Functions::ifheld_3(player, ItemId::COINS.id(), 20) {
                        Functions::say_3(player, n, &arr!([s("Oh dear I don't seem to have enough money")])).await;
                        if can_haggle {
                            Functions::npcsay(player, n, &arr!([s("Well, okay I'll go down to 18 coins")])).await;
                            bargained = true;
                        }
                    } else {
                        Functions::say_3(player, n, &arr!([s("Yeah okay here you go")])).await;
                        player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 20));
                        player.message(&s("You buy a fur from Baraek"));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::FUR.id()));
                    }
                } else if opts == 1 {
                    Functions::say_3(player, n, &arr!([s("20 gold coins that's an outrage")])).await;
                    if !can_haggle {
                        Functions::npcsay(player, n, &arr!([s("Well I can't go any cheaper than that mate"), s("I have a family to feed")])).await;
                        Functions::say_3(player, n, &arr!([s("Ah well never mind")])).await;
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Well, okay I'll go down to 18")])).await;
                        bargained = true;
                    }
                }
            } else if chosen_option == 2 {
                Functions::say_3(player, n, &arr!([s("Hello I am in search of a quest")])).await;
                Functions::npcsay(player, n, &arr!([s("Sorry kiddo, I'm a fur trader not a damsel in distress")])).await;
            } else if chosen_option == 3 {
                Functions::say_3(player, n, &arr!([s("Would you like to buy my fur?")])).await;
                Functions::npcsay(player, n, &arr!([s("Lets have a look at it")])).await;
                player.message(&s("Baraek examines a fur"));
                Functions::npcsay(player, n, &arr!([s("It's not in the best of condition"), s("I guess I could give 12 coins to take it off your hands")])).await;
                let opts: i32 = Functions::multi_3(player, n, &arr!([s("Yeah that'll do"), s("I think I'll keep hold of it actually")])).await;
                if opts == 0 {
                    Functions::mes(&arr!([s("You give Baraek a fur")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("And he gives you twelve coins")]));
                    Functions::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(ItemId::FUR.id()));
                    Functions::give(player, ItemId::COINS.id(), 12);
                } else if opts == 1 {
                    Functions::npcsay(player, n, &arr!([s("Oh ok"), s("Didn't want it anyway")])).await;
                }
            } else if chosen_option == 4 {
                Functions::say_3(player, n, &arr!([s("Would you like to buy my grey wolf fur?")])).await;
                Functions::npcsay(player, n, &arr!([s("Grey wolf fur, now you're talking"), s("Hmm I'll give you 120 per fur, does that sound fair?")])).await;
                let wolfmenu: i32 = Functions::multi_4(player, n, false, &arr!([s("Yep sounds fine"), s("No I almost got my throat torn out by a wolf to get this")])).await;
                if wolfmenu == 0 {
                    Functions::say_3(player, n, &arr!([s("Yep that sounds fine")])).await;
                    let count: i32 = player.get_carried_items().get_inventory().count_id(ItemId::GREY_WOLF_FUR.id());
                    for i in 0..count {
                        player.get_carried_items().remove(&Item::new(ItemId::GREY_WOLF_FUR.id()));
                        Functions::give(player, ItemId::COINS.id(), 120);
                        Functions::delay().await;
                    }
                } else if wolfmenu == 1 {
                    Functions::say_3(player, n, &arr!([s("No I almost got my throat torn out by a wolf to get this")])).await;
                }
            }
            if bargained {
                let sub_opts: i32 = Functions::multi_4(player, n, false, &arr!([s("Okay here you go"), s("No thanks I'll leave it")])).await;
                if sub_opts == 0 {
                    if !Functions::ifheld_3(player, ItemId::COINS.id(), 18) {
                        Functions::say_3(player, n, &arr!([s("Oh dear I don't seem to have enough money")])).await;
                        Functions::npcsay(player, n, &arr!([s("Well I can't go any cheaper than that mate"), s("I have a family to feed")])).await;
                        Functions::say_3(player, n, &arr!([s("Ah well never mind")])).await;
                    } else {
                        Functions::say_3(player, n, &arr!([s("Okay here you go")])).await;
                        player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 18));
                        player.message(&s("You buy a fur from Baraek"));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::FUR.id()));
                    }
                } else if sub_opts == 1 {
                    Functions::say_3(player, n, &arr!([s("No thanks, I'll leave it")])).await;
                    Functions::npcsay(player, n, &arr!([s("It's your loss mate")])).await;
                }
            }
        })
    }
    pub fn can_get_info_gang(&self, player: &Player) -> bool {
        return player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) == 2 || player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) == 3 && !player.get_cache().has_key(&s("arrav_mission"));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::BARAEK.id();
    }
}
