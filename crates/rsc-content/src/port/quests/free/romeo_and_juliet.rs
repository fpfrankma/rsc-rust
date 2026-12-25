// Translated from com.openrsc.server.plugins.authentic.quests.free.RomeoAndJuliet by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub RomeoAndJuliet(RomeoAndJulietFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.RomeoAndJuliet" [QuestInterface, TalkNpcTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| RomeoAndJuliet::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| RomeoAndJuliet::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| RomeoAndJuliet::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| RomeoAndJuliet::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| RomeoAndJuliet::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| RomeoAndJuliet::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| RomeoAndJuliet::of(this).block_talk_npc(player, n);
    }
}

impl RomeoAndJuliet {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::ROMEO_N_JULIET;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Romeo & Juliet");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::ROMEO_N_JULIET().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("You have completed the quest of Romeo and Juliet"));
            let reward: QuestReward = Quest::ROMEO_N_JULIET().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
        })
    }
    pub fn romeo_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            match player.get_quest_stage_questinterface(&self.up()) {
                0 => {
                    Functions::npcsay(player, n, &arr!([s("Juliet, Juliet, Juliet!  Wherefore Art thou?"), s("Kind friend, Have you seen Juliet?"), s("Her and her Father seem to have disappeared")])).await;
                    let choice: i32 = Functions::multi_3(player, n, &arr!([s("Yes, I have seen her"), s("No, but that's girls for you"), s("Can I help find her for you?")])).await;
                    if choice == 0 {
                        Functions::say_3(player, n, &arr!([s("I think it was her. Blond, stressed")])).await;
                        Functions::npcsay(player, n, &arr!([s("Yes, that sounds like her"), s("Please tell her I long to be with her")])).await;
                        let choice2: i32 = Functions::multi_4(player, n, false, &arr!([s("Yes, I will tell her"), s("Sorry, I am too busy. Maybe later?")])).await;
                        if choice2 == 0 {
                            Functions::say_3(player, n, &arr!([s("Yes, I will tell her how you feel")])).await;
                            Functions::npcsay(player, n, &arr!([s("You are the saviour of my heart, thank you.")])).await;
                            Functions::say_3(player, n, &arr!([s("err, yes. Ok. Thats.... nice. ")])).await;
                            player.update_quest_stage_questinterface_int(&self.up(), 1);
                        } else if choice2 == 1 {
                            Functions::say_3(player, n, &arr!([s("Sorry, I am too busy. Maybe later?")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well if you do find her, I would be most grateful")])).await;
                        }
                    } else if choice == 1 {
                        Functions::npcsay(player, n, &arr!([s("Not my dear Juliet. She is different"), s("Could you find her for me?"), s("Please tell her I long to be with her")])).await;
                        let choice3: i32 = Functions::multi_3(player, n, &arr!([s("Yes, I will tell her how you feel"), s("I can't, it sounds like work to me")])).await;
                        if choice3 == 0 {
                            Functions::npcsay(player, n, &arr!([s("You are the saviour of my heart, thank you.")])).await;
                            Functions::say_3(player, n, &arr!([s("err, yes. Ok. Thats.... nice. ")])).await;
                            player.update_quest_stage_questinterface_int(&self.up(), 1);
                        } else if choice3 == 1 {
                            Functions::npcsay(player, n, &arr!([s("Well, I guess you are not the romantic type"), s("Goodbye")])).await;
                        }
                    } else if choice == 2 {
                        Functions::npcsay(player, n, &arr!([s("Oh would you? That would be wonderful!"), s("Please tell her I long to be with her")])).await;
                        Functions::say_3(player, n, &arr!([s("Yes, I will tell her how you feel")])).await;
                        Functions::npcsay(player, n, &arr!([s("You are the saviour of my heart, thank you.")])).await;
                        Functions::say_3(player, n, &arr!([s("err, yes. Ok. Thats.... nice. ")])).await;
                        player.update_quest_stage_questinterface_int(&self.up(), 1);
                    }
                }
                1 => {
                    Functions::npcsay(player, n, &arr!([s("Please find my Juliet. I am so, so sad")])).await;
                }
                2 => {
                    let count: i32 = self.message_count(player);
                    if count < 2 {
                        Functions::say_3(player, n, &arr!([s("Romeo, I have a message from Juliet")])).await;
                    } else if count < 3 {
                        Functions::say_3(player, n, &arr!([s("Romeo, I have a message from Juliet"), s("Except that I seem to have lost it")])).await;
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Ah, it seems that you can deliver a message after all"), s("My faith in you is restored!")])).await;
                    }
                    player.message(&s("You pass Juliet's message to Romeo"));
                    player.get_carried_items().remove(&Item::new(ItemId::MESSAGE.id()));
                    Functions::npcsay(player, n, &arr!([s("Tragic news. Her father is opposing our marriage"), s("If her father sees me, he will kill me"), s("I dare not go near his lands"), s("She says Father Lawrence can help us"), s("Please find him for me. Tell him of our plight")])).await;
                    player.update_quest_stage(self.get_quest_id(), 3);
                    player.get_cache().remove(&s("romeo_juliet_msgs"));
                }
                3 => {
                    Functions::npcsay(player, n, &arr!([s("Please friend, how goes our quest?"), s("Father Lawrence must be told. only he can help")])).await;
                }
                4 => {
                    Functions::npcsay(player, n, &arr!([s("Did you find the Father? What did he suggest?")])).await;
                    let menu: i32 = Functions::multi_3(player, n, &arr!([s("He sent me to the apothecary"), s("He seems keen for you to marry Juliet")])).await;
                    if menu == 0 {
                        Functions::npcsay(player, n, &arr!([s("I know him. He lives near the town square"), s("the small house behind the sloped building"), s("Good luck")])).await;
                    } else if menu == 1 {
                        Functions::npcsay(player, n, &arr!([s("I think he wants some peace. He was our messenger"), s("before you were kind enough to help us")])).await;
                    }
                }
                5 => {
                    Functions::npcsay(player, n, &arr!([s("I hope the potion is near ready"), s("It is the last step for the great plan"), s("I hope I will be with my dear one soon")])).await;
                }
                6 => {
                    Functions::npcsay(player, n, &arr!([s("Ah, you have the potion. I was told what to do by the good Father"), s("Better get it to Juliet. She knows what is happening")])).await;
                }
                7 => {
                    Functions::say_3(player, n, &arr!([s("Romeo, its all set. Juliet has the potion")])).await;
                    Functions::npcsay(player, n, &arr!([s("Ah right"), s("What potion would that be then?")])).await;
                    Functions::say_3(player, n, &arr!([s("The one to get her to the crypt.")])).await;
                    Functions::npcsay(player, n, &arr!([s("Ah right"), s("So she is dead then. Ah thats a shame"), s("Thanks for your help anyway.")])).await;
                    player.send_quest_complete(ServerConstantsQuests::ROMEO_N_JULIET).await;
                }
                -1 => {
                    Functions::npcsay(player, n, &arr!([s("I heard Juliet had died. Terrible business"), s("Her cousin and I are getting on well though"), s("Thanks for your help")])).await;
                }
                _ => {}
            }
        })
    }
    pub fn juliet_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            match player.get_quest_stage_questinterface(&self.up()) {
                0 => {
                    Functions::npcsay(player, n, &arr!([s("Romeo, Romeo, wherefore art thou Romeo?"), s("Bold adventurer, have you seen Romeo on your travels?"), s("Skinny guy, a bit wishy washy, head full of poetry")])).await;
                    let choice: i32 = Functions::multi_4(player, n, false, &arr!([s("Yes I have met him"), s("No, I think I would have remembered if I had"), s("I guess I could find him"), s("I think you could do better")])).await;
                    if choice == 0 {
                        Functions::say_3(player, n, &arr!([s("I did see Romeo somewhere."), s("He seemed a bit depressed.")])).await;
                        Functions::npcsay(player, n, &arr!([s("Yes, that would be him."), s("Could you please deliver a messge to him?")])).await;
                        let sub_choice: i32 = Functions::multi_4(player, n, false, &arr!([s("Certainly, I will do so straight away"), s("No, he was a little too weird for me")])).await;
                        if sub_choice == 0 {
                            Functions::say_3(player, n, &arr!([s("Certinly, I will deliver your message straight away")])).await;
                            Functions::npcsay(player, n, &arr!([s("It may be our only hope")])).await;
                            player.message(&s("Juliet gives you a message"));
                            player.get_carried_items().get_inventory().add(&Item::new(ItemId::MESSAGE.id()));
                            player.get_cache().set(&s("romeo_juliet_msgs"), 1);
                            player.update_quest_stage(self.get_quest_id(), 2);
                        } else if sub_choice == 1 {
                            Functions::say_3(player, n, &arr!([s("No")])).await;
                            Functions::npcsay(player, n, &arr!([s("Oh dear, that will be the ruin of our love"), s("Well, I will just stay here and worry"), s("You unromantic soul.")])).await;
                        }
                    } else if choice == 1 {
                        Functions::say_3(player, n, &arr!([s("No, I think I would have remembered")])).await;
                        Functions::npcsay(player, n, &arr!([s("Could you please deliver a message to him?")])).await;
                        let sub_choice: i32 = Functions::multi_4(player, n, false, &arr!([s("Certinly, I will do so straight away"), s("No, I have better things to do")])).await;
                        if sub_choice == 0 {
                            Functions::say_3(player, n, &arr!([s("Certinly, I will deliver your message straight away")])).await;
                            Functions::npcsay(player, n, &arr!([s("It may be our only hope")])).await;
                            player.message(&s("Juliet gives you a message"));
                            player.get_carried_items().get_inventory().add(&Item::new(ItemId::MESSAGE.id()));
                            player.get_cache().set(&s("romeo_juliet_msgs"), 1);
                            player.update_quest_stage(self.get_quest_id(), 2);
                        } else if sub_choice == 1 {
                            Functions::say_3(player, n, &arr!([s("No, I have better things to do")])).await;
                            Functions::npcsay(player, n, &arr!([s("I will not keep you from them. Goodbye")])).await;
                        }
                    } else if choice == 2 {
                        Functions::say_3(player, n, &arr!([s("I guess I could find him")])).await;
                        Functions::npcsay(player, n, &arr!([s("That is most kind of you"), s("Could you please deliver a message to him?")])).await;
                        Functions::say_3(player, n, &arr!([s("Certinly, I will deliver your message straight away")])).await;
                        Functions::npcsay(player, n, &arr!([s("It may be our only hope")])).await;
                        player.message(&s("Juliet gives you a message"));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::MESSAGE.id()));
                        player.get_cache().set(&s("romeo_juliet_msgs"), 1);
                        player.update_quest_stage(self.get_quest_id(), 2);
                    } else if choice == 3 {
                        Functions::say_3(player, n, &arr!([s("I think you could do better")])).await;
                        Functions::npcsay(player, n, &arr!([s("He has his good points"), s("He doesn't spend all day on the internet, at least")])).await;
                    }
                }
                1 => {
                    Functions::say_3(player, n, &arr!([s("Juliet, I come from Romeo"), s("He begs me tell you he cares still")])).await;
                    Functions::npcsay(player, n, &arr!([s("Please, Take this message to him")])).await;
                    Functions::say_3(player, n, &arr!([s("Certinly, I will deliver your message straight away")])).await;
                    Functions::npcsay(player, n, &arr!([s("It may be our only hope")])).await;
                    player.message(&s("Juliet gives you a message"));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::MESSAGE.id()));
                    player.get_cache().set(&s("romeo_juliet_msgs"), 1);
                    player.update_quest_stage(self.get_quest_id(), 2);
                }
                2 => {
                    let count: i32 = self.message_count(player);
                    if count <= 2 && player.get_carried_items().has_catalog_id_2(ItemId::MESSAGE.id(), &Optional::of(&Some(false))) {
                        Functions::npcsay(player, n, &arr!([s("Please, deliver the message to Romeo with all speed")])).await;
                    } else {
                        if count < 2 {
                            Functions::npcsay(player, n, &arr!([s("How could you lose this most important message?"), s("Please, take this message to him, and please don't lose it")])).await;
                            player.message(&s("Juliet gives you another message"));
                            player.get_carried_items().get_inventory().add(&Item::new(ItemId::MESSAGE.id()));
                            player.get_cache().set(&s("romeo_juliet_msgs"), 2);
                        } else if count < 3 {
                            Functions::npcsay(player, n, &arr!([s("It seems I cannot trust you with a simple message"), s("I am sorry, I need a more reliable messenger")])).await;
                            player.get_cache().set(&s("romeo_juliet_msgs"), 3);
                        } else {
                            Functions::npcsay(player, n, &arr!([s("I am sorry, I do need a more reliable messenger"), s("Can you send any friends my way?"), s("Preferably tall, dark and handsome")])).await;
                        }
                    }
                }
                3 => {
                    Functions::say_3(player, n, &arr!([s("I have passed on your message"), s("Now I go to Father Lawrence for help")])).await;
                    Functions::npcsay(player, n, &arr!([s("Yes, he knows many things that can be done"), s("I hope you find him soon")])).await;
                }
                4 => {
                    Functions::say_3(player, n, &arr!([s("I found the Father. Now I seek the apothecary")])).await;
                    Functions::npcsay(player, n, &arr!([s("I do not know where he lives"), s("but please, make haste. My father is close")])).await;
                }
                5 => {
                    Functions::say_3(player, n, &arr!([s("I have to get a potion made for you"), s("Not done that bit yet though. Still trying")])).await;
                    Functions::npcsay(player, n, &arr!([s("Fair luck to you, the end is close")])).await;
                }
                6 => {
                    Functions::say_3(player, n, &arr!([s("I have a potion from Father Lawrence"), s("it should make you seem dead, and get you away from this place")])).await;
                    player.message(&s("You pass the potion to Juliet"));
                    player.get_carried_items().remove(&Item::new(ItemId::CADAVA.id()));
                    Functions::npcsay(player, n, &arr!([s("Wonderful. I just hope Romeo can remember to get me from the Crypt"), s("Many thanks kind friend"), s("Please go to Romeo, make sure he understands"), s("He can be a bit dense sometimes")])).await;
                    player.update_quest_stage(self.get_quest_id(), 7);
                }
                7 => {
                    Functions::npcsay(player, n, &arr!([s("Have you seen Romeo? He will reward you for your help"), s("He is the wealth in this story"), s("I am just the glamour")])).await;
                }
                -1 => {
                    Functions::npcsay(player, n, &arr!([s("I sat in that cold crypt for ages waiting for Romeo"), s("That useless fool never showed up"), s("And all I got was indigestion. I am done with men like him"), s("Now go away before I call my father!")])).await;
                }
                _ => {}
            }
        })
    }
    pub fn message_count(&self, player: &Player) -> i32 {
        if !player.get_cache().has_key(&s("romeo_juliet_msgs")) {
            return 0;
        } else {
            return player.get_cache().get_int(&s("romeo_juliet_msgs"));
        }
        unreachable!()
    }
    pub fn lawrence_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            match player.get_quest_stage_questinterface(&self.up()) {
                0 | 1 | 2 => {
                    let count: i32 = self.message_count(player);
                    if player.get_quest_stage_questinterface(&self.up()) < 2 || count < 3 {
                        Functions::npcsay(player, n, &arr!([s("Hello adventurer, do you seek a quest?")])).await;
                        let choice: i32 = Functions::multi_3(player, n, &arr!([s("I am always looking for a quest"), s("No, I prefer just to kill things"), s("Can you recommend a good bar?")])).await;
                        if choice == 0 {
                            Functions::npcsay(player, n, &arr!([s("Well, I see poor Romeo wandering around the square. I think he may need help"), s("I was helping him and Juliet to meet, but it became impossible"), s("I am sure he can use some help")])).await;
                        } else if choice == 1 {
                            Functions::npcsay(player, n, &arr!([s("That's a fine career in these lands"), s("There is more that needs killing every day")])).await;
                        } else if choice == 2 {
                            Functions::npcsay(player, n, &arr!([s("Drinking will be the death of you"), s("But the Blue Moon in the city is cheap enough"), s("And providing you buy one drink an hour they let you stay all night")])).await;
                        }
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Oh to be a father in the times of whiskey"), s("I sing and I drink and I wake up in gutters"), s("To err is human, to forgive, quite difficult")])).await;
                    }
                }
                3 => {
                    Functions::say_3(player, n, &arr!([s("Romeo sent me. He says you can help")])).await;
                    Functions::npcsay(player, n, &arr!([s("Ah Romeo, yes. A fine lad, but a little bit confused")])).await;
                    Functions::say_3(player, n, &arr!([s("Juliet must be rescued from her fathers control")])).await;
                    Functions::npcsay(player, n, &arr!([s("I know just the thing. A potion to make her appear dead"), s("Then Romeo can collect her from the crypt"), s("Go to the Apothecary, tell him I sent you"), s("You need some Cadava Potion")])).await;
                    player.update_quest_stage(self.get_quest_id(), 4);
                }
                4 => {
                    Functions::npcsay(player, n, &arr!([s("Ah, have you found the Apothecary yet?"), s("Remember, Cadava potion, for Father Lawrence")])).await;
                }
                5 => {
                    if player.get_carried_items().has_catalog_id_2(ItemId::MESSAGE.id(), &Optional::of(&Some(false))) {
                        Functions::npcsay(player, n, &arr!([s("Did you find the Apothecary?")])).await;
                        Functions::say_3(player, n, &arr!([s("I am on my way back to him with the ingredients")])).await;
                        Functions::npcsay(player, n, &arr!([s("Good work. Get the potion to Juliet when you have it"), s("I will tell Romeo to be ready")])).await;
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Did you find the Apothecary?")])).await;
                        Functions::say_3(player, n, &arr!([s("Yes, I must find some berries")])).await;
                        Functions::npcsay(player, n, &arr!([s("Well, take care. They are poisonous to the touch"), s("You will need gloves")])).await;
                    }
                }
                6 => {
                    Functions::npcsay(player, n, &arr!([s("Did you find the Apothecary?")])).await;
                    Functions::say_3(player, n, &arr!([s("Yes, I must find some berries")])).await;
                    Functions::npcsay(player, n, &arr!([s("Well, take care. They are poisonous to the touch"), s("You will need gloves")])).await;
                    Functions::say_3(player, n, &arr!([s("I am on my way back to him with the ingredients")])).await;
                    Functions::npcsay(player, n, &arr!([s("Good work. Get the potion to Juliet when you have it"), s("I will tell Romeo to be ready")])).await;
                }
                7 => {
                    Functions::npcsay(player, n, &arr!([s("Oh to be a father in the times of whiskey"), s("I sing and I drink and I wake up in gutters"), s("Top of the morning to you"), s("To err is human, to forgive, quite difficult")])).await;
                }
                -1 => {
                    Functions::npcsay(player, n, &arr!([s("Oh to be a father in the times of whiskey"), s("I sing and I drink and I wake up in gutters"), s("I need a think I drink")])).await;
                }
                _ => {}
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::ROMEO.id() {
                self.romeo_dialogue(player, n).await;
            } else if n.get_id() == NpcId::JULIET.id() {
                self.juliet_dialogue(player, n).await;
            } else if n.get_id() == NpcId::FATHER_LAWRENCE.id() {
                self.lawrence_dialogue(player, n).await;
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::ROMEO.id() || n.get_id() == NpcId::JULIET.id() || n.get_id() == NpcId::FATHER_LAWRENCE.id();
    }
}
