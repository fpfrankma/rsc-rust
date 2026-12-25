// Translated from com.openrsc.server.plugins.authentic.quests.members.TreeGnomeVillage by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub TreeGnomeVillage(TreeGnomeVillageFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.TreeGnomeVillage" [QuestInterface, TalkNpcTrigger, OpBoundTrigger, OpLocTrigger, KillNpcTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| TreeGnomeVillage::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| TreeGnomeVillage::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| TreeGnomeVillage::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| TreeGnomeVillage::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| TreeGnomeVillage::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| TreeGnomeVillage::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| TreeGnomeVillage::of(this).on_talk_npc(player, n);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| TreeGnomeVillage::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| TreeGnomeVillage::of(this).on_op_bound(player, obj, click);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| TreeGnomeVillage::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| TreeGnomeVillage::of(this).on_op_loc(player, obj, command);
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| TreeGnomeVillage::of(this).block_kill_npc(player, n);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| TreeGnomeVillage::of(this).on_kill_npc(player, n);
    }
}

impl TreeGnomeVillage {
    pub const KHAZARD_CHEST_OPEN: i32 = 409;
    pub const KHAZARD_CHEST_CLOSED: i32 = 410;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::TREE_GNOME_VILLAGE;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Tree Gnome Village (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::TREE_GNOME_VILLAGE().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("Well done you have completed the treequest"));
            let reward: QuestReward = Quest::TREE_GNOME_VILLAGE().get().reward();
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::give(player, ItemId::GNOME_EMERALD_AMULET_OF_PROTECTION.id(), 1);
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return DataConversions::in_array(&arr!([NpcId::ELKOY.id(), NpcId::LOCAL_GNOME.id(), NpcId::REMSAI.id(), NpcId::BOLREN.id(), NpcId::GNOME_TROOP.id(), NpcId::COMMANDER_MONTAI.id(), NpcId::TRACKER_3.id(), NpcId::TRACKER_1.id(), NpcId::KHAZARD_WARLORD.id(), NpcId::KALRON.id()]), n.get_id());
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::KHAZARD_WARLORD.id() {
                match player.get_quest_stage(self.get_quest_id()) {
                    0 | 1 | 2 | 3 | 4 => {
                        Functions::say_3(player, n, &arr!([s("hello, how are you?")])).await;
                        Functions::npcsay(player, n, &arr!([s("don't speak to me you insignificant wretch!"), s("die, in the name of khazard!")])).await;
                        n.start_combat(player);
                    }
                    5 => {
                        Functions::say_3(player, n, &arr!([s("hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("you think you're so clever"), s("you know nothing!")])).await;
                        Functions::say_3(player, n, &arr!([s("what?")])).await;
                        Functions::npcsay(player, n, &arr!([s("i'll crush you and those pesky little green men!")])).await;
                        n.start_combat(player);
                    }
                    6 | -1 => {
                        if player.get_quest_stage(self.get_quest_id()) == 6 && player.get_cache().has_key(&s("looted_orbs_protect")) || player.get_quest_stage(self.get_quest_id()) == -1 {
                            Functions::say_3(player, n, &arr!([s("i thought i killed you?")])).await;
                            Functions::npcsay(player, n, &arr!([s("fool.. warriors blessed by khazard don't die"), s("you can't kill that which is already dead"), s("however i can kill you")])).await;
                            n.start_combat(player);
                        } else {
                            Functions::say_3(player, n, &arr!([s("you there, stop!")])).await;
                            Functions::npcsay(player, n, &arr!([s("go back to your pesky little green friends")])).await;
                            Functions::say_3(player, n, &arr!([s("i've come for the orbs")])).await;
                            Functions::npcsay(player, n, &arr!([s("you're out of your depth traveller"), s("these orbs are part of a much larger picture")])).await;
                            Functions::say_3(player, n, &arr!([s("they're stolen goods"), s("now give them here")])).await;
                            Functions::npcsay(player, n, &arr!([s("hee hee you really think you stand a chance?"), s("i'll crush you!")])).await;
                            Functions::delay_1(2).await;
                            n.start_combat(player);
                        }
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::TRACKER_1.id() {
                match player.get_quest_stage(self.get_quest_id()) {
                    0 | 1 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("i can't talk now"), s("can't you see we're trying to win a battle here?")])).await;
                    }
                    2 => {
                        Functions::say_3(player, n, &arr!([s("hi there")])).await;
                        Functions::npcsay(player, n, &arr!([s("we're trying to hold them back"), s("but without more wood we won't be able to last long")])).await;
                        Functions::say_3(player, n, &arr!([s("hang in there little man")])).await;
                    }
                    3 | 4 => {
                        Functions::say_3(player, n, &arr!([s("do you know the coordinates"), s("of the khazard stronghold?")])).await;
                        Functions::npcsay(player, n, &arr!([s("i managed to get one although it wasn't easy"), s("the height coordinate is 4")])).await;
                        Functions::say_3(player, n, &arr!([s("well done")])).await;
                        Functions::npcsay(player, n, &arr!([s("the other two tracker gnomes"), s("should have the other coordinates"), s("if they're still alive")])).await;
                        Functions::say_3(player, n, &arr!([s("ok, take care")])).await;
                    }
                    5 => {
                        if player.get_carried_items().has_catalog_id_2(ItemId::ORB_OF_PROTECTION.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("how are you tracker?")])).await;
                            Functions::npcsay(player, n, &arr!([s("now we have the globe i'm much better"), s("they won't stand a chance without it")])).await;
                            return;
                        }
                        Functions::say_3(player, n, &arr!([s("hello again\"")])).await;
                        Functions::npcsay(player, n, &arr!([s("well done, you've broken down there defenses"), s("this battle must be ours")])).await;
                    }
                    6 | -1 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("when will this battle end?"), s("i feel like i've been fighting forever")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::TRACKER_3.id() {
                match player.get_quest_stage(self.get_quest_id()) {
                    0 | 1 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("i can't talk now"), s("can't you see we're trying to win a battle here?")])).await;
                    }
                    2 => {
                        Functions::say_3(player, n, &arr!([s("hi there")])).await;
                        Functions::npcsay(player, n, &arr!([s("i can't stand this war"), s("the misery, the pain, it's driving me crazy"), s("when will it end?")])).await;
                        player.message(&s("He doesn't seem to be dealing with the battle very well"));
                    }
                    3 | 4 => {
                        Functions::say_3(player, n, &arr!([s("are you ok?")])).await;
                        player.message(&s("The gnome looks dilerious"));
                        Functions::npcsay(player, n, &arr!([s("ok? who's ok? not me"), s("hee hee")])).await;
                        Functions::say_3(player, n, &arr!([s("what's wrong?")])).await;
                        Functions::npcsay(player, n, &arr!([s("you can't see me, no one can"), s("monsters, demons, they're all around me")])).await;
                        Functions::say_3(player, n, &arr!([s("what do you mean?")])).await;
                        Functions::npcsay(player, n, &arr!([s("they're dancing, all of them hee hee")])).await;
                        player.message(&s("He's clearly lost the plot"));
                        Functions::say_3(player, n, &arr!([s("do you have the x coordinate for the khazard stronghold?")])).await;
                        Functions::npcsay(player, n, &arr!([s("who holds the stronghold?")])).await;
                        Functions::say_3(player, n, &arr!([s("what?")])).await;
                        Functions::npcsay(player, n, &arr!([s("more than me"), s("less than our feet")])).await;
                        Functions::say_3(player, n, &arr!([s("you're mad")])).await;
                        Functions::npcsay(player, n, &arr!([s("more than we"), s("and khazard's men are beat")])).await;
                        player.message(&s("The toll of war has affected his mind"));
                        Functions::say_3(player, n, &arr!([s("i'll pray for you little man")])).await;
                        Functions::npcsay(player, n, &arr!([s("all day we pray in the hay"), s("hee hee")])).await;
                        player.message(&s("The poor gnome has gone mad"));
                    }
                    5 => {
                        if player.get_carried_items().has_catalog_id_2(ItemId::ORB_OF_PROTECTION.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("hello again\"")])).await;
                            Functions::npcsay(player, n, &arr!([s("don't talk to me, you can't see me"), s("no one can just the demons")])).await;
                            player.message(&s("The poor gnome has gone mad"));
                            return;
                        }
                        Functions::say_3(player, n, &arr!([s("hello again")])).await;
                        Functions::npcsay(player, n, &arr!([s("don't talk to me, you can't see me"), s("no one can just the demons")])).await;
                        player.message(&s("The poor gnome has gone mad"));
                    }
                    6 | -1 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("i feel dizzy, where am i?"), s("oh dear, oh dear i need some rest")])).await;
                        Functions::say_3(player, n, &arr!([s("I think you do")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::COMMANDER_MONTAI.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("i can't talk now"), s("can't you see we're trying to win a battle here?"), s("if we can't hold back khazard's men"), s("we're all doomed")])).await;
                    }
                    1 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello traveller"), s("are you here to help or just to watch?")])).await;
                        Functions::say_3(player, n, &arr!([s("I've been sent by king Bolren"), s("to retrieve the orb of protection")])).await;
                        Functions::npcsay(player, n, &arr!([s("excellent we need all the help we can get"), s("i'm commander montai"), s("the orb is in the khazard stronghold to the north"), s("but until we weaken their defences"), s("we can't get close")])).await;
                        Functions::say_3(player, n, &arr!([s("what can i do?")])).await;
                        Functions::npcsay(player, n, &arr!([s("first we need to strengthen our own defences"), s("we desperately need wood to make more battlements"), s("six loads of logs should do it"), s("once the battlements are gone it's all over")])).await;
                        let first_orb: i32 = Functions::multi_4(player, n, false, &arr!([s("Ok, i'll gather some wood"), s("Sorry i no longer want to be involved")])).await;
                        if first_orb == 0 {
                            Functions::say_3(player, n, &arr!([s("ok, i'll gather some wood")])).await;
                            Functions::npcsay(player, n, &arr!([s("please be as quick as you can"), s("i don't know how much longer we can hold out")])).await;
                            player.update_quest_stage(self.get_quest_id(), 2);
                        } else if first_orb == 1 {
                            Functions::say_3(player, n, &arr!([s("sorry i no longer want to be involved")])).await;
                            Functions::npcsay(player, n, &arr!([s("that's a shame we could"), s("have done with your help")])).await;
                        }
                    }
                    2 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello again, we're still desperate for wood soldier")])).await;
                        if Functions::ifheld_3(player, ItemId::LOGS.id(), 6) {
                            for i in 0..6 {
                                player.get_carried_items().remove(&Item::new(ItemId::LOGS.id()));
                            }
                            Functions::say_3(player, n, &arr!([s("i have some here")])).await;
                            player.message(&s("you give some wood to the commander"));
                            Functions::npcsay(player, n, &arr!([s("that's excellent now we can make more defensive battlements"), s("give me a moment to organise the troops"), s("and then come speak to me"), s("i'll inform you of our next phase of attack")])).await;
                            player.update_quest_stage(self.get_quest_id(), 3);
                        } else {
                            Functions::npcsay(player, n, &arr!([s("we need at least six loads of logs")])).await;
                            Functions::say_3(player, n, &arr!([s("i'll see what i can do")])).await;
                            Functions::npcsay(player, n, &arr!([s("thankyou")])).await;
                        }
                    }
                    3 => {
                        Functions::say_3(player, n, &arr!([s("how are you doing montai?")])).await;
                        Functions::npcsay(player, n, &arr!([s("we're hanging in there soldier"), s("for the next phase of the attack"), s("we need to breech their stronghold"), s("the ballista can break through the stronghold wall"), s("and then we can advance and seize back the orb")])).await;
                        Functions::say_3(player, n, &arr!([s("so what's the problem?")])).await;
                        Functions::npcsay(player, n, &arr!([s("from this distance we can't get an accurate shot away"), s("we need the correct coordinates of the stronghold"), s("for a direct hit"), s("i've sent out three tracker gnomes to gather them")])).await;
                        Functions::say_3(player, n, &arr!([s("have they returned?")])).await;
                        Functions::npcsay(player, n, &arr!([s("i'm afraid not and we're running out of time"), s("I need you to go into the heart of the battlefield"), s("find the trackers and bring back the coordinates."), s("Do you think you can do it?")])).await;
                        let phasetwo: i32 = Functions::multi_4(player, n, false, &arr!([s("No, i've had enough of your battle"), s("I'll try my best")])).await;
                        if phasetwo == 0 {
                            Functions::say_3(player, n, &arr!([s("no, i've had enough of your battle")])).await;
                            Functions::npcsay(player, n, &arr!([s("i understand, this isn't your fight")])).await;
                        } else if phasetwo == 1 {
                            Functions::say_3(player, n, &arr!([s("i'll try my best")])).await;
                            Functions::npcsay(player, n, &arr!([s("thankyou, you're braver than most"), s("i don't know how long i will be able to hold out"), s("once you have the coordinates"), s("come back and fire the ballista"), s("right into those monsters"), s("if you can retrieve the orb and bring safety back to my people"), s("none of the blood spilled on this field will be in vain")])).await;
                            player.update_quest_stage(self.get_quest_id(), 4);
                        }
                    }
                    4 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello warrior we need the coordinates"), s("for a direct hit from the ballista"), s("once you have a direct hit you will be able"), s("to enter the stronghold and retrieve the orb")])).await;
                    }
                    5 => {
                        if player.get_carried_items().has_catalog_id_2(ItemId::ORB_OF_PROTECTION.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("i have the orb of protection")])).await;
                            Functions::npcsay(player, n, &arr!([s("incredible, for a human"), s("you really are something")])).await;
                            Functions::say_3(player, n, &arr!([s("thanks... i think!")])).await;
                            Functions::npcsay(player, n, &arr!([s("I'll stay here with my troops"), s("and try and hold khazard's men back"), s("you return the orb to the gnome village"), s("go as quick as you can"), s("the village is still unprotected")])).await;
                            return;
                        }
                        Functions::say_3(player, n, &arr!([s("i've breeched the stronghold")])).await;
                        Functions::npcsay(player, n, &arr!([s("i saw, that was a beautiful sight"), s("the khazard troops didn't know what hit them"), s("now is the time to retrieve the orb"), s("it's all in your hands"), s("i'll be praying for you")])).await;
                    }
                    6 | -1 => {
                        Functions::say_3(player, n, &arr!([s("hello montai, how are you?")])).await;
                        Functions::npcsay(player, n, &arr!([s("i'm ok, this battle is going"), s("to take longer to win than i expected"), s("the khazard troops won't give up even without the orb")])).await;
                        Functions::say_3(player, n, &arr!([s("hang in there")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::GNOME_TROOP.id() {
                if player.get_quest_stage(self.get_quest_id()) == 5 || player.get_quest_stage(self.get_quest_id()) == -1 {
                    Functions::say_3(player, n, &arr!([s("hi")])).await;
                    Functions::npcsay(player, n, &arr!([s("draw your sword warrior"), s("and fight along side us!")])).await;
                    return;
                } else if player.get_quest_stage(self.get_quest_id()) == 0 || player.get_quest_stage(self.get_quest_id()) >= 2 || player.get_quest_stage(self.get_quest_id()) <= 4 {
                    Functions::say_3(player, n, &arr!([s("hello")])).await;
                    Functions::npcsay(player, n, &arr!([s("i can't talk now"), s("can't you see we're trying"), s("to win a battle here?")])).await;
                    return;
                } else {
                    Functions::say_3(player, n, &arr!([s("hello")])).await;
                    Functions::npcsay(player, n, &arr!([s("death to khazard and all who serve him!")])).await;
                    return;
                }
            } else if n.get_id() == NpcId::BOLREN.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("well hello stranger"), s("my name's bolren, i'm the king of the tree gnomes"), s("i'm surprised you made it in"), s("maybe i made the maze too easy")])).await;
                        Functions::say_3(player, n, &arr!([s("maybe")])).await;
                        Functions::npcsay(player, n, &arr!([s("i'm afraid i have more serious concerns at the moment"), s("very serious")])).await;
                        let first: i32 = Functions::multi_4(player, n, false, &arr!([s("I'll leave you to it then"), s("Can i help at all?")])).await;
                        if first == 0 {
                            Functions::say_3(player, n, &arr!([s("i'll leave you too it then")])).await;
                            Functions::npcsay(player, n, &arr!([s("ok take care")])).await;
                        } else if first == 1 {
                            Functions::say_3(player, n, &arr!([s("can i help at all?")])).await;
                            Functions::npcsay(player, n, &arr!([s("i'm glad you asked"), s("the truth is my people are in grave danger"), s("we have always been protected by the spirit tree"), s("no creature dark of heart can harm us"), s("while its three orbs are in place."), s("We are not a violent race"), s("but we fight when we must"), s("many gnomes have fallen"), s("battling the dark forces of khazard to the north"), s("we became desperate"), s("so we took one orb of protection to the battlefield"), s("it was a foolish move"), s("khazard troops siezed the orb"), s("and now we are completely defenseless")])).await;
                            Functions::say_3(player, n, &arr!([s("how can i help?")])).await;
                            Functions::npcsay(player, n, &arr!([s("you would be a huge benefit on the battlefield"), s("if you would go there and try and retrieve the orb"), s("my people and i will be forever grateful")])).await;
                            let second: i32 = Functions::multi_4(player, n, false, &arr!([s("I would be glad to help"), s("I'm sorry but i won't be involved")])).await;
                            if second == 0 {
                                Functions::say_3(player, n, &arr!([s("i would be glad to help")])).await;
                                Functions::npcsay(player, n, &arr!([s("thank you"), s("the battlefield is to the north of the maze"), s("commander montai will inform you of their current situation"), s("that's if he's still alive"), s("my assistant shall guide you out"), s("try your best to return the orb"), s("good luck friend")])).await;
                                player.message(&s("A gnome guides you out of the maze"));
                                player.teleport_3(624, 675, false);
                                if player.get_quest_stage(self.get_quest_id()) == 0 {
                                    player.update_quest_stage(self.get_quest_id(), 1);
                                }
                            } else if second == 1 {
                                Functions::say_3(player, n, &arr!([s("i'm sorry but i won't be involved")])).await;
                                Functions::npcsay(player, n, &arr!([s("ok then, travel safe")])).await;
                            }
                        }
                    }
                    1 => {
                        Functions::say_3(player, n, &arr!([s("hello bolren")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello traveller, we must retrieve the orb"), s("it's being held by khazard troops"), s("to the west of the maze"), s("above the khazard fight arena")])).await;
                        Functions::say_3(player, n, &arr!([s("ok i'll try my best")])).await;
                    }
                    2 | 3 | 4 => {
                        Functions::say_3(player, n, &arr!([s("hello bolren")])).await;
                        Functions::npcsay(player, n, &arr!([s("the orb is being held at the battlefield"), s("to the north of the maze"), s("above the khazard fight arena")])).await;
                    }
                    5 => {
                        Functions::say_3(player, n, &arr!([s("king bolren are you ok?")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::ORB_OF_PROTECTION.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("i have the orb")])).await;
                            Functions::npcsay(player, n, &arr!([s("thank you traveller, but it's too late"), s("we're all doomed"), s("oh my the misery, the horror")])).await;
                            Functions::say_3(player, n, &arr!([s("what happened?")])).await;
                            Functions::npcsay(player, n, &arr!([s("they came in the night"), s("i don't how many, enough")])).await;
                            Functions::say_3(player, n, &arr!([s("who?")])).await;
                            Functions::npcsay(player, n, &arr!([s("khazard troops"), s("they slaughtered anyone who got in their way"), s("women, children, my wife")])).await;
                            Functions::say_3(player, n, &arr!([s("i'm sorry")])).await;
                            Functions::npcsay(player, n, &arr!([s("they took the other orbs"), s("now we're defenseless")])).await;
                            Functions::say_3(player, n, &arr!([s("where did they take them?")])).await;
                            Functions::npcsay(player, n, &arr!([s("they headed north of the"), s("battlefields to the dead valleys"), s("a warlord carries the orbs")])).await;
                            let new_orbs: i32 = Functions::multi_4(player, n, false, &arr!([s("I will find the warlord and bring back the orbs"), s("I'm sorry but i can't help")])).await;
                            if new_orbs == 0 {
                                Functions::say_3(player, n, &arr!([s("i will find the warlord and bring back the orbs")])).await;
                                Functions::npcsay(player, n, &arr!([s("you are brave"), s("but this task will be tough even for you,"), s("i wish you the best of luck traveller"), s("once again you are our only hope"), s("i will safeguard this orb"), s("and pray for your safe return"), s("my assistant will guide you out")])).await;
                                player.message(&s("A gnome guides you out of the maze"));
                                player.teleport_3(624, 675, false);
                                player.update_quest_stage(self.get_quest_id(), 6);
                                player.get_carried_items().remove(&Item::new(ItemId::ORB_OF_PROTECTION.id()));
                            } else if new_orbs == 1 {
                                Functions::say_3(player, n, &arr!([s("i'm sorry but i can't help")])).await;
                                Functions::npcsay(player, n, &arr!([s("i understand, this isn't your battle")])).await;
                            }
                        } else {
                            Functions::npcsay(player, n, &arr!([s("do you have the orb?")])).await;
                            Functions::say_3(player, n, &arr!([s("no, i'm afraid not")])).await;
                            Functions::npcsay(player, n, &arr!([s("please, we must have the orb"), s("if we are to survive")])).await;
                        }
                    }
                    6 => {
                        if player.get_carried_items().has_catalog_id_2(ItemId::ORBS_OF_PROTECTION.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("bolren, i have returned")])).await;
                            Functions::npcsay(player, n, &arr!([s("you made it back"), s("do you have the orbs?")])).await;
                            Functions::say_3(player, n, &arr!([s("i have them here")])).await;
                            Functions::npcsay(player, n, &arr!([s("hooray, you're amazing"), s("i didn't think it was possible"), s("but you've saved us"), s("once the orbs are replaced we will be safe once more"), s("come with me and we shall begin the ceremony")])).await;
                            player.teleport_3(658, 696, true);
                            Functions::say_3(player, n, &arr!([s("what now?")])).await;
                            Functions::npcsay(player, n, &arr!([s("the spirit tree has looked over us for centuries"), s("now we must pay our respects")])).await;
                            Functions::mes(&arr!([s("bolren takes the orbs")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("the gnomes begin to chant")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("Su tana, en tania")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("They continue to chant")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("As the king gnome climbs the tree")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("placing the two Orbs at the peak of the spirit tree")]));
                            Functions::delay_1(3).await;
                            player.get_carried_items().remove(&Item::new(ItemId::ORBS_OF_PROTECTION.id()));
                            n.display_npc_teleport_bubble(656, 695);
                            Functions::delay_1(2).await;
                            n.display_npc_teleport_bubble(656, 695);
                            Functions::delay_1(2).await;
                            n.display_npc_teleport_bubble(656, 695);
                            Functions::npcsay(player, n, &arr!([s("now at last my people are safe once more"), s("and can live in peace")])).await;
                            Functions::say_3(player, n, &arr!([s("i'm pleased i could help")])).await;
                            Functions::npcsay(player, n, &arr!([s("you are modest brave traveller"), s("please for your efforts take this amulet"), s("it's made from the same sacred stone as the orbs of protection"), s("it will help keep you safe on your journeys")])).await;
                            Functions::say_3(player, n, &arr!([s("thank you king bolren")])).await;
                            Functions::npcsay(player, n, &arr!([s("the tree has many other powers"), s("some of which i cannot reveal"), s("however as a friend of the gnome"), s("people you can now use the tree's"), s("magic to teleport to other trees"), s("grown from related seeds")])).await;
                            player.get_cache().remove(&s("looted_orbs_protect"));
                            player.send_quest_complete(ServerConstantsQuests::TREE_GNOME_VILLAGE).await;
                        } else if player.get_cache().has_key(&s("looted_orbs_protect")) {
                            Functions::say_3(player, n, &arr!([s("bolren, i have returned")])).await;
                            Functions::npcsay(player, n, &arr!([s("you made it back"), s("do you have the orbs?")])).await;
                            Functions::say_3(player, n, &arr!([s("no, i'm afraid not")])).await;
                            Functions::npcsay(player, n, &arr!([s("please, we must have the orbs"), s("if we are to survive")])).await;
                        } else {
                            Functions::say_3(player, n, &arr!([s("hello bolren")])).await;
                            Functions::npcsay(player, n, &arr!([s("the orbs are gone"), s("taken north of the battlefield by a khazard warlord"), s("we're all doomed")])).await;
                        }
                    }
                    -1 => {
                        Functions::say_3(player, n, &arr!([s("hello again bolren")])).await;
                        Functions::npcsay(player, n, &arr!([s("well hello, it's good to see you again")])).await;
                        if !player.get_carried_items().has_catalog_id_2(ItemId::GNOME_EMERALD_AMULET_OF_PROTECTION.id(), &Optional::<Option<bool>>::empty()) {
                            Functions::say_3(player, n, &arr!([s("i've lost my amulet")])).await;
                            Functions::npcsay(player, n, &arr!([s("oh dear"), s("here take another")])).await;
                            Functions::give(player, ItemId::GNOME_EMERALD_AMULET_OF_PROTECTION.id(), 1);
                        } else {
                            Functions::say_3(player, n, &arr!([s("good to see you")])).await;
                        }
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::REMSAI.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("well done, well done"), s("not many find their way in here"), s("i'm remsai, a tree gnome"), s("we live in this maze for our protection"), s("have a look around and enjoy")])).await;
                    }
                    1 => {
                        Functions::npcsay(player, n, &arr!([s("oh my, oh my")])).await;
                        Functions::say_3(player, n, &arr!([s("what's wrong?")])).await;
                        Functions::npcsay(player, n, &arr!([s("the orb, they have the orb"), s("it must be returned"), s("or we're doomed")])).await;
                    }
                    2 | 3 | 4 => {
                        Functions::npcsay(player, n, &arr!([s("the orb, they have the orb"), s("if it's not returned we're doomed")])).await;
                    }
                    5 => {
                        Functions::say_3(player, n, &arr!([s("hello remsai")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello, did you find the orb?")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::ORB_OF_PROTECTION.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("i have it here")])).await;
                            Functions::npcsay(player, n, &arr!([s("you're our saviour")])).await;
                        } else {
                            Functions::say_3(player, n, &arr!([s("no, i'm afraid not")])).await;
                            Functions::npcsay(player, n, &arr!([s("please we must have the orb"), s("if we are to survive")])).await;
                        }
                    }
                    6 => {
                        if player.get_carried_items().has_catalog_id_2(ItemId::ORBS_OF_PROTECTION.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("i've returned")])).await;
                            Functions::npcsay(player, n, &arr!([s("you're back, well done brave adventurer"), s("now the orbs are safe"), s("we can perform the ritual for the orb tree"), s("and we can live in peace once again")])).await;
                        } else {
                            Functions::say_3(player, n, &arr!([s("are you ok?")])).await;
                            Functions::npcsay(player, n, &arr!([s("Khazard's men came"), s("without the orb we were defenseless"), s("they killed many"), s("and then took our last hope"), s("the other orbs"), s("now surely we're all doomed"), s("without them the spirit tree is useless")])).await;
                        }
                    }
                    -1 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("hi there traveller"), s("you're a legend around these parts")])).await;
                        Functions::say_3(player, n, &arr!([s("thanks remsai")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::LOCAL_GNOME.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 1 | 2 | 3 | 4 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("lardi dee, lardi da")])).await;
                        Functions::say_3(player, n, &arr!([s("are you alright?")])).await;
                        Functions::npcsay(player, n, &arr!([s("hee hee, lardi da, lardi dee")])).await;
                        player.message(&s("The gnome appears to be singing"));
                    }
                    5 => {
                        Functions::say_3(player, n, &arr!([s("hello little man")])).await;
                        Functions::npcsay(player, n, &arr!([s("little man stronger than big man"), s("hee hee"), s("lardi dee, lardi da")])).await;
                        player.message(&s("Cheeky little gnome"));
                    }
                    6 => {
                        if player.get_cache().has_key(&s("looted_orbs_protect")) {
                            Functions::say_3(player, n, &arr!([s("hello gnome")])).await;
                            Functions::npcsay(player, n, &arr!([s("soon we're gonna have the sacred ceremony"), s("and boy am i going to party"), s("lock up your daughters"), s("hee hee")])).await;
                        } else {
                            Functions::say_3(player, n, &arr!([s("hi")])).await;
                            Functions::npcsay(player, n, &arr!([s("must save the orbs and kill the khazard warlord"), s("that will be fun"), s("hee hee")])).await;
                        }
                    }
                    -1 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("you're the best")])).await;
                        Functions::say_3(player, n, &arr!([s("thanks")])).await;
                        Functions::npcsay(player, n, &arr!([s("well, i'm better"), s("hee hee")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::ELKOY.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello, welcome to our maze"), s("i'm elkoy the tree gnome")])).await;
                        Functions::say_3(player, n, &arr!([s("i haven't heard of your sort")])).await;
                        Functions::npcsay(player, n, &arr!([s("there's not many of us left"), s("once you could find tree gnomes"), s("anywhere in the world, now we hide"), s("in small groups to avoid capture")])).await;
                        Functions::say_3(player, n, &arr!([s("capture by whom?")])).await;
                        Functions::npcsay(player, n, &arr!([s("tree gnomes have been hunted"), s("for so called 'fun' since i"), s("can remember, our main threat"), s("nowadays are General Khazard's troops"), s("they know no mercy, but are also"), s("very dense, they'll never find"), s("their way through our maze"), s("have fun")])).await;
                    }
                    1 => {
                        Functions::say_3(player, n, &arr!([s("hello elkoy")])).await;
                        Functions::npcsay(player, n, &arr!([s("oh my, oh my")])).await;
                        Functions::say_3(player, n, &arr!([s("what's wrong?")])).await;
                        Functions::npcsay(player, n, &arr!([s("the orb, they have the orb"), s("we're doomed")])).await;
                    }
                    2 | 3 | 4 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("you must retrieve the orb"), s("or the gnome village is doomed")])).await;
                    }
                    5 => {
                        Functions::say_3(player, n, &arr!([s("hello elkoy")])).await;
                        Functions::npcsay(player, n, &arr!([s("you're back! and the orb?")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::ORB_OF_PROTECTION.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("i have it here")])).await;
                            Functions::npcsay(player, n, &arr!([s("you're our saviour"), s("please return it to the village and we are all saved"), s("would you like me to show you the way to the village?")])).await;
                            let got_orb: i32 = Functions::multi_4(player, n, false, &arr!([s("Yes please"), s("No thanks Elkoy")])).await;
                            if got_orb == 0 {
                                Functions::say_3(player, n, &arr!([s("yes please")])).await;
                                Functions::npcsay(player, n, &arr!([s("ok then follow me")])).await;
                                player.message(&s("elkoy leads you to the gnome village"));
                                player.teleport_3(644, 697, false);
                            } else if got_orb == 1 {
                                Functions::say_3(player, n, &arr!([s("no thanks elkoy")])).await;
                                Functions::npcsay(player, n, &arr!([s("ok then take care")])).await;
                            }
                        } else {
                            Functions::say_3(player, n, &arr!([s("no, i'm afraid not")])).await;
                            Functions::npcsay(player, n, &arr!([s("please, we must have the orb"), s("if we are to survive")])).await;
                        }
                    }
                    6 => {
                        Functions::say_3(player, n, &arr!([s("hello elkoy")])).await;
                        if player.get_cache().has_key(&s("looted_orbs_protect")) {
                            Functions::npcsay(player, n, &arr!([s("you truly are a hero")])).await;
                            Functions::say_3(player, n, &arr!([s("thanks")])).await;
                            Functions::npcsay(player, n, &arr!([s("you saved us by"), s("returning the orbs of\""), s("protection, i'm humbled"), s("and wish you well"), s("would you like me to show"), s("you the way to the village?")])).await;
                            let finale_menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Yes please"), s("No thanks elkoy")])).await;
                            if finale_menu == 0 {
                                Functions::say_3(player, n, &arr!([s("yes please")])).await;
                                Functions::npcsay(player, n, &arr!([s("ok then follow me")])).await;
                                player.message(&s("elkoy leads you to the gnome village"));
                                player.teleport_3(644, 697, false);
                            } else if finale_menu == 1 {
                                Functions::say_3(player, n, &arr!([s("no thanks elkoy")])).await;
                                Functions::npcsay(player, n, &arr!([s("ok then take care")])).await;
                            }
                        } else {
                            Functions::npcsay(player, n, &arr!([s("did you hear? khazard's men"), s("have pillaged the village!"), s("they slaughtered many"), s("and took the other orbs"), s("in an attempt to lead us"), s("all out of the maze"), s("when will the misery end?"), s("would you like me to show"), s("you the way to the village?")])).await;
                            let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Yes please"), s("No thanks elkoy")])).await;
                            if menu == 0 {
                                Functions::say_3(player, n, &arr!([s("yes please")])).await;
                                Functions::npcsay(player, n, &arr!([s("ok then follow me")])).await;
                                player.message(&s("elkoy leads you to the gnome village"));
                                player.teleport_3(644, 697, false);
                            } else if menu == 1 {
                                Functions::say_3(player, n, &arr!([s("no thanks elkoy")])).await;
                                Functions::npcsay(player, n, &arr!([s("ok then take care")])).await;
                            }
                        }
                    }
                    -1 => {
                        Functions::say_3(player, n, &arr!([s("hello little man")])).await;
                        Functions::npcsay(player, n, &arr!([s("hi there, hope life"), s("is treating you well"), s("would you like me to show"), s("you the way to the village?")])).await;
                        let elkoy: i32 = Functions::multi_4(player, n, false, &arr!([s("Yes please"), s("No thanks elkoy")])).await;
                        if elkoy == 0 {
                            Functions::say_3(player, n, &arr!([s("yes please")])).await;
                            Functions::npcsay(player, n, &arr!([s("ok then follow me")])).await;
                            player.message(&s("elkoy leads you to the gnome village"));
                            player.teleport_3(644, 697, false);
                        } else if elkoy == 1 {
                            Functions::say_3(player, n, &arr!([s("no thanks elkoy")])).await;
                            Functions::npcsay(player, n, &arr!([s("ok then take care")])).await;
                        }
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::KALRON.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 1 | 2 | 3 | 4 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("gotta find a way out"), s("we built this maze for protection"), s("but i can't get used to it"), s("i'm always getting lost")])).await;
                    }
                    5 => {
                        Functions::say_3(player, n, &arr!([s("hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("oh my, oh my"), s("the village has been"), s("and i'm still lost"), s("oh dear")])).await;
                    }
                    6 => {
                        if player.get_cache().has_key(&s("looted_orbs_protect")) {
                            Functions::say_3(player, n, &arr!([s("hello little man")])).await;
                            Functions::npcsay(player, n, &arr!([s("hello i hope they come out and find me soon,"), s("it's getting cold")])).await;
                        } else {
                            Functions::say_3(player, n, &arr!([s("hello, how are you?")])).await;
                            Functions::npcsay(player, n, &arr!([s("oh my i'll never find my way back"), s("before khazard's men come and hunt me down")])).await;
                        }
                    }
                    -1 => {
                        Functions::say_3(player, n, &arr!([s("hello there, you look lost")])).await;
                        Functions::npcsay(player, n, &arr!([s("are you trying to be funny?")])).await;
                        Functions::say_3(player, n, &arr!([s("no")])).await;
                        Functions::npcsay(player, n, &arr!([s("hmmm")])).await;
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return obj.get_id() == 101 && obj.get_y() == 705 || obj.get_id() == 101 && obj.get_x() == 540 && obj.get_y() == 445;
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 101 && obj.get_y() == 705 {
                player.message(&s("You push your way through the fence"));
                Functions::do_door_3(obj, player, 16);
            } else if obj.get_id() == 101 && obj.get_x() == 540 && obj.get_y() == 445 {
                player.message(&s("You push your way through the fence"));
                Functions::do_door_3(obj, player, 16);
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return DataConversions::in_array(&arr!([392, 388, 393, TreeGnomeVillage::KHAZARD_CHEST_OPEN, TreeGnomeVillage::KHAZARD_CHEST_CLOSED]), obj.get_id());
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 392 {
                let tracker_two: Npc = Functions::ifnearvisnpc(player, NpcId::TRACKER_2.id(), 5);
                if tracker_two.is_null() {
                    return;
                }
                match player.get_quest_stage(self.get_quest_id()) {
                    0 | 1 => {
                        Functions::say_3(player, &tracker_two, &arr!([s("hello")])).await;
                        Functions::npcsay(player, &tracker_two, &arr!([s("i can't talk now"), s("if the guards catch me i'll be dead gnome meat")])).await;
                    }
                    2 => {
                        Functions::say_3(player, &tracker_two, &arr!([s("hi there")])).await;
                        Functions::npcsay(player, &tracker_two, &arr!([s("the battle is far from over"), s("if you have a pure heart you will help us win")])).await;
                    }
                    3 | 4 => {
                        player.message(&s("The gnome looks beaten and weak"));
                        Functions::npcsay(player, &tracker_two, &arr!([s("they caught me spying on the stronghold.."), s("they beat and tortured me"), s("but i didn't crack, i told them nothing"), s("they can't break me")])).await;
                        Functions::say_3(player, &tracker_two, &arr!([s("i'm sorry little man")])).await;
                        Functions::npcsay(player, &tracker_two, &arr!([s("don't be, i have the position of the stronghold"), s("the y coordinate is 5")])).await;
                        Functions::say_3(player, &tracker_two, &arr!([s("well done")])).await;
                        Functions::npcsay(player, &tracker_two, &arr!([s("now leave before they find you and all is lost")])).await;
                        Functions::say_3(player, &tracker_two, &arr!([s("hang in there")])).await;
                        Functions::npcsay(player, &tracker_two, &arr!([s("go")])).await;
                    }
                    5 => {
                        if player.get_carried_items().has_catalog_id_2(ItemId::ORB_OF_PROTECTION.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, &tracker_two, &arr!([s("how are you tracker?")])).await;
                            Functions::npcsay(player, &tracker_two, &arr!([s("now we have the globe 'm much better"), s("soon my comrades will come and free me")])).await;
                            return;
                        }
                        Functions::say_3(player, &tracker_two, &arr!([s("hello again")])).await;
                        Functions::npcsay(player, &tracker_two, &arr!([s("well done you've broken down there defenses"), s("this battle must be ours")])).await;
                    }
                    6 | -1 => {
                        Functions::say_3(player, &tracker_two, &arr!([s("hello")])).await;
                        Functions::npcsay(player, &tracker_two, &arr!([s("when will this battle end?"), s("i feel like i've been locked up my whole life")])).await;
                    }
                    _ => {}
                }
            } else if obj.get_id() == 388 {
                if player.get_quest_stage(self.get_quest_id()) >= 5 || player.get_quest_stage(self.get_quest_id()) == -1 {
                    player.message(&s("The ballista has been damaged, it is out of use"));
                    return;
                } else if player.get_quest_stage(self.get_quest_id()) < 4 {
                    Functions::mes(&arr!([s("The ballista is damaged")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("It cannot be used until the gnomes have finished their repairs")]));
                    Functions::delay_1(3).await;
                } else if player.get_quest_stage(self.get_quest_id()) == 4 {
                    self.fire_ballista_menu(player, obj).await;
                }
            } else if obj.get_id() == 393 {
                if player.get_quest_stage(self.get_quest_id()) >= 5 || player.get_quest_stage(self.get_quest_id()) == -1 {
                    Functions::mes(&arr!([s("The wall is reduced to")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Rubble, you manage to climb over")]));
                    Functions::delay_1(3).await;
                    if player.get_y() >= 633 {
                        player.teleport_3(659, 632, false);
                        if !player.get_cache().has_key(&s("over_gnomefield_wall")) {
                            let commander: Npc = Functions::ifnearvisnpc(player, NpcId::KHAZARD_COMMANDER.id(), 12);
                            if !commander.is_null() {
                                Functions::npcsay(player, &commander, &arr!([s("what?! how did you manage to get in here?")])).await;
                                Functions::say_3(player, &commander, &arr!([s("i've come for the orb")])).await;
                                Functions::npcsay(player, &commander, &arr!([s("i'll never let you take it!")])).await;
                                commander.start_combat(player);
                            }
                            player.get_cache().store(&s("over_gnomefield_wall"), Some(true));
                        }
                    } else {
                        player.teleport_3(659, 633, false);
                    }
                } else {
                    if player.get_y() >= 633 {
                        Functions::mes(&arr!([s("The wall is damaged")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("But not enough to climb through")]));
                        Functions::delay_1(3).await;
                    } else {
                        Functions::mes(&arr!([s("The wall is glitchy")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("you manage to climb over")]));
                        Functions::delay_1(3).await;
                        player.teleport_3(659, 633, false);
                    }
                }
            } else if obj.get_id() == TreeGnomeVillage::KHAZARD_CHEST_OPEN || obj.get_id() == TreeGnomeVillage::KHAZARD_CHEST_CLOSED {
                if command.equals_ignore_case(&s("open")) {
                    Functions::open_generic_object(obj, player, TreeGnomeVillage::KHAZARD_CHEST_OPEN, &arr!([s("You open the chest")]));
                } else if command.equals_ignore_case(&s("close")) {
                    Functions::close_generic_object(obj, player, TreeGnomeVillage::KHAZARD_CHEST_OPEN, &arr!([s("You close the chest")]));
                } else {
                    if !player.get_carried_items().has_catalog_id_2(ItemId::ORB_OF_PROTECTION.id(), &Optional::<Option<bool>>::empty()) {
                        player.message(&s("You search the chest"));
                        player.message(&s("And find the orb of protection"));
                        Functions::give(player, ItemId::ORB_OF_PROTECTION.id(), 1);
                    } else {
                        player.message(&s("You search the chest, but find nothing"));
                    }
                }
            }
        })
    }
    pub fn fire_ballista_menu<'a>(&'a self, player: &'a Player, obj: &'a GameObject) -> Later<'a, ()> {
        Box::pin(async move {
            let mut first_option: bool = false;
            let mut second_option: bool = false;
            let mut third_option: bool = false;
            Functions::mes(&arr!([s("To fire the ballista you Must first set the coordinates")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("Set the height coordinate to")]));
            Functions::delay_1(3).await;
            let menu_ballista_one: i32 = Functions::multi(player, &arr!([s("coord 1"), s("coord 2"), s("coord 3"), s("coord 4"), s("coord 5")])).await;
            if menu_ballista_one >= 0 || menu_ballista_one <= 4 {
                player.message(&s("Set the x coordinate to"));
                if menu_ballista_one == 3 {
                    first_option = true;
                }
                let menu_ballista_two: i32 = Functions::multi(player, &arr!([s("coord 1"), s("coord 2"), s("coord 3"), s("coord 4"), s("coord 5")])).await;
                if menu_ballista_two >= 0 || menu_ballista_two <= 4 {
                    player.message(&s("Set the y coordinate to"));
                    if menu_ballista_two == 2 {
                        second_option = true;
                    }
                    let menu_ballista_three: i32 = Functions::multi(player, &arr!([s("coord 1"), s("coord 2"), s("coord 3"), s("coord 4"), s("coord 5")])).await;
                    if menu_ballista_three == 4 {
                        third_option = true;
                    }
                }
            }
            player.message(&s("You fire the ballista"));
            Functions::mes(&arr!([s("The huge spear flies through the air")]));
            Functions::delay_1(3).await;
            if first_option && second_option && third_option {
                Functions::mes(&arr!([s("And screams down directly into the Khazard stronghold")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("A deafening crash echoes over the battlefield")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("The front entrance is reduced to rubble")]));
                Functions::delay_1(3).await;
                player.update_quest_stage(self.get_quest_id(), 5);
            } else {
                Functions::mes(&arr!([s("Straight over the khazard stronghold")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Into the valleys behond")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("You've missed the target")]));
                Functions::delay_1(3).await;
            }
        })
    }
    pub fn block_kill_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::KHAZARD_WARLORD.id();
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::KHAZARD_WARLORD.id() {
                if player.get_quest_stage(self.get_quest_id()) == 6 {
                    Functions::mes(&arr!([s("As he falls to the ground...")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("A ghostly vapour floats upwards from his battle worn armour")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Out of sight, you hear a shrill scream in the still air of the valley")]));
                    Functions::delay_1(3).await;
                    if !player.get_carried_items().has_catalog_id_2(ItemId::ORBS_OF_PROTECTION.id(), &Optional::<Option<bool>>::empty()) {
                        player.message(&s("You search his satchel and find the orbs of protection"));
                        Functions::give(player, ItemId::ORBS_OF_PROTECTION.id(), 1);
                        if !player.get_cache().has_key(&s("looted_orbs_protect")) {
                            player.get_cache().store(&s("looted_orbs_protect"), Some(true));
                        }
                    }
                }
            }
        })
    }
}
