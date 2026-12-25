// Translated from com.openrsc.server.plugins.authentic.quests.members.Observatory by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Observatory(ObservatoryFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.Observatory" [QuestInterface, TalkNpcTrigger, OpLocTrigger, UseLocTrigger] {
        selected_number: i32,
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| Observatory::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| Observatory::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| Observatory::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| Observatory::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| Observatory::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Observatory::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Observatory::of(this).on_talk_npc(player, n);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| Observatory::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| Observatory::of(this).on_op_loc(player, obj, command);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| Observatory::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| Observatory::of(this).on_use_loc(player, obj, item);
    }
}

impl Observatory {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().selected_number.set(0);
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::OBSERVATORY_QUEST;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Observatory quest (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::OBSERVATORY_QUEST().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let reward: QuestReward = Quest::OBSERVATORY_QUEST().get().reward();
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            for xp_reward in Arrays::stream(&reward.get_xp_rewards()).filter(|x: &XPReward| !x.get_skill().obj().equals(&ConstantsSkills::NONE.obj())).to_array().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            player.get_cache().remove(&s("keep_key_gate"));
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::OBSERVATORY_ASSISTANT.id() || n.get_id() == NpcId::OBSERVATORY_PROFESSOR.id() || n.get_id() == NpcId::PROFESSOR.id() || n.get_id() == NpcId::GOBLIN_GUARD.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::PROFESSOR.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::npcsay(player, n, &arr!([s("Hello friend"), s("This is my poorly telescope"), s("It's been tampered with and is not working"), s("If your good at crafting"), s("I would appreciate your help!"), s("Come to the reception if you can")])).await;
                    }
                    1 | 2 | 3 | 4 | 5 => {
                        Functions::npcsay(player, n, &arr!([s("Hello friend"), s("I hope you get all the parts soon"), s("Return to the reception"), s("When you have the things I need")])).await;
                    }
                    6 => {
                        Functions::npcsay(player, n, &arr!([s("Hello friend"), s("It's time to use the telescope")])).await;
                    }
                    -1 => {
                        Functions::npcsay(player, n, &arr!([s("Hello friend"), s("The stars hold many secrets"), s("The moon rises in Scorpio...")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::OBSERVATORY_ASSISTANT.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::npcsay(player, n, &arr!([s("Hello wanderer"), s("Do you require any assistance ?")])).await;
                        let first: i32 = Functions::multi_3(player, n, &arr!([s("Yes, what do you two do here ?"), s("No, just looking around thanks"), s("Can I have a look through that telescope ?")])).await;
                        if first == 0 {
                            Functions::npcsay(player, n, &arr!([s("This is the observatory reception"), s("Up on the cliff is the observatory dome"), s("From here we view the heavens"), s("That is before the telescope was damaged"), s("By those monsters outside...")])).await;
                        } else if first == 1 {
                            Functions::npcsay(player, n, &arr!([s("Okay, be my guest"), s("If you need any help let me know...")])).await;
                        } else if first == 2 {
                            Functions::npcsay(player, n, &arr!([s("I'm sorry but it's broken!"), s("The Professor will explain if you speak to him")])).await;
                        }
                    }
                    1 => {
                        Functions::npcsay(player, n, &arr!([s("How can I help you ?")])).await;
                        let help: i32 = Functions::multi_3(player, n, &arr!([s("I can't find any planks!"), s("I dont need any help thanks")])).await;
                        if help == 0 {
                            Functions::npcsay(player, n, &arr!([s("I understand planks can be found at the barbarian outpost"), s("To the north east of ardougne"), s("You will probably have to trek over there to find some...")])).await;
                        } else if help == 1 {
                            Functions::npcsay(player, n, &arr!([s("Oh, okay then if you are sure")])).await;
                            player.message(&s("The assistant continues with his work"));
                        }
                    }
                    2 => {
                        Functions::npcsay(player, n, &arr!([s("How can I help you ?")])).await;
                        let bronze: i32 = Functions::multi_3(player, n, &arr!([s("I can't see any bronze around"), s("I dont need any help thanks")])).await;
                        if bronze == 0 {
                            Functions::npcsay(player, n, &arr!([s("You'll need to mix purified copper and tin together"), s("To produce this metal")])).await;
                        } else if bronze == 1 {
                            Functions::npcsay(player, n, &arr!([s("Oh, okay then if you are sure")])).await;
                            player.message(&s("The assistant continues with his work"));
                        }
                    }
                    3 => {
                        Functions::npcsay(player, n, &arr!([s("How can I help you ?")])).await;
                        let molten: i32 = Functions::multi_3(player, n, &arr!([s("I'm having problems getting glass"), s("I don't need any help thanks")])).await;
                        if molten == 0 {
                            Functions::npcsay(player, n, &arr!([s("Don't you know how to make glass ?"), s("Unfortunately we dont have those skills"), s("I remember reading about that somewhere...")])).await;
                        } else if molten == 1 {
                            Functions::npcsay(player, n, &arr!([s("Oh, okay then if you are sure")])).await;
                            player.message(&s("The assistant continues with his work"));
                        }
                    }
                    4 => {
                        Functions::npcsay(player, n, &arr!([s(" How can I help you ?")])).await;
                        let mould: i32 = Functions::multi_3(player, n, &arr!([s("I cant find the lens mould"), s("I don't need any help thanks")])).await;
                        if mould == 0 {
                            Functions::npcsay(player, n, &arr!([s("Can't you find the mould ?"), s("I'm sure I heard one of those goblins talking about it..."), s("I bet they have hidden it somewhere")])).await;
                        } else if mould == 1 {
                            Functions::npcsay(player, n, &arr!([s("Oh, okay then if you are sure")])).await;
                            player.message(&s("The assistant continues with his work"));
                        }
                    }
                    5 => {
                        Functions::npcsay(player, n, &arr!([s("How can I help you ?")])).await;
                        let lens: i32 = Functions::multi_3(player, n, &arr!([s("I can't make the lens!"), s("I don't need any help thanks")])).await;
                        if lens == 0 {
                            Functions::npcsay(player, n, &arr!([s("Crafting objects like this requires skill"), s("You may need to practice more first...")])).await;
                        } else if lens == 1 {
                            Functions::npcsay(player, n, &arr!([s("Oh, okay then if you are sure")])).await;
                            player.message(&s("The assistant continues with his work"));
                        }
                    }
                    6 => {
                        Functions::npcsay(player, n, &arr!([s("Well hello again"), s("thanks for helping out the professor"), s("You've made my life much easier!"), s("Have a drink on me!")])).await;
                        player.message(&s("The assistant gives you some wine"));
                        Functions::say_3(player, n, &arr!([s("Thanks very much")])).await;
                        Functions::give(player, ItemId::WINE.id(), 1);
                    }
                    -1 => {
                        if !player.get_cache().has_key(&s("observatory_assistant_drink")) {
                            Functions::npcsay(player, n, &arr!([s("Well hello again"), s("thanks for helping out the professor"), s("You've made my life much easier!"), s("Have a drink on me!")])).await;
                            player.message(&s("The assistant gives you some wine"));
                            Functions::give(player, ItemId::WINE.id(), 1);
                            Functions::say_3(player, n, &arr!([s("Thanks very much")])).await;
                            player.get_cache().store(&s("observatory_assistant_drink"), Some(true));
                            return;
                        }
                        Functions::npcsay(player, n, &arr!([s("Thanks again")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::OBSERVATORY_PROFESSOR.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::npcsay(player, n, &arr!([s("Hello adventurer"), s("What brings you to these parts ?")])).await;
                        let first: i32 = Functions::multi_4(player, n, false, &arr!([s("I am lost!!!"), s("I'd like to have a look through that telescope"), s("Whats the ladder over there for ?"), s("It is of no concern of yours...")])).await;
                        if first == 0 {
                            Functions::say_3(player, n, &arr!([s("I am lost!!!")])).await;
                            Functions::npcsay(player, n, &arr!([s("Lost ? it must have been those gnomes that have lead you astray"), s("Head North-East to find the land Ardougne")])).await;
                            Functions::say_3(player, n, &arr!([s("I'm sure I'll find the way"), s("Thanks for your help")])).await;
                            Functions::npcsay(player, n, &arr!([s("No problem at all, come and visit again")])).await;
                        } else if first == 1 {
                            Functions::say_3(player, n, &arr!([s("I'd like to have a look through that telescope")])).await;
                            Functions::npcsay(player, n, &arr!([s("So would I !!"), s("The trouble is, its not working")])).await;
                            Functions::say_3(player, n, &arr!([s("What do you mean ?")])).await;
                            Functions::npcsay(player, n, &arr!([s("Did you see those houses outside ?")])).await;
                            Functions::say_3(player, n, &arr!([s("Yes, I've seen them")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well it's a family of goblins"), s("Since they moved here they cause me nothing but trouble"), s("Last week my telescope was tampered with"), s("And now parts need replacing before it can be used again"), s("Err, I don't suppose you would be willing to help?")])).await;
                            let second: i32 = Functions::multi_3(player, n, &arr!([s("Sounds interesting, what can I do for you ?"), s("Oh sorry, I don't have time for that")])).await;
                            if second == 0 {
                                Functions::npcsay(player, n, &arr!([s("Oh thanks so much!"), s("I need three new parts for the telescope so it can be used again"), s("I need wood to make a new tripod"), s("Bronze to make a new tube"), s("And glass for a replacement lens"), s("My assistant will help you obtaining these"), s("Ask him if you need any help")])).await;
                                Functions::say_3(player, n, &arr!([s("Okay what do I need to do ?")])).await;
                                Functions::npcsay(player, n, &arr!([s("First I need three planks of wood for the tripod")])).await;
                                player.update_quest_stage(self.get_quest_id(), 1);
                            } else if second == 1 {
                                Functions::npcsay(player, n, &arr!([s("Oh dear, I really do need some help"), s("If you see anyone who can help please send them my way")])).await;
                                player.message(&s("The Professor carries on with his duties"));
                            }
                        } else if first == 2 {
                            Functions::say_3(player, n, &arr!([s("What's the ladder there for ?")])).await;
                            Functions::npcsay(player, n, &arr!([s("The ladder leads to the entrance of the cavern"), s("That leads from here to the observatory")])).await;
                        } else if first == 3 {
                            Functions::say_3(player, n, &arr!([s("It is of no concern of yours...")])).await;
                            Functions::npcsay(player, n, &arr!([s("Okay Okay, there's no need to be insulting!")])).await;
                            player.message(&s("The professor carries on with his studies"));
                        }
                    }
                    1 => {
                        Functions::npcsay(player, n, &arr!([s("I'ts my helping hand back again!"), s("Do you have the planks yet ?")])).await;
                        let planks: i32 = Functions::multi_3(player, n, &arr!([s("Yes I've got them"), s("No, sorry not yet")])).await;
                        if planks == 0 {
                            if player.get_carried_items().get_inventory().count_id(ItemId::PLANK.id()) >= 3 {
                                Functions::npcsay(player, n, &arr!([s("Well done, I can start the tripod construction now"), s("Now for the bronze")])).await;
                                for i in 0..3 {
                                    player.get_carried_items().remove(&Item::new(ItemId::PLANK.id()));
                                }
                                player.update_quest_stage(self.get_quest_id(), 2);
                            } else {
                                Functions::npcsay(player, n, &arr!([s("You don't seem to have enough planks!"), s("I need three in total")])).await;
                            }
                        } else if planks == 1 {
                            Functions::npcsay(player, n, &arr!([s("Oh dear, well please bring them soon")])).await;
                        }
                    }
                    2 => {
                        Functions::npcsay(player, n, &arr!([s(" Hello again, do you have the bronze yet ?")])).await;
                        let bronze: i32 = Functions::multi_3(player, n, &arr!([s("Yes I have it"), s("I'm still looking")])).await;
                        if bronze == 0 {
                            if player.get_carried_items().get_inventory().count_id(ItemId::BRONZE_BAR.id()) >= 1 {
                                Functions::npcsay(player, n, &arr!([s("Great, now all I need is the lens made"), s("Next on the list is molten glass")])).await;
                                player.get_carried_items().remove(&Item::new(ItemId::BRONZE_BAR.id()));
                                player.update_quest_stage(self.get_quest_id(), 3);
                            } else {
                                Functions::npcsay(player, n, &arr!([s("That's not bronze!"), s("Please bring me some")])).await;
                            }
                        } else if bronze == 1 {
                            Functions::npcsay(player, n, &arr!([s("Please carry on trying to find some")])).await;
                        }
                    }
                    3 => {
                        Functions::npcsay(player, n, &arr!([s("How are you getting on finding me some glass ?")])).await;
                        let molten: i32 = Functions::multi_3(player, n, &arr!([s("Here it is!"), s("No luck yet I'm afraid")])).await;
                        if molten == 0 {
                            if player.get_carried_items().get_inventory().count_id(ItemId::MOLTEN_GLASS.id()) >= 1 {
                                Functions::npcsay(player, n, &arr!([s("Excellent! now all I need is to make the lens"), s("Oh no, I can't use this glass!"), s("Until I find the lens mould used to cast it")])).await;
                                Functions::say_3(player, n, &arr!([s("What do you mean, lens mould")])).await;
                                Functions::npcsay(player, n, &arr!([s("I need my lens mould"), s("Without it I'll never get the correct shape"), s("I'll have to ask you to try and find it")])).await;
                                player.update_quest_stage(self.get_quest_id(), 4);
                            } else {
                                Functions::npcsay(player, n, &arr!([s("Sorry, you don't have any glass with you"), s("Please don't tease me, I really need this part!")])).await;
                            }
                        } else if molten == 1 {
                            Functions::npcsay(player, n, &arr!([s("I hope you find some soon")])).await;
                        }
                    }
                    4 => {
                        Functions::npcsay(player, n, &arr!([s("Did you bring me the mould ?")])).await;
                        let mould: i32 = Functions::multi_3(player, n, &arr!([s("Yes, I've managed to find it"), s("I haven't found it yet"), s("I had it then lost it")])).await;
                        if mould == 0 {
                            if player.get_carried_items().get_inventory().count_id(ItemId::LENS_MOULD.id()) >= 1 {
                                Functions::npcsay(player, n, &arr!([s("At last you've brought all the items I need"), s("To repair the telescope"), s("Oh no! I can't do this")])).await;
                                Functions::say_3(player, n, &arr!([s("What do you mean ?")])).await;
                                Functions::npcsay(player, n, &arr!([s("My crafting skill is not good enough"), s("To finish this off"), s("Are you skilled at crafting ?")])).await;
                                let craft: i32 = Functions::multi_3(player, n, &arr!([s("Yes I have much experience in crafting"), s("No sorry I'm not good at that")])).await;
                                if craft == 0 {
                                    Functions::npcsay(player, n, &arr!([s("Thank goodness for that!"), s("You can use the mould with molten glass"), s("To make a new lens"), s("As long as you have practised your crafting skills")])).await;
                                    player.update_quest_stage(self.get_quest_id(), 5);
                                } else if craft == 1 {
                                    Functions::npcsay(player, n, &arr!([s("Oh dear, without the lens its useless"), s("Maybe you'll find someone who can Finish the job for you ?")])).await;
                                    player.update_quest_stage(self.get_quest_id(), 5);
                                }
                            } else {
                                Functions::npcsay(player, n, &arr!([s("Where is the mould! You dont even have it on you"), s("Please try and find it")])).await;
                            }
                        } else if mould == 1 {
                            Functions::npcsay(player, n, &arr!([s("Perhaps the goblins have stolen it ?")])).await;
                        } else if mould == 2 {
                            Functions::npcsay(player, n, &arr!([s("Well, I wouldn't worry"), s("No doubt the goblins copied the design"), s("I'm sure if you checked again"), s("You'll find another one")])).await;
                        }
                    }
                    5 => {
                        Functions::npcsay(player, n, &arr!([s("Is the lens finished ?")])).await;
                        let finished: i32 = Functions::multi_3(player, n, &arr!([s("Yes here it is"), s("I haven't finished it yet")])).await;
                        if finished == 0 {
                            if player.get_carried_items().get_inventory().count_id(ItemId::LENS.id()) >= 1 {
                                player.get_carried_items().remove(&Item::new(ItemId::LENS.id()));
                                Functions::npcsay(player, n, &arr!([s("Wonderful, at last I can fix the telescope")])).await;
                                if player.get_carried_items().has_catalog_id_2(ItemId::LENS_MOULD.id(), &Optional::of(&Some(false))) {
                                    Functions::npcsay(player, n, &arr!([s("I'll take back that mould for use again")])).await;
                                    player.get_carried_items().remove(&Item::new(ItemId::LENS_MOULD.id()));
                                }
                                Functions::npcsay(player, n, &arr!([s("Meet me at the Observatory later...")])).await;
                                player.update_quest_stage(self.get_quest_id(), 6);
                            } else {
                                Functions::npcsay(player, n, &arr!([s("Why do you tell lies ?"), s("Please come back when the lens is made")])).await;
                            }
                        } else if finished == 1 {
                            Functions::npcsay(player, n, &arr!([s("Oh, okay please hurry")])).await;
                        }
                    }
                    6 => {
                        Functions::npcsay(player, n, &arr!([s("The telescope is now repaired"), s("Let's go to the Observatory")])).await;
                    }
                    -1 => {
                        Functions::npcsay(player, n, &arr!([s("Aha, my friend returns"), s("Thanks for all your help with the telescope"), s("What can I do for you ?")])).await;
                        let completed_quest: i32 = Functions::multi_4(player, n, false, &arr!([s("Do you have any more quests"), s("Nothing, thanks")])).await;
                        if completed_quest == 0 {
                            Functions::say_3(player, n, &arr!([s("Do you have any more quests ?")])).await;
                            Functions::npcsay(player, n, &arr!([s("No I'm all out of quests now"), s("But the stars may hold a secret for you...")])).await;
                        } else if completed_quest == 1 {
                            Functions::say_3(player, n, &arr!([s("Nothing, thanks")])).await;
                            Functions::npcsay(player, n, &arr!([s("Okay no problem")])).await;
                        }
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::GOBLIN_GUARD.id() {
                Functions::npcsay(player, n, &arr!([s("What are you doing here ?"), s("This is our domain now"), s("Begone foul human!")])).await;
                n.start_combat(player);
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return DataConversions::in_array(&arr!([928, 937, 936, 929, 917, 930, 919, 935, 934, 927, 925]), obj.get_id()) || obj.get_id() == 926 && obj.get_x() == 689 && obj.get_y() == 3513;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 928 {
                if player.get_quest_stage(self.get_quest_id()) == 0 {
                    player.teleport_3(712, 3512, false);
                    player.message(&s("You climb down the ladder"));
                    return;
                }
                if player.get_quest_stage(self.get_quest_id()) == 6 || player.get_quest_stage(self.get_quest_id()) == -1 {
                    player.teleport_3(712, 3512, false);
                    return;
                }
                if player.get_quest_stage(self.get_quest_id()) >= 1 || player.get_quest_stage(self.get_quest_id()) <= 5 {
                    let assistant: Npc = Functions::ifnearvisnpc(player, NpcId::OBSERVATORY_ASSISTANT.id(), 6);
                    if !assistant.is_null() {
                        Functions::npcsay(player, &assistant, &arr!([s("Take great care down there"), s("Remember the goblins have taken over the cavern")])).await;
                        Functions::say_3(player, &assistant, &arr!([s("Oh, okay thanks for the warning")])).await;
                        player.teleport_3(712, 3512, false);
                    }
                    return;
                }
            } else if obj.get_id() == 937 {
                player.message(&s("You open the chest"));
                player.get_world().replace_game_object(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), 936, obj.get_direction(), obj.get_type()));
            } else if obj.get_id() == 936 {
                player.message(&s("You search the chest"));
                player.message(&s("The chest contains nothing"));
                player.get_world().replace_game_object(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), 937, obj.get_direction(), obj.get_type()));
            } else if obj.get_id() == 929 {
                player.message(&s("You open the chest"));
                player.get_world().replace_game_object(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), 917, obj.get_direction(), obj.get_type()));
            } else if obj.get_id() == 917 {
                player.message(&s("You search the chest"));
                player.message(&s("The chest contains a poisonous spider!"));
                let spider: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::DUNGEON_SPIDER.id(), obj.get_x(), obj.get_y(), 120000);
                spider.set_chasing(player);
                player.get_world().register_game_object(&GameObject::new_5(&obj.get_world(), &obj.get_location(), 929, obj.get_direction(), obj.get_type()));
            } else if obj.get_id() == 930 {
                player.message(&s("You open the chest"));
                player.get_world().register_game_object(&GameObject::new_5(&obj.get_world(), &obj.get_location(), 919, obj.get_direction(), obj.get_type()));
            } else if obj.get_id() == 919 {
                player.message(&s("You search the chest"));
                player.message(&s("You find a small key inside"));
                if player.get_carried_items().has_catalog_id_2(ItemId::KEEP_KEY.id(), &Optional::of(&Some(false))) {
                    Functions::mes(&arr!([s("You already have a keep key")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Another one will have no use")]));
                    Functions::delay_1(3).await;
                } else {
                    Functions::give(player, ItemId::KEEP_KEY.id(), 1);
                }
                player.get_world().register_game_object(&GameObject::new_5(&obj.get_world(), &obj.get_location(), 930, obj.get_direction(), obj.get_type()));
            } else if obj.get_id() == 935 {
                player.message(&s("You open the chest"));
                player.get_world().register_game_object(&GameObject::new_5(&obj.get_world(), &obj.get_location(), 934, obj.get_direction(), obj.get_type()));
            } else if obj.get_id() == 934 {
                player.message(&s("You search the chest"));
                player.message(&s("The chest contains some poison cure"));
                Functions::give(player, ItemId::ONE_CURE_POISON_POTION.id(), 1);
                player.get_world().register_game_object(&GameObject::new_5(&obj.get_world(), &obj.get_location(), 935, obj.get_direction(), obj.get_type()));
            } else if obj.get_id() == 926 && obj.get_x() == 689 && obj.get_y() == 3513 {
                if player.get_cache().has_key(&s("keep_key_gate")) || player.get_quest_stage(self.get_quest_id()) == -1 {
                    if player.get_y() <= 3513 {
                        player.teleport_3(690, 3514, false);
                        Functions::say_3(player, &null(), &arr!([s("I'd better be quick"), s("There may be more guards about")])).await;
                    } else {
                        player.message(&s("you go through the gate"));
                        player.teleport_3(690, 3513, false);
                    }
                } else {
                    player.message(&s("The gate is locked"));
                }
            } else if obj.get_id() == 927 {
                if !player.get_carried_items().has_catalog_id_2(ItemId::LENS_MOULD.id(), &Optional::of(&Some(false))) {
                    player.message(&s("Underneath you find a peculiar mould"));
                    Functions::give(player, ItemId::LENS_MOULD.id(), 1);
                } else {
                    player.message(&s("You already have this lens mould"));
                    player.message(&s("Another one will be of no use"));
                }
            } else if obj.get_id() == 925 {
                if player.get_quest_stage(self.get_quest_id()) == -1 {
                    let professor: Npc = Functions::ifnearvisnpc(player, NpcId::PROFESSOR.id(), 10);
                    if !professor.is_null() {
                        player.message(&s("You look through the telescope"));
                        self.constellation(player, player.get_quest_stage(self.get_quest_id()));
                        let completed_quest: i32 = Functions::multi_3(player, &professor, &arr!([s("I can see a constellation through the telescope"), s("I see something, but I don't know what it is")])).await;
                        if completed_quest == 0 {
                            Functions::npcsay(player, &professor, &arr!([s("Yes, I feel the stars have a message for you...")])).await;
                        } else if completed_quest == 1 {
                            Functions::npcsay(player, &professor, &arr!([s("With time you may come to learn"), s("The secrets of the stars")])).await;
                        }
                    }
                    return;
                } else if player.get_quest_stage(self.get_quest_id()) == 6 {
                    let professor: Npc = Functions::ifnearvisnpc(player, NpcId::PROFESSOR.id(), 10);
                    if !professor.is_null() {
                        Functions::npcsay(player, &professor, &arr!([s("Well done, well done!!"), s("Let's see what the stars have in store for us today")])).await;
                        player.message(&s("You look through the telescope"));
                        self.constellation(player, player.get_quest_stage(self.get_quest_id()));
                        let telescop: i32 = Functions::multi_3(player, &professor, &arr!([s("I can see a constellation"), s("What am I looking at ?")])).await;
                        if telescop == 0 {
                            Functions::npcsay(player, &professor, &arr!([s("Yes, with this device"), s("The heavens are opened to us..."), s("The constellation you saw was")])).await;
                            self.constellation_name_and_reward(player, &professor).await;
                            player.send_quest_complete(ServerConstantsQuests::OBSERVATORY_QUEST).await;
                            Functions::npcsay(player, &professor, &arr!([s("By Saradomin's earlobes!"), s("You must be a friend of the gods indeed")])).await;
                            player.message(&s("Well done, you have completed the Observatory quest"));
                            Functions::npcsay(player, &professor, &arr!([s("Look in your backpack for your reward"), s("In payment for your work")])).await;
                            player.message(&s("After repairing the telescope you feel more knowledgable in the skill of crafting"));
                            Functions::npcsay(player, &professor, &arr!([s("Now I have work to do...")])).await;
                            player.message(&s("The professor goes about his business"));
                        } else if telescop == 1 {
                            Functions::npcsay(player, &professor, &arr!([s("This is the revealed sky"), s("The constellation you saw was")])).await;
                            self.constellation_name_and_reward(player, &professor).await;
                            player.send_quest_complete(ServerConstantsQuests::OBSERVATORY_QUEST).await;
                            Functions::npcsay(player, &professor, &arr!([s("By Saradomin's earlobes!"), s("You must be a friend of the gods indeed")])).await;
                            player.message(&s("Well done, you have completed the Observatory quest"));
                            Functions::npcsay(player, &professor, &arr!([s("Look in your backpack for your reward"), s("In payment for your work")])).await;
                            player.message(&s("After repairing the telescope you feel more knowledgable in the skill of crafting"));
                            Functions::npcsay(player, &professor, &arr!([s("Now I have work to do...")])).await;
                            player.message(&s("The professor goes about his business"));
                        }
                    }
                } else {
                    player.message(&s("It seems that the telescope is not operational"));
                    self.constellation(player, player.get_quest_stage(self.get_quest_id()));
                }
            }
        })
    }
    pub fn give_optional_reward(&self, player: &Player, n: &Npc, skill: &Skill) {
        let orig_xp_reward: XPReward = Arrays::stream(&Quest::OBSERVATORY_QUEST().get().reward().get_xp_rewards()).filter(|x: &XPReward| !x.get_skill().obj().equals(&ConstantsSkills::CRAFTING.obj())).to_array().at(0);
        let xp_reward: XPReward = orig_xp_reward.copy_to(skill);
        Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
    }
    pub fn constellation_name_and_reward<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if self.f().selected_number.get() == 0 {
                Functions::npcsay(player, n, &arr!([s("Virgo the virtuous"), s("The strong and peaceful nature of virgo boosts your defence")])).await;
                self.give_optional_reward(player, n, &Skill::DEFENSE().get());
            } else if self.f().selected_number.get() == 1 {
                Functions::npcsay(player, n, &arr!([s("Libra the scales"), s("The scales of justice award you with Law Runes")])).await;
                Functions::give(player, ItemId::LAW_RUNE.id(), 3);
            } else if self.f().selected_number.get() == 2 {
                Functions::npcsay(player, n, &arr!([s("Gemini the twins"), s("The double nature of Gemini awards you a two-handed weapon")])).await;
                Functions::give(player, ItemId::BLACK_2_HANDED_SWORD.id(), 1);
            } else if self.f().selected_number.get() == 3 {
                Functions::npcsay(player, n, &arr!([s("Pisces the fish"), s("The gods rain food from the sea on you")])).await;
                Functions::give(player, ItemId::TUNA.id(), 3);
            } else if self.f().selected_number.get() == 4 {
                Functions::npcsay(player, n, &arr!([s("Taurus the bull"), s("You are given the strength of a bull")])).await;
                Functions::give(player, ItemId::FULL_SUPER_STRENGTH_POTION.id(), 1);
            } else if self.f().selected_number.get() == 5 {
                Functions::npcsay(player, n, &arr!([s("Aquarius the water-bearer"), s("the Gods of water award you with water runes")])).await;
                Functions::give(player, ItemId::WATER_RUNE.id(), 25);
            } else if self.f().selected_number.get() == 6 {
                Functions::npcsay(player, n, &arr!([s("Scorpio the scorpion"), s("The scorpion gives you poison from it's sting")])).await;
                Functions::give(player, ItemId::WEAPON_POISON.id(), 1);
            } else if self.f().selected_number.get() == 7 {
                Functions::npcsay(player, n, &arr!([s("Aries the ram"), s("The ram's strength improves your attack abilites")])).await;
                self.give_optional_reward(player, n, &Skill::ATTACK().get());
            } else if self.f().selected_number.get() == 8 {
                Functions::npcsay(player, n, &arr!([s("Sagittarius the Centaur"), s("The Gods award you a maple longbow")])).await;
                Functions::give(player, ItemId::MAPLE_LONGBOW.id(), 1);
            } else if self.f().selected_number.get() == 9 {
                Functions::npcsay(player, n, &arr!([s("Leo the lion"), s("The power of the lion has increased your hitpoints")])).await;
                self.give_optional_reward(player, n, &Skill::HITS().get());
            } else if self.f().selected_number.get() == 10 {
                Functions::npcsay(player, n, &arr!([s("Capricorn the goat"), s("you are granted an increase in strength")])).await;
                self.give_optional_reward(player, n, &Skill::STRENGTH().get());
            } else if self.f().selected_number.get() == 11 {
                Functions::npcsay(player, n, &arr!([s("Cancer the crab"), s("The armoured crab gives you an amulet of protection")])).await;
                Functions::give(player, ItemId::EMERALD_AMULET_OF_PROTECTION.id(), 1);
            }
            Functions::give(player, ItemId::UNCUT_SAPPHIRE.id(), 1);
        })
    }
    pub fn constellation(&self, player: &Player, stage: i32) {
        self.f().selected_number.set(0);
        if stage == -1 {
            ActionSender::send_box(player, &s("                                                                                                                                                                                                                                                                                                                 *                                                                                                                               *                                                                                                      *                                                                                                                     *                    *                                                                                                                                                                                                                                                     *                                                                                         *                                                                                                                                                                                                                                *              *                                                                                                    *                    *                                                                                                   *        *                                                                           "), true);
            return;
        } else if stage < 6 {
            ActionSender::send_box(player, &s("                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      "), true);
            return;
        }
        let random: i32 = DataConversions::random(0, 11);
        if random == 0 {
            ActionSender::send_box(player, &s("                                                                                                                                                                                                                                                                                                    *                                                                                               *                                                                                                                             *                                   *                                                                                                               *                  *                                                                     *         *                                                                                                                                                 *     *                                                                                  *                          *                                                                                                                    *                                                                                                    *                                                                                                                                 *                                                          "), true);
        } else if random == 1 {
            ActionSender::send_box(player, &s("                                                                                                                                                                                                                                                                                                                *                                                                                            *                                                                                                                           *             *                                                                                                                                                                                                                                                                    *                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               *                                                                                                                                                                                                                             *                                                    "), true);
        } else if random == 2 {
            ActionSender::send_box(player, &s("                                                                                                                                                                                                                                                                                                 *                                                                                                                                 *                                                                                                        *                                                                                                                                                                                                                                                 *                        *                                                                                                                               *                                                                                                                                                                                                                        *                                                                                                                              *                                                                                                                  *                                                                                                                                      *                                     "), true);
        } else if random == 3 {
            ActionSender::send_box(player, &s("                                                                                                                                                                                                                                                                                              *                                                                                                                    *                                                                                                                                                                                                                                                 *                                                                                                                                                                                                                                            *                                                                                                                                                                                                                                           *                                                                                                                                                                                                                                           *          *                   *                                                                                                                                       *             *                                                                                                                   *                                                                                                                                   *                                                                                             *        *                          "), true);
        } else if random == 4 {
            ActionSender::send_box(player, &s("                                                                                                                                                                                                                                                                                       *                                                                                                                                                                                                                                               *                                                                                                                                                                                                                                                                          *                                                                                                                    *                                                                                                                              *                                                                                                                                          *                                                                                                               *           *                                                                                                                                                                                                                                   *                                                                                                                                                                                                                                         *                                    "), true);
        } else if random == 5 {
            ActionSender::send_box(player, &s("                                                                                                                                                                                                                                                                                                      *                                                                                                                      *                                                                                                                                          *                                                                                                *                                    *                                                                                              *                                                                                                                                                                                                                       *                                                                                                                *                                                                                                                            *                                                                      "), true);
        } else if random == 6 {
            ActionSender::send_box(player, &s("                                                                                                                                                                                                                                                                                                                 *                                                                                                                               *                                                                                                      *                                                                                                                     *                    *                                                                                                                                                                                                                                                     *                                                                                         *                                                                                                                                                                                                                                *              *                                                                                                    *                    *                                                                                                   *        *                                                                           "), true);
        } else if random == 7 {
            ActionSender::send_box(player, &s("                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             *                                                                                                                                     *                                                                                                                             *                                                                                            *                                                                                                                *                                                                                                                                                       *                            "), true);
        } else if random == 8 {
            ActionSender::send_box(player, &s("                                                                                                                                                                                                                                                                                                        *  *                                                                                                                                         *                                                                                                                   *                                                                                                             *                                                                                                                                                                                                                                                               *                                                                                                      *                                                                                                                                                *                                                                                                                                                                                                                                        *                                                                                 *                                                              "), true);
        } else if random == 9 {
            ActionSender::send_box(player, &s("                                                                                                                                                                                                                                                                                                                   *                                                                                                             *                                                                                                        *                              *                                                                                                              *                                                                                          *                                                                                                                                        *             *                                                                                                                                                                                                                               *                                                                                                                                           *                                                                                                                               *                                 "), true);
        } else if random == 10 {
            ActionSender::send_box(player, &s("                                                                                                                                                                                                                                                                                                                               *                                                                                                                   *                                                                                         *                                                                                                                  *                *                                                                                                                                                                                                                                                                  *                                                                                                 *                                                                                                                                                                                                                                                     *       *                                               "), true);
        } else if random == 11 {
            ActionSender::send_box(player, &s("                                                                                                                                                                                                                                                                                                           *                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   *                                                                                                                                                                                                                                               *                                                                                                                                                                                                                                                                                                                                                                   *                                                                                                                                                                                                                                                                 *                                 "), true);
        }
        self.f().selected_number.set(random);
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == 926 && item.get_catalog_id() == ItemId::KEEP_KEY.id();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 926 && item.get_catalog_id() == ItemId::KEEP_KEY.id() {
                player.message(&s("The gate unlocks"));
                player.message(&s("The keep key is broken - I'll discard it"));
                player.get_carried_items().remove(&Item::new(ItemId::KEEP_KEY.id()));
                if !player.get_cache().has_key(&s("keep_key_gate")) {
                    player.get_cache().store(&s("keep_key_gate"), Some(true));
                }
                let guard: Npc = Functions::ifnearvisnpc(player, NpcId::GOBLIN_GUARD.id(), 5);
                if !guard.is_null() {
                    guard.set_chasing(player);
                }
            }
        })
    }
}
