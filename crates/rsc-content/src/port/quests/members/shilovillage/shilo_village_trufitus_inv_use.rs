// Translated from com.openrsc.server.plugins.authentic.quests.members.shilovillage.ShiloVillageTrufitusInvUse by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ShiloVillageTrufitusInvUse(ShiloVillageTrufitusInvUseFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.shilovillage.ShiloVillageTrufitusInvUse" [UseNpcTrigger] {
    }
    methods {
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, n, item| ShiloVillageTrufitusInvUse::of(this).block_use_npc(player, n, item);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, n, item| ShiloVillageTrufitusInvUse::of(this).on_use_npc(player, n, item);
    }
}

impl ShiloVillageTrufitusInvUse {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_use_npc(&self, player: &Player, n: &Npc, item: &Item) -> bool {
        return n.get_id() == NpcId::TRUFITUS.id() && Functions::in_array_object_objects(&item.get_catalog_id().obj(), &arr!([ItemId::STONE_PLAQUE.id().obj(), ItemId::CRUMPLED_SCROLL.id().obj(), ItemId::TATTERED_SCROLL.id().obj(), ItemId::ZADIMUS_CORPSE.id().obj(), ItemId::BONE_KEY.id().obj(), ItemId::BONE_SHARD.id().obj(), ItemId::LOCATING_CRYSTAL.id().obj(), ItemId::BERVIRIUS_TOMB_NOTES.id().obj(), ItemId::SWORD_POMMEL.id().obj(), ItemId::RASHILIYA_CORPSE.id().obj()]));
    }
    pub fn bone_key_work<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Does the key work?")])).await;
            let menu: i32 = Functions::multi_3(player, n, &arr!([s("Yes and I explored inside some sort of cavern."), s("I don't know, I haven't tried it yet.")])).await;
            if menu == 0 {
                Functions::npcsay(player, n, &arr!([s("How interesting Bwana, did you find anything?")])).await;
                let submenu: i32 = Functions::multi_3(player, n, &arr!([s("Not really."), s("Yes, I found lots of things.")])).await;
                if submenu == 0 {
                    if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == -1 {
                        Functions::npcsay(player, n, &arr!([s("Maybe you should go back and try to find some more things."), s("Maybe there are more items to be found at Ah Za Rhoon?")])).await;
                        return;
                    }
                    Functions::npcsay(player, n, &arr!([s("Maybe you should go back and try to find some more things."), s("Show me any other items that you may have."), s("We need any clue to locate Rashiliyia's resting place.")])).await;
                } else if submenu == 1 {
                    Functions::npcsay(player, n, &arr!([s("If you let me see them Bwana,"), s("perhaps I can offer you some extra information.")])).await;
                }
            } else if menu == 1 {
                Functions::npcsay(player, n, &arr!([s("It may be an idea to try it and then scout out the area."), s("If it relates to Rashiliyia, it might help us to defeat her.")])).await;
            }
        })
    }
    pub fn corpse_buried_chat<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Ah, interesting, so you think that Zadimus gave you the bone?"), s("What makes you say that?")])).await;
            let alt: i32 = Functions::multi_3(player, n, &arr!([s("He said something after he gave it to me."), s("I'm not sure.")])).await;
            if alt == 0 {
                Functions::npcsay(player, n, &arr!([s("What did he say?")])).await;
                let opt: i32 = Functions::multi_4(player, n, false, &arr!([s("The spirit said something about keys and kin?"), s("The spirit rambled on about some nonsense.")])).await;
                if opt == 0 {
                    Functions::say_3(player, n, &arr!([s(" \"The spirit said something about keys and kin?\"")])).await;
                    Functions::npcsay(player, n, &arr!([s("Hmmm, maybe it's a clue of some kind?"), s("Well, Rashiliyias only kin, Bervirius, is entombed"), s("on a small island which lies to the South West."), s("I will do some research into this as well."), s("But I think we must take this clue literally"), s("and get some item that belonged to Bervirius"), s("as it may be the only way to approach Rashiliyia.")])).await;
                    if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == 4 {
                        player.update_quest_stage(ServerConstantsQuests::SHILO_VILLAGE, 5);
                    }
                } else if opt == 1 {
                    Functions::say_3(player, n, &arr!([s("The spirit rambled on about some nonsense.")])).await;
                    Functions::npcsay(player, n, &arr!([s("Oh, so it most likely was not very important then?")])).await;
                }
            } else if alt == 1 {
                Functions::npcsay(player, n, &arr!([s("Oh, right."), s("Come back and talk with me if you get an idea.")])).await;
            }
        })
    }
    pub fn bronze_necklace_chat<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Well, Bwana, I would guess that you would need"), s("to get some bronze metal and work it into something"), s("that could be turned into a necklace?")])).await;
            let option3: i32 = Functions::multi_3(player, n, &arr!([s("What should I put on the necklace?"), s("Thanks!")])).await;
            if option3 == 0 {
                self.put_on_necklace_chat(player, n).await;
            } else if option3 == 1 {
                Functions::npcsay(player, n, &arr!([s("You're more than welcome Bwana!"), s("Good luck for the rest of your quest.")])).await;
            }
        })
    }
    pub fn put_on_necklace_chat<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Perhaps Zadimus's clue has the answer?"), s("Now, what was it that he said again?"), s("Something about kin and keys?")])).await;
            let option2: i32 = Functions::multi_3(player, n, &arr!([s("How do I make a bronze necklace?"), s("Thanks!")])).await;
            if option2 == 0 {
                self.bronze_necklace_chat(player, n).await;
            } else if option2 == 1 {
                Functions::npcsay(player, n, &arr!([s("You're more than welcome Bwana!"), s("Good luck for the rest of your quest.")])).await;
            }
        })
    }
    pub fn off_my_hands_chat<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("I dare not take them, I may be taken"), s("over by the evil spirit of Rashiliyia!")])).await;
            let opt: i32 = Functions::multi_3(player, n, &arr!([s("What should I do with them?"), s("Thanks!")])).await;
            if opt == 0 {
                self.do_with_them_chat(player, n).await;
            } else if opt == 1 {
                Functions::npcsay(player, n, &arr!([s("You're more than welcome Bwana!"), s("Good luck for the rest of your quest.")])).await;
            }
        })
    }
    pub fn do_with_them_chat<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Hmm, I'm not exactly sure..."), s("perhaps there is a clue in one "), s("of the artifacts you have found?")])).await;
            let opt2: i32 = Functions::multi_3(player, n, &arr!([s("Can you take them off my hands?"), s("Thanks!")])).await;
            if opt2 == 0 {
                self.off_my_hands_chat(player, n).await;
            } else if opt2 == 1 {
                Functions::npcsay(player, n, &arr!([s("You're more than welcome Bwana!"), s("Good luck for the rest of your quest.")])).await;
            }
        })
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, n: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::TRUFITUS.id() && item.get_catalog_id() == ItemId::RASHILIYA_CORPSE.id() {
                if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == -1 {
                    Functions::say_3(player, n, &arr!([s("Have a look at this.")])).await;
                    Functions::npcsay(player, n, &arr!([s("Hmmm, I'm not sure you will get much use out of this."), s("Why not see if you can sell it in Shilo Village.")])).await;
                    return;
                }
                player.message(&s("You show Trufitus the remains..."));
                Functions::say_3(player, n, &arr!([s("Could you have a look at this..")])).await;
                Functions::npcsay(player, n, &arr!([s("This is truly incredible bwana..."), s("so these are the remains of the dread queen Rashiliyia?")])).await;
                Functions::say_3(player, n, &arr!([s("Yes, I think so.")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("What should I do with them?"), s("Can you take them off my hands?")])).await;
                if menu == 0 {
                    self.do_with_them_chat(player, n).await;
                } else if menu == 1 {
                    self.off_my_hands_chat(player, n).await;
                }
            } else if n.get_id() == NpcId::TRUFITUS.id() && item.get_catalog_id() == ItemId::SWORD_POMMEL.id() {
                if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == -1 {
                    Functions::say_3(player, n, &arr!([s("Have a look at this.")])).await;
                    Functions::npcsay(player, n, &arr!([s("Hmmm, I'm not sure you will get much use out of this."), s("Why not see if you can sell it in Shilo Village.")])).await;
                    return;
                }
                player.message(&s("You show Trufitus the sword pommel."));
                Functions::npcsay(player, n, &arr!([s("It is a very nice item Bwana."), s("It may be just what we need to gain access to Rashiliyias tomb."), s("While you were away, I did some research"), s("Rashiliyia would spare the lives of those who wore bronze necklaces."), s("This item may have some significance to Bervirius."), s("Perhaps you can craft something from it that can help?"), s("My guess is that you will need some protection to enter her tomb!")])).await;
                let option: i32 = Functions::multi_3(player, n, &arr!([s("How do I make a bronze necklace?"), s("What should I put on the necklace?")])).await;
                if option == 0 {
                    self.bronze_necklace_chat(player, n).await;
                } else if option == 1 {
                    self.put_on_necklace_chat(player, n).await;
                }
            } else if n.get_id() == NpcId::TRUFITUS.id() && item.get_catalog_id() == ItemId::BERVIRIUS_TOMB_NOTES.id() {
                if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == -1 {
                    Functions::say_3(player, n, &arr!([s("Have a look at this.")])).await;
                    Functions::npcsay(player, n, &arr!([s("Hmmm, I'm not sure you will get much use out of this."), s("Why not see if you can sell it in Shilo Village.")])).await;
                    return;
                }
                player.message(&s("You hand the notes over to Trufitus."));
                Functions::npcsay(player, n, &arr!([s("Hmm, these notes are quite extraordinary Bwana."), s("They give location details of Rashiliyias tomb, "), s("and some information on how to use the crystal."), s("The information is quite specific, North of Ah Za Rhoon!"), s("That's a great place to start looking!")])).await;
                if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == 6 {
                    player.update_quest_stage(ServerConstantsQuests::SHILO_VILLAGE, 7);
                }
            } else if n.get_id() == NpcId::TRUFITUS.id() && item.get_catalog_id() == ItemId::LOCATING_CRYSTAL.id() {
                if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == -1 {
                    Functions::say_3(player, n, &arr!([s("Have a look at this.")])).await;
                    Functions::npcsay(player, n, &arr!([s("Hmmm, I'm not sure you will get much use out of this."), s("Why not see if you can sell it in Shilo Village.")])).await;
                    return;
                }
                player.message(&s("You show Trufitus the Locating Crystal"));
                Functions::npcsay(player, n, &arr!([s("This is incredible Bwana,")])).await;
                Functions::say_3(player, n, &arr!([s("It is?")])).await;
                Functions::npcsay(player, n, &arr!([s("Absolutely!"), s("This will help you to locate the entrance to Rashiliyia's tomb."), s("Simply activate it when you think you are near, and it should "), s("glow different colours to show how near you are.")])).await;
            } else if n.get_id() == NpcId::TRUFITUS.id() && item.get_catalog_id() == ItemId::BONE_KEY.id() {
                if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == -1 {
                    Functions::say_3(player, n, &arr!([s("Have a look at this.")])).await;
                    Functions::npcsay(player, n, &arr!([s("Hmmm, I'm not sure you will get much use out of this."), s("Why not see if you can sell it in Shilo Village.")])).await;
                    return;
                }
                Functions::say_3(player, n, &arr!([s("Have a look at this!")])).await;
                Functions::npcsay(player, n, &arr!([s("This is amazing Bwana,the level of detail is incredible."), s("Where did you find it?")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("I made it from the bone shard that Zadimus gave me."), s("Do you know what it opens?")])).await;
                if menu == 0 {
                    Functions::npcsay(player, n, &arr!([s("How very inventive Bwana."), s("You must have seen the lock to have crafted it so well.")])).await;
                    self.bone_key_work(player, n).await;
                } else if menu == 1 {
                    Functions::npcsay(player, n, &arr!([s("You must already know what it opens to have carved it"), s("so pefectly."), s("Perhaps in your travels you have come "), s("across some unique doors with a unique lock"), s("I hope this helps with your quest.")])).await;
                }
            } else if n.get_id() == NpcId::TRUFITUS.id() && item.get_catalog_id() == ItemId::BONE_SHARD.id() {
                if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == -1 {
                    Functions::say_3(player, n, &arr!([s("Have a look at this.")])).await;
                    Functions::npcsay(player, n, &arr!([s("Hmmm, I'm not sure you will get much use out of this."), s("Why not see if you can sell it in Shilo Village.")])).await;
                    return;
                }
                player.message(&s("You show Trufitus the Bone Shard."));
                Functions::say_3(player, n, &arr!([s("Could you have a look at this please ?")])).await;
                Functions::mes(&arr!([s("Trufitus looks at the object for a moment.")]));
                Functions::delay_1(3).await;
                Functions::npcsay(player, n, &arr!([s("It looks like a simple shard of bone."), s("Why do you think it is significant ?")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("It appeared when I buried Zadimus's Corpse."), s("No reason really.")])).await;
                if menu == 0 {
                    self.corpse_buried_chat(player, n).await;
                } else if menu == 1 {
                    Functions::npcsay(player, n, &arr!([s("Well why are you showing it to me then?")])).await;
                    let sub_menu: i32 = Functions::multi_3(player, n, &arr!([s("It appeared when I buried Zadimus's Corpse."), s("I'm not sure.")])).await;
                    if sub_menu == 0 {
                        self.corpse_buried_chat(player, n).await;
                    } else if sub_menu == 1 {
                        Functions::npcsay(player, n, &arr!([s("Oh, right."), s("Come back and talk with me if you get an idea.")])).await;
                    }
                }
            } else if n.get_id() == NpcId::TRUFITUS.id() && item.get_catalog_id() == ItemId::CRUMPLED_SCROLL.id() {
                if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == -1 {
                    Functions::say_3(player, n, &arr!([s("Have a look at this.")])).await;
                    Functions::npcsay(player, n, &arr!([s("Hmmm, I'm not sure you will get much use out of this."), s("Why not see if you can sell it in Shilo Village.")])).await;
                    return;
                }
                player.message(&s("You hand the crumpled scroll to Trufitus."));
                Functions::say_3(player, n, &arr!([s("Have a look at this, tell me what you think.")])).await;
                Functions::npcsay(player, n, &arr!([s("I am speechless Bwana, this is truly ancient."), s("Where did you find it?")])).await;
                Functions::say_3(player, n, &arr!([s("In an underground building of some sort.")])).await;
                Functions::npcsay(player, n, &arr!([s("You must truly have found the temple of Ah Za Rhoon!"), s("The scroll gives some interesting details about "), s("Rashiliyia, some things I didn't know before.")])).await;
                player.message(&s("Trufitus gives back the scroll."));
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("Anything that can help?"), s("Ok, thanks!")])).await;
                if menu == 0 {
                    Functions::npcsay(player, n, &arr!([s("Hmmm, well just that part about the wards..")])).await;
                    Functions::mes(&arr!([s("Trufitus seems to drift off in thought.")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, n, &arr!([s("It may be possible to make a ward like that?"), s("But what is the best thing to make it from?")])).await;
                    if player.get_carried_items().has_catalog_id_2(ItemId::ZADIMUS_CORPSE.id(), &Optional::of(&Some(false))) {
                        Functions::npcsay(player, n, &arr!([s("Now...what was it that Zadimus said...")])).await;
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Perhaps you'll get some clues from other items?")])).await;
                    }
                } else if menu == 1 {
                    Functions::npcsay(player, n, &arr!([s("You're quite welcome Bwana.")])).await;
                }
            } else if n.get_id() == NpcId::TRUFITUS.id() && item.get_catalog_id() == ItemId::TATTERED_SCROLL.id() {
                if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == -1 {
                    Functions::say_3(player, n, &arr!([s("Have a look at this.")])).await;
                    Functions::npcsay(player, n, &arr!([s("Hmmm, I'm not sure you will get much use out of this."), s("Why not see if you can sell it in Shilo Village.")])).await;
                    return;
                }
                player.message(&s("You hand the Tattered Scroll to Trufitus"));
                Functions::say_3(player, n, &arr!([s("What do you make of this?")])).await;
                Functions::npcsay(player, n, &arr!([s("Truly amazing Bwana, this scroll must be ancient."), s("I am unsure if I get any more meaning from it than you though."), s("Perhaps Bervirius' tomb is still accessible?")])).await;
                player.message(&s("Trufitus hands the Tattered scroll back to you."));
            } else if n.get_id() == NpcId::TRUFITUS.id() && item.get_catalog_id() == ItemId::ZADIMUS_CORPSE.id() {
                if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == -1 {
                    Functions::say_3(player, n, &arr!([s("Have a look at this.")])).await;
                    Functions::npcsay(player, n, &arr!([s("Hmmm, I'm not sure you will get much use out of this."), s("Why not see if you can sell it in Shilo Village.")])).await;
                    return;
                }
                player.message(&s("You show Trufitus the corpse."));
                Functions::say_3(player, n, &arr!([s("What do you make of this?")])).await;
                Functions::npcsay(player, n, &arr!([s("! GASP !"), s("That's incredible, where did you find it?")])).await;
                Functions::say_3(player, n, &arr!([s("I found the corpse in a decomposing gallows"), s("I get a very strange feeling every time I try to bury the body")])).await;
                Functions::npcsay(player, n, &arr!([s("Hmmm, that sounds very strange"), s("I sense a spirit in torment, you should try to bury the remains.")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("Is there any sacred ground around here?"), s("Can you dispose of this for me?")])).await;
                if menu == 0 {
                    Functions::npcsay(player, n, &arr!([s("The ground in the centre of the village is very sacred to us"), s("Maybe you could try there ?")])).await;
                } else if menu == 1 {
                    player.message(&s("Trufitus pulls away"));
                    Functions::npcsay(player, n, &arr!([s("I dare not touch it. I am a spiritual man and"), s("the spirit of this being may possess me and "), s("turn me into a minion of Rashiliyia.")])).await;
                }
            } else if n.get_id() == NpcId::TRUFITUS.id() && item.get_catalog_id() == ItemId::STONE_PLAQUE.id() {
                if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == -1 {
                    Functions::say_3(player, n, &arr!([s("Have a look at this.")])).await;
                    Functions::npcsay(player, n, &arr!([s("Hmmm, I'm not sure you will get much use out of this."), s("Why not see if you can sell it in Shilo Village.")])).await;
                    return;
                }
                player.message(&s("You hand over the Stone Plaque to Trufitus."));
                Functions::say_3(player, n, &arr!([s("Can you decipher this please?")])).await;
                Functions::npcsay(player, n, &arr!([s("This is an ancient artifact!")])).await;
                player.message(&s("Trufitus looks at the item in awe."));
                Functions::npcsay(player, n, &arr!([s("I can certainly try!"), s("Hmm, incredible, it seems very ancient,"), s("and mentions something about Zadimus and Ah Za Rhoon."), s("It says,'Here lies the traitor Zadimus, let his spirit"), s("be forever tormented'")])).await;
                player.message(&s("Trufitus hands the Stone Plaque back"));
                Functions::npcsay(player, n, &arr!([s("If you have found anything else that you need help with"), s("please just let me know.")])).await;
            }
        })
    }
}
