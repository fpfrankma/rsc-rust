// Translated from com.openrsc.server.plugins.authentic.quests.members.shilovillage.ShiloVillageMosolRei by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ShiloVillageMosolRei(ShiloVillageMosolReiFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.shilovillage.ShiloVillageMosolRei" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| ShiloVillageMosolRei::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| ShiloVillageMosolRei::of(this).on_talk_npc(player, n);
    }
}

impl ShiloVillageMosolRei {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::MOSOL.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::MOSOL.id() {
                self.mosel_rei_dialogue(player, n, -1).await;
            }
        })
    }
    pub fn mosel_rei_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::MOSOL.id() {
                if c_id == -1 {
                    match player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) {
                        -1 => {
                            Functions::say_3(player, n, &arr!([s("Greetings!")])).await;
                            Functions::npcsay(player, n, &arr!([s("Hello Effendi,"), s("We have removed the threat of Rashiliyia and even though"), s("there are still some random outbreaks of undead activity,"), s("we are more than able to deal with it."), s("You can now enter Shilo village."), s("Please follow me...")])).await;
                            let my_menu: i32 = Functions::multi(player, &arr!([s("Yes, OK, I'll go into the village!"), s("I think I'll see it some other time.")])).await;
                            if my_menu == 0 {
                                player.message(&s("Mosol leads you into the village."));
                                player.teleport(395, 851);
                                player.message(&s("@yel@Mosol: Have a nice time!"));
                                player.message(&s("Mosol leaves you by the gate and walks back out into the jungle."));
                            } else if my_menu == 1 {
                                player.message(&s("You decide to stay where you are."));
                            }
                        }
                        0 => {
                            player.message(&s("Mosol seems to be looking around very cautiously."));
                            player.message(&s("He jumps a little when you approach and talk to him."));
                            Functions::npcsay(player, n, &arr!([s("Run! Run for your life!"), s("Save yourself!"), s("I'll keep them back as long as I can...")])).await;
                            let menu: i32 = Functions::multi_3(player, n, &arr!([s("Why do I need to run?"), s("Yeah..Ok, I'm running!"), s("Who are you?")])).await;
                            if menu == 0 {
                                Functions::npcsay(player, n, &arr!([s("Your very life is in danger!"), s("Rashiliyia has returned and we are all doomed!")])).await;
                                let menu3: i32 = Functions::multi_3(player, n, &arr!([s("Rashiliyia? Who is she?"), s("What danger is there around here?")])).await;
                                if menu3 == 0 {
                                    Functions::npcsay(player, n, &arr!([s("Rashiliyia? She is the Queen of the dead!"), s("She has returned and has bought a plague of undead with her."), s("They now occupy our village and we have them trapped."), s("We warn people like yourself to stay away!")])).await;
                                    let menu4: i32 = Functions::multi_3(player, n, &arr!([s("What can we do?"), s("Uh, it sounds nasty, just the kind of thing I want to avoid!")])).await;
                                    if menu4 == 0 {
                                        self.mosel_rei_dialogue(player, n, ShiloVillageMosolReiMoselRei::WHAT_CAN_WE_DO).await;
                                        player.update_quest_stage(ServerConstantsQuests::SHILO_VILLAGE, 1);
                                    } else if menu4 == 1 {
                                        Functions::mes(&arr!([s("Mosol casts a disaproving glance at you")]));
                                        Functions::delay_1(3).await;
                                        Functions::npcsay(player, n, &arr!([s("Quite right, bwana, please make all haste!"), s("Before your spine turns to water as we speak.")])).await;
                                    }
                                } else if menu3 == 1 {
                                    self.mosel_rei_dialogue(player, n, ShiloVillageMosolReiMoselRei::WHAT_DANGER_IS_THERE).await;
                                }
                            } else if menu == 1 {
                                Functions::npcsay(player, n, &arr!([s("God speed to you my friend!")])).await;
                            } else if menu == 2 {
                                Functions::npcsay(player, n, &arr!([s("I am Mosol Rei, a jungle warrior. "), s("I used to live in this village."), s("But it is too dangerous for you to stay around here!")])).await;
                                let menu2: i32 = Functions::multi_3(player, n, &arr!([s("Mosol Rei, that's a nice name."), s("What danger is there around here?")])).await;
                                if menu2 == 0 {
                                    player.message(&s("Mosol looks at you and shakes his head in bewilderment."));
                                    Functions::npcsay(player, n, &arr!([s("Thanks! But you really should leave!")])).await;
                                } else if menu2 == 1 {
                                    self.mosel_rei_dialogue(player, n, ShiloVillageMosolReiMoselRei::WHAT_DANGER_IS_THERE).await;
                                }
                            }
                        }
                        1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 => {
                            Functions::npcsay(player, n, &arr!([s("Oh are you still here?"), s("The undead seem to be getting stronger!")])).await;
                            let option: i32 = Functions::multi_3(player, n, &arr!([s("Why are the undead here?"), s("What can we do?")])).await;
                            if option == 0 {
                                Functions::npcsay(player, n, &arr!([s("Rashiliyia! The Queen of the dead has risen!"), s("She is the mother of the undead creatures that roam this land."), s("But I know nothing of the legend that surounds her")])).await;
                                let sub_opt: i32 = Functions::multi_3(player, n, &arr!([s("Legend you say?"), s("I don't think this is something I can help with at the moment!")])).await;
                                if sub_opt == 0 {
                                    Functions::npcsay(player, n, &arr!([s("Yes. I said it was a legend that I know nothing about.")])).await;
                                    let sub_opt2: i32 = Functions::multi_3(player, n, &arr!([s("Oh, Ok, sorry for bothering you"), s("Oh come on, you must know something!"), s("Maybe you know someone who does know something?")])).await;
                                    if sub_opt2 == 0 {
                                        Functions::npcsay(player, n, &arr!([s("Ok, perhaps you'd like to be on your way now?")])).await;
                                    } else if sub_opt2 == 1 {
                                        Functions::mes(&arr!([s("Mosol lowers his brows in deep concentration")]));
                                        Functions::delay_1(3).await;
                                        Functions::npcsay(player, n, &arr!([s("Well, let me have a think?")])).await;
                                        Functions::mes(&arr!([s("He scratches his head.")]));
                                        Functions::delay_1(3).await;
                                        Functions::npcsay(player, n, &arr!([s("Hmmm, there was something I think that might help..."), s("No, sorry, it's gone.")])).await;
                                        let sub_opt3: i32 = Functions::multi_3(player, n, &arr!([s("Maybe you know someone who does know something?"), s("Oh, Ok, sorry for bothering you")])).await;
                                        if sub_opt3 == 0 {
                                            self.mosel_rei_dialogue(player, n, ShiloVillageMosolReiMoselRei::SOMEONE_WHO_DOES_KNOW).await;
                                        } else if sub_opt3 == 1 {
                                            Functions::npcsay(player, n, &arr!([s("Ok, perhaps you'd like to be on your way now?")])).await;
                                        }
                                    } else if sub_opt2 == 2 {
                                        self.mosel_rei_dialogue(player, n, ShiloVillageMosolReiMoselRei::SOMEONE_WHO_DOES_KNOW).await;
                                    }
                                } else if sub_opt == 1 {
                                    Functions::npcsay(player, n, &arr!([s("Ok, I understand, you may as well be on your way then.")])).await;
                                }
                            } else if option == 1 {
                                self.mosel_rei_dialogue(player, n, ShiloVillageMosolReiMoselRei::WHAT_CAN_WE_DO).await;
                            }
                        }
                        _ => {}
                    }
                }
                match c_id {
                    ShiloVillageMosolReiMoselRei::WHAT_DANGER_IS_THERE => {
                        Functions::npcsay(player, n, &arr!([s("Can you not see Bwana?"), s("This whole area is infested with the Living dead.")])).await;
                    }
                    ShiloVillageMosolReiMoselRei::WHAT_CAN_WE_DO => {
                        Functions::npcsay(player, n, &arr!([s("We are doing all that we can just to keep the undead at bay!"), s("The village is covered in a deadly green mist."), s("If you go into the village, a terrible sickness will befall you."), s("And the undead creatures are even stonger beyond the gates."), s("My guess is that it has something to do with the legend of Rashiliyia."), s("But you would need to speak to the Witch Doctor in the Tai Bwo Wannai village."), s("To get more details about that."), s("I really have to go now and fight these undead!")])).await;
                    }
                    ShiloVillageMosolReiMoselRei::SOMEONE_WHO_DOES_KNOW => {
                        Functions::npcsay(player, n, &arr!([s("My guess is that this has something to do with the legend of Rashiliyia."), s("But you need to speak to the Witch Doctor in 'Tai Bwo Wannai' village."), s("To get more details about that."), s("I really have to go now and fight these undead"), s("Before they take over the world!")])).await;
                    }
                    _ => {}
                }
            }
        })
    }
}

class! {
    pub ShiloVillageMosolReiMoselRei(ShiloVillageMosolReiMoselReiFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.shilovillage.ShiloVillageMosolRei$MoselRei" [] {
        outer: ShiloVillageMosolRei,
    }
    methods {
    }
}

impl ShiloVillageMosolReiMoselRei {
    pub const WHAT_DANGER_IS_THERE: i32 = 0;
    pub const WHAT_CAN_WE_DO: i32 = 1;
    pub const SOMEONE_WHO_DOES_KNOW: i32 = 2;
    pub fn new(outer: &ShiloVillageMosolRei) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
