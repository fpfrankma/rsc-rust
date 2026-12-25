// Translated from com.openrsc.server.plugins.authentic.quests.members.MurderMystery by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub MurderMystery(MurderMysteryFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.MurderMystery" [QuestInterface, TalkNpcTrigger, TakeObjTrigger, OpBoundTrigger, OpLocTrigger, UseInvTrigger, UseLocTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| MurderMystery::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| MurderMystery::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| MurderMystery::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| MurderMystery::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| MurderMystery::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| MurderMystery::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| MurderMystery::of(this).on_talk_npc(player, n);
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, i| MurderMystery::of(this).block_take_obj(player, i);
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, i| MurderMystery::of(this).on_take_obj(player, i);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| MurderMystery::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| MurderMystery::of(this).on_op_bound(player, obj, click);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| MurderMystery::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| MurderMystery::of(this).on_op_loc(player, obj, command);
        USE_INV_TRIGGER_BLOCK_USE_INV: fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool = |this, player, inv_index, item1, item2| MurderMystery::of(this).block_use_inv(player, inv_index, item1, item2);
        USE_INV_TRIGGER_ON_USE_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()> = |this, player, inv_index, item1, item2| MurderMystery::of(this).on_use_inv(player, inv_index, item1, item2);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, game_object, item| MurderMystery::of(this).on_use_loc(player, game_object, item);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, game_object, item| MurderMystery::of(this).block_use_loc(player, game_object, item);
    }
}

impl MurderMystery {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::MURDER_MYSTERY;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Murder Mystery (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::MURDER_MYSTERY().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let reward: QuestReward = Quest::MURDER_MYSTERY().get().reward();
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            player.message(&s("You have completed the Murder Mystery Quest"));
        })
    }
    pub fn sinclair_suspect_dialogue<'a>(player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([s("I'm here to help the guards with their investigation")])).await;
            if n.get_id() == NpcId::CAROL_SINCLAIR.id() {
                Functions::npcsay(player, n, &arr!([s("Well, ask what you want to know then")])).await;
            } else if n.get_id() == NpcId::ELIZABETH_SINCLAIR.id() {
                Functions::npcsay(player, n, &arr!([s("What's so important you need to bother me with then?")])).await;
            } else if n.get_id() == NpcId::ANNA_SINCLAIR.id() {
                Functions::npcsay(player, n, &arr!([s("Oh really? what do you want to know then?")])).await;
            } else if n.get_id() == NpcId::FRANK_SINCLAIR.id() {
                Functions::npcsay(player, n, &arr!([s("Good for you. Now what do you want?"), s("And can you spare me any money? I'm a little short...")])).await;
            } else if n.get_id() == NpcId::BOB_SINCLAIR.id() {
                Functions::npcsay(player, n, &arr!([s("I suppose I had better talk to you then.")])).await;
            } else if n.get_id() == NpcId::DAVID_SINCLAIR.id() {
                Functions::npcsay(player, n, &arr!([s("And? Make this quick, I have better things to"), s("do than be interrogated by halfwits all day")])).await;
            }
            let mut menu: i32 = 0;
            if player.get_cache().has_key(&s("poison_opt")) && player.get_cache().has_key(&s("thread")) {
                menu = Functions::multi_3(player, n, &arr!([s("Who do you think was responsible?"), s("Where were you when the murder happened?"), s("Do you recognise this thread?"), s("Why did you buy poison the other day?")])).await;
            } else if player.get_cache().has_key(&s("poison_opt")) && !player.get_cache().has_key(&s("thread")) {
                menu = Functions::multi_3(player, n, &arr!([s("Who do you think was responsible?"), s("Where were you when the murder happened?"), s("Why did you buy poison the other day?")])).await;
            } else if player.get_cache().has_key(&s("thread")) {
                menu = Functions::multi_3(player, n, &arr!([s("Who do you think was responsible?"), s("Where were you when the murder happened?"), s("Do you recognise this thread?")])).await;
            } else {
                menu = Functions::multi_3(player, n, &arr!([s("Who do you think was responsible?"), s("Where were you when the murder happened?")])).await;
            }
            if menu == 0 {
                if n.get_id() == NpcId::CAROL_SINCLAIR.id() {
                    Functions::npcsay(player, n, &arr!([s("I don't know. I think its very convenient"), s("that you have arrived here so soon after it happened."), s("Maybe it was you")])).await;
                } else if n.get_id() == NpcId::ELIZABETH_SINCLAIR.id() {
                    Functions::npcsay(player, n, &arr!([s("Could have been anyone. The old man was an"), s("idiot. Hes been asking for it for years.")])).await;
                } else if n.get_id() == NpcId::ANNA_SINCLAIR.id() {
                    Functions::npcsay(player, n, &arr!([s("It was clearly an intruder.")])).await;
                    Functions::say_3(player, n, &arr!([s("Well, I don't think it was")])).await;
                    Functions::npcsay(player, n, &arr!([s("It was one of our lazy servants then")])).await;
                } else if n.get_id() == NpcId::FRANK_SINCLAIR.id() {
                    Functions::npcsay(player, n, &arr!([s("I don't know."), s("You don't know how long it takes an inheritance"), s("to come through do you? I could really use that"), s("money pretty soon...")])).await;
                } else if n.get_id() == NpcId::BOB_SINCLAIR.id() {
                    Functions::npcsay(player, n, &arr!([s("I don't really care as long as noone thinks its me"), s("Maybe that strange poison seller who headed towards the seers village.")])).await;
                } else if n.get_id() == NpcId::DAVID_SINCLAIR.id() {
                    Functions::npcsay(player, n, &arr!([s("I don't really know or care"), s("Frankly, the old man deserved to die"), s("There was a suspicious red headed man who came"), s("to the house the other day selling poison now I"), s("think about it. Last I saw he was headed towards"), s("the tavern in the Seers village.")])).await;
                }
            } else if menu == 1 {
                if n.get_id() == NpcId::CAROL_SINCLAIR.id() {
                    Functions::npcsay(player, n, &arr!([s("Why? Are you accusing me of something?"), s("You seem to have a very high opinion of yourself"), s("I was in my room if you must know, alone.")])).await;
                } else if n.get_id() == NpcId::ELIZABETH_SINCLAIR.id() {
                    Functions::npcsay(player, n, &arr!([s("I was out")])).await;
                    Functions::say_3(player, n, &arr!([s("Care to be any more specific?")])).await;
                    Functions::npcsay(player, n, &arr!([s("not really. I don't have to justify myself to the likes of you."), s("I know the king personally you know. Now are we finished here?")])).await;
                } else if n.get_id() == NpcId::ANNA_SINCLAIR.id() {
                    Functions::npcsay(player, n, &arr!([s("in the library. Noone else was there so"), s("you'll just have to take my word for it")])).await;
                } else if n.get_id() == NpcId::FRANK_SINCLAIR.id() {
                    Functions::npcsay(player, n, &arr!([s("I don't know, somewhere around here probably."), s("Could you spare me a few coins?"), s("I'll be able to pay you double tomorrow"), s("its just theres this poker night tonight in town...")])).await;
                } else if n.get_id() == NpcId::BOB_SINCLAIR.id() {
                    Functions::npcsay(player, n, &arr!([s("I was walking by myself in the garden.")])).await;
                    Functions::say_3(player, n, &arr!([s("And can anyone vouch for that?")])).await;
                    Functions::npcsay(player, n, &arr!([s("No. But I was.")])).await;
                } else if n.get_id() == NpcId::DAVID_SINCLAIR.id() {
                    Functions::npcsay(player, n, &arr!([s("that is none of your business."), s("Are we finished now, or are you just going"), s("to stand there irritating me with your"), s("idiotic questions all day?")])).await;
                }
            } else if menu == 2 && player.get_cache().has_key(&s("thread")) {
                if n.get_id() == NpcId::CAROL_SINCLAIR.id() && !player.get_carried_items().has_catalog_id(ItemId::THREAD_RED.id()) {
                    player.message(&s("you show Carol the thread found at the crime scene"));
                    Functions::npcsay(player, n, &arr!([s("Its some thread. Sorry, do you have a point here?"), s("Or do you just enjoy wasting peoples time?")])).await;
                } else if n.get_id() == NpcId::CAROL_SINCLAIR.id() && player.get_carried_items().has_catalog_id(ItemId::THREAD_RED.id()) {
                    player.message(&s("You show her the thread from the study window"));
                    Functions::npcsay(player, n, &arr!([s("Its some red thread... it kind of looks like the"), s("Same material as my trousers. But obviously its not.")])).await;
                } else if n.get_id() == NpcId::ELIZABETH_SINCLAIR.id() && !player.get_carried_items().has_catalog_id(ItemId::THREAD_BLUE.id()) {
                    player.message(&s("You show her the thread from the study window"));
                    Functions::npcsay(player, n, &arr!([s("Its some thread. You're not very good"), s("at this whole investigation thing are you?")])).await;
                } else if n.get_id() == NpcId::ELIZABETH_SINCLAIR.id() && player.get_carried_items().has_catalog_id(ItemId::THREAD_BLUE.id()) {
                    player.message(&s("You show her the thread from the study window"));
                    Functions::npcsay(player, n, &arr!([s("Looks like Blue thread to me."), s("If you can't work that out for yourself I"), s("don't hold much hope of you solving this crime")])).await;
                    Functions::say_3(player, n, &arr!([s("It looks a lot like the material your trousers"), s("are made of doesn't it?")])).await;
                    Functions::npcsay(player, n, &arr!([s("I suppose it does. So what?")])).await;
                } else if n.get_id() == NpcId::ANNA_SINCLAIR.id() && !player.get_carried_items().has_catalog_id(ItemId::THREAD_GREEN.id()) {
                    player.message(&s("You show Anna the thread from the study"));
                    Functions::npcsay(player, n, &arr!([s("Not really, no. Thread is fairly common")])).await;
                } else if n.get_id() == NpcId::ANNA_SINCLAIR.id() && player.get_carried_items().has_catalog_id(ItemId::THREAD_GREEN.id()) {
                    player.message(&s("You show Anna the thread from the study"));
                    Functions::npcsay(player, n, &arr!([s("Its some Green thread. Its not exactly uncommon is it?"), s("My trousers are made of the same material")])).await;
                } else if n.get_id() == NpcId::FRANK_SINCLAIR.id() && !player.get_carried_items().has_catalog_id(ItemId::THREAD_BLUE.id()) {
                    player.message(&s("Frank examines the thread from the crime scene"));
                    Functions::npcsay(player, n, &arr!([s("It looks like thread to me, but I'm not exactly"), s("an expert. Is it worth something?"), s("Can I have it? Actually, can you spare me a few gold?")])).await;
                } else if n.get_id() == NpcId::FRANK_SINCLAIR.id() && player.get_carried_items().has_catalog_id(ItemId::THREAD_BLUE.id()) {
                    player.message(&s("Frank examines the thread from the crime scene"));
                    Functions::npcsay(player, n, &arr!([s("it kind of looks like the same material as"), s("my trousers are made of... same colour anyway"), s("think its worth anything? Can I have it? Or just some money?")])).await;
                } else if n.get_id() == NpcId::BOB_SINCLAIR.id() && !player.get_carried_items().has_catalog_id(ItemId::THREAD_RED.id()) {
                    player.message(&s("you show him the thread you discovered"));
                    Functions::npcsay(player, n, &arr!([s("Its some thread. great clue. No, really.")])).await;
                } else if n.get_id() == NpcId::BOB_SINCLAIR.id() && player.get_carried_items().has_catalog_id(ItemId::THREAD_RED.id()) {
                    player.message(&s("you show him the thread you discovered"));
                    Functions::npcsay(player, n, &arr!([s("Its some red thread. I suppose you think"), s("thats some kind of clue? It looks like"), s("the material my trousers are made of")])).await;
                } else if n.get_id() == NpcId::DAVID_SINCLAIR.id() && !player.get_carried_items().has_catalog_id(ItemId::THREAD_GREEN.id()) {
                    player.message(&s("You show him the thread you found on the study window"));
                    Functions::npcsay(player, n, &arr!([s("No. Can I go yet? your face irritates me.")])).await;
                } else if n.get_id() == NpcId::DAVID_SINCLAIR.id() && player.get_carried_items().has_catalog_id(ItemId::THREAD_GREEN.id()) {
                    player.message(&s("You show him the thread you found on the study window"));
                    Functions::npcsay(player, n, &arr!([s("Its some Green thread, like my trousers are made of."), s("Are you finished? I'm not sure which I dislike more"), s("about you, your face or your general bad odour")])).await;
                }
            } else if menu == 3 || menu == 2 && !player.get_cache().has_key(&s("thread")) {
                if n.get_id() == NpcId::CAROL_SINCLAIR.id() {
                    Functions::npcsay(player, n, &arr!([s("I don't see what on earth it has to"), s("do with you, but the drain outside was"), s("blocked, and as nobody else here has the"), s("intelligence to even unblock a simple drain"), s("I felt I had to do it myself")])).await;
                    if player.get_cache().has_key(&s("murder_carol")) {
                        player.get_cache().store(&s("p_carol"), Some(true));
                        player.get_cache().store(&s("poison_opt2"), Some(true));
                    }
                } else if n.get_id() == NpcId::ELIZABETH_SINCLAIR.id() {
                    Functions::npcsay(player, n, &arr!([s("there was a nest of mosquitos under the fountain"), s("in the garden, which I killed with poison the other day."), s("You can see for yourself if you're capable"), s("of managing that, which I somehow doubt")])).await;
                    Functions::say_3(player, n, &arr!([s("I hate mosquitos")])).await;
                    Functions::npcsay(player, n, &arr!([s("Doesn't everyone?")])).await;
                    if player.get_cache().has_key(&s("murder_eliz")) {
                        player.get_cache().store(&s("p_eliza"), Some(true));
                        player.get_cache().store(&s("poison_opt2"), Some(true));
                    }
                } else if n.get_id() == NpcId::ANNA_SINCLAIR.id() {
                    Functions::npcsay(player, n, &arr!([s("That useless Gardener Stanford has let his"), s("Compost heap fester. Its an eyesore to the garden"), s("So I bought some poison from a travelling salesman"), s("So that I could kill off some of the wildlife living in it")])).await;
                    if player.get_cache().has_key(&s("murder_anna")) {
                        player.get_cache().store(&s("p_anna"), Some(true));
                        player.get_cache().store(&s("poison_opt2"), Some(true));
                    }
                } else if n.get_id() == NpcId::FRANK_SINCLAIR.id() {
                    Functions::npcsay(player, n, &arr!([s("Would you like to buy some? I'm kind of strapped"), s("for cash right now, I'll sell it to you cheap, its hardly"), s("been used at all, I just used a bit to clean that family"), s("crest outside up a bit. Do you think I can get much money"), s("For the family crest, actually? Its cleaned up a bit now")])).await;
                    if player.get_cache().has_key(&s("murder_frank")) {
                        player.get_cache().store(&s("p_frank"), Some(true));
                        player.get_cache().store(&s("poison_opt2"), Some(true));
                    }
                } else if n.get_id() == NpcId::BOB_SINCLAIR.id() {
                    Functions::npcsay(player, n, &arr!([s("what's it to you anyway?"), s("If you absolutely must know, we had a problem"), s("with the beehive in the garden, and as all of our"), s("servants are so pathetically useless, I decided"), s("I would deal with it myself. So I did.")])).await;
                    if player.get_cache().has_key(&s("murder_bob")) {
                        player.get_cache().store(&s("p_bob"), Some(true));
                        player.get_cache().store(&s("poison_opt2"), Some(true));
                    }
                } else if n.get_id() == NpcId::DAVID_SINCLAIR.id() {
                    Functions::npcsay(player, n, &arr!([s("There was a nest of spiders upstairs between the"), s("Two Servants quarters. Obviously I had to kill them before"), s("our pathetic servants whined at my father some more"), s("Honestly, its like they expect to be treated like royalty"), s("If I had my way I would fire the whole workshy lot of them")])).await;
                    if player.get_cache().has_key(&s("murder_david")) {
                        player.get_cache().store(&s("p_david"), Some(true));
                        player.get_cache().store(&s("poison_opt2"), Some(true));
                    }
                }
            }
        })
    }
    pub fn who_you_suspect<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("You tell the guard who you suspect of the crime"));
            Functions::npcsay(player, n, &arr!([s("Great work, show me the evidence"), s("and we'll take them to the dungeons"), s("you *DO* have evidence of their crime, right?")])).await;
            Functions::say_3(player, n, &arr!([s("uh....")])).await;
            Functions::npcsay(player, n, &arr!([s("tch. You wouldn't last a day in the guards"), s("with sloppy thinking like that."), s("come see me when you have some proof of your accusations")])).await;
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return DataConversions::in_array(&arr!([NpcId::GUARD_SINCLAIR_MANSION.id(), NpcId::POISON_SALESMAN.id(), NpcId::DAVID_SINCLAIR.id(), NpcId::ANNA_SINCLAIR.id(), NpcId::FRANK_SINCLAIR.id(), NpcId::BOB_SINCLAIR.id(), NpcId::ELIZABETH_SINCLAIR.id(), NpcId::CAROL_SINCLAIR.id(), NpcId::HOBBES_THE_BUTLER.id(), NpcId::LOUISA_THE_COOK.id(), NpcId::STANFORD_THE_GARDENER.id(), NpcId::PIERRE_THE_DOG_HANDLER.id(), NpcId::DONOVAN_THE_HANDYMAN.id(), NpcId::MARY_THE_MAID.id(), NpcId::MAN_SINCLAIR_MANSION.id()]), n.get_id());
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::GUARD_SINCLAIR_MANSION.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("What's going on here?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Oh, its terrible."), s("Lord Sinclair has been murdered"), s("And we don't have any clues as to"), s("who or why. We're totally baffled"), s("If you can help us"), s("we will be very grateful")])).await;
                        let menu: i32 = Functions::multi_3(player, n, &arr!([s("Sure, I'll help"), s("You should do your own dirty work")])).await;
                        if menu == 0 {
                            Functions::npcsay(player, n, &arr!([s("thanks a lot!")])).await;
                            Functions::say_3(player, n, &arr!([s("What should I be doing to help?")])).await;
                            Functions::npcsay(player, n, &arr!([s("Look around and investigate who might be responsible"), s("the sarge said every murder leaves clues to who done it"), s("but frankly we're out of our depth here")])).await;
                            player.update_quest_stage_questinterface_int(&self.up(), 1);
                            let random_murder: i32 = DataConversions::random(1, 6);
                            if random_murder == 1 {
                                player.get_cache().store(&s("murder_david"), Some(true));
                            } else if random_murder == 2 {
                                player.get_cache().store(&s("murder_anna"), Some(true));
                            } else if random_murder == 3 {
                                player.get_cache().store(&s("murder_carol"), Some(true));
                            } else if random_murder == 4 {
                                player.get_cache().store(&s("murder_bob"), Some(true));
                            } else if random_murder == 5 {
                                player.get_cache().store(&s("murder_frank"), Some(true));
                            } else if random_murder == 6 {
                                player.get_cache().store(&s("murder_eliz"), Some(true));
                            }
                        } else if menu == 1 {
                            Functions::npcsay(player, n, &arr!([s("get lost then, this is private property."), s("...unless you'd like to be taken for questioning yourself")])).await;
                        }
                    }
                    1 => {
                        let opt: i32 = Functions::multi_3(player, n, &arr!([s("What should I be doing to help again?"), s("How did Lord Sinclair die?"), s("I know who did it!")])).await;
                        if opt == 0 {
                            Functions::npcsay(player, n, &arr!([s("Look around and investigate who might be responsible"), s("the sarge said every murder leaves clues to who done it"), s("but frankly we're out of our depth here")])).await;
                        } else if opt == 1 {
                            Functions::npcsay(player, n, &arr!([s("well its all very mysterious."), s("Mary the maid found the body in the study next to his bedroom"), s("on the east wing of the ground floor, the door was found locked,"), s("from the inside, and he seemed to have been stabbed"), s("but there was an odd smell in the room. Frankly, I'm stumped")])).await;
                        } else if opt == 2 {
                            if !player.get_cache().has_key(&s("thread")) && !player.get_cache().has_key(&s("evidence")) && !player.get_cache().has_key(&s("culprit")) {
                                Functions::npcsay(player, n, &arr!([s("Really? That was quick work! Who?")])).await;
                                let variable_d: i32 = Functions::multi_3(player, n, &arr!([s("It was an intruder!"), s("the butler did it!"), s("It was one of the servants"), s("It was one of his family")])).await;
                                if variable_d == 0 {
                                    Functions::npcsay(player, n, &arr!([s("Thats what we were thinking too."), s("That someone broke in, to steal something"), s("was discovered by Lord Sinclair, stabbed him and ran."), s("Its odd that apparently nothing was stolen though."), s("Find out something has been stolen, and the case is closed"), s("But the murdered man was a friend of the king"), s("and its more than my jobs worth not to investigate fully")])).await;
                                } else if variable_d == 1 {
                                    Functions::npcsay(player, n, &arr!([s("I hope you have proof to that effect."), s("we have to arrest someone for this and it seems to me that"), s("only the actual murderer would gain by falsely accusing someone")])).await;
                                    Functions::delay_1(3).await;
                                    Functions::npcsay(player, n, &arr!([s("although having said that"), s("the butler is kind of shifty looking...")])).await;
                                } else if variable_d == 2 {
                                    Functions::npcsay(player, n, &arr!([s("Oh really? Which one?")])).await;
                                    let variable_a: i32 = Functions::multi_3(player, n, &arr!([s("It was one of the women"), s("It was one of the men")])).await;
                                    if variable_a == 0 {
                                        Functions::npcsay(player, n, &arr!([s("Oh really? Which one?")])).await;
                                        let variable_b: i32 = Functions::multi_4(player, n, false, &arr!([s("it was so obviously Louisa The Cook"), s("It must have been Mary The Maid")])).await;
                                        if variable_b >= 0 {
                                            self.who_you_suspect(player, n).await;
                                        }
                                    } else if variable_a == 1 {
                                        Functions::npcsay(player, n, &arr!([s("Oh really? Which one?")])).await;
                                        let variable_c: i32 = Functions::multi_4(player, n, false, &arr!([s("it can only be Donovan the Handyman"), s("Pierre the Dog Handler. No question."), s("Hobbes the Butler. the butler *always* did it"), s("you must know it was Stanford The Gardener")])).await;
                                        if variable_c >= 0 && variable_c != 2 {
                                            self.who_you_suspect(player, n).await;
                                        } else if variable_c == 2 {
                                            Functions::say_3(player, n, &arr!([s("the butler did it!")])).await;
                                            Functions::npcsay(player, n, &arr!([s("I hope you have proof to that effect."), s("we have to arrest someone for this and it seems to me that"), s("only the actual murderer would gain by falsely accusing someone")])).await;
                                            Functions::delay_1(3).await;
                                            Functions::npcsay(player, n, &arr!([s("although having said that"), s("the butler is kind of shifty looking...")])).await;
                                        }
                                    }
                                } else if variable_d == 3 {
                                    Functions::npcsay(player, n, &arr!([s("Oh really? Which one?")])).await;
                                    let family: i32 = Functions::multi_3(player, n, &arr!([s("It was one of the women"), s("It was one of the men")])).await;
                                    if family == 0 {
                                        Functions::npcsay(player, n, &arr!([s("Oh really? Which one?")])).await;
                                        let variable_i: i32 = Functions::multi_4(player, n, false, &arr!([s("I know it was Anna"), s("I am so sure it was Carol"), s("Ill bet you anything it was Elizabeth")])).await;
                                        if variable_i >= 0 {
                                            self.who_you_suspect(player, n).await;
                                        }
                                    } else if family == 1 {
                                        Functions::npcsay(player, n, &arr!([s("Oh really? Which one?")])).await;
                                        let variable_e: i32 = Functions::multi_4(player, n, false, &arr!([s("I'm certain it was Bob"), s("It was David. No doubt about it."), s("If it wasn't Frank I'll eat my shoes")])).await;
                                        if variable_e >= 0 {
                                            self.who_you_suspect(player, n).await;
                                        }
                                    }
                                }
                            } else if player.get_cache().has_key(&s("thread")) && player.get_cache().has_key(&s("evidence")) && player.get_cache().has_key(&s("culprit")) {
                                player.get_cache().remove(&s("poison_opt"));
                                Functions::say_3(player, n, &arr!([s("I have conclusive Proof who the killer was")])).await;
                                Functions::npcsay(player, n, &arr!([s("You do? thats excellent work. Lets hear it then")])).await;
                                Functions::say_3(player, n, &arr!([s("I don't think it was an intruder, and I don't think Lord"), s("Sinclair was killed by being stabbed.")])).await;
                                Functions::npcsay(player, n, &arr!([s("hmmm? really? why not?")])).await;
                                Functions::say_3(player, n, &arr!([s("nobody heard the guard dog barking, which it would have if"), s("it had been an intruder who was responsible."), s("nobody heard any signs of a struggle either."), s("I think the knife was there to throw suspicion away from the real culprit.")])).await;
                                Functions::npcsay(player, n, &arr!([s("Yes, that makes sense. But who did do it then?")])).await;
                                if player.get_cache().has_key(&s("murder_david")) {
                                    player.message(&s("You prove to the guard the thread matches Davids clothes"));
                                } else if player.get_cache().has_key(&s("murder_anna")) {
                                    player.message(&s("You prove to the guard the thread matches Annas clothes"));
                                } else if player.get_cache().has_key(&s("murder_carol")) {
                                    player.message(&s("You prove to the guard the thread matches Carols clothes"));
                                } else if player.get_cache().has_key(&s("murder_bob")) {
                                    player.message(&s("You prove to the guard the thread matches Bobs clothes"));
                                } else if player.get_cache().has_key(&s("murder_frank")) {
                                    player.message(&s("You prove to the guard the thread matches Franks clothes"));
                                } else if player.get_cache().has_key(&s("murder_eliz")) {
                                    player.message(&s("You prove to the guard the thread matches Elizabeths clothes"));
                                }
                                Functions::npcsay(player, n, &arr!([s("Yes, I'd have to agree with that... but we need more evidence")])).await;
                                if player.get_cache().has_key(&s("murder_david")) {
                                    player.message(&s("You prove to the guard David did not use poison on the spiders nest"));
                                } else if player.get_cache().has_key(&s("murder_anna")) {
                                    player.message(&s("You prove to the guard Anna did not use poison on the compost heap"));
                                } else if player.get_cache().has_key(&s("murder_carol")) {
                                    player.message(&s("You prove to the guard Carol did not use poison on the drain"));
                                } else if player.get_cache().has_key(&s("murder_bob")) {
                                    player.message(&s("You prove to the guard Bob did not use poison on the beehive"));
                                } else if player.get_cache().has_key(&s("murder_frank")) {
                                    player.message(&s("You prove to the guard Frank did not use poison on the Sinclair Crest"));
                                } else if player.get_cache().has_key(&s("murder_eliz")) {
                                    player.message(&s("You prove to the guard Elizabeth did not use poison on the fountain"));
                                }
                                Functions::npcsay(player, n, &arr!([s("Excellent work - have you considered a career as a detective?"), s("But i'm afraid its still not quite enough...")])).await;
                                if player.get_cache().has_key(&s("murder_david")) {
                                    player.message(&s("You match Davids fingerprints with those on the dagger"));
                                } else if player.get_cache().has_key(&s("murder_anna")) {
                                    player.message(&s("You match Annas fingerprints with those on the dagger"));
                                } else if player.get_cache().has_key(&s("murder_carol")) {
                                    player.message(&s("You match Carols fingerprints with those on the dagger"));
                                } else if player.get_cache().has_key(&s("murder_bob")) {
                                    player.message(&s("You match Bobs fingerprints with those on the dagger"));
                                } else if player.get_cache().has_key(&s("murder_frank")) {
                                    player.message(&s("You match Franks fingerprints with those on the dagger"));
                                } else if player.get_cache().has_key(&s("murder_eliz")) {
                                    player.message(&s("You match Elizabeths fingerprints with those on the dagger"));
                                }
                                player.message(&s("Found in the body of Lord Sinclair"));
                                Functions::npcsay(player, n, &arr!([s("..."), s("Yes. theres no doubt about it.")])).await;
                                let mut obj_pronoun: Str = s("");
                                if player.get_cache().has_key(&s("murder_david")) && player.get_cache().has_key(&s("p_david2")) {
                                    Functions::npcsay(player, n, &arr!([s("It must have been David who killed his father")])).await;
                                    player.get_cache().remove(&s("murder_david"));
                                    obj_pronoun = s("him");
                                } else if player.get_cache().has_key(&s("murder_anna")) && player.get_cache().has_key(&s("p_anna2")) {
                                    Functions::npcsay(player, n, &arr!([s("It must have been Anna who killed her father")])).await;
                                    player.get_cache().remove(&s("murder_anna"));
                                    obj_pronoun = s("her");
                                } else if player.get_cache().has_key(&s("murder_carol")) && player.get_cache().has_key(&s("p_carol2")) {
                                    Functions::npcsay(player, n, &arr!([s("It must have been Carol who killed her father")])).await;
                                    player.get_cache().remove(&s("murder_carol"));
                                    obj_pronoun = s("her");
                                } else if player.get_cache().has_key(&s("murder_bob")) && player.get_cache().has_key(&s("p_bob2")) {
                                    Functions::npcsay(player, n, &arr!([s("It must have been Bob who killed his father")])).await;
                                    player.get_cache().remove(&s("murder_bob"));
                                    obj_pronoun = s("him");
                                } else if player.get_cache().has_key(&s("murder_frank")) && player.get_cache().has_key(&s("p_frank2")) {
                                    Functions::npcsay(player, n, &arr!([s("It must have been Frank who killed his father")])).await;
                                    player.get_cache().remove(&s("murder_frank"));
                                    obj_pronoun = s("him");
                                } else if player.get_cache().has_key(&s("murder_eliz")) && player.get_cache().has_key(&s("p_eliza2")) {
                                    Functions::npcsay(player, n, &arr!([s("It must have been Elizabeth who killed her father")])).await;
                                    player.get_cache().remove(&s("murder_eliz"));
                                    obj_pronoun = s("her");
                                }
                                Functions::npcsay(player, n, &arr!([s("All of the guards must congratulate you on your"), s("Excellent work in helping us to solve this case"), s("We don't have many murders here in RuneScape"), s("And i'm afraid we wouldn't have been able to solve it"), cat!("by ourselves. We will hold ", obj_pronoun, " here under house arrest"), cat!("Until such time as we can bring ", obj_pronoun, " to trial"), s("You have our gratitude, and I'm sure the rest of the"), s("families as well, in helping to apprehend the murderer"), s("I'll just take the evidence from you now")])).await;
                                player.message(&s("You hand over all the evidence"));
                                let item_ids: Array<i32> = arr!([ItemId::THREAD_GREEN.id(), ItemId::THREAD_BLUE.id(), ItemId::THREAD_RED.id(), ItemId::MURDER_SCENE_POT.id(), ItemId::A_SILVER_DAGGER.id(), ItemId::MURDERERS_FINGERPRINT.id(), ItemId::ANNAS_FINGERPRINT.id(), ItemId::BOBS_FINGERPRINT.id(), ItemId::CAROLS_FINGERPRINT.id(), ItemId::DAVIDS_FINGERPRINT.id(), ItemId::ELIZABETHS_FINGERPRINT.id(), ItemId::FRANKS_FINGERPRINT.id(), ItemId::UNIDENTIFIED_FINGERPRINT.id(), ItemId::ANNAS_SILVER_NECKLACE.id(), ItemId::BOBS_SILVER_TEACUP.id(), ItemId::CAROLS_SILVER_BOTTLE.id(), ItemId::DAVIDS_SILVER_BOOK.id(), ItemId::ELIZABETHS_SILVER_NEEDLE.id(), ItemId::FRANKS_SILVER_POT.id(), ItemId::ANNAS_SILVER_NECKLACE_FLOUR.id(), ItemId::BOBS_SILVER_TEACUP_FLOUR.id(), ItemId::CAROLS_SILVER_BOTTLE_FLOUR.id(), ItemId::DAVIDS_SILVER_BOOK_FLOUR.id(), ItemId::ELIZABETHS_SILVER_NEEDLE_FLOUR.id(), ItemId::FRANKS_SILVER_POT_FLOUR.id()]);
                                let mut amt: i32 = 0;
                                for item_id in item_ids.each() {
                                    amt = i32::max(player.get_carried_items().get_inventory().count_id(item_id), 0);
                                    player.get_carried_items().remove(&Item::new_int_int(item_id, amt));
                                }
                                player.send_quest_complete(ServerConstantsQuests::MURDER_MYSTERY).await;
                                Functions::npcsay(player, n, &arr!([s("Please accept this reward from the family!")])).await;
                                player.message(&s("You received 2000 gold!"));
                                Functions::give(player, ItemId::COINS.id(), 2000);
                                player.get_cache().remove_strings(&arr!([s("evidence"), s("culprit"), s("p_anna"), s("p_bob"), s("p_carol"), s("p_eliza"), s("p_david"), s("p_frank")]));
                                player.get_cache().remove_strings(&arr!([s("p_anna2"), s("p_bob2"), s("p_carol2"), s("p_eliza2"), s("p_david2"), s("p_frank2")]));
                                player.get_cache().remove_strings(&arr!([s("murder_anna"), s("murder_bob"), s("murder_frank"), s("murder_eliz"), s("murder_david")]));
                                player.get_cache().remove_strings(&arr!([s("thread"), s("poison_opt"), s("poison_opt2")]));
                            } else if player.get_cache().has_key(&s("thread")) ^ player.get_cache().has_key(&s("evidence")) ^ player.get_cache().has_key(&s("culprit")) ^ (player.get_cache().has_key(&s("thread")) && player.get_cache().has_key(&s("evidence")) && player.get_cache().has_key(&s("culprit"))) {
                                if player.get_cache().has_key(&s("thread")) {
                                    self.thread_dialogue(player, n).await;
                                    return;
                                } else if player.get_cache().has_key(&s("evidence")) {
                                    self.evidence_dialogue(player, n).await;
                                    return;
                                } else if player.get_cache().has_key(&s("culprit")) {
                                    self.fingerprint_dialogue(player, n).await;
                                    return;
                                }
                            } else {
                                if player.get_cache().has_key(&s("thread")) && player.get_cache().has_key(&s("evidence")) {
                                    let subopt: i32 = Functions::multi_4(player, n, false, &arr!([s("I have proof that it wasn't any of the servants"), s("I have proof one of the family lied about the poison")])).await;
                                    if subopt == 0 {
                                        self.thread_dialogue(player, n).await;
                                        return;
                                    } else if subopt == 1 {
                                        self.evidence_dialogue(player, n).await;
                                        return;
                                    }
                                } else if player.get_cache().has_key(&s("thread")) && player.get_cache().has_key(&s("culprit")) {
                                    let subopt: i32 = Functions::multi_4(player, n, false, &arr!([s("I have proof that it wasn't any of the servants"), s("I have the fingerprints of the culprit")])).await;
                                    if subopt == 0 {
                                        self.thread_dialogue(player, n).await;
                                        return;
                                    } else if subopt == 1 {
                                        self.fingerprint_dialogue(player, n).await;
                                        return;
                                    }
                                } else if player.get_cache().has_key(&s("evidence")) && player.get_cache().has_key(&s("culprit")) {
                                    let subopt: i32 = Functions::multi_4(player, n, false, &arr!([s("I have proof one of the family lied about the poison"), s("I have the fingerprints of the culprit")])).await;
                                    if subopt == 0 {
                                        self.evidence_dialogue(player, n).await;
                                        return;
                                    } else if subopt == 1 {
                                        self.fingerprint_dialogue(player, n).await;
                                        return;
                                    }
                                }
                            }
                        }
                    }
                    -1 => {
                        Functions::npcsay(player, n, &arr!([s("Excellent work on solving the murder"), s("All of the guards I know are very impressed"), s("And don't worry, we have the murderer under guard"), s("until they can be taken to trial")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::BOB_SINCLAIR.id() || n.get_id() == NpcId::FRANK_SINCLAIR.id() || n.get_id() == NpcId::DAVID_SINCLAIR.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 0 {
                    player.message(&s("he is ignoring you"));
                } else if player.get_quest_stage_questinterface(&self.up()) == -1 {
                    Functions::npcsay(player, n, &arr!([s("Apparently you aren't as stupid as you look")])).await;
                } else {
                    MurderMystery::sinclair_suspect_dialogue(player, n).await;
                }
            } else if n.get_id() == NpcId::ANNA_SINCLAIR.id() || n.get_id() == NpcId::ELIZABETH_SINCLAIR.id() || n.get_id() == NpcId::CAROL_SINCLAIR.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 0 {
                    player.message(&s("she is ignoring you"));
                } else if player.get_quest_stage_questinterface(&self.up()) == -1 {
                    Functions::npcsay(player, n, &arr!([s("Apparently you aren't as stupid as you look")])).await;
                } else {
                    MurderMystery::sinclair_suspect_dialogue(player, n).await;
                }
            } else if n.get_id() == NpcId::HOBBES_THE_BUTLER.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 0 {
                    Functions::npcsay(player, n, &arr!([s("This is private property! Please leave!")])).await;
                } else if player.get_quest_stage_questinterface(&self.up()) == -1 {
                    Functions::npcsay(player, n, &arr!([s("Thank you for all your help in solving the murder")])).await;
                } else {
                    self.other_suspect_dialogue(player, n).await;
                }
            } else if n.get_id() == NpcId::LOUISA_THE_COOK.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 0 {
                    Functions::npcsay(player, n, &arr!([s("I'm far too upset to talk to random people right now")])).await;
                } else if player.get_quest_stage_questinterface(&self.up()) == -1 {
                    Functions::npcsay(player, n, &arr!([s("Thank you for all your help in solving the murder")])).await;
                } else {
                    self.other_suspect_dialogue(player, n).await;
                }
            } else if n.get_id() == NpcId::STANFORD_THE_GARDENER.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 0 {
                    Functions::npcsay(player, n, &arr!([s("Have you no shame? we are all grieving at the moment")])).await;
                } else if player.get_quest_stage_questinterface(&self.up()) == -1 {
                    Functions::npcsay(player, n, &arr!([s("Thank you for all your help in solving the murder")])).await;
                } else {
                    self.other_suspect_dialogue(player, n).await;
                }
            } else if n.get_id() == NpcId::PIERRE_THE_DOG_HANDLER.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 0 {
                    Functions::npcsay(player, n, &arr!([s("The Guards told me not to talk to anyone")])).await;
                } else if player.get_quest_stage_questinterface(&self.up()) == -1 {
                    Functions::npcsay(player, n, &arr!([s("Thank you for all your help in solving the murder")])).await;
                } else {
                    self.other_suspect_dialogue(player, n).await;
                }
            } else if n.get_id() == NpcId::MAN_SINCLAIR_MANSION.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 0 {
                    Functions::npcsay(player, n, &arr!([s("Theres some kind of commotion up at the Sinclair place"), s("I hear. Not surprising all things considered")])).await;
                } else if player.get_quest_stage_questinterface(&self.up()) == -1 {
                    Functions::npcsay(player, n, &arr!([s("I heard you solved the murder"), s("Was I of any help to you at all?")])).await;
                } else {
                    Functions::say_3(player, n, &arr!([s("I'm investigating the murder up at the Sinclair place")])).await;
                    Functions::npcsay(player, n, &arr!([s("Murder is it?"), s("Well, i'm not really surprised...")])).await;
                    let menu: i32 = Functions::multi_3(player, n, &arr!([s("What can you tell me about the Sinclairs?"), s("Who do you think was responsible?"), s("Why do the Sinclairs live so far from town?"), s("I think the butler did it"), s("I am so confused about who did it")])).await;
                    if menu == 0 {
                        Functions::npcsay(player, n, &arr!([s("Well, what do you want to know?")])).await;
                        let menu2: i32 = Functions::multi_3(player, n, &arr!([s("Tell me about Lord Sinclair"), s("what can you tell me about his sons?"), s("what can you tell me about his daughters?")])).await;
                        if menu2 == 0 {
                            Functions::npcsay(player, n, &arr!([s("Old Lord Sinclair was a great man with a lot of"), s("respect in these parts. More than his worthless"), s("children have anyway")])).await;
                            Functions::say_3(player, n, &arr!([s("His children? They have something to gain by his death?")])).await;
                            Functions::npcsay(player, n, &arr!([s("yes. you could say that. not that im one to gossip")])).await;
                        } else if menu2 == 1 {
                            Functions::npcsay(player, n, &arr!([s("His sons eh? They all have their own skeletons"), s("In their cupboards. You'll have to be more specific."), s("Who are you interested in exactly?")])).await;
                            let menu3: i32 = Functions::multi_3(player, n, &arr!([s("Tell me about Bob"), s("Tell me about David"), s("Tell me about Frank")])).await;
                            if menu3 == 0 {
                                Functions::npcsay(player, n, &arr!([s("Bob is an odd character indeed..."), s("I'm not one to gossip, but I heard"), s("Bob is addicted to Tea. He can't make it through the day"), s("Without having at least 20 cups!"), s("You might not think thats such a big thing,"), s("But he has spent thousands of gold to feed his habit"), s("At one point he stole a lot of silverware from the kitchen"), s("and pawned it just so he could afford to buy his daily"), s("tea allowance. If his father ever found out, he would"), s("be in so much trouble... he might even get disowned")])).await;
                            } else if menu3 == 1 {
                                Functions::npcsay(player, n, &arr!([s("David... oh david..."), s("not many people know this, but David really"), s("has an anger problem. Hes always screaming and shouting"), s("at the household servants when hes angry, and they live"), s("in a state of fear, always walking on eggshells around him"), s("but none of them have the courage to talk to his father about"), s("his behaviour. If they did Lord Sinclair would almost certainly"), s("kick him out of the house, as some of the servants have"), s("been there longer than he has, and he definitely"), s("has no right to treat them like he does... but"), s("I'm not one to gossip about people.")])).await;
                            } else if menu3 == 2 {
                                Functions::npcsay(player, n, &arr!([s("I'm not one to talk ill of people behind their back"), s("but frank is a real piece of work. He is an absolutely"), s("terrible gambler... he can't pass 2 dogs in the street"), s("without putting a bet on which one will bark first"), s("He has already squandered all of his allowance, and I heard"), s("he had stolen a number of paintings of his Fathers to sell"), s("to try and cover his debts, but he still owes a lot of"), s("people a lot of money. If his Father ever found out, he would"), s("stop his income, and then he would be in serious trouble")])).await;
                            }
                        } else if menu2 == 2 {
                            Functions::npcsay(player, n, &arr!([s("His daughters eh? They're all nasty pieces of work"), s("which of them specifically did you want to know about?")])).await;
                            let menu4: i32 = Functions::multi_3(player, n, &arr!([s("Tell me about Anna"), s("Tell me about Carol"), s("Tell me about Elizabeth")])).await;
                            if menu4 == 0 {
                                Functions::npcsay(player, n, &arr!([s("Anna... ah yes..."), s("Anna has 2 great loves:"), s("Sewing and Gardening. But one thing"), s("she has kept secret is that she once had"), s("an affair with Stanford the gardener"), s("and tried to get him fired when they broke up"), s("by killing all of the flowers in the garden"), s("If her father ever found out she had done that"), s("He would be so furious he would probably disown her")])).await;
                            } else if menu4 == 1 {
                                Functions::npcsay(player, n, &arr!([s("Oh Carol... she is such a fool"), s("You didn't hear this from me, but I heard"), s("a while ago she was conned out of a lot of money"), s("by a travelling salesman who sold her a box full"), s("of beans by telling her they were magic. But they weren't."), s("She sold some rare books from the library to cover her debts"), s("But her father would be incredibly annoyed"), s("If he ever found out - he might even throw her out of the house")])).await;
                            } else if menu4 == 2 {
                                Functions::npcsay(player, n, &arr!([s("Elizabeth? Elizabeth has a strange problem"), s("She cannot help herself, but is always stealing small"), s("objects - its pretty sad that she is rich enough to afford"), s("to buy things, but would rather steal them instead."), s("Now, I don't want to spread stories, but I heard"), s("She even stole a silver needle from her father that"), s("had great sentimental value for him. He was devestated when"), s("it was lost, and cried for a week thinking he had lost it"), s("If he ever found out that it was her who had stolen it"), s("He would go absolutely mental, maybe even disowning her")])).await;
                            }
                        }
                    } else if menu == 1 {
                        Functions::npcsay(player, n, &arr!([s("well, I guess it could have been an intruder"), s("but with that big guard dog of theirs"), s("I seriously doubt it."), s("I suspect it was someone closer to home..."), s("Especially as I heard that that poison salesman"), s("in the seers village made a big sale to one"), s("of the family the other day.")])).await;
                    } else if menu == 2 {
                        Functions::npcsay(player, n, &arr!([s("Well, they used to live in the big castle"), s("but old Lord Sinclair gave it up so that those"), s("strange knights could live there instead"), s("So the king built him a new house to the North"), s("Its more cramped than his old place, but he seemed to like it"), s("his children were furious at him for doing it though")])).await;
                    } else if menu == 3 {
                        Functions::npcsay(player, n, &arr!([s("And I think you've been reading too many"), s("cheap detective novels"), s("Hobbes is kind of uptight, but his loyalty"), s("to Old Lord Sinclair is beyond question")])).await;
                    } else if menu == 4 {
                        Functions::say_3(player, n, &arr!([s("think you could give me any hints?")])).await;
                        let hint: i32 = DataConversions::random(0, 4);
                        match hint {
                            0 => {
                                Functions::npcsay(player, n, &arr!([s("well, I dont know if its related"), s("But I heard from that Poison Salesman in town"), s("That he sold some poison to one of the family the other day"), s("I don't think he has any stock left now though...")])).await;
                            }
                            1 => {
                                Functions::npcsay(player, n, &arr!([s("Well I don't know how much help this is"), s("but I heard that their guard dog will bark loudly at anyone"), s("it doesn't recognise"), s("maybe you should find out if anyone heard anything suspicious?")])).await;
                            }
                            2 => {
                                Functions::npcsay(player, n, &arr!([s("Well, this might be of some help to you"), s("My father was in the guards when he was younger"), s("and he always said that there isn't a crime that can't be"), s("solved through careful examination of the crime scene"), s("and all surrounding areas")])).await;
                            }
                            3 => {
                                Functions::npcsay(player, n, &arr!([s("I don't know how much help this is to you"), s("but my dad was in the guard once"), s("and he told me that the marks on your hands"), s("Are totally unique. He called them 'finger prints'"), s("He said you can find them easily on any shiny metallic surface"), s("By using a fine powder to mark out where the marks are"), s("and then using some sticky paper to lift the print from the object"), s("I bet if you could find a way to get everyones 'finger prints'"), s("you could solve the crime pretty easily")])).await;
                            }
                            4 => {
                                Functions::npcsay(player, n, &arr!([s("My father used to be in the guard."), s("He always wrote himself notes on a piece of paper"), s("so he could keep track of information easily."), s("Maybe you should try that?"), s("Don't forget to thank me if I help you solve the case!")])).await;
                            }
                            _ => {}
                        }
                    }
                }
            } else if n.get_id() == NpcId::DONOVAN_THE_HANDYMAN.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 0 {
                    Functions::npcsay(player, n, &arr!([s("I have no interest in talking to gawkers")])).await;
                } else if player.get_quest_stage_questinterface(&self.up()) == -1 {
                    Functions::npcsay(player, n, &arr!([s("Thank you for all your help in solving the murder")])).await;
                } else {
                    self.other_suspect_dialogue(player, n).await;
                }
            } else if n.get_id() == NpcId::MARY_THE_MAID.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 0 {
                    player.message(&s("she is ignoring you"));
                } else if player.get_quest_stage_questinterface(&self.up()) == -1 {
                    Functions::npcsay(player, n, &arr!([s("Thank you for all your help in solving the murder")])).await;
                } else {
                    self.other_suspect_dialogue(player, n).await;
                }
            } else if n.get_id() == NpcId::POISON_SALESMAN.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("Hi.")])).await;
                        Functions::npcsay(player, n, &arr!([s("I'm afraid I'm all sold out of poison at the moment."), s("People know a bargain when they see it!")])).await;
                    }
                    1 => {
                        Functions::say_3(player, n, &arr!([s("I'm investigating the murder at the Sinclair house.")])).await;
                        Functions::npcsay(player, n, &arr!([s("There was a murder at the Sinclair House???"), s("Thats terrible! And I was only there the other day too"), s("They bought the last of my Patented Multi Purpose Poison!")])).await;
                        let mut menu: i32 = 0;
                        if player.get_carried_items().has_catalog_id_2(ItemId::MURDER_SCENE_POT.id(), &Optional::of(&Some(false))) {
                            menu = Functions::multi_3(player, n, &arr!([s("Patented Multi Purpose Poison?"), s("Who did you sell Poison to at the house?"), s("Can I buy some Poison?"), s("I have this pot I found at the murder scene...")])).await;
                        } else {
                            menu = Functions::multi_3(player, n, &arr!([s("Patented Multi Purpose Poison?"), s("Who did you sell Poison to at the house?"), s("Can I buy some Poison?")])).await;
                        }
                        if menu == 0 {
                            Functions::npcsay(player, n, &arr!([s("Aaaaah... a miracle of modern apothecarys, this exclusive"), s("concoction has been tested on all known forms of life"), s("and been proven to kill them all in varying dilutions"), s("from cockroaches to king dragons"), s("so incredibly versatile, it can be used as pest"), s("control, a cleansing agent, drain cleaner, metal polish"), s("and washes whiter than white, all with our uniquely"), s("fragrant concoction that is immediately recognisable"), s("across the land as Peter Potters Patented Poison potion")])).await;
                            Functions::mes(&arr!([s("The salesman stops for breath")]));
                            Functions::delay_1(3).await;
                            Functions::npcsay(player, n, &arr!([s("I'd love to sell you some but I've sold out recently"), s("Thats just how good it is! Three hundred and Twenty"), s("Eight people in this area alone cannot be wrong!"), s("Nine out of Ten poisoners prefer it in controlled tests!"), s("Can I help you with anything else?"), s("Perhaps I can take your name and add it to our mailing list"), s("Of poison users? We will only send you information related to"), s("the use of poison and other Peter Potter Products")])).await;
                            Functions::say_3(player, n, &arr!([s("uh... no, its ok")])).await;
                        } else if menu == 1 {
                            Functions::npcsay(player, n, &arr!([s("Well, Peter Potters Patented Multi Purpose Poison"), s("is a product of such obvious quality that I am"), s("glad to say I managed to sell a bottle to each of the"), s("Sinclairs - Anna, Bob, Carol, David, Elizabeth and Frank"), s("all bought a bottle - in fact they bought the last of my supplies"), s("Maybe I can take your name and address, and I will"), s("personally come and visit you when stocks return?")])).await;
                            if !player.get_cache().has_key(&s("poison_opt")) {
                                player.get_cache().store(&s("poison_opt"), Some(true));
                            }
                            Functions::say_3(player, n, &arr!([s("uh... no, its ok")])).await;
                        } else if menu == 2 {
                            Functions::npcsay(player, n, &arr!([s("I'm afraid I am totally out of stock at the moment"), s("After my successful trip to the Sinclair's House the other day"), s("but don't worry, our factories are working overtime"), s("to produce Peter Potters Patented Multi Purpose Poison"), s("possibly the finest multi purpose poison and cleaner yet"), s("available to the general market. And its unique fragrance"), s("makes it the number one choice for cleaners, and exterminators"), s("the whole country over")])).await;
                        } else if menu == 3 {
                            player.message(&s("You show the poison salesman the pot you found at"));
                            player.message(&s("The murder scene with the unusual smell"));
                            Functions::npcsay(player, n, &arr!([s("hmmm... yes, that smells exactly like my"), s("Patented Multi Purpose Poison, but I don't see how it could be"), s("It quite clearly says on the label of all bottles"), s("not to be taken internally - extremely poisonous")])).await;
                            Functions::say_3(player, n, &arr!([s("Perhaps someone else put it in his wine?")])).await;
                            Functions::npcsay(player, n, &arr!([s("yes... I suppose that could have happened...")])).await;
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn other_suspect_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([s("I'm here to help the guards with their investigation")])).await;
            Functions::npcsay(player, n, &arr!([s("How can I help?")])).await;
            let mut menu: i32 = 0;
            if player.get_cache().has_key(&s("poison_opt")) {
                menu = Functions::multi_3(player, n, &arr!([s("Who do you think is responsible?"), s("Where were you at the time of the murder?"), s("Did you hear any suspicious noises at all?"), s("Do you know why so much poison was bought recently?")])).await;
            } else {
                menu = Functions::multi_3(player, n, &arr!([s("Who do you think is responsible?"), s("Where were you at the time of the murder?"), s("Did you hear any suspicious noises at all?")])).await;
            }
            if menu == 0 {
                if n.get_id() == NpcId::HOBBES_THE_BUTLER.id() {
                    Functions::npcsay(player, n, &arr!([s("Well, in my considered opinion it must be"), s("David. The man is nothing more than a bully"), s("And I happen to know that poor Lord Sinclair"), s("and David had a massive argument about the way"), s("he treats the staff in the living room the"), s("other day. I did not intend to overhear their conversation"), s("But they were shouting so loudly I could not help but"), s("Overhear it. David definitely used the words"), s("'I am going to kill you!' as well"), s("I think he should be the prime suspect."), s("He has a nasty temper that one.")])).await;
                } else if n.get_id() == NpcId::STANFORD_THE_GARDENER.id() {
                    Functions::npcsay(player, n, &arr!([s("It was Anna. She is seriously unbalanced."), s("She trashed the garden once then tried to blame it on me!"), s("I bet it was her. Its just the kind of thing she'd do"), s("She really hates me and was arguing with Lord Sinclair"), s("about trashing the garden a few days ago.")])).await;
                } else if n.get_id() == NpcId::PIERRE_THE_DOG_HANDLER.id() {
                    Functions::npcsay(player, n, &arr!([s("honestly? I think it was Carol."), s("I saw her in a huge argument with Lord Sinclair"), s("in the library the other day. It was something"), s("to do with stolen books. She definitely seemed"), s("upset enough to have done it afterwards")])).await;
                } else if n.get_id() == NpcId::LOUISA_THE_COOK.id() {
                    Functions::npcsay(player, n, &arr!([s("Elizabeth."), s("Her father confronted her about her"), s("constant petty thieving, and was"), s("devestated to find she had stolen a silver"), s("needle which meant a lot to him."), s("You could hear their argument from Lumbridge!")])).await;
                } else if n.get_id() == NpcId::MARY_THE_MAID.id() {
                    Functions::npcsay(player, n, &arr!([s("Oh I don't know..."), s("Frank was acting kind of funny..."), s("After that big argument him and the Lord"), s("had the other day by the beehive... so"), s("I guess maybe him... but its really scary"), s("to think someone here might have been responsible."), s("I actually hope it was a burglar")])).await;
                } else if n.get_id() == NpcId::DONOVAN_THE_HANDYMAN.id() {
                    Functions::npcsay(player, n, &arr!([s("Oh... I really couldn't say."), s("I wouldn't really want to point any fingers at anybody"), s("If I had to make a guess I'd have to say it was probably"), s("Bob though. I saw him arguing with Lord Sinclair about"), s("some missing silverware from the Kitchen"), s("It was a very heated argument.")])).await;
                }
            } else if menu == 1 {
                if n.get_id() == NpcId::HOBBES_THE_BUTLER.id() {
                    Functions::npcsay(player, n, &arr!([s("I was assisting the cook with the evening meal"), s("I gave Mary His Lordships dinner, and sent her"), s("to take it to him, then heard the scream as she"), s("found the body.")])).await;
                } else if n.get_id() == NpcId::STANFORD_THE_GARDENER.id() {
                    Functions::npcsay(player, n, &arr!([s("Right here, by my little shed."), s("Its very cosy to sit and think in")])).await;
                } else if n.get_id() == NpcId::PIERRE_THE_DOG_HANDLER.id() {
                    Functions::npcsay(player, n, &arr!([s("I was in town at the inn. When I got back"), s("The house was swarming with guards who told"), s("me what had happened. Sorry.")])).await;
                } else if n.get_id() == NpcId::LOUISA_THE_COOK.id() {
                    Functions::npcsay(player, n, &arr!([s("I was right here with Hobbes and Mary."), s("You can't suspect me surely!")])).await;
                } else if n.get_id() == NpcId::MARY_THE_MAID.id() {
                    Functions::npcsay(player, n, &arr!([s("I was with hobbes and Louisa in the Kitchen"), s("helping to prepare Lord Sinclair's meal, and then"), s("when I took it to his study..."), s("I saw... oh, it was horrible... he was....")])).await;
                    Functions::mes(&arr!([s("She seems to be on the verge of crying.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("You decide not to push her anymore for details.")]));
                    Functions::delay_1(3).await;
                } else if n.get_id() == NpcId::DONOVAN_THE_HANDYMAN.id() {
                    Functions::npcsay(player, n, &arr!([s("Me? I was sound asleep here in the servants"), s("Quarters. Its very hard work as a handyman"), s("around here, theres always something to do")])).await;
                }
            } else if menu == 2 {
                if n.get_id() == NpcId::HOBBES_THE_BUTLER.id() {
                    Functions::npcsay(player, n, &arr!([s("how do you mean suspicious?")])).await;
                    Functions::say_3(player, n, &arr!([s("Any sounds of a struggle with Lord Sinclair?")])).await;
                    Functions::npcsay(player, n, &arr!([s("No, I definitely didn't hear anything like that.")])).await;
                    Functions::say_3(player, n, &arr!([s("How about the guard dog barking at all?")])).await;
                    Functions::npcsay(player, n, &arr!([s("You know, now you come to mention it"), s("I don't believe I did. I suppose that is"), s("Proof enough that it could not have been an"), s("intruder who is responsible.")])).await;
                } else if n.get_id() == NpcId::STANFORD_THE_GARDENER.id() {
                    Functions::npcsay(player, n, &arr!([s("Not that I remember.")])).await;
                    Functions::say_3(player, n, &arr!([s("So no sounds of a struggle between Lord Sinclair and an intruder?")])).await;
                    Functions::npcsay(player, n, &arr!([s("Not to the best of my recollection")])).await;
                    Functions::say_3(player, n, &arr!([s("How about the guard dog barking?")])).await;
                    Functions::npcsay(player, n, &arr!([s("Not that I can recall")])).await;
                } else if n.get_id() == NpcId::PIERRE_THE_DOG_HANDLER.id() {
                    Functions::npcsay(player, n, &arr!([s("well, like what?")])).await;
                    Functions::say_3(player, n, &arr!([s("Any sounds of a struggle with Lord Sinclair?")])).await;
                    Functions::npcsay(player, n, &arr!([s("No, I don't remember hearing anything like that.")])).await;
                    Functions::say_3(player, n, &arr!([s("How about the guard dog barking at all?")])).await;
                    Functions::npcsay(player, n, &arr!([s("I hear him bark all the time."), s("its one of his favorite things to do."), s("I can't say I did the night of the murder though"), s("As I wasn't close enough to hear either way")])).await;
                } else if n.get_id() == NpcId::LOUISA_THE_COOK.id() {
                    Functions::npcsay(player, n, &arr!([s("suspicious? what do you mean suspicious?")])).await;
                    Functions::say_3(player, n, &arr!([s("Any sounds of a struggle with an intruder for example?")])).await;
                    Functions::npcsay(player, n, &arr!([s("No, I'm sure I don't recall any such thing.")])).await;
                    Functions::say_3(player, n, &arr!([s("How about the guard dog barking at an intruder?")])).await;
                    Functions::npcsay(player, n, &arr!([s("No, I didn't."), s("If you don't have anything else to ask can"), s("You go and leave me alone now? I have a lot"), s("Of cooking to do for this evening.")])).await;
                } else if n.get_id() == NpcId::MARY_THE_MAID.id() {
                    Functions::npcsay(player, n, &arr!([s("I don't really remember hearing anything out of the ordinary")])).await;
                    Functions::say_3(player, n, &arr!([s("no sounds of a struggle then?")])).await;
                    Functions::npcsay(player, n, &arr!([s("No, I don't remember hearing anything like that.")])).await;
                    Functions::say_3(player, n, &arr!([s("How about the guard dog barking?")])).await;
                    Functions::npcsay(player, n, &arr!([s("Oh that horrible dog is always barking at nothing"), s("but I don't think I did...")])).await;
                } else if n.get_id() == NpcId::DONOVAN_THE_HANDYMAN.id() {
                    Functions::npcsay(player, n, &arr!([s("hmmm..... No, I didn't, but I sleep very soundly at night.")])).await;
                    Functions::say_3(player, n, &arr!([s("So you didn't hear any sounds of a struggle or any"), s("barking from the guard dog next to his study window?")])).await;
                    Functions::npcsay(player, n, &arr!([s("Now you mention it, no. it is odd I didn't hear anything"), s("like that. But I do sleep very soundly as I said and"), s("wouldn't necessarily have heard it if there was any such noise")])).await;
                }
            } else if menu == 3 {
                if n.get_id() == NpcId::HOBBES_THE_BUTLER.id() {
                    Functions::npcsay(player, n, &arr!([s("Well, I do know that Elizabeth was extremely"), s("annoyed by the mosquito nest under the fountain"), s("in the garden, and was going to do something about"), s("it. I suspect any poison she bought would have been"), s("to get rid of it. A Good job too,"), s("I hate mosquitos.")])).await;
                    Functions::say_3(player, n, &arr!([s("Yeah, so do I")])).await;
                    Functions::npcsay(player, n, &arr!([s("you'd really have to ask her though.")])).await;
                } else if n.get_id() == NpcId::STANFORD_THE_GARDENER.id() {
                    Functions::npcsay(player, n, &arr!([s("Well, Bob mentioned to me the other day"), s("he wanted to get rid of the bees in that hive"), s("over there. I think I saw him buying poison"), s("from that poison salesman the other day"), s("I assume it was to sort out those bees"), s("you'd really have to ask him though.")])).await;
                } else if n.get_id() == NpcId::PIERRE_THE_DOG_HANDLER.id() {
                    Functions::npcsay(player, n, &arr!([s("Well, I know David said that he was"), s("going to do something about the spiders nest thats"), s("between the two servants quarters upstairs"), s("He made a big deal about it to Mary the Maid, calling"), s("her useless and incompetent. I felt quite sorry"), s("for her actually."), s("you'd really have to ask him though.")])).await;
                } else if n.get_id() == NpcId::LOUISA_THE_COOK.id() {
                    Functions::npcsay(player, n, &arr!([s("I told Carol to buy some from that strange"), s("poison salesman and clean the drains before they"), s("began to smell any worse. She was the one who"), s("blocked them in the first place with a load"), s("of beans that she bought for some reason."), s("There were far too many to eat, and they"), s("were almost rotten when she bought them anyway"), s("you'd really have to ask her though.")])).await;
                } else if n.get_id() == NpcId::MARY_THE_MAID.id() {
                    Functions::npcsay(player, n, &arr!([s("I overheard Anna saying to Stanford"), s("that if he didn't do something about the"), s("state of his compost heap, she was going to."), s("She really doesn't get on well with Stanford"), s("I really have no idea why"), s("you'd really have to ask her though.")])).await;
                } else if n.get_id() == NpcId::DONOVAN_THE_HANDYMAN.id() {
                    Functions::npcsay(player, n, &arr!([s("Well, I do know Frank bought some poison"), s("recently to clean the family crest thats outside"), s("Its very old and rusty, and I couldn't clean it"), s("myself, so he said he would buy some cleaner and"), s("clean it himself. He probably just got some from that"), s("Poison Salesman who came to the door the other day"), s("you'd really have to ask him though.")])).await;
                }
            }
        })
    }
    pub fn thread_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([s("I have proof that it wasn't any of the servants")])).await;
            player.message(&s("you show the guard the thread you found on the window"));
            Functions::say_3(player, n, &arr!([s("All the servants dress in black so"), s("it couldn't have been one of them")])).await;
            Functions::npcsay(player, n, &arr!([s("Thats some good work there. I guess it wasn't a servant."), s("You still havent proved who did do it though")])).await;
        })
    }
    pub fn evidence_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_cache().has_key(&s("p_anna2")) {
                Functions::say_3(player, n, &arr!([s("I have proof that Anna is lying about the poison")])).await;
                Functions::npcsay(player, n, &arr!([s("Oh really? How did you get that?")])).await;
                player.message(&s("you tell the guard about the compost heap"));
            } else if player.get_cache().has_key(&s("p_carol2")) {
                Functions::say_3(player, n, &arr!([s("I have proof that Carol is lying about the poison")])).await;
                Functions::npcsay(player, n, &arr!([s("Oh really? How did you get that?")])).await;
                player.message(&s("you tell the guard about the drain"));
            } else if player.get_cache().has_key(&s("p_eliza2")) {
                Functions::say_3(player, n, &arr!([s("I have proof that Elizabeth is lying about the poison")])).await;
                Functions::npcsay(player, n, &arr!([s("Oh really? How did you get that?")])).await;
                player.message(&s("you tell the guard about the mosquitos at the fountain"));
            } else if player.get_cache().has_key(&s("p_bob2")) {
                Functions::say_3(player, n, &arr!([s("I have proof that Bob is lying about the poison")])).await;
                Functions::npcsay(player, n, &arr!([s("Oh really? How did you get that?")])).await;
                player.message(&s("you tell the guard about the beehive"));
            } else if player.get_cache().has_key(&s("p_frank2")) {
                Functions::say_3(player, n, &arr!([s("I have proof that Frank is lying about the poison")])).await;
                Functions::npcsay(player, n, &arr!([s("Oh really? How did you get that?")])).await;
                player.message(&s("you tell the guard about the tarnished family crest"));
            } else if player.get_cache().has_key(&s("p_david2")) {
                Functions::say_3(player, n, &arr!([s("I have proof that David is lying about the poison")])).await;
                Functions::npcsay(player, n, &arr!([s("Oh really? How did you get that?")])).await;
                player.message(&s("you tell the guard about the spiders nest"));
            }
            Functions::npcsay(player, n, &arr!([s("Hmm. thats some good detective work there."), s("We need more evidence before we can close the case though"), s("Keep up the good work")])).await;
        })
    }
    pub fn fingerprint_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([s("I have the fingerprints of the culprit")])).await;
            if player.get_cache().has_key(&s("murder_david")) {
                Functions::say_3(player, n, &arr!([s("I have Davids' Fingerprints here.")])).await;
            } else if player.get_cache().has_key(&s("murder_bob")) {
                Functions::say_3(player, n, &arr!([s("I have Bobs' Fingerprints here.")])).await;
            } else if player.get_cache().has_key(&s("murder_anna")) {
                Functions::say_3(player, n, &arr!([s("I have Annas' Fingerprints here.")])).await;
            } else if player.get_cache().has_key(&s("murder_eliz")) {
                Functions::say_3(player, n, &arr!([s("I have Elizabeths' Fingerprints here.")])).await;
            } else if player.get_cache().has_key(&s("murder_frank")) {
                Functions::say_3(player, n, &arr!([s("I have Franks' Fingerprints here.")])).await;
            } else if player.get_cache().has_key(&s("murder_carol")) {
                Functions::say_3(player, n, &arr!([s("I have Carols' Fingerprints here.")])).await;
            }
            Functions::say_3(player, n, &arr!([s("You can see for yourself they match the"), s("Fingerprints on the murder weapon exactly")])).await;
            player.message(&s("You show the guard the finger prints evidence"));
            Functions::npcsay(player, n, &arr!([s("...")])).await;
            Functions::npcsay(player, n, &arr!([s("I'm impressed. How on earth did you think"), s("of something like that? I've never heard"), s("of such a technique for finding criminals before"), s("This will come in very handy in the future"), s("But we can't arrest someone on just this."), s("I'm afraid you'll still need to find more evidence"), s("Before we can close this case completely")])).await;
        })
    }
    pub fn block_take_obj(&self, player: &Player, i: &GroundItem) -> bool {
        return i.get_id() == ItemId::A_SILVER_DAGGER.id() || i.get_id() == ItemId::MURDER_SCENE_POT.id();
    }
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, i: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            if i.get_id() == ItemId::A_SILVER_DAGGER.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 1 => {
                        player.message(&s("This knife doesn't seem sturdy enough to have killed Lord Sinclair"));
                        if !player.get_carried_items().has_catalog_id_2(ItemId::A_SILVER_DAGGER.id(), &Optional::of(&Some(false))) {
                            Functions::give(player, ItemId::A_SILVER_DAGGER.id(), 1);
                        } else {
                            player.message(&s("You already have the murderweapon"));
                        }
                    }
                    -1 => {
                        player.message(&s("you cannot take the flimsy dagger."));
                        player.message(&s("The guards will need it as Evidence."));
                    }
                    _ => {}
                }
            } else if i.get_id() == ItemId::MURDER_SCENE_POT.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 1 => {
                        player.message(&s("It seems like Lord Sinclair was drinking from this before he died"));
                        if !player.get_carried_items().has_catalog_id_2(ItemId::MURDER_SCENE_POT.id(), &Optional::of(&Some(false))) {
                            Functions::give(player, ItemId::MURDER_SCENE_POT.id(), 1);
                        } else {
                            player.message(&s("You already have the sickly smelling pot"));
                        }
                    }
                    -1 => {
                        player.message(&s("you cannot take the strange smelling pot."));
                        player.message(&s("The guards will need it as Evidence."));
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return obj.get_id() == 205;
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 205 {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | -1 => {
                        player.message(&s("You need the guards permission to do that"));
                    }
                    1 => {
                        Functions::mes(&arr!([s("Some thread seems to have been caught")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("on a loose nail on the window")]));
                        Functions::delay_1(3).await;
                        if !player.get_cache().has_key(&s("thread")) && !player.get_carried_items().has_catalog_id(ItemId::THREAD_GREEN.id()) && !player.get_carried_items().has_catalog_id(ItemId::THREAD_RED.id()) && !player.get_carried_items().has_catalog_id(ItemId::THREAD_BLUE.id()) {
                            if player.get_cache().has_key(&s("murder_david")) {
                                Functions::give(player, ItemId::THREAD_GREEN.id(), 1);
                            } else if player.get_cache().has_key(&s("murder_anna")) {
                                Functions::give(player, ItemId::THREAD_GREEN.id(), 1);
                            } else if player.get_cache().has_key(&s("murder_carol")) {
                                Functions::give(player, ItemId::THREAD_RED.id(), 1);
                            } else if player.get_cache().has_key(&s("murder_frank")) {
                                Functions::give(player, ItemId::THREAD_BLUE.id(), 1);
                            } else if player.get_cache().has_key(&s("murder_eliz")) {
                                Functions::give(player, ItemId::THREAD_BLUE.id(), 1);
                            } else if player.get_cache().has_key(&s("murder_bob")) {
                                Functions::give(player, ItemId::THREAD_RED.id(), 1);
                            }
                            Functions::mes(&arr!([s("You take the thread")]));
                            Functions::delay_1(3).await;
                            player.get_cache().store(&s("thread"), Some(true));
                            if !player.get_cache().has_key(&s("thread")) {
                                player.get_cache().store(&s("thread"), Some(true));
                            }
                            return;
                        } else if player.get_cache().has_key(&s("thread")) && !player.get_carried_items().has_catalog_id(ItemId::THREAD_GREEN.id()) && !player.get_carried_items().has_catalog_id(ItemId::THREAD_RED.id()) && !player.get_carried_items().has_catalog_id(ItemId::THREAD_BLUE.id()) {
                            if player.get_cache().has_key(&s("murder_david")) {
                                Functions::give(player, ItemId::THREAD_GREEN.id(), 1);
                            } else if player.get_cache().has_key(&s("murder_anna")) {
                                Functions::give(player, ItemId::THREAD_GREEN.id(), 1);
                            } else if player.get_cache().has_key(&s("murder_carol")) {
                                Functions::give(player, ItemId::THREAD_RED.id(), 1);
                            } else if player.get_cache().has_key(&s("murder_frank")) {
                                Functions::give(player, ItemId::THREAD_BLUE.id(), 1);
                            } else if player.get_cache().has_key(&s("murder_eliz")) {
                                Functions::give(player, ItemId::THREAD_BLUE.id(), 1);
                            } else if player.get_cache().has_key(&s("murder_bob")) {
                                Functions::give(player, ItemId::THREAD_RED.id(), 1);
                            }
                            Functions::mes(&arr!([s("Lucky for you theres some thread left")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("You should be less careless in future")]));
                            Functions::delay_1(3).await;
                        } else {
                            player.message(&s("You have already taken the thread"));
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return DataConversions::in_array(&arr!([1133, 1132, 1136, 1137, 1135, 1134]), obj.get_id()) || obj.get_id() == 1139 || obj.get_id() == 1138 || DataConversions::in_array(&arr!([1126, 1130, 1127, 1128, 1140, 1131, 1129]), obj.get_id());
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 1133 || obj.get_id() == 1132 || obj.get_id() == 1136 || obj.get_id() == 1137 || obj.get_id() == 1135 || obj.get_id() == 1134 || obj.get_id() == 1139 || obj.get_id() == 1126 || obj.get_id() == 1130 || obj.get_id() == 1127 || obj.get_id() == 1128 || obj.get_id() == 1140 || obj.get_id() == 1138 || obj.get_id() == 1131 || obj.get_id() == 1129 {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | -1 => {
                        player.message(&s("You need the guards permission to do that"));
                    }
                    1 => {
                        if obj.get_id() == 1133 {
                            player.message(&s("Theres something shiny hidden at the bottom"));
                            if !player.get_carried_items().has_catalog_id_2(ItemId::BOBS_SILVER_TEACUP.id(), &Optional::of(&Some(false))) {
                                player.message(&s("You take Bobs silver cup"));
                                Functions::give(player, ItemId::BOBS_SILVER_TEACUP.id(), 1);
                            } else {
                                player.message(&s("You already have Bobs cup"));
                            }
                        } else if obj.get_id() == 1132 {
                            player.message(&s("Theres something shiny hidden at the bottom"));
                            if !player.get_carried_items().has_catalog_id_2(ItemId::ANNAS_SILVER_NECKLACE.id(), &Optional::of(&Some(false))) {
                                player.message(&s("You take Annas Silver Necklace"));
                                Functions::give(player, ItemId::ANNAS_SILVER_NECKLACE.id(), 1);
                            } else {
                                player.message(&s("You already have Annas Necklace"));
                            }
                        } else if obj.get_id() == 1136 {
                            player.message(&s("Theres something shiny hidden at the bottom"));
                            if !player.get_carried_items().has_catalog_id_2(ItemId::ELIZABETHS_SILVER_NEEDLE.id(), &Optional::of(&Some(false))) {
                                player.message(&s("You take Elizabeths silver needle"));
                                Functions::give(player, ItemId::ELIZABETHS_SILVER_NEEDLE.id(), 1);
                            } else {
                                player.message(&s("You already have Elizabeths Needle"));
                            }
                        } else if obj.get_id() == 1137 {
                            player.message(&s("Theres something shiny hidden at the bottom"));
                            if !player.get_carried_items().has_catalog_id_2(ItemId::FRANKS_SILVER_POT.id(), &Optional::of(&Some(false))) {
                                player.message(&s("You take franks silver pot"));
                                Functions::give(player, ItemId::FRANKS_SILVER_POT.id(), 1);
                            } else {
                                player.message(&s("You already have Franks pot"));
                            }
                        } else if obj.get_id() == 1135 {
                            player.message(&s("Theres something shiny hidden at the bottom"));
                            if !player.get_carried_items().has_catalog_id_2(ItemId::DAVIDS_SILVER_BOOK.id(), &Optional::of(&Some(false))) {
                                player.message(&s("You take Davids silver book"));
                                Functions::give(player, ItemId::DAVIDS_SILVER_BOOK.id(), 1);
                            } else {
                                player.message(&s("You already have Davids book"));
                            }
                        } else if obj.get_id() == 1134 {
                            player.message(&s("Theres something shiny hidden at the bottom"));
                            if !player.get_carried_items().has_catalog_id_2(ItemId::CAROLS_SILVER_BOTTLE.id(), &Optional::of(&Some(false))) {
                                player.message(&s("You take Carols silver bottle"));
                                Functions::give(player, ItemId::CAROLS_SILVER_BOTTLE.id(), 1);
                            } else {
                                player.message(&s("You already have Carols bottle"));
                            }
                        } else if obj.get_id() == 1139 {
                            player.message(&s("Theres some flypaper in there."));
                            player.message(&s("Do you take it?"));
                            let sack: i32 = Functions::multi(player, &arr!([s("Yes, it might be useful"), s("No, I don't see any need for it")])).await;
                            if sack == 0 {
                                player.message(&s("You take a piece of fly paper"));
                                player.message(&s("There is still plenty of fly paper left"));
                                Functions::give(player, ItemId::FLYPAPER.id(), 1);
                            } else if sack == 1 {
                                player.message(&s("you leave the paper in the sack"));
                            }
                        } else if obj.get_id() == 1126 {
                            if player.get_cache().has_key(&s("poison_opt2")) && player.get_cache().has_key(&s("murder_anna")) {
                                Functions::mes(&arr!([s("The compost is teeming with maggots")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("Somebody should really do something about it")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("Its certainly clear nobodies used poison here.")]));
                                Functions::delay_1(3).await;
                                player.get_cache().store(&s("evidence"), Some(true));
                                player.get_cache().store(&s("p_anna2"), Some(true));
                            } else if player.get_cache().has_key(&s("poison_opt2")) && !player.get_cache().has_key(&s("murder_anna")) {
                                Functions::mes(&arr!([s("There is a faint smell of poison behind the smell of the compost")]));
                                Functions::delay_1(3).await;
                            } else {
                                player.message(&s("Its a heap of Compost"));
                            }
                        } else if obj.get_id() == 1130 {
                            if player.get_cache().has_key(&s("poison_opt2")) && player.get_cache().has_key(&s("murder_eliz")) {
                                Functions::mes(&arr!([s("The fountain is swarming with mosquitos")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("Theres a nest of them underneath the fountain")]));
                                Functions::delay_1(3).await;
                                Functions::say_3(player, &null(), &arr!([s("I hate mosquitos, they're so annoying")])).await;
                                Functions::mes(&arr!([s("Its certainly clear nobodies used poison here.")]));
                                Functions::delay_1(3).await;
                                player.get_cache().store(&s("evidence"), Some(true));
                                player.get_cache().store(&s("p_eliza2"), Some(true));
                            } else if player.get_cache().has_key(&s("poison_opt2")) && !player.get_cache().has_key(&s("murder_eliz")) {
                                Functions::mes(&arr!([s("There are a lot of dead mosquitos around")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("the base of the fountain. A faint smell of")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("poison is in the air, but the water seems clean")]));
                                Functions::delay_1(3).await;
                            } else {
                                player.message(&s("A fountain with large numbers of insects around the base"));
                            }
                        } else if obj.get_id() == 1127 {
                            if player.get_cache().has_key(&s("poison_opt2")) && player.get_cache().has_key(&s("murder_bob")) {
                                Functions::mes(&arr!([s("The beehive buzzes with activity")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("These bees definitely don't seem poisoned at all")]));
                                Functions::delay_1(3).await;
                                player.get_cache().store(&s("evidence"), Some(true));
                                player.get_cache().store(&s("p_bob2"), Some(true));
                            } else if player.get_cache().has_key(&s("poison_opt2")) && !player.get_cache().has_key(&s("murder_bob")) {
                                Functions::mes(&arr!([s("The hive is empty. There are a few dead bees and")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("a faint smell of poison")]));
                                Functions::delay_1(3).await;
                            } else {
                                player.message(&s("Its a very old beehive"));
                            }
                        } else if obj.get_id() == 1128 {
                            if player.get_cache().has_key(&s("poison_opt2")) && player.get_cache().has_key(&s("murder_carol")) {
                                Functions::mes(&arr!([s("The drain is totally blocked")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("It really stinks. No, it *Really* smells bad.")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("Its certainly clear nobodies cleaned it recently.")]));
                                Functions::delay_1(3).await;
                                player.get_cache().store(&s("evidence"), Some(true));
                                player.get_cache().store(&s("p_carol2"), Some(true));
                            } else if player.get_cache().has_key(&s("poison_opt2")) && !player.get_cache().has_key(&s("murder_carol")) {
                                Functions::mes(&arr!([s("The drain seems to have been recently cleaned")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("You can still smell the faint aroma of poison")]));
                                Functions::delay_1(3).await;
                            } else {
                                player.message(&s("Its the drains from the kitchen"));
                            }
                        } else if obj.get_id() == 1140 {
                            Functions::mes(&arr!([s("As you approach the gate the Guard Dog starts barking loudly at you")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("There is no way an intruder could have committed the murder")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("It must have been someone the dog knew to get past it quietly")]));
                            Functions::delay_1(3).await;
                        } else if obj.get_id() == 1138 {
                            player.message(&s("A barrel full of finely sifted flour"));
                            if !player.get_carried_items().has_catalog_id_2(ItemId::POT.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::MURDER_SCENE_POT.id(), &Optional::of(&Some(false))) {
                                player.message(&s("You need something to put the flour in"));
                            } else if player.get_carried_items().has_catalog_id_2(ItemId::POT.id(), &Optional::of(&Some(false))) {
                                player.message(&s("You take some flour from the barrel"));
                                player.get_carried_items().remove(&Item::new(ItemId::POT.id()));
                                player.get_carried_items().get_inventory().add(&Item::new(ItemId::POT_OF_FLOUR.id()));
                                player.message(&s("Theres still plenty of flour left"));
                            } else if player.get_carried_items().has_catalog_id_2(ItemId::MURDER_SCENE_POT.id(), &Optional::of(&Some(false))) {
                                Functions::mes(&arr!([s("You probably shouldn't use evidence from a crime")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("scene to keep flour in...")]));
                                Functions::delay_1(3).await;
                            }
                        } else if obj.get_id() == 1131 {
                            if player.get_cache().has_key(&s("poison_opt2")) && player.get_cache().has_key(&s("murder_frank")) {
                                Functions::mes(&arr!([s("It looks like the Sinclair Family Crest")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("but it is very dirty.")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("you can barely make it out under all of the grime")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("Its certainly clear nobodies cleaned it recently.")]));
                                Functions::delay_1(3).await;
                                player.get_cache().store(&s("evidence"), Some(true));
                                player.get_cache().store(&s("p_frank2"), Some(true));
                            } else if player.get_cache().has_key(&s("poison_opt2")) && !player.get_cache().has_key(&s("murder_frank")) {
                                Functions::mes(&arr!([s("The sinclair family crest")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("its shiny and freshly polished")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("And has a slight smell of poison")]));
                                Functions::delay_1(3).await;
                            } else {
                                player.message(&s("The Sinclair Family Crest is hung up here"));
                            }
                        } else if obj.get_id() == 1129 {
                            if player.get_cache().has_key(&s("poison_opt2")) && player.get_cache().has_key(&s("murder_david")) {
                                Functions::mes(&arr!([s("There is a spiders nest here")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("You estimate there must be at least a few hundred spiders ready to hatch")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("Its certainly clear nobodies used poison here.")]));
                                Functions::delay_1(3).await;
                                player.get_cache().store(&s("evidence"), Some(true));
                                player.get_cache().store(&s("p_david2"), Some(true));
                            } else if player.get_cache().has_key(&s("poison_opt2")) && !player.get_cache().has_key(&s("murder_david")) {
                                Functions::mes(&arr!([s("A faint smell of poison and a few dead spiders")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("is all that remains of the spiders nest")]));
                                Functions::delay_1(3).await;
                            } else {
                                player.message(&s("It looks like a Spiders Nest of some kind"));
                            }
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn block_use_inv(&self, player: &Player, inv_index: Option<i32>, item1: &Item, item2: &Item) -> bool {
        return Functions::compare_items_ids(item1, item2, ItemId::A_SILVER_DAGGER.id(), ItemId::POT_OF_FLOUR.id()) || Functions::compare_items_ids(item1, item2, ItemId::ANNAS_SILVER_NECKLACE.id(), ItemId::POT_OF_FLOUR.id()) || Functions::compare_items_ids(item1, item2, ItemId::BOBS_SILVER_TEACUP.id(), ItemId::POT_OF_FLOUR.id()) || Functions::compare_items_ids(item1, item2, ItemId::CAROLS_SILVER_BOTTLE.id(), ItemId::POT_OF_FLOUR.id()) || Functions::compare_items_ids(item1, item2, ItemId::DAVIDS_SILVER_BOOK.id(), ItemId::POT_OF_FLOUR.id()) || Functions::compare_items_ids(item1, item2, ItemId::ELIZABETHS_SILVER_NEEDLE.id(), ItemId::POT_OF_FLOUR.id()) || Functions::compare_items_ids(item1, item2, ItemId::FRANKS_SILVER_POT.id(), ItemId::POT_OF_FLOUR.id()) || Functions::compare_items_ids(item1, item2, ItemId::MURDER_SCENE_POT.id(), ItemId::POT_OF_FLOUR.id()) || Functions::compare_items_ids(item1, item2, ItemId::A_SILVER_DAGGER_FLOUR.id(), ItemId::FLYPAPER.id()) || Functions::compare_items_ids(item1, item2, ItemId::ANNAS_SILVER_NECKLACE_FLOUR.id(), ItemId::FLYPAPER.id()) || Functions::compare_items_ids(item1, item2, ItemId::BOBS_SILVER_TEACUP_FLOUR.id(), ItemId::FLYPAPER.id()) || Functions::compare_items_ids(item1, item2, ItemId::CAROLS_SILVER_BOTTLE_FLOUR.id(), ItemId::FLYPAPER.id()) || Functions::compare_items_ids(item1, item2, ItemId::DAVIDS_SILVER_BOOK_FLOUR.id(), ItemId::FLYPAPER.id()) || Functions::compare_items_ids(item1, item2, ItemId::ELIZABETHS_SILVER_NEEDLE_FLOUR.id(), ItemId::FLYPAPER.id()) || Functions::compare_items_ids(item1, item2, ItemId::FRANKS_SILVER_POT_FLOUR.id(), ItemId::FLYPAPER.id()) || item1.get_catalog_id() == ItemId::UNIDENTIFIED_FINGERPRINT.id() && DataConversions::in_array(&arr!([ItemId::ANNAS_FINGERPRINT.id(), ItemId::BOBS_FINGERPRINT.id(), ItemId::CAROLS_FINGERPRINT.id(), ItemId::DAVIDS_FINGERPRINT.id(), ItemId::ELIZABETHS_FINGERPRINT.id(), ItemId::FRANKS_FINGERPRINT.id()]), item2.get_catalog_id()) || item2.get_catalog_id() == ItemId::UNIDENTIFIED_FINGERPRINT.id() && DataConversions::in_array(&arr!([ItemId::ANNAS_FINGERPRINT.id(), ItemId::BOBS_FINGERPRINT.id(), ItemId::CAROLS_FINGERPRINT.id(), ItemId::DAVIDS_FINGERPRINT.id(), ItemId::ELIZABETHS_FINGERPRINT.id(), ItemId::FRANKS_FINGERPRINT.id()]), item1.get_catalog_id());
    }
    pub fn on_use_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item1: &'a Item, item2: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::compare_items_ids(item1, item2, ItemId::A_SILVER_DAGGER.id(), ItemId::POT_OF_FLOUR.id()) {
                player.message(&s("You sprinkle a small amount of flour on the murderweapon"));
                player.message(&s("the murderweapon is now coated with a thin layer of flour"));
                player.get_carried_items().remove(&Item::new(ItemId::POT_OF_FLOUR.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::POT.id()));
                player.get_carried_items().remove(&Item::new(ItemId::A_SILVER_DAGGER.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::A_SILVER_DAGGER_FLOUR.id()));
            } else if Functions::compare_items_ids(item1, item2, ItemId::A_SILVER_DAGGER_FLOUR.id(), ItemId::FLYPAPER.id()) {
                player.message(&s("You use the flypaper on the floury dagger"));
                player.message(&s("You have a clean impression of the murderers finger prints"));
                player.get_carried_items().remove(&Item::new(ItemId::A_SILVER_DAGGER_FLOUR.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::A_SILVER_DAGGER.id()));
                Functions::give(player, ItemId::UNIDENTIFIED_FINGERPRINT.id(), 1);
                player.get_carried_items().remove(&Item::new(ItemId::FLYPAPER.id()));
            } else if Functions::compare_items_ids(item1, item2, ItemId::ANNAS_SILVER_NECKLACE.id(), ItemId::POT_OF_FLOUR.id()) {
                player.message(&s("You sprinkle the flour on Annas Necklace"));
                player.message(&s("the necklace is now coated with a thin layer of flour"));
                player.get_carried_items().remove(&Item::new(ItemId::POT_OF_FLOUR.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::POT.id()));
                player.get_carried_items().remove(&Item::new(ItemId::ANNAS_SILVER_NECKLACE.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::ANNAS_SILVER_NECKLACE_FLOUR.id()));
            } else if Functions::compare_items_ids(item1, item2, ItemId::ANNAS_SILVER_NECKLACE_FLOUR.id(), ItemId::FLYPAPER.id()) {
                player.message(&s("You use the flypaper on the flour covered Necklace"));
                player.message(&s("You have a clean impression of Annas finger prints"));
                player.get_carried_items().remove(&Item::new(ItemId::ANNAS_SILVER_NECKLACE_FLOUR.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::ANNAS_SILVER_NECKLACE.id()));
                Functions::give(player, ItemId::ANNAS_FINGERPRINT.id(), 1);
                player.get_carried_items().remove(&Item::new(ItemId::FLYPAPER.id()));
            } else if Functions::compare_items_ids(item1, item2, ItemId::BOBS_SILVER_TEACUP.id(), ItemId::POT_OF_FLOUR.id()) {
                player.message(&s("You sprinkle the flour on Bobs Cup"));
                player.message(&s("the cup is now coated with a thin layer of flour"));
                player.get_carried_items().remove(&Item::new(ItemId::POT_OF_FLOUR.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::POT.id()));
                player.get_carried_items().remove(&Item::new(ItemId::BOBS_SILVER_TEACUP.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::BOBS_SILVER_TEACUP_FLOUR.id()));
            } else if Functions::compare_items_ids(item1, item2, ItemId::BOBS_SILVER_TEACUP_FLOUR.id(), ItemId::FLYPAPER.id()) {
                player.message(&s("You use the flypaper on the flour covered Cup"));
                player.message(&s("You have a clean impression of Bobs finger prints"));
                player.get_carried_items().remove(&Item::new(ItemId::BOBS_SILVER_TEACUP_FLOUR.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::BOBS_SILVER_TEACUP.id()));
                Functions::give(player, ItemId::BOBS_FINGERPRINT.id(), 1);
                player.get_carried_items().remove(&Item::new(ItemId::FLYPAPER.id()));
            } else if Functions::compare_items_ids(item1, item2, ItemId::CAROLS_SILVER_BOTTLE.id(), ItemId::POT_OF_FLOUR.id()) {
                player.message(&s("You sprinkle the flour on Carols Bottle"));
                player.message(&s("the bottle is now coated with a thin layer of flour"));
                player.get_carried_items().remove(&Item::new(ItemId::POT_OF_FLOUR.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::POT.id()));
                player.get_carried_items().remove(&Item::new(ItemId::CAROLS_SILVER_BOTTLE.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::CAROLS_SILVER_BOTTLE_FLOUR.id()));
            } else if Functions::compare_items_ids(item1, item2, ItemId::CAROLS_SILVER_BOTTLE_FLOUR.id(), ItemId::FLYPAPER.id()) {
                player.message(&s("You use the flypaper on the flour covered Bottle"));
                player.message(&s("You have a clean impression of Carols finger prints"));
                player.get_carried_items().remove(&Item::new(ItemId::CAROLS_SILVER_BOTTLE_FLOUR.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::CAROLS_SILVER_BOTTLE.id()));
                Functions::give(player, ItemId::CAROLS_FINGERPRINT.id(), 1);
                player.get_carried_items().remove(&Item::new(ItemId::FLYPAPER.id()));
            } else if Functions::compare_items_ids(item1, item2, ItemId::DAVIDS_SILVER_BOOK.id(), ItemId::POT_OF_FLOUR.id()) {
                player.message(&s("You sprinkle the flour on Davids Book"));
                player.message(&s("the book is now coated with a thin layer of flour"));
                player.get_carried_items().remove(&Item::new(ItemId::POT_OF_FLOUR.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::POT.id()));
                player.get_carried_items().remove(&Item::new(ItemId::DAVIDS_SILVER_BOOK.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::DAVIDS_SILVER_BOOK_FLOUR.id()));
            } else if Functions::compare_items_ids(item1, item2, ItemId::DAVIDS_SILVER_BOOK_FLOUR.id(), ItemId::FLYPAPER.id()) {
                player.message(&s("You use the flypaper on the flour covered Book"));
                player.message(&s("You have a clean impression of Davids finger prints"));
                player.get_carried_items().remove(&Item::new(ItemId::DAVIDS_SILVER_BOOK_FLOUR.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::DAVIDS_SILVER_BOOK.id()));
                Functions::give(player, ItemId::DAVIDS_FINGERPRINT.id(), 1);
                player.get_carried_items().remove(&Item::new(ItemId::FLYPAPER.id()));
            } else if Functions::compare_items_ids(item1, item2, ItemId::ELIZABETHS_SILVER_NEEDLE.id(), ItemId::POT_OF_FLOUR.id()) {
                player.message(&s("You sprinkle the flour on Elizabeths Needle"));
                player.message(&s("the needle is now coated with a thin layer of flour"));
                player.get_carried_items().remove(&Item::new(ItemId::POT_OF_FLOUR.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::POT.id()));
                player.get_carried_items().remove(&Item::new(ItemId::ELIZABETHS_SILVER_NEEDLE.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::ELIZABETHS_SILVER_NEEDLE_FLOUR.id()));
            } else if Functions::compare_items_ids(item1, item2, ItemId::ELIZABETHS_SILVER_NEEDLE_FLOUR.id(), ItemId::FLYPAPER.id()) {
                player.message(&s("You use the flypaper on the flour covered Needle"));
                player.message(&s("You have a clean impression of Elizabeths finger prints"));
                player.get_carried_items().remove(&Item::new(ItemId::ELIZABETHS_SILVER_NEEDLE_FLOUR.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::ELIZABETHS_SILVER_NEEDLE.id()));
                Functions::give(player, ItemId::ELIZABETHS_FINGERPRINT.id(), 1);
                player.get_carried_items().remove(&Item::new(ItemId::FLYPAPER.id()));
            } else if Functions::compare_items_ids(item1, item2, ItemId::FRANKS_SILVER_POT.id(), ItemId::POT_OF_FLOUR.id()) {
                player.message(&s("You sprinkle the flour on Franks Pot"));
                player.message(&s("the pot is now coated with a thin layer of flour"));
                player.get_carried_items().remove(&Item::new(ItemId::POT_OF_FLOUR.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::POT.id()));
                player.get_carried_items().remove(&Item::new(ItemId::FRANKS_SILVER_POT.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::FRANKS_SILVER_POT_FLOUR.id()));
            } else if Functions::compare_items_ids(item1, item2, ItemId::FRANKS_SILVER_POT_FLOUR.id(), ItemId::FLYPAPER.id()) {
                player.message(&s("You use the flypaper on the flour covered Pot"));
                player.message(&s("You have a clean impression of Franks finger prints"));
                player.get_carried_items().remove(&Item::new(ItemId::FRANKS_SILVER_POT_FLOUR.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::FRANKS_SILVER_POT.id()));
                Functions::give(player, ItemId::FRANKS_FINGERPRINT.id(), 1);
                player.get_carried_items().remove(&Item::new(ItemId::FLYPAPER.id()));
            } else if Functions::compare_items_ids(item1, item2, ItemId::MURDER_SCENE_POT.id(), ItemId::POT_OF_FLOUR.id()) {
                player.message(&s("You sprinkle a small amount of flour on the strange smelling pot"));
                player.message(&s("The surface isn't shiny enough to take a fingerprint from"));
                player.get_carried_items().remove(&Item::new(ItemId::POT_OF_FLOUR.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::POT.id()));
            } else if item1.get_catalog_id() == ItemId::UNIDENTIFIED_FINGERPRINT.id() && DataConversions::in_array(&arr!([ItemId::ANNAS_FINGERPRINT.id(), ItemId::BOBS_FINGERPRINT.id(), ItemId::CAROLS_FINGERPRINT.id(), ItemId::DAVIDS_FINGERPRINT.id(), ItemId::ELIZABETHS_FINGERPRINT.id(), ItemId::FRANKS_FINGERPRINT.id()]), item2.get_catalog_id()) || item2.get_catalog_id() == ItemId::UNIDENTIFIED_FINGERPRINT.id() && DataConversions::in_array(&arr!([ItemId::ANNAS_FINGERPRINT.id(), ItemId::BOBS_FINGERPRINT.id(), ItemId::CAROLS_FINGERPRINT.id(), ItemId::DAVIDS_FINGERPRINT.id(), ItemId::ELIZABETHS_FINGERPRINT.id(), ItemId::FRANKS_FINGERPRINT.id()]), item1.get_catalog_id()) {
                if item1.get_catalog_id() == ItemId::DAVIDS_FINGERPRINT.id() || item2.get_catalog_id() == ItemId::DAVIDS_FINGERPRINT.id() {
                    if player.get_cache().has_key(&s("murder_david")) {
                        player.message(&s("The fingerprints are an exact match to Davids"));
                        player.get_carried_items().remove(&Item::new(ItemId::UNIDENTIFIED_FINGERPRINT.id()));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::MURDERERS_FINGERPRINT.id()));
                        if !player.get_cache().has_key(&s("culprit")) {
                            player.get_cache().store(&s("culprit"), Some(true));
                        }
                    } else {
                        player.message(&s("They don't seem to be the same"));
                        player.get_carried_items().remove(&Item::new(ItemId::DAVIDS_FINGERPRINT.id()));
                        player.message(&s("I guess that clears David of the crime"));
                        Functions::delay_1(2).await;
                        player.message(&s("You destroy the useless fingerprint"));
                    }
                } else if item1.get_catalog_id() == ItemId::BOBS_FINGERPRINT.id() || item2.get_catalog_id() == ItemId::BOBS_FINGERPRINT.id() {
                    if player.get_cache().has_key(&s("murder_bob")) {
                        player.message(&s("The fingerprints are an exact match to Bobs"));
                        player.get_carried_items().remove(&Item::new(ItemId::UNIDENTIFIED_FINGERPRINT.id()));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::MURDERERS_FINGERPRINT.id()));
                        if !player.get_cache().has_key(&s("culprit")) {
                            player.get_cache().store(&s("culprit"), Some(true));
                        }
                    } else {
                        player.message(&s("They don't seem to be the same"));
                        player.get_carried_items().remove(&Item::new(ItemId::BOBS_FINGERPRINT.id()));
                        player.message(&s("I guess that clears Bob of the crime"));
                        Functions::delay_1(2).await;
                        player.message(&s("You destroy the useless fingerprint"));
                    }
                } else if item1.get_catalog_id() == ItemId::ELIZABETHS_FINGERPRINT.id() || item2.get_catalog_id() == ItemId::ELIZABETHS_FINGERPRINT.id() {
                    if player.get_cache().has_key(&s("murder_eliz")) {
                        player.message(&s("The fingerprints are an exact match to Elizabeths"));
                        player.get_carried_items().remove(&Item::new(ItemId::UNIDENTIFIED_FINGERPRINT.id()));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::MURDERERS_FINGERPRINT.id()));
                        if !player.get_cache().has_key(&s("culprit")) {
                            player.get_cache().store(&s("culprit"), Some(true));
                        }
                    } else {
                        player.message(&s("They don't seem to be the same"));
                        player.get_carried_items().remove(&Item::new(ItemId::ELIZABETHS_FINGERPRINT.id()));
                        player.message(&s("I guess that clears Elizabeth of the crime"));
                        Functions::delay_1(2).await;
                        player.message(&s("You destroy the useless fingerprint"));
                    }
                } else if item1.get_catalog_id() == ItemId::ANNAS_FINGERPRINT.id() || item2.get_catalog_id() == ItemId::ANNAS_FINGERPRINT.id() {
                    if player.get_cache().has_key(&s("murder_anna")) {
                        player.message(&s("The fingerprints are an exact match to Annas"));
                        player.get_carried_items().remove(&Item::new(ItemId::UNIDENTIFIED_FINGERPRINT.id()));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::MURDERERS_FINGERPRINT.id()));
                        if !player.get_cache().has_key(&s("culprit")) {
                            player.get_cache().store(&s("culprit"), Some(true));
                        }
                    } else {
                        player.message(&s("They don't seem to be the same"));
                        player.get_carried_items().remove(&Item::new(ItemId::ANNAS_FINGERPRINT.id()));
                        player.message(&s("I guess that clears Anna of the crime"));
                        Functions::delay_1(2).await;
                        player.message(&s("You destroy the useless fingerprint"));
                    }
                } else if item1.get_catalog_id() == ItemId::CAROLS_FINGERPRINT.id() || item2.get_catalog_id() == ItemId::CAROLS_FINGERPRINT.id() {
                    if player.get_cache().has_key(&s("murder_carol")) {
                        player.message(&s("The fingerprints are an exact match to Carols"));
                        player.get_carried_items().remove(&Item::new(ItemId::UNIDENTIFIED_FINGERPRINT.id()));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::MURDERERS_FINGERPRINT.id()));
                        if !player.get_cache().has_key(&s("culprit")) {
                            player.get_cache().store(&s("culprit"), Some(true));
                        }
                    } else {
                        player.message(&s("They don't seem to be the same"));
                        player.get_carried_items().remove(&Item::new(ItemId::CAROLS_FINGERPRINT.id()));
                        player.message(&s("I guess that clears Carol of the crime"));
                        Functions::delay_1(2).await;
                        player.message(&s("You destroy the useless fingerprint"));
                    }
                } else if item1.get_catalog_id() == ItemId::FRANKS_FINGERPRINT.id() || item2.get_catalog_id() == ItemId::FRANKS_FINGERPRINT.id() {
                    if player.get_cache().has_key(&s("murder_frank")) {
                        player.message(&s("The fingerprints are an exact match to Franks"));
                        player.get_carried_items().remove(&Item::new(ItemId::UNIDENTIFIED_FINGERPRINT.id()));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::MURDERERS_FINGERPRINT.id()));
                        if !player.get_cache().has_key(&s("culprit")) {
                            player.get_cache().store(&s("culprit"), Some(true));
                        }
                    } else {
                        player.message(&s("They don't seem to be the same"));
                        player.get_carried_items().remove(&Item::new(ItemId::FRANKS_FINGERPRINT.id()));
                        player.message(&s("I guess that clears Frank of the crime"));
                        Functions::delay_1(2).await;
                        player.message(&s("You destroy the useless fingerprint"));
                    }
                }
            }
        })
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, game_object: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if game_object.get_id() == 1138 {
                if item.get_catalog_id() == ItemId::MURDER_SCENE_POT.id() {
                    Functions::mes(&arr!([s("You probably shouldn't use evidence from a crime")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("scene to keep flour in...")]));
                    Functions::delay_1(3).await;
                    return;
                }
                if item.get_catalog_id() == ItemId::POT.id() {
                    player.message(&s("You take some flour from the barrel"));
                    player.get_carried_items().remove(&Item::new(ItemId::POT.id()));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::POT_OF_FLOUR.id()));
                    player.message(&s("Theres still plenty of flour left"));
                    return;
                }
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, game_object: &GameObject, item: &Item) -> bool {
        if game_object.get_id() == 1138 {
            return item.get_catalog_id() == ItemId::MURDER_SCENE_POT.id() || item.get_catalog_id() == ItemId::POT.id();
        }
        return false;
    }
}
