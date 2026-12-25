// Translated from com.openrsc.server.plugins.authentic.quests.free.GoblinDiplomacy by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GoblinDiplomacy(GoblinDiplomacyFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.GoblinDiplomacy" [QuestInterface, TalkNpcTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| GoblinDiplomacy::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| GoblinDiplomacy::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| GoblinDiplomacy::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| GoblinDiplomacy::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| GoblinDiplomacy::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| GoblinDiplomacy::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| GoblinDiplomacy::of(this).block_talk_npc(player, n);
    }
}

impl GoblinDiplomacy {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::GOBLIN_DIPLOMACY;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Goblin diplomacy");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::GOBLIN_DIPLOMACY().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("Well done you have completed the goblin diplomacy quest"));
            let reward: QuestReward = Quest::GOBLIN_DIPLOMACY().get().reward();
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            player.message(&s("general wartface gives you a gold bar as thanks"));
            player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::GOLD_BAR.id(), 1));
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let other_goblin: Npc = if n.get_id() == NpcId::GENERAL_WARTFACE.id() { player.get_world().get_npc_5(NpcId::GENERAL_BENTNOZE.id(), 314, 330, 441, 457) } else { player.get_world().get_npc_5(NpcId::GENERAL_WARTFACE.id(), 321, 445, 326, 449) };
            if n.get_id() == NpcId::GENERAL_WARTFACE.id() || n.get_id() == NpcId::GENERAL_BENTNOZE.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 0 {
                    if n.get_id() == NpcId::GENERAL_WARTFACE.id() {
                        Functions::npcsay(player, n, &arr!([s("green armour best")])).await;
                        Functions::npcsay(player, &other_goblin, &arr!([s("No no Red every time")])).await;
                        Functions::npcsay(player, n, &arr!([s("go away human, we busy")])).await;
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Red armour best")])).await;
                        Functions::npcsay(player, &other_goblin, &arr!([s("No no green every time")])).await;
                        Functions::npcsay(player, n, &arr!([s("go away human, we busy")])).await;
                    }
                } else if player.get_quest_stage_questinterface(&self.up()) == 1 {
                    if n.get_id() == NpcId::GENERAL_WARTFACE.id() {
                        Functions::npcsay(player, n, &arr!([s("green armour best")])).await;
                        Functions::npcsay(player, &other_goblin, &arr!([s("No no Red every time")])).await;
                        Functions::npcsay(player, n, &arr!([s("go away human, we busy")])).await;
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Red armour best")])).await;
                        Functions::npcsay(player, &other_goblin, &arr!([s("No no green every time")])).await;
                        Functions::npcsay(player, n, &arr!([s("go away human, we busy")])).await;
                    }
                    let option: i32 = Functions::multi_4(player, n, false, &arr!([s("Why are you arguing about the colour of your armour?"), s("Wouldn't you prefer peace?"), s("Do you want me to pick an armour colour for you?")])).await;
                    match option {
                        0 => {
                            Functions::say_3(player, n, &arr!([s("Why are you arguing about the colour of your armour?")])).await;
                            Functions::npcsay(player, n, &arr!([s("We decide to celebrate goblin new century"), s("By changing the colour of our armour"), s("Light blue get boring after a bit"), s("And we want change"), s("Problem is they want different change to us")])).await;
                        }
                        1 => {
                            Functions::say_3(player, n, &arr!([s("Wouldn't you prefer peace")])).await;
                            Functions::npcsay(player, n, &arr!([s("Yeah peace is good as long as it is peace wearing Green armour")])).await;
                            Functions::npcsay(player, &other_goblin, &arr!([s("But green to much like skin!"), s("Nearly make you look naked!")])).await;
                        }
                        2 => {
                            Functions::say_3(player, n, &arr!([s("Do you want me to pick an armour colour for you?"), s("different to either green or red")])).await;
                            Functions::npcsay(player, n, &arr!([s("Hmm me dunno what that'd look like"), s("You'd have to bring me some, so us could decide")])).await;
                            Functions::npcsay(player, &other_goblin, &arr!([s("Yep bring us orange armour")])).await;
                            Functions::npcsay(player, n, &arr!([s("Yep orange might be good")])).await;
                            player.update_quest_stage(self.get_quest_id(), 2);
                        }
                        _ => {}
                    }
                } else if player.get_quest_stage_questinterface(&self.up()) == 2 {
                    Functions::npcsay(player, n, &arr!([s("Oh it you")])).await;
                    if player.get_carried_items().has_catalog_id(ItemId::ORANGE_GOBLIN_ARMOUR.id()) {
                        Functions::say_3(player, n, &arr!([s("I have some orange armour")])).await;
                        Functions::mes(&arr!([s("You give some goblin armour to the goblins")]));
                        Functions::delay_1(3).await;
                        player.get_carried_items().remove(&Item::new(ItemId::ORANGE_GOBLIN_ARMOUR.id()));
                        Functions::npcsay(player, n, &arr!([s("No I don't like that much")])).await;
                        Functions::npcsay(player, &other_goblin, &arr!([s("It clashes with my skin colour")])).await;
                        Functions::npcsay(player, n, &arr!([s("Try bringing us dark blue armour")])).await;
                        player.update_quest_stage(self.get_quest_id(), 3);
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Have you got some orange goblin armour yet?")])).await;
                        Functions::say_3(player, n, &arr!([s("Err no")])).await;
                        Functions::npcsay(player, n, &arr!([s("Come back when you have some")])).await;
                    }
                } else if player.get_quest_stage_questinterface(&self.up()) == 3 {
                    Functions::npcsay(player, n, &arr!([s("Oh it you")])).await;
                    if player.get_carried_items().has_catalog_id(ItemId::BLUE_GOBLIN_ARMOUR.id()) {
                        Functions::say_3(player, n, &arr!([s("I have some dark blue armour")])).await;
                        Functions::mes(&arr!([s("You give some goblin armour to the goblins")]));
                        Functions::delay_1(3).await;
                        player.get_carried_items().remove(&Item::new(ItemId::BLUE_GOBLIN_ARMOUR.id()));
                        Functions::npcsay(player, n, &arr!([s("Doesn't seem quite right")])).await;
                        Functions::npcsay(player, &other_goblin, &arr!([s("maybe if it was a bit lighter")])).await;
                        Functions::npcsay(player, n, &arr!([s("Yeah try light blue")])).await;
                        Functions::say_3(player, n, &arr!([s("I thought that was the amour you were changing from"), s("But never mind, anything is worth a try")])).await;
                        player.update_quest_stage(self.get_quest_id(), 4);
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Have you got some Dark Blue goblin armour yet?")])).await;
                        Functions::say_3(player, n, &arr!([s("Err no")])).await;
                        Functions::npcsay(player, n, &arr!([s("Come back when you have some")])).await;
                    }
                } else if player.get_quest_stage_questinterface(&self.up()) == 4 {
                    if player.get_carried_items().has_catalog_id(ItemId::GOBLIN_ARMOUR.id()) {
                        Functions::say_3(player, n, &arr!([s("Ok I've got light blue armour")])).await;
                        Functions::mes(&arr!([s("You give some goblin armour to the goblins")]));
                        Functions::delay_1(3).await;
                        player.get_carried_items().remove(&Item::new(ItemId::GOBLIN_ARMOUR.id()));
                        Functions::npcsay(player, n, &arr!([s("That is rather nice")])).await;
                        Functions::npcsay(player, &other_goblin, &arr!([s("Yes I could see myself wearing somethin' like that")])).await;
                        Functions::npcsay(player, n, &arr!([s("It' a deal then"), s("Light blue it is"), s("Thank you for sorting our argument")])).await;
                        player.send_quest_complete(ServerConstantsQuests::GOBLIN_DIPLOMACY).await;
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Have you got some Light Blue goblin armour yet?")])).await;
                        Functions::say_3(player, n, &arr!([s("Err no")])).await;
                        Functions::npcsay(player, n, &arr!([s("Come back when you have some")])).await;
                    }
                } else if player.get_quest_stage_questinterface(&self.up()) == -1 {
                    Functions::npcsay(player, n, &arr!([s("Now you've solved our argument we gotta think of something else to do")])).await;
                    Functions::npcsay(player, &other_goblin, &arr!([s("Yep, we bored now")])).await;
                }
            } else if n.get_id() == NpcId::GOBLIN_RED_ARMOUR_LVL13.id() {
                Functions::npcsay(player, n, &arr!([s("Red Armour best")])).await;
                let gobopt: i32 = Functions::multi_3(player, n, &arr!([s("Err Ok"), s("Why is red best?")])).await;
                if gobopt == 1 {
                    Functions::npcsay(player, n, &arr!([s("Cos General Bentnoze says so"), s("And he bigger than me")])).await;
                }
            } else if n.get_id() == NpcId::GOBLIN_GREEN_ARMOUR_LVL13.id() {
                Functions::npcsay(player, n, &arr!([s("green Armour best")])).await;
                let gobopt: i32 = Functions::multi_3(player, n, &arr!([s("Err Ok"), s("Why is green best?")])).await;
                if gobopt == 1 {
                    Functions::npcsay(player, n, &arr!([s("I forgot now"), s("but General Wartface says it is"), s("So it must be")])).await;
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::GENERAL_WARTFACE.id() || n.get_id() == NpcId::GENERAL_BENTNOZE.id() || n.get_id() == NpcId::GOBLIN_RED_ARMOUR_LVL13.id() || n.get_id() == NpcId::GOBLIN_GREEN_ARMOUR_LVL13.id();
    }
}
