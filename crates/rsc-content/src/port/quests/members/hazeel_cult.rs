// Translated from com.openrsc.server.plugins.authentic.quests.members.HazeelCult by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub HazeelCult(HazeelCultFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.HazeelCult" [QuestInterface, TalkNpcTrigger, KillNpcTrigger, OpLocTrigger, UseLocTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| HazeelCult::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| HazeelCult::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| HazeelCult::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| HazeelCult::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| HazeelCult::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| HazeelCult::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| HazeelCult::of(this).on_talk_npc(player, n);
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| HazeelCult::of(this).block_kill_npc(player, n);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| HazeelCult::of(this).on_kill_npc(player, n);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| HazeelCult::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| HazeelCult::of(this).on_op_loc(player, obj, command);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| HazeelCult::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| HazeelCult::of(this).on_use_loc(player, obj, item);
    }
}

impl HazeelCult {
    pub const BUTLERS_CUPBOARD_OPEN: i32 = 441;
    pub const BUTLERS_CUPBOARD_CLOSED: i32 = 440;
    pub const BASEMENT_CRATE: i32 = 439;
    pub const TOP_LEVEL_BOOKCASE: i32 = 436;
    pub const CARNILLEAN_CHEST_OPEN: i32 = 437;
    pub const CARNILLEAN_CHEST_CLOSED: i32 = 438;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::THE_HAZEEL_CULT;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("The Hazeel Cult (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::THE_HAZEEL_CULT().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let reward: QuestReward = Quest::THE_HAZEEL_CULT().get().reward();
            if player.get_cache().has_key(&s("good_side")) {
                player.message(&s("Well done you have completed the Hazeel cult quest"));
                for xp_reward in reward.get_xp_rewards().each() {
                    Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
                }
                Functions::inc_qp(player, Some(reward.get_quest_points()), true);
                player.message(&s("ceril gives you 2000 gold coins"));
                Functions::give(player, ItemId::COINS.id(), 2000);
            } else if player.get_cache().has_key(&s("evil_side")) {
                player.message(&s("Hazeel gives you some coins"));
                Functions::give(player, ItemId::COINS.id(), 2000);
                for xp_reward in reward.get_xp_rewards().each() {
                    Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
                }
                Functions::inc_qp(player, Some(reward.get_quest_points()), true);
                player.message(&s("you have completed the hazeel cult quest"));
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return DataConversions::in_array(&arr!([NpcId::CLAUS.id(), NpcId::CERIL.id(), NpcId::BUTLER.id(), NpcId::HENRYETA.id(), NpcId::PHILIPE.id(), NpcId::CARNILLEAN_GUARD.id(), NpcId::CLIVET.id(), NpcId::CULT_MEMBER.id(), NpcId::ALOMONE.id()]), n.get_id());
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::CERIL.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("blooming, thieving, wierdos"), s("why don't they leave me alone?")])).await;
                        let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("What's wrong?"), s("You probably deserve it"), s("You seem uptight, I'll leave you alone")])).await;
                        if menu == 0 {
                            Functions::say_3(player, n, &arr!([s("What's wrong?")])).await;
                            Functions::npcsay(player, n, &arr!([s("it's those strange folk from the forest"), s("those freaks keep breaking into my house")])).await;
                            Functions::say_3(player, n, &arr!([s("have they taken much?")])).await;
                            Functions::npcsay(player, n, &arr!([s("they first broke in months ago and stole a suit of armour"), s("the strange thing is that they've broken in four times since"), s("but took nothing")])).await;
                            Functions::say_3(player, n, &arr!([s("and you are...?")])).await;
                            Functions::npcsay(player, n, &arr!([s("why, i'm ceril carnillean"), s("we really are quite a famous bloodline"), s("we've played a large part in ardounge pollitics for generations"), s("maybe you could help retrieve the armour?"), s("of course there would be a handsom cash reward for yourself")])).await;
                            let option: i32 = Functions::multi_4(player, n, false, &arr!([s("No thanks i've got plans"), s("yes, off course,i'd be happy to help")])).await;
                            if option == 0 {
                                Functions::say_3(player, n, &arr!([s("no thanks i've got plans")])).await;
                                Functions::npcsay(player, n, &arr!([s("no wonder i'm the one with the big house and you're on the streets")])).await;
                            } else if option == 1 {
                                Functions::say_3(player, n, &arr!([s("yes of course, i'd be happy to help")])).await;
                                Functions::npcsay(player, n, &arr!([s("that's very kind of you"), s("I caught a glimpse of the thieves leaving"), s("but due to ermm... my cold... I was unable to give chase"), s("they were dressed all in black"), s("I think they may have belonged to some sort of cult")])).await;
                                Functions::say_3(player, n, &arr!([s("do you know where they are?")])).await;
                                Functions::npcsay(player, n, &arr!([s("my old butler once followed them"), s("to a cave entrance in the forest south of here"), s("unfortunately the next night he died in his sleep")])).await;
                                Functions::say_3(player, n, &arr!([s("that's awful")])).await;
                                Functions::npcsay(player, n, &arr!([s("it's ok, a replacement arrived the next day"), s("he's been great, cooks an excellent broth")])).await;
                                Functions::say_3(player, n, &arr!([s("ok ceril, i'll see what i can do")])).await;
                                player.update_quest_stage_questinterface_int(&self.up(), 1);
                            }
                        } else if menu == 1 {
                            Functions::say_3(player, n, &arr!([s("you probably deserve it")])).await;
                            Functions::npcsay(player, n, &arr!([s("who are you to judge me?"), s("hmmm, you look like a peasant"), s("i'm wasting my time talking to you")])).await;
                        } else if menu == 2 {
                            Functions::say_3(player, n, &arr!([s("you seem uptight,i'll leave you alone")])).await;
                            Functions::npcsay(player, n, &arr!([s("yes, i doubt you could help")])).await;
                        }
                    }
                    1 | 2 => {
                        Functions::say_3(player, n, &arr!([s("hello ceril")])).await;
                        Functions::npcsay(player, n, &arr!([s("it's sir ceril to you"), s("and shouldn't you be out recovering my suit of armour?")])).await;
                    }
                    3 => {
                        Functions::npcsay(player, n, &arr!([s("have you had any luck yet?")])).await;
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello ceril, i've discovered the hideout")])).await;
                            Functions::npcsay(player, n, &arr!([s("well done... and the armour?")])).await;
                            Functions::say_3(player, n, &arr!([s("i'm afraid not"), s("i spoke to a cult member in the entrance of the cave"), s("but he escaped into the sewer systems"), s("seems they have a grievance with your family"), s("something to do with some bloke called hazeel")])).await;
                            Functions::npcsay(player, n, &arr!([s("err errmm... no"), s("They're obviously all mad"), s("just find them and bring back the armour")])).await;
                            return;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("i'm afraid not ceril")])).await;
                            Functions::npcsay(player, n, &arr!([s("well that's strange"), s("the butler seemed quite sure about their location")])).await;
                            return;
                        }
                    }
                    4 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            if player.get_carried_items().has_catalog_id_2(ItemId::CARNILLEAN_ARMOUR.id(), &Optional::of(&Some(false))) {
                                Functions::say_3(player, n, &arr!([s("ceril, how are you?"), s("Look, I've found the armour")])).await;
                                Functions::npcsay(player, n, &arr!([s("well done i must say i am impressed")])).await;
                                Functions::mes(&arr!([s("you give ceril the family armour")]));
                                Functions::delay_1(3).await;
                                player.get_carried_items().remove(&Item::new(ItemId::CARNILLEAN_ARMOUR.id()));
                                Functions::npcsay(player, n, &arr!([s("before we send you on your way"), s("i'll get our butler jones"), s("to whip you up some of his special broth")])).await;
                                Functions::say_3(player, n, &arr!([s("i'd rather not"), s("i overheard the cult members talking"), s("the buttler is really working for them")])).await;
                                let mut ceril: Npc = null();
                                if Formulae::get_height_point(&n.get_location()) == 0 {
                                    Functions::npcsay(player, n, &arr!([s("that's it, come with me"), s("we'll sort this out once and for all")])).await;
                                    Functions::mes(&arr!([s("you follow ceril up to butler Jones' room")]));
                                    Functions::delay_1(3).await;
                                    player.teleport(613, 1562);
                                    ceril = Functions::ifnearvisnpc(player, NpcId::CERIL.id(), 10);
                                } else {
                                    Functions::npcsay(player, n, &arr!([s("that's it"), s("we'll sort this out once and for all")])).await;
                                    ceril = n.clone();
                                }
                                if !ceril.is_null() {
                                    Functions::mes(&arr!([s("ceril speaks briefly with Jones")]));
                                    Functions::delay_1(3).await;
                                    Functions::npcsay(player, &ceril, &arr!([s("Well, he assures me that he's a loyal hard working man"), s("I cannot fathom, why you would believe he is a spy")])).await;
                                    Functions::say_3(player, &ceril, &arr!([s("surely you won't take his word for it?")])).await;
                                    Functions::npcsay(player, &ceril, &arr!([s("we have also decided that due to the humilliation you have caused"), s("it is only fair that Jones shall recieve your reward"), s("you shall recieve payment more suited to your low life personality")])).await;
                                    Functions::mes(&arr!([s("ceril gives you 5 gold coins")]));
                                    Functions::delay_1(3).await;
                                    Functions::give(player, ItemId::COINS.id(), 5);
                                    Functions::mes(&arr!([s("ceril gives jones 695 gold coins")]));
                                    Functions::delay_1(3).await;
                                    Functions::npcsay(player, &ceril, &arr!([s("now take it and leave")])).await;
                                    Functions::mes(&arr!([s("butler Jones has a slight grin")]));
                                    Functions::delay_1(3).await;
                                    Functions::mes(&arr!([s("You're going to need more than just your word")]));
                                    Functions::delay_1(3).await;
                                    Functions::mes(&arr!([s("To prove Jones' treachary")]));
                                    Functions::delay_1(3).await;
                                    player.update_quest_stage_questinterface_int(&self.up(), 5);
                                }
                            } else {
                                Functions::say_3(player, n, &arr!([s("ceril, how are you?")])).await;
                                Functions::npcsay(player, n, &arr!([s("Im ok. Have you found the armour")])).await;
                                Functions::say_3(player, n, &arr!([s("i'm afraid not")])).await;
                                Functions::npcsay(player, n, &arr!([s("well i'm not paying you to see the sights")])).await;
                                Functions::say_3(player, n, &arr!([s("okay, i'll go and try and retrieve it for you")])).await;
                            }
                            return;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hello again")])).await;
                            Functions::npcsay(player, n, &arr!([s("oh my, the misery, the pain"), s("my son is a good boy but stupid as well"), s("i can't believe he gave his dinner to scruffy"), s("without having the servents check it for poison first"), s("how could he be so careless?")])).await;
                            Functions::say_3(player, n, &arr!([s("scruffy?")])).await;
                            Functions::npcsay(player, n, &arr!([s("he's been in the family for twenty years the poor dog"), s("what did he ever do to hurt anyone?")])).await;
                            return;
                        }
                    }
                    5 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("you owe me money")])).await;
                            Functions::npcsay(player, n, &arr!([s("i owe you nothing now go away"), s("before i have jones throw you out")])).await;
                            return;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("ceril, how are you?")])).await;
                            Functions::npcsay(player, n, &arr!([s("I'm devestated"), s("i don't know what to do with myself since i lost scruffy")])).await;
                            Functions::mes(&arr!([s("ceril bursts into tears")]));
                            Functions::delay_1(3).await;
                            return;
                        }
                    }
                    6 => {
                        Functions::say_3(player, n, &arr!([s("hello ceril, how are you?")])).await;
                        Functions::npcsay(player, n, &arr!([s("I think the thieves may have been back in the house")])).await;
                        Functions::say_3(player, n, &arr!([s("why?")])).await;
                        Functions::npcsay(player, n, &arr!([s("i'm not sure but it seem's as if some of my books"), s("have been re-arranged in my study"), s("it's either that or i'm losing my marbles")])).await;
                    }
                    -1 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello ceril")])).await;
                            Functions::npcsay(player, n, &arr!([s("well hello there"), s("brave adventurer, it's good to see you again"), s("if it wasn't for you"), s("that butler jones would have poisoned me by now")])).await;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hello ceril")])).await;
                            Functions::npcsay(player, n, &arr!([s("i maybe wrong"), s("but ever since i asked for your help"), s("thing's have gone from bad to worse"), s("i think from now on you better keep out of my way")])).await;
                        }
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::BUTLER.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 2 => {
                        Functions::say_3(player, n, &arr!([s("hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello,how are you today?")])).await;
                        Functions::say_3(player, n, &arr!([s("good thanks and yourself")])).await;
                        Functions::npcsay(player, n, &arr!([s("fine and dandy")])).await;
                    }
                    1 => {
                        Functions::say_3(player, n, &arr!([s("hello, what is this building?")])).await;
                        Functions::npcsay(player, n, &arr!([s("this is the property of Sir Ceril Carnillean"), s("of the noble carnillean family"), s("you're welcome to look around"), s("but i'm afraid i'll have to keep an eye on you"), s("we've been having a real problem with thieves"), s("strange cult folk coming out the forest")])).await;
                        Functions::say_3(player, n, &arr!([s("that's a shame")])).await;
                        Functions::npcsay(player, n, &arr!([s("yes well these things are bound to happen"), s("when you're as wealthy as the Varnilleans")])).await;
                        let but_menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Have you any more info on the carnilleans?"), s("How long have you worked here?"), s("Ok then take care")])).await;
                        if but_menu == 0 {
                            Functions::say_3(player, n, &arr!([s("Have you any more info on the carnilleans?")])).await;
                            Functions::npcsay(player, n, &arr!([s("there's a lot i could tell you"), s("about the carnillean family history"), s("i'm afraid if did speak about such matter's"), s("i would lose my job and that i cannot risk")])).await;
                        } else if but_menu == 1 {
                            Functions::say_3(player, n, &arr!([s("how long have you worked here?")])).await;
                            Functions::npcsay(player, n, &arr!([s("long enough to know the carnilleans"), s("are not as innocent or noble as they seem")])).await;
                        } else if but_menu == 2 {
                            Functions::say_3(player, n, &arr!([s("ok then take care")])).await;
                            Functions::npcsay(player, n, &arr!([s("you to")])).await;
                        }
                    }
                    3 => {
                        Functions::say_3(player, n, &arr!([s("how long have you worked here?")])).await;
                        Functions::npcsay(player, n, &arr!([s("long enough to know the carnillean's"), s("are not as innocent or noble as they seem")])).await;
                    }
                    4 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("jones i need to talk to you")])).await;
                            Functions::npcsay(player, n, &arr!([s("do you need some help with your quest?")])).await;
                            Functions::say_3(player, n, &arr!([s("you can stop the act jones"), s("i know you're working for the cult")])).await;
                            Functions::npcsay(player, n, &arr!([s("what? don't be so silly")])).await;
                            Functions::say_3(player, n, &arr!([s("I overheard the cult leader talking about you")])).await;
                            Functions::npcsay(player, n, &arr!([s("look here,you may think you know something"), s("but really you have no idea")])).await;
                            Functions::say_3(player, n, &arr!([s("i know once i reveal the truth"), s("you'll be locked up")])).await;
                            Functions::npcsay(player, n, &arr!([s("you think that old fool ceril"), s("will take your word over mine"), s("he completely trust's me")])).await;
                            Functions::say_3(player, n, &arr!([s("we will have to see about that")])).await;
                            Functions::npcsay(player, n, &arr!([s("i'll warn you once more traveller"), s("don't get involved")])).await;
                            return;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hello there")])).await;
                            Functions::npcsay(player, n, &arr!([s("hello friend,i heard about your handy work"), s("quite amusing really"), s("I'm sure hazeel will be pleased with you anyway"), s("keep up the good work")])).await;
                            return;
                        }
                    }
                    5 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("you fool"), s("did you think you could simply accuse me and save the day?"), s("we've been working on this for years"), s("your interference is only a minor set back to our plans"), s("and when the mighty hazeel does return"), s("the likes of you and the carnilleans will be the first of many to suffer")])).await;
                            return;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::npcsay(player, n, &arr!([s("hello again friend"), s("I see you you have the mark"), s("you should keep that covered up")])).await;
                            Functions::say_3(player, n, &arr!([s("oh that's just an old family pass down")])).await;
                            Functions::npcsay(player, n, &arr!([s("you don't have to pretend to me friend"), s("our cause is one and the same"), s("the sooner lord hazeel is avenged"), s("the better for us and this city")])).await;
                            Functions::say_3(player, n, &arr!([s("have you any idea where the sacred script is")])).await;
                            Functions::npcsay(player, n, &arr!([s("no idea i'm afraid"), s("it must be somewhere in the house"), s("but i can't find it for the life of me"), s("i've searched high and low")])).await;
                            Functions::say_3(player, n, &arr!([s("doesn't ceril get suspisous")])).await;
                            Functions::npcsay(player, n, &arr!([s("that old fool"), s("he can't can't see the forest for the tree's")])).await;
                            return;
                        }
                    }
                    6 => {
                        Functions::say_3(player, n, &arr!([s("hello jones")])).await;
                        Functions::npcsay(player, n, &arr!([s("have you managed to find the script?")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::SCRIPT_OF_HAZEEL.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("I have it here")])).await;
                            Functions::npcsay(player, n, &arr!([s("incredible, we owe you a lot"), s("you better get it back to our hideout as quick as you can"), s("these our exciting times traveller"), s("once the great hazeel returns"), s("things are going to really change around here")])).await;
                        } else {
                            Functions::say_3(player, n, &arr!([s("i'm afraid i've lost it")])).await;
                            Functions::npcsay(player, n, &arr!([s("how could you be so foolish"), s("the future of our people completly relys on that script"), s("you better find it again quickly")])).await;
                        }
                    }
                    -1 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello stranger")])).await;
                            Functions::npcsay(player, n, &arr!([s("why hello there")])).await;
                            Functions::say_3(player, n, &arr!([s("i take it you're the new butler")])).await;
                            Functions::npcsay(player, n, &arr!([s("that's right"), s("i think they had some problems with the last one")])).await;
                            Functions::say_3(player, n, &arr!([s("you could say that")])).await;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hello jones")])).await;
                            Functions::npcsay(player, n, &arr!([s("it's an honour to be in your presence again traveller"), s("I hope things are well")])).await;
                            Functions::say_3(player, n, &arr!([s("not bad, yourself")])).await;
                            Functions::npcsay(player, n, &arr!([s("i'm good thanks")])).await;
                        }
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::HENRYETA.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 1 | 2 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("oh hello"), s("if you wish to look around the carnillean family home"), s("please refraine from touching anything"), s("with those grubby hands of yours")])).await;
                    }
                    3 => {
                        Functions::say_3(player, n, &arr!([s("hello madam")])).await;
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::npcsay(player, n, &arr!([s("i hope you've found those awful holigans"), s("I can't sleep at night")])).await;
                            Functions::say_3(player, n, &arr!([s("i'm working on it madam")])).await;
                            Functions::npcsay(player, n, &arr!([s("i don't know"), s("there really are some strange folk around these parts")])).await;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::npcsay(player, n, &arr!([s("i hope you found those awful hooligans"), s("I can't sleep at night")])).await;
                            Functions::say_3(player, n, &arr!([s("I'm afraid not")])).await;
                            Functions::npcsay(player, n, &arr!([s("you really are useless")])).await;
                            Functions::say_3(player, n, &arr!([s("thanks a lot")])).await;
                        }
                    }
                    4 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("oh, hello there adventurer"), s("i hope you were careful dealing with those nasty men")])).await;
                            Functions::say_3(player, n, &arr!([s("i was fine, thanks")])).await;
                            return;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hello are you ok?")])).await;
                            Functions::npcsay(player, n, &arr!([s("no i'm not ok"), s("those animals slaughtered my precious scruffy"), s("i'll never recover"), s("i'm emotionaly scarred for life")])).await;
                            Functions::say_3(player, n, &arr!([s("i'm sorry to hear that")])).await;
                            Functions::npcsay(player, n, &arr!([s("don't be sorry it's not your fault"), s("just find those animals and punish them severely"), s("before i get to them first")])).await;
                            return;
                        }
                    }
                    5 | 6 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello henyeta")])).await;
                            Functions::npcsay(player, n, &arr!([s("don't think you can accuse my trusted staff"), s("then be friends with me")])).await;
                            Functions::say_3(player, n, &arr!([s("what i said about jones is true")])).await;
                            Functions::npcsay(player, n, &arr!([s("don't be so ridiculous"), s("next you'll tell me he murdered our old butler")])).await;
                            return;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("i'm sorry i'm too depressed to talk to you"), s("poor scruffy...")])).await;
                            Functions::say_3(player, n, &arr!([s("yeah, poor scruffy!")])).await;
                            return;
                        }
                    }
                    -1 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("hello again adventurer\""), s("things really have picked up around here"), s("since you dealt with those nasty cult members"), s("good to hear")])).await;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("i've been instructed by my husband not to talk to you"), s("so go away and leave me alone")])).await;
                            Functions::say_3(player, n, &arr!([s("charming")])).await;
                        }
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::PHILIPE.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 1 | 2 => {
                        Functions::say_3(player, n, &arr!([s("hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("what have you brought me?"), s("I want some more toys")])).await;
                        Functions::say_3(player, n, &arr!([s("I'm afraid i don't have any")])).await;
                        Functions::npcsay(player, n, &arr!([s("toys, i want toys")])).await;
                    }
                    3 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("i want more toys")])).await;
                            Functions::say_3(player, n, &arr!([s("sorry i don't have any")])).await;
                            Functions::npcsay(player, n, &arr!([s("i want sweets, gimme sweets")])).await;
                            Functions::say_3(player, n, &arr!([s("no sorrry i don't have sweets either")])).await;
                            Functions::npcsay(player, n, &arr!([s("i hate you, i want my mum")])).await;
                            return;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("i want more toys")])).await;
                            Functions::say_3(player, n, &arr!([s("sorry i don't have any")])).await;
                            Functions::npcsay(player, n, &arr!([s("i want sweets, gimme sweets")])).await;
                            Functions::say_3(player, n, &arr!([s("no sorrry i don't have sweets either")])).await;
                            Functions::npcsay(player, n, &arr!([s("i hate you, i want my mum")])).await;
                            return;
                        }
                    }
                    4 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("mommy said your here to"), s("kill all the nasty men"), s("that come into our house")])).await;
                            Functions::say_3(player, n, &arr!([s("something like that")])).await;
                            Functions::npcsay(player, n, &arr!([s("can i watch?")])).await;
                            Functions::say_3(player, n, &arr!([s("no")])).await;
                            return;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hello youngster")])).await;
                            Functions::mes(&arr!([s("the boy looks very upset")]));
                            Functions::delay_1(3).await;
                            Functions::npcsay(player, n, &arr!([s("someone killed scruffy"), s("i liked scruffy"), s("he never told me off")])).await;
                            Functions::say_3(player, n, &arr!([s("that's unfortunate")])).await;
                            Functions::npcsay(player, n, &arr!([s("i want my mommy")])).await;
                            return;
                        }
                    }
                    5 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello youngster")])).await;
                            Functions::npcsay(player, n, &arr!([s("daddy say's you dont like Jones"), s("Jones is nice"), s("he brings me toys and sweets")])).await;
                            Functions::say_3(player, n, &arr!([s("jones is a bad person philipe")])).await;
                            Functions::npcsay(player, n, &arr!([s("you're a bad person"), s("i don't like you")])).await;
                            Functions::say_3(player, n, &arr!([s("ok")])).await;
                            return;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("mommy said your here to"), s("kill all the nasty men"), s("that come into our house")])).await;
                            Functions::say_3(player, n, &arr!([s("something like that")])).await;
                            Functions::npcsay(player, n, &arr!([s("can i watch?")])).await;
                            Functions::say_3(player, n, &arr!([s("no")])).await;
                            return;
                        }
                    }
                    6 => {
                        Functions::say_3(player, n, &arr!([s("hello youngster")])).await;
                        Functions::npcsay(player, n, &arr!([s("why are you still here?")])).await;
                        Functions::say_3(player, n, &arr!([s("just looking around")])).await;
                        Functions::npcsay(player, n, &arr!([s("have you got me some toys?")])).await;
                        Functions::say_3(player, n, &arr!([s("no")])).await;
                        Functions::npcsay(player, n, &arr!([s("then i don't like you")])).await;
                        Functions::say_3(player, n, &arr!([s("that's a shame")])).await;
                    }
                    -1 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello philipe")])).await;
                            Functions::npcsay(player, n, &arr!([s("i want more toys")])).await;
                            Functions::say_3(player, n, &arr!([s("sorry i don't have any")])).await;
                            Functions::npcsay(player, n, &arr!([s("i want sweets, gimme sweets")])).await;
                            Functions::say_3(player, n, &arr!([s("no sorrry"), s("I don't have any sweets either")])).await;
                            Functions::npcsay(player, n, &arr!([s("i hate you,i want my mum")])).await;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hello philipe")])).await;
                            Functions::npcsay(player, n, &arr!([s("i want more toys")])).await;
                            Functions::say_3(player, n, &arr!([s("sorry i don't have any")])).await;
                            Functions::npcsay(player, n, &arr!([s("i want sweets, gimme sweets")])).await;
                            Functions::say_3(player, n, &arr!([s("no sorrry"), s("I don't have any sweets either")])).await;
                            Functions::npcsay(player, n, &arr!([s("i hate you,i want my mum")])).await;
                        }
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::CLAUS.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 1 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("sorry i can't talk now"), s("you would be amazed how many"), s("meals this family can go through")])).await;
                    }
                    2 => {
                    }
                    3 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("you're that chap they've asked to help get those nasty folk"), s("that keep breaking in")])).await;
                        Functions::say_3(player, n, &arr!([s("yep, that's me")])).await;
                        Functions::npcsay(player, n, &arr!([s("well i wish the best of luck")])).await;
                    }
                    4 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello there")])).await;
                            Functions::npcsay(player, n, &arr!([s("hello, how are you today")])).await;
                            Functions::say_3(player, n, &arr!([s("not bad thanks")])).await;
                            Functions::npcsay(player, n, &arr!([s("good good")])).await;
                            return;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::npcsay(player, n, &arr!([s("hello there"), s("caught any thieves yet?")])).await;
                            Functions::say_3(player, n, &arr!([s("afraid not")])).await;
                            Functions::npcsay(player, n, &arr!([s("keep at it")])).await;
                            return;
                        }
                    }
                    5 => {
                        if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hello there")])).await;
                            Functions::npcsay(player, n, &arr!([s("i don't understand it"), s("how could someone slip poison in my cooking"), s("without me even noticing"), s("I'll be lucky if the carnilleans don't fire me"), s("those animals how could they do it"), s("poor scruffy")])).await;
                            return;
                        } else if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello there")])).await;
                            Functions::npcsay(player, n, &arr!([s("hello, how are you today")])).await;
                            Functions::say_3(player, n, &arr!([s("not bad thanks")])).await;
                            Functions::npcsay(player, n, &arr!([s("good good")])).await;
                            return;
                        }
                    }
                    6 => {
                        Functions::say_3(player, n, &arr!([s("hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("those animals how could they do it"), s("poor scruffy")])).await;
                    }
                    -1 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello cook")])).await;
                            Functions::npcsay(player, n, &arr!([s("well hello there traveller"), s("are we fit and well")])).await;
                            Functions::say_3(player, n, &arr!([s("yes i'm fine")])).await;
                            Functions::npcsay(player, n, &arr!([s("good to hear")])).await;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hello cook")])).await;
                            Functions::npcsay(player, n, &arr!([s("get out of my kitchen"), s("can't you tell your not welcome around here")])).await;
                        }
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::CARNILLEAN_GUARD.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 1 | 2 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello,i haven't seen you before"), s("if you've come to look at the carnillean family home"), s("just make sure you behave yourself"), s("we've had enough wierdos causing trouble"), s("round here of late")])).await;
                    }
                    3 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("hi i heard you're after the cult"), s("who broke in the other night"), s("blooming wierdo's")])).await;
                    }
                    4 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("hello brave adventurer"), s("keep up the good work")])).await;
                            return;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hello there")])).await;
                            Functions::npcsay(player, n, &arr!([s("oh hello, did you hear?"), s("the cult members have been back"), s("I don't know what they've done"), s("but ceril is really upset")])).await;
                            return;
                        }
                    }
                    5 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("hello adventurer"), s("i heard you've accused butler jones"), s("of being involved with the cult"), s("that's right"), s("to be honest i haven't"), s("trusted him since he turned up here"), s("a day after the old butler died"), s("it seems too much of a coincidence to me")])).await;
                            return;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("hello adventurer"), s("you're still hanging around then")])).await;
                            return;
                        }
                    }
                    6 => {
                        Functions::say_3(player, n, &arr!([s("hello guard")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello there"), s("i hope you find the cult soon"), s("we think there may have been another burglary")])).await;
                        Functions::say_3(player, n, &arr!([s("that's worrying")])).await;
                        Functions::npcsay(player, n, &arr!([s("i just don't know how they do it"), s("it seems like they're right under our noses")])).await;
                    }
                    -1 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("well if it isn't our own local hero"), s("it's good to see you in these parts again")])).await;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("you again"), s("didn't i tell you you're not welcome around here"), s("now leave before we have to get rough with you")])).await;
                        }
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::CLIVET.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("what do you want traveller")])).await;
                        Functions::say_3(player, n, &arr!([s("just passing by")])).await;
                        Functions::npcsay(player, n, &arr!([s("you have no business here"), s("leave...now")])).await;
                    }
                    1 => {
                        Functions::say_3(player, n, &arr!([s("do you know the carnilleans?")])).await;
                        Functions::npcsay(player, n, &arr!([s("i'll mind my business you mind yours")])).await;
                        Functions::say_3(player, n, &arr!([s("look i know you're hiding something"), s("i've heard there's a cult hideout down here")])).await;
                        Functions::npcsay(player, n, &arr!([s("if you know what's best for you you'll leave now")])).await;
                        Functions::say_3(player, n, &arr!([s("i have my orders")])).await;
                        Functions::npcsay(player, n, &arr!([s("so that two faced cold hearted snob has got to you too has he?")])).await;
                        Functions::say_3(player, n, &arr!([s("ceril carnillean is a decent man")])).await;
                        Functions::npcsay(player, n, &arr!([s("there's a lot more than meets the eye to the carnilleans"), s("and none of it's decent")])).await;
                        player.update_quest_stage_questinterface_int(&self.up(), 2);
                        let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("What do you mean?"), s("I've heard enough of your rubbish")])).await;
                        if menu == 0 {
                            Functions::say_3(player, n, &arr!([s("what do you mean?")])).await;
                            Functions::npcsay(player, n, &arr!([s("the carnillean family house does not belong to them"), s("it's original owner was lord hazeel"), s("hazeel was one of the mahjarrat followers of zamorak"), s("The carnilleans harassed hazeel and his family for decades"), s("then one night they stormed hazeel's home"), s("one by one they tortured and then butchered him and his family"), s("the next day the carnillean forefathers moved into the property"), s("they've lived there on hazeel's wealth ever since")])).await;
                            Functions::say_3(player, n, &arr!([s("ardounge history and pollitics are not my concern"), s("i've been asked to do a job and i plan to carry it through")])).await;
                            Functions::npcsay(player, n, &arr!([s("well now i'm asking you to do a job"), s("hazeel is going to return my friend"), s("those who aid his journey will gain rewards"), s("help us avenge hazeel's spirit so he may return")])).await;
                            let choose_side_menu: i32 = Functions::multi_4(player, n, false, &arr!([s("You're crazy, i'd never help you"), s("So what would i have to do?")])).await;
                            if choose_side_menu == 0 {
                                Functions::say_3(player, n, &arr!([s("You're crazy, i'd never help you")])).await;
                                Functions::npcsay(player, n, &arr!([s("then you're a fool"), s("go back to your adventures traveller")])).await;
                                Functions::mes(&arr!([s("clivet boards the raft and pushes of down the sewer system")]));
                                Functions::delay_1(3).await;
                                n.remove();
                                Functions::mes(&arr!([s("you hear him call out")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("@yel@clivet:you'll never find us...")]));
                                Functions::delay_1(3).await;
                                player.update_quest_stage_questinterface_int(&self.up(), 3);
                                player.get_cache().store(&s("good_side"), Some(true));
                            } else if choose_side_menu == 1 {
                                Functions::say_3(player, n, &arr!([s("so what would i have to do?")])).await;
                                Functions::npcsay(player, n, &arr!([s("first you must prove your loyalty to the cause"), s("you must kill one of the carnillean family members"), s("then we will know who's side you're really on"), s("so will you do it?")])).await;
                                let which_side_menu: i32 = Functions::multi_4(player, n, false, &arr!([s("No i won't do it"), s("Ok i'll do it")])).await;
                                if which_side_menu == 0 {
                                    Functions::say_3(player, n, &arr!([s("no i won't do it")])).await;
                                    Functions::npcsay(player, n, &arr!([s("then you're a fool"), s("go back to your adventures traveller")])).await;
                                    Functions::mes(&arr!([s("clivet boards the raft and pushes of down the sewer system")]));
                                    Functions::delay_1(3).await;
                                    n.remove();
                                    Functions::mes(&arr!([s("you hear him call out")]));
                                    Functions::delay_1(3).await;
                                    Functions::mes(&arr!([s("@yel@clivet:you'll never find us...")]));
                                    Functions::delay_1(3).await;
                                    player.update_quest_stage_questinterface_int(&self.up(), 3);
                                    player.get_cache().store(&s("good_side"), Some(true));
                                } else if which_side_menu == 1 {
                                    Functions::say_3(player, n, &arr!([s("ok, i'll do it")])).await;
                                    Functions::npcsay(player, n, &arr!([s("good, few see through the carnillean lies"), s("but i guessed you were of stronger character"), s("here take this poison, pour it into one of their meals"), s("once the deed is done return here")])).await;
                                    Functions::give(player, ItemId::POISON.id(), 1);
                                    player.update_quest_stage_questinterface_int(&self.up(), 3);
                                    player.get_cache().store(&s("evil_side"), Some(true));
                                }
                            }
                        } else if menu == 1 {
                            Functions::say_3(player, n, &arr!([s("I've heard enough of your rubbish")])).await;
                            Functions::npcsay(player, n, &arr!([s("then leave, fool")])).await;
                        }
                    }
                    2 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("so you've returned\""), s("now do you want to know the truth about the carnilleans?")])).await;
                        let menu2: i32 = Functions::multi_4(player, n, false, &arr!([s("What do you mean?"), s("I've heard enough of your rubbish")])).await;
                        if menu2 == 0 {
                            Functions::say_3(player, n, &arr!([s("what do you mean?")])).await;
                            Functions::npcsay(player, n, &arr!([s("the carnillean family house does not belong to them"), s("it's original owner was lord hazeel"), s("hazeel was one of the mahjarrat followers of zamorak"), s("The carnilleans harassed hazeel and his family for decades"), s("then one night they stormed hazeel's home"), s("one by one they tortured and then butchered him and his family"), s("the next day the carnillean forefathers moved into the property"), s("they've lived there on hazeel's wealth ever since")])).await;
                            Functions::say_3(player, n, &arr!([s("ardounge history and pollitics are not my concern"), s("i've been asked to do a job and i plan to carry it through")])).await;
                            Functions::npcsay(player, n, &arr!([s("well now i'm asking you to do a job"), s("hazeel is going to return my friend"), s("those who aid his journey will gain rewards"), s("help us avenge hazeel's spirit so he may return")])).await;
                            let choose_side_menu: i32 = Functions::multi_4(player, n, false, &arr!([s("You're crazy, i'd never help you"), s("So what would i have to do?")])).await;
                            if choose_side_menu == 0 {
                                Functions::say_3(player, n, &arr!([s("You're crazy, i'd never help you")])).await;
                                Functions::npcsay(player, n, &arr!([s("then you're a fool"), s("go back to your adventures traveller")])).await;
                                Functions::mes(&arr!([s("the man jumps onto a small raft")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("and pushes off down the sewer system")]));
                                Functions::delay_1(3).await;
                                n.remove();
                                Functions::mes(&arr!([s("you hear him call out")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("@yel@clivet:you'll never find us...")]));
                                Functions::delay_1(3).await;
                                player.update_quest_stage_questinterface_int(&self.up(), 3);
                                player.get_cache().store(&s("good_side"), Some(true));
                            } else if choose_side_menu == 1 {
                                Functions::say_3(player, n, &arr!([s("so what would i have to do?")])).await;
                                Functions::npcsay(player, n, &arr!([s("first you must prove your loyalty to the cause"), s("you must kill one of the carnillean family members"), s("then we will know who's side you're really on"), s("so will you do it?")])).await;
                                let which_side_menu: i32 = Functions::multi_4(player, n, false, &arr!([s("No i won't do it"), s("Ok i'll do it")])).await;
                                if which_side_menu == 0 {
                                    Functions::say_3(player, n, &arr!([s("no i won't do it")])).await;
                                    Functions::npcsay(player, n, &arr!([s("then you're a fool"), s("go back to your adventures traveller")])).await;
                                    Functions::mes(&arr!([s("clivet boards the raft and pushes of down the sewer system")]));
                                    Functions::delay_1(3).await;
                                    n.remove();
                                    Functions::mes(&arr!([s("you hear him call out")]));
                                    Functions::delay_1(3).await;
                                    Functions::mes(&arr!([s("@yel@clivet:you'll never find us...")]));
                                    Functions::delay_1(3).await;
                                    player.update_quest_stage_questinterface_int(&self.up(), 3);
                                    player.get_cache().store(&s("good_side"), Some(true));
                                } else if which_side_menu == 1 {
                                    Functions::say_3(player, n, &arr!([s("ok, i'll do it")])).await;
                                    Functions::npcsay(player, n, &arr!([s("good, few see through the carnillean lies"), s("but i guessed you were of stronger character"), s("here take this poison, pour it into one of their meals"), s("once the deed is done return here")])).await;
                                    Functions::give(player, ItemId::POISON.id(), 1);
                                    player.update_quest_stage_questinterface_int(&self.up(), 3);
                                    player.get_cache().store(&s("evil_side"), Some(true));
                                }
                            }
                        } else if menu2 == 1 {
                            Functions::say_3(player, n, &arr!([s("I've heard enough of your rubbish")])).await;
                            Functions::npcsay(player, n, &arr!([s("then leave, fool")])).await;
                        }
                    }
                    3 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello there")])).await;
                            Functions::npcsay(player, n, &arr!([s("oh not you again")])).await;
                            Functions::say_3(player, n, &arr!([s("where is the cult hideout?")])).await;
                            Functions::npcsay(player, n, &arr!([s("you're a fool if you think you'll ever find it"), s("soon hazeel will return and you'll be punished")])).await;
                            return;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hello there")])).await;
                            Functions::npcsay(player, n, &arr!([s("traveller you have a mission"), s("go to the carnillean house and poison their meal")])).await;
                            return;
                        }
                    }
                    4 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("You again! I warned you to keep away"), s("hazeel will punish you for your interference")])).await;
                            return;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            if !player.get_carried_items().has_catalog_id_2(ItemId::MARK_OF_HAZEEL.id(), &Optional::of(&Some(false))) {
                                Functions::say_3(player, n, &arr!([s("hello"), s("I poured the poison into the carnillean's meal as requested")])).await;
                                Functions::npcsay(player, n, &arr!([s("yes we have people on the inside who informed me of your deed"), s("hazeel will reward you for your loyalty")])).await;
                                Functions::say_3(player, n, &arr!([s("ok, so what's next?")])).await;
                                Functions::npcsay(player, n, &arr!([s("first you must wear the sign of hazeel")])).await;
                                Functions::mes(&arr!([s("clivet hands you a small metal amulet")]));
                                Functions::delay_1(3).await;
                                Functions::give(player, ItemId::MARK_OF_HAZEEL.id(), 1);
                                Functions::npcsay(player, n, &arr!([s("the amulet is proof to other cult members that you're one of us"), s("it is also the key to finding the cult hideout")])).await;
                                Functions::say_3(player, n, &arr!([s("in what way?")])).await;
                                Functions::npcsay(player, n, &arr!([s("the flow of the sewer's are controlled by 5 sewer valves above"), s("turn them correctly and the sewer will carry you to the hideout"), s("the sign of hazeel is your guide - you must begin at the tail"), s("The cult leader alomone shall be expecting you")])).await;
                            } else {
                                Functions::say_3(player, n, &arr!([s("hello")])).await;
                                Functions::npcsay(player, n, &arr!([s("hello traveller"), s("have you found the cult hideout yet?")])).await;
                                Functions::say_3(player, n, &arr!([s("not yet im afraid")])).await;
                                Functions::npcsay(player, n, &arr!([s("hurry! soon hazeel will return")])).await;
                            }
                            return;
                        }
                    }
                    5 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("You again! I warned you to keep away"), s("hazeel will punish you for your interference")])).await;
                            return;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("hello traveller"), s("all we need now is the sacred script of hazeel"), s("once we have that Hazeel can return")])).await;
                            return;
                        }
                    }
                    6 => {
                        Functions::say_3(player, n, &arr!([s("hello again")])).await;
                        Functions::npcsay(player, n, &arr!([s("have you managed to find the script of hazeel?")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::SCRIPT_OF_HAZEEL.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("yes, i found it in the house")])).await;
                            Functions::npcsay(player, n, &arr!([s("amazing, the last piece"), s("now the time has come to change history and avenge lord hazeel"), s("take the script to alomone as quick as you can")])).await;
                        } else {
                            Functions::say_3(player, n, &arr!([s("errm, no, i misplaced it")])).await;
                            Functions::npcsay(player, n, &arr!([s("go to the house and don't return until you have the script")])).await;
                        }
                    }
                    -1 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("You again! I warned you to keep away"), s("bother someone else"), s("go find some goblins to hack up")])).await;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("It's good to see you again"), s("i am patiently waiting for for hazeel to call upon me")])).await;
                        }
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::CULT_MEMBER.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 1 | 2 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("what how did you get in here?"), s("leave now traveller")])).await;
                    }
                    3 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello there")])).await;
                            Functions::npcsay(player, n, &arr!([s("what, how did you get in here"), s("leave now traveller")])).await;
                            n.set_chasing(player);
                            return;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hello there")])).await;
                            Functions::npcsay(player, n, &arr!([s("can't you see i'm busy"), s("the great hazeel shall return soon")])).await;
                            return;
                        }
                    }
                    4 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("what, an outsider"), s("how did you get in here"), s("you must leave, now")])).await;
                            n.set_chasing(player);
                            return;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hi")])).await;
                            Functions::npcsay(player, n, &arr!([s("hello, oh, are you new")])).await;
                            Functions::say_3(player, n, &arr!([s("that's right")])).await;
                            Functions::npcsay(player, n, &arr!([s("well it's good to have you on board"), s("soon we should retrieved the sacred hazeel script"), s("then at last we can bring are lord back from the dead")])).await;
                            return;
                        }
                    }
                    5 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("what, an outsider"), s("how did you get in here"), s("you must leave, now")])).await;
                            n.set_chasing(player);
                            return;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("hello there"), s("untill we have the hazeel script"), s("we cannot summon our master")])).await;
                            return;
                        }
                    }
                    6 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("you truly are our savior"), s("you found the script of hazeel"), s("now his injustice can be resolved")])).await;
                    }
                    -1 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("An outsider!"), s("how did you get in here?"), s("leave now fool or die")])).await;
                            n.set_chasing(player);
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("the traveller returns"), s("we are forever in your dept brave adventurer"), s("i bow before you")])).await;
                        }
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::ALOMONE.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 1 | 2 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("what, an intruder"), s("kill him")])).await;
                        let cults: Npc = Functions::ifnearvisnpc(player, NpcId::CULT_MEMBER.id(), 20);
                        if !cults.is_null() {
                            cults.set_chasing(player);
                        }
                    }
                    3 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::npcsay(player, n, &arr!([s("How did get you get in here?")])).await;
                            Functions::say_3(player, n, &arr!([s("I've come for the carnillean family armour")])).await;
                            Functions::npcsay(player, n, &arr!([s("I thought I told the butler to get rid of you"), s("he must be going soft")])).await;
                            Functions::say_3(player, n, &arr!([s("so the butler is working for you too?"), s("Why's it always the Butler? I should have guessed")])).await;
                            Functions::delay_1(3).await;
                            n.set_chasing(player);
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("Can't you see I'm busy?")])).await;
                            return;
                        }
                    }
                    4 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello alomone")])).await;
                            Functions::npcsay(player, n, &arr!([s("out of my way"), s("can't you see we're busy here?")])).await;
                            n.set_chasing(player);
                            return;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hi there")])).await;
                            Functions::npcsay(player, n, &arr!([s("well well, we have a new recruit"), s("Clivet told me about your willingness to prove yourself"), s("we must retrieve the sacred script of hazeel"), s("From the Carnillean house"), s("an ancient spell which if read over Hazeel's grave"), s("will bring him back to this world"), s("the Carnilleans aren't aware of it's existence"), s("we have eyes in the house"), s("Butler Jones is one of us"), s("go back to the house and try to find the script")])).await;
                            player.update_quest_stage_questinterface_int(&self.up(), 5);
                            return;
                        }
                    }
                    5 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("out of my way"), s("can't you see we're busy here?")])).await;
                            return;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hello alomone")])).await;
                            Functions::npcsay(player, n, &arr!([s("hazeel has waited long enough traveller"), s("the sooner you find the hazeel script the better")])).await;
                            return;
                        }
                    }
                    6 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("Do you have the sacred script of hazeel?")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::SCRIPT_OF_HAZEEL.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("yes I have it here")])).await;
                            Functions::npcsay(player, n, &arr!([s("finally our lord hazeel can return")])).await;
                            Functions::mes(&arr!([s("alomone takes the hazeel script")]));
                            Functions::delay_1(3).await;
                            player.get_carried_items().remove(&Item::new(ItemId::SCRIPT_OF_HAZEEL.id()));
                            Functions::npcsay(player, n, &arr!([s("with these words our lord will return and save us all"), s("come with me adventurer and let the ceromony begin")])).await;
                            player.teleport(580, 3419);
                            n.teleport(580, 3419);
                            Functions::npcsay(player, n, &arr!([s("I do this for you lord hazeel and all followers of zamorak")])).await;
                            Functions::mes(&arr!([s("alomone kneels down infront of the shrine")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("he begins to read the script")]));
                            Functions::delay_1(3).await;
                            player.message(&s("the language is something you have never heard"));
                            Functions::mes(&arr!([s("alomone reads on")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("Alomone finishes the script")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("the room is silent")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("suddenly a shrill scream comes from the coffin of hazeel")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("A shadowy figure appears")]));
                            Functions::delay_1(3).await;
                            let lord_hazeel: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::LORD_HAZEEL.id(), 580, 3420, TimeUnit::SECONDS.to_millis(120) as i32);
                            ActionSender::send_tele_bubble(player, 580, 3420, true);
                            for pe in player.get_view_area().get_players_in_view().each() {
                                ActionSender::send_tele_bubble(&pe, 580, 3420, true);
                            }
                            let interaction: NpcInteraction = NpcInteraction::NPC_TALK_TO;
                            NpcInteraction::set_interactions(&lord_hazeel, player, interaction);
                            Functions::mes(&arr!([s("the cult begin to chant")]));
                            Functions::delay_1(3).await;
                            Functions::npcsay(player, &lord_hazeel, &arr!([s("my followers i am proud of you all"), s("I never expected to retun to these lands"), s("I can see I have much to attend to"), s("In due time you will all be rewarded for your part"), s("brave adventurer, i believe your contribution was the most critical"), s("i owe you much, you may not be a follower of the great zamorak"), s("but you understand injustice and anger"), s("for this I certainly shall call upon your help in the future"), s("my people gain strength day to day"), s("you would be wise to join us while you can")])).await;
                            Functions::say_3(player, &lord_hazeel, &arr!([s("I fight for myself")])).await;
                            Functions::npcsay(player, &lord_hazeel, &arr!([s("hmm, fair enough for now"), s("I shall reward you with money"), s("But your reward of Zamorak's approval is far greater")])).await;
                            player.send_quest_complete(ServerConstantsQuests::THE_HAZEEL_CULT).await;
                            Functions::npcsay(player, &lord_hazeel, &arr!([s("now i must leave you"), s("i have much business to attend to with my brothers in the north"), s("i will see you all again but be aware"), s("soon much blood will be spilt over runescape")])).await;
                            if !lord_hazeel.is_null() {
                                lord_hazeel.remove();
                            }
                            ActionSender::send_tele_bubble(player, 580, 3420, true);
                            for pe in player.get_view_area().get_players_in_view().each() {
                                ActionSender::send_tele_bubble(&pe, 580, 3420, true);
                            }
                        } else {
                            Functions::say_3(player, n, &arr!([s("i'm afraid not")])).await;
                            Functions::npcsay(player, n, &arr!([s("we need the script if hazeel is to return")])).await;
                        }
                    }
                    -1 => {
                        if player.get_cache().has_key(&s("good_side")) {
                            Functions::say_3(player, n, &arr!([s("hello again")])).await;
                            Functions::npcsay(player, n, &arr!([s("leave here now intruder"), s("before i loose my patience")])).await;
                        } else if player.get_cache().has_key(&s("evil_side")) {
                            Functions::say_3(player, n, &arr!([s("hello again")])).await;
                            Functions::npcsay(player, n, &arr!([s("we wait patiently for lord hazeel's calling")])).await;
                            Functions::say_3(player, n, &arr!([s("ok, take care")])).await;
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn block_kill_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::ALOMONE.id();
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::ALOMONE.id() {
                if player.get_cache().has_key(&s("good_side")) {
                    if !player.get_carried_items().has_catalog_id_2(ItemId::CARNILLEAN_ARMOUR.id(), &Optional::<Option<bool>>::empty()) {
                        Functions::mes(&arr!([s("you have killed alomone")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("lying behind his corpse")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("you see the carnillean family armour")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("you place it in your bag")]));
                        Functions::delay_1(3).await;
                        Functions::give(player, ItemId::CARNILLEAN_ARMOUR.id(), 1);
                        if player.get_quest_stage_questinterface(&self.up()) == 3 {
                            player.update_quest_stage_questinterface_int(&self.up(), 4);
                        }
                    }
                }
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return DataConversions::in_array(&arr!([HazeelCult::BUTLERS_CUPBOARD_OPEN, HazeelCult::BUTLERS_CUPBOARD_CLOSED, HazeelCult::BASEMENT_CRATE, HazeelCult::TOP_LEVEL_BOOKCASE, HazeelCult::CARNILLEAN_CHEST_CLOSED]), obj.get_id());
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == HazeelCult::BUTLERS_CUPBOARD_OPEN || obj.get_id() == HazeelCult::BUTLERS_CUPBOARD_CLOSED {
                if command.equals_ignore_case(&s("open")) {
                    Functions::open_cupboard(obj, player, HazeelCult::BUTLERS_CUPBOARD_OPEN);
                } else if command.equals_ignore_case(&s("close")) {
                    Functions::close_cupboard(obj, player, HazeelCult::BUTLERS_CUPBOARD_CLOSED);
                } else {
                    Functions::mes(&arr!([s("you search the cupboard")]));
                    Functions::delay_1(3).await;
                    if player.get_quest_stage_questinterface(&self.up()) == 5 && player.get_cache().has_key(&s("good_side")) {
                        Functions::mes(&arr!([s("you find a bottle of poison")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("and a strange amulet")]));
                        Functions::delay_1(3).await;
                        let ceril: Npc = Functions::ifnearvisnpc(player, NpcId::CERIL.id(), 10);
                        if !ceril.is_null() {
                            Functions::mes(&arr!([s("you pass your finds to ceril")]));
                            Functions::delay_1(3).await;
                            Functions::say_3(player, &ceril, &arr!([s("look what i've found?")])).await;
                            Functions::npcsay(player, &ceril, &arr!([s("what's this for jones?")])).await;
                            Functions::mes(&arr!([s("ceril takes the bottle")]));
                            Functions::delay_1(3).await;
                            Functions::npcsay(player, &ceril, &arr!([s("i don't believe it, it's poison")])).await;
                            let butler: Npc = Functions::ifnearvisnpc(player, NpcId::BUTLER.id(), 10);
                            Functions::npcsay(player, &butler, &arr!([s("mr carnillean, it's for the rats"), s("i'm just a loyal servent")])).await;
                            Functions::npcsay(player, &ceril, &arr!([s("i've seen this amulet before"), s("the thieves that broke in"), s("one of them  was wearing exactly the same amulet"), s("jones i don't believe it"), s("we trusted you")])).await;
                            Functions::npcsay(player, &butler, &arr!([s("that's because you're an old fool ceril"), s("I should have got rid of you and your family weeks ago")])).await;
                            Functions::mes(&arr!([s("ceril calls for the guards")]));
                            Functions::delay_1(3).await;
                            Functions::npcsay(player, &butler, &arr!([s("don't worry ceril"), s("we'll make sure you and your family pay")])).await;
                            Functions::npcsay(player, &ceril, &arr!([s("looks like i owe you an apology traveller")])).await;
                            Functions::say_3(player, &ceril, &arr!([s("that's ok, we all make mistakes")])).await;
                            Functions::npcsay(player, &ceril, &arr!([s("if it wasn't for you he could have poisoned my whole family"), s("i'm sorry for the way i spoke to you"), s("the least i can do is give you a proper reward")])).await;
                            player.send_quest_complete(ServerConstantsQuests::THE_HAZEEL_CULT).await;
                            Functions::say_3(player, &ceril, &arr!([s("thanks ceril")])).await;
                            Functions::npcsay(player, &ceril, &arr!([s("thankyou, you're welcome here any time traveller")])).await;
                        }
                    } else {
                        Functions::mes(&arr!([s("but find nothing")]));
                        Functions::delay_1(3).await;
                    }
                }
            } else if obj.get_id() == HazeelCult::BASEMENT_CRATE {
                Functions::mes(&arr!([s("you search the crate")]));
                Functions::delay_1(3).await;
                if player.get_quest_stage_questinterface(&self.up()) == 5 && player.get_cache().has_key(&s("evil_side")) {
                    if !player.get_carried_items().has_catalog_id_2(ItemId::CARNILLEAN_KEY.id(), &Optional::of(&Some(false))) {
                        player.message(&s("under the food packages"));
                        player.message(&s("you find an old rusty key"));
                        Functions::give(player, ItemId::CARNILLEAN_KEY.id(), 1);
                    } else {
                        player.message(&s("but find nothing"));
                    }
                } else {
                    player.message(&s("but find nothing"));
                }
            } else if obj.get_id() == HazeelCult::TOP_LEVEL_BOOKCASE {
                Functions::mes(&arr!([s("you search the book case")]));
                Functions::delay_1(3).await;
                if player.get_quest_stage_questinterface(&self.up()) == 5 && player.get_cache().has_key(&s("evil_side")) {
                    Functions::mes(&arr!([s("as you pull out one of the books")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("the shelves slide to the side")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("revealing a secret passage")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("you walk through")]));
                    Functions::delay_1(3).await;
                    player.teleport(614, 2504);
                    Functions::mes(&arr!([s("the passage leads upwards")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("to an empty room")]));
                    Functions::delay_1(3).await;
                } else {
                    player.message(&s("but find nothing interesting"));
                }
            } else if obj.get_id() == HazeelCult::CARNILLEAN_CHEST_CLOSED {
                player.message(&s("the chest is locked"));
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == HazeelCult::CARNILLEAN_CHEST_CLOSED && item.get_catalog_id() == ItemId::CARNILLEAN_KEY.id();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == HazeelCult::CARNILLEAN_CHEST_CLOSED && item.get_catalog_id() == ItemId::CARNILLEAN_KEY.id() {
                player.message(&s("you use the key to open"));
                player.message(&s("the chest"));
                Functions::changeloc_3(obj, HazeelCult::CARNILLEAN_CHEST_OPEN, 437);
                player.message(&s("inside the chest you find the sacred script of hazeel"));
                Functions::give(player, ItemId::SCRIPT_OF_HAZEEL.id(), 1);
                if player.get_quest_stage_questinterface(&self.up()) == 5 {
                    player.update_quest_stage_questinterface_int(&self.up(), 6);
                }
            }
        })
    }
}
