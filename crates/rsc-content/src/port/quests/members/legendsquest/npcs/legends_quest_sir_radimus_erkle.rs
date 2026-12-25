// Translated from com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.LegendsQuestSirRadimusErkle by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LegendsQuestSirRadimusErkle(LegendsQuestSirRadimusErkleFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.LegendsQuestSirRadimusErkle" [QuestInterface, TalkNpcTrigger, UseNpcTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| LegendsQuestSirRadimusErkle::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| LegendsQuestSirRadimusErkle::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| LegendsQuestSirRadimusErkle::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| LegendsQuestSirRadimusErkle::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| LegendsQuestSirRadimusErkle::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LegendsQuestSirRadimusErkle::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| LegendsQuestSirRadimusErkle::of(this).on_talk_npc(player, n);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, n, item| LegendsQuestSirRadimusErkle::of(this).block_use_npc(player, n, item);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, n, item| LegendsQuestSirRadimusErkle::of(this).on_use_npc(player, n, item);
    }
}

impl LegendsQuestSirRadimusErkle {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::LEGENDS_QUEST;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Legend's Quest (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::LEGENDS_QUEST().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("@gre@Well done - you have completed the Legends Guild Quest!"));
            let reward: QuestReward = Quest::LEGENDS_QUEST().get().reward();
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            Functions::delay_1(3).await;
            let caches: Array<Str> = arr!([s("gujuo_potion"), s("JUNGLE_EAST"), s("JUNGLE_MIDDLE"), s("JUNGLE_WEST"), s("already_cast_holy_spell"), s("ran_from_2nd_nezi"), s("legends_choose_reward"), s("legends_reward_claimed"), s("ancient_wall_runes"), s("gave_glowing_dagger"), s("met_spirit"), s("cavernous_opening"), s("viyeldi_companions"), s("killed_viyeldi"), s("legends_wooden_beam"), s("rewarded_totem"), s("holy_water_neiz"), s("crafted_totem_pole")]);
            for s_ in caches.each() {
                if player.get_cache().has_key(&s_) {
                    player.get_cache().remove(&s_);
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::SIR_RADIMUS_ERKLE_HOUSE.id() || n.get_id() == NpcId::SIR_RADIMUS_ERKLE_GUILD.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::SIR_RADIMUS_ERKLE_HOUSE.id() {
                self.radimus_in_house_dialogue(player, n, -1).await;
            } else if n.get_id() == NpcId::SIR_RADIMUS_ERKLE_GUILD.id() {
                self.radimus_in_guild_dialogue(player, n, -1).await;
            }
        })
    }
    pub fn radimus_in_guild_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::SIR_RADIMUS_ERKLE_GUILD.id() {
                if c_id == -1 {
                    match player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) {
                        11 => {
                            if !player.get_cache().has_key(&s("legends_choose_reward")) {
                                Functions::npcsay(player, n, &arr!([s("Welcome to the Legends Guild Main Hall."), s("We have placed your Totem Pole as pride of place."), s("All members of the Legends Guild will see it as they walk in."), s("They will know that you were the person to bring it back."), s("Congratulations, you're now a fully fledged member."), s("I would like to to offer you some training."), s("Which will increase your experience and abilities "), s("In four areas."), s("Would you like to train now?")])).await;
                                player.get_cache().store(&s("legends_choose_reward"), Some(true));
                            } else {
                                Functions::npcsay(player, n, &arr!([s("Hello again..."), s("Would you like to continue with your training?")])).await;
                            }
                            let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Yes, I'll train now."), s("No, I've got something else to do at the moment.")])).await;
                            if menu == 0 {
                                Functions::npcsay(player, n, &arr!([cat!("You can choose ", self.get_reward_claim_count(player), " area", if self.get_reward_claim_count(player) > 1 { s("s") } else { s("") }, " to increase your abilities in.")])).await;
                                self.radimus_in_guild_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInGuild::SKILL_MENU_ONE).await;
                            } else if menu == 1 {
                                Functions::say_3(player, n, &arr!([s("No, I've got something else to do at the moment.")])).await;
                                Functions::npcsay(player, n, &arr!([player.get_text(&s("LegendsQuestSirRadimusErkleVeryWellYoungOne")), s("Return when you are able, but don't leave it too long."), s("You'll benefit alot from this training."), s("Now, do excuse me while, I have other things to attend to."), s("Do feel free to explore the rest of the building.")])).await;
                            }
                        }
                        -1 => {
                            if self.do_combat_odyssey(player, n) {
                                return;
                            }
                            Functions::npcsay(player, n, &arr!([s("Hello there! How are you enjoying the Legends Guild?")])).await;
                            Functions::mes_2(n, &arr!([s("Radimus looks busy...")]));
                            Functions::delay_1(2).await;
                            Functions::npcsay(player, n, &arr!([s("Excuse me a moment won't you."), s("Do feel free to explore the rest of the building.")])).await;
                        }
                        _ => {}
                    }
                }
                match c_id {
                    LegendsQuestSirRadimusErkleRadimusInGuild::SKILL_MENU_ONE => {
                        let menu_one: i32 = Functions::multi(player, &arr!([s("* Attack *"), s("* Defense * "), s("* Strength * "), s("--- Go to Skill Menu 2 ----")])).await;
                        if menu_one == 0 {
                            self.skill_reward(player, n, &Skill::ATTACK().get()).await;
                        } else if menu_one == 1 {
                            self.skill_reward(player, n, &Skill::DEFENSE().get()).await;
                        } else if menu_one == 2 {
                            self.skill_reward(player, n, &Skill::STRENGTH().get()).await;
                        } else if menu_one == 3 {
                            self.radimus_in_guild_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInGuild::SKILL_MENU_TWO).await;
                        }
                    }
                    LegendsQuestSirRadimusErkleRadimusInGuild::SKILL_MENU_TWO => {
                        let menu_two: i32 = Functions::multi(player, &arr!([s("* Hits * "), s("* Prayer * "), s("* Magic *"), s("--- Go to Skill Menu 3  ----")])).await;
                        if menu_two == 0 {
                            self.skill_reward(player, n, &Skill::HITS().get()).await;
                        } else if menu_two == 1 {
                            self.skill_reward(player, n, &Skill::PRAYER().get()).await;
                        } else if menu_two == 2 {
                            self.skill_reward(player, n, &Skill::MAGIC().get()).await;
                        } else if menu_two == 3 {
                            self.radimus_in_guild_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInGuild::SKILL_MENU_THREE).await;
                        }
                    }
                    LegendsQuestSirRadimusErkleRadimusInGuild::SKILL_MENU_THREE => {
                        let menu_three: i32 = Functions::multi(player, &arr!([s("* Woodcutting * "), s("* Crafting * "), s("* Smithing * "), s("--- Go to Skill Menu 4 ----")])).await;
                        if menu_three == 0 {
                            self.skill_reward(player, n, &Skill::WOODCUTTING().get()).await;
                        } else if menu_three == 1 {
                            self.skill_reward(player, n, &Skill::CRAFTING().get()).await;
                        } else if menu_three == 2 {
                            self.skill_reward(player, n, &Skill::SMITHING().get()).await;
                        } else if menu_three == 3 {
                            self.radimus_in_guild_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInGuild::SKILL_MENU_FOUR).await;
                        }
                    }
                    LegendsQuestSirRadimusErkleRadimusInGuild::SKILL_MENU_FOUR => {
                        let menu_four: i32 = Functions::multi(player, &arr!([s("* Herblaw *"), s("* Agility *"), s("* Thieving *"), s("--- Go to Skill Menu 1 ----")])).await;
                        if menu_four == 0 {
                            self.skill_reward(player, n, &Skill::HERBLAW().get()).await;
                        } else if menu_four == 1 {
                            self.skill_reward(player, n, &Skill::AGILITY().get()).await;
                        } else if menu_four == 2 {
                            self.skill_reward(player, n, &Skill::THIEVING().get()).await;
                        } else if menu_four == 3 {
                            self.radimus_in_guild_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInGuild::SKILL_MENU_ONE).await;
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn get_reward_claim_count(&self, player: &Player) -> i32 {
        let mut reward_count: i32 = 4;
        if player.get_cache().has_key(&s("legends_reward_claimed")) {
            reward_count = player.get_cache().get_int(&s("legends_reward_claimed"));
        }
        return reward_count;
    }
    pub fn update_reward_claim_count(&self, player: &Player) {
        if !player.get_cache().has_key(&s("legends_reward_claimed")) {
            player.get_cache().set(&s("legends_reward_claimed"), 3);
        } else {
            let left_to_claim: i32 = player.get_cache().get_int(&s("legends_reward_claimed"));
            player.get_cache().set(&s("legends_reward_claimed"), left_to_claim - 1);
        }
    }
    pub fn skill_reward<'a>(&'a self, player: &'a Player, n: &'a Npc, skill: &'a Skill) -> Later<'a, ()> {
        Box::pin(async move {
            let orig_xp_reward: XPReward = Quest::LEGENDS_QUEST().get().reward().get_xp_rewards().at(0);
            let xp_reward: XPReward = orig_xp_reward.copy_to(skill);
            Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            self.update_reward_claim_count(player);
            player.message(&cat!("You receive some training and increase experience to your ", StringUtil::convert_to_title_case(&skill.name()), "."));
            if self.get_reward_claim_count(player) == 0 {
                Functions::npcsay(player, n, &arr!([s("Right, that's all the training I can offer.! "), s("Hope you're happy with your new skills."), s("Excuse me now won't you ?"), s("Do feel free to explore the rest of the building.")])).await;
                player.send_quest_complete(ServerConstantsQuests::LEGENDS_QUEST).await;
            } else {
                Functions::npcsay(player, n, &arr!([cat!("You can choose ", self.get_reward_claim_count(player), " area", if self.get_reward_claim_count(player) > 1 { s("s") } else { s("") }, " to increase your abilities in.")])).await;
                self.radimus_in_guild_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInGuild::SKILL_MENU_ONE).await;
            }
        })
    }
    pub fn radimus_in_house_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::SIR_RADIMUS_ERKLE_HOUSE.id() {
                if c_id == -1 {
                    match player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) {
                        0 => {
                            Functions::npcsay(player, n, &arr!([player.get_text(&s("LegendsQuestSirRadimusErkleGoodDayToYou")), s("No doubt you are keen to become a member of the Legends Guild ?")])).await;
                            let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Yes actually, what's involved?"), s("Maybe some other time."), s("Who are you?")])).await;
                            if menu == 0 {
                                Functions::say_3(player, n, &arr!([s("Yes actually, what's involved ?")])).await;
                                self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::WHATS_INVOLVED).await;
                            } else if menu == 1 {
                                Functions::say_3(player, n, &arr!([s("Maybe some other time.")])).await;
                                self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::MAYBE_SOME_OTHER_TIME).await;
                            } else if menu == 2 {
                                Functions::say_3(player, n, &arr!([s("Who are you?")])).await;
                                self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::WHO_ARE_YOU).await;
                            }
                        }
                        1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 => {
                            Functions::npcsay(player, n, &arr!([s("Hello there, how is the quest going?")])).await;
                            if player.get_carried_items().has_catalog_id_2(ItemId::RADIMUS_SCROLLS.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::RADIMUS_SCROLLS_COMPLETE.id(), &Optional::of(&Some(false))) {
                                self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::SAME_MENU_HAS_SCROLLS).await;
                            } else {
                                self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::SAME_MENU_NO_SCROLLS).await;
                            }
                        }
                        11 => {
                            Functions::npcsay(player, n, &arr!([s("Hello again, go through to the main Legends Guild Hall,"), s("I'll meet you in there. "), s("And we can discuss your reward !")])).await;
                        }
                        -1 => {
                            if self.do_combat_odyssey(player, n) {
                                return;
                            }
                            Functions::npcsay(player, n, &arr!([s("Hello there! How are you enjoying the Legends Guild?")])).await;
                            Functions::mes_2(n, &arr!([s("Radimus looks busy...")]));
                            Functions::delay_1(2).await;
                            Functions::npcsay(player, n, &arr!([s("Excuse me a moment won't you."), s("Do feel free to explore the rest of the building.")])).await;
                        }
                        _ => {}
                    }
                }
                match c_id {
                    LegendsQuestSirRadimusErkleRadimusInHouse::WHATS_INVOLVED => {
                        Functions::npcsay(player, n, &arr!([s("Well, you need to complete a quest for us."), s("You need to map an area called the Kharazi Jungle"), s("It is the unexplored southern part of Karamja Island."), s("You also need to befriend a native from the Kharazi tribe"), s("in order to get a gift or token of friendship."), s("We want to display it in the Legends Guild Main hall."), s("Are you interested in this quest?")])).await;
                        let quest_menu: i32 = Functions::multi_3(player, n, &arr!([s("Yes, it sounds great!"), s("Not just at the moment.")])).await;
                        if quest_menu == 0 {
                            Functions::npcsay(player, n, &arr!([s("Excellent!"), s("Ok, you'll need this starting map of the Kharazi Jungle.")])).await;
                            player.message(&s("Grand Vizier Erkle gives you some notes and a map."));
                            Functions::give(player, ItemId::RADIMUS_SCROLLS.id(), 1);
                            Functions::npcsay(player, n, &arr!([s("Complete this map when you get to the Kharazi Jungle."), s("It's towards the southern most part of Karamja."), s("You'll need additional papyrus and charcoal to complete the map."), s("There are three different sectors of the Kharazi jungle to map.")])).await;
                            Functions::mes(&arr!([s("Radimus shuffles around the back of his desk.")]));
                            Functions::delay_1(2).await;
                            Functions::npcsay(player, n, &arr!([s("It is likely to be very tough going."), s("You'll need an axe and a machette to cut through "), s("the dense Kharazi jungle,collect a machette from the "), s("cupboard before you leave. Bring back some sort of token "), s("which we can display in the Guild."), s("And very good luck to you !")])).await;
                            player.update_quest_stage(ServerConstantsQuests::LEGENDS_QUEST, 1);
                        } else if quest_menu == 1 {
                            Functions::npcsay(player, n, &arr!([s("Very well, if you change your mind, please come back and see me.")])).await;
                        }
                    }
                    LegendsQuestSirRadimusErkleRadimusInHouse::MAYBE_SOME_OTHER_TIME => {
                        Functions::npcsay(player, n, &arr!([s("Ok, as you wish...")])).await;
                    }
                    LegendsQuestSirRadimusErkleRadimusInHouse::WHO_ARE_YOU => {
                        Functions::npcsay(player, n, &arr!([s("My name is Radimus Erkle, I am the Grand Vizier of the Legends Guild."), s("Are you interested in becoming a member?")])).await;
                        let opt: i32 = Functions::multi_4(player, n, false, &arr!([s("Yes actually, what's involved?"), s("Maybe some other time.")])).await;
                        if opt == 0 {
                            Functions::say_3(player, n, &arr!([s("Yes actually, what's involved ?")])).await;
                            self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::WHATS_INVOLVED).await;
                        } else if opt == 1 {
                            Functions::say_3(player, n, &arr!([s("Maybe some other time.")])).await;
                            self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::MAYBE_SOME_OTHER_TIME).await;
                        }
                    }
                    LegendsQuestSirRadimusErkleRadimusInHouse::SAME_MENU_HAS_SCROLLS => {
                        let option: i32 = Functions::multi_3(player, n, &arr!([s("It's Ok, but I have forgotten what to do."), s("I need another machete."), s("I've run out of Charcoal."), s("I've run out of Papyrus."), s("I've completed the quest.")])).await;
                        if option == 0 {
                            self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::FORGOTTEN_WHAT_TO_DO).await;
                        } else if option == 1 {
                            self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::ANOTHER_MACHETE).await;
                        } else if option == 2 {
                            self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::CHARCOAL).await;
                        } else if option == 3 {
                            self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::PAPYRUS).await;
                        } else if option == 4 {
                            self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::IVE_COMPLETED_QUEST).await;
                        }
                    }
                    LegendsQuestSirRadimusErkleRadimusInHouse::SAME_MENU_NO_SCROLLS => {
                        let my_menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Terrible, I lost my map of the Kharazi Jungle."), s("It's Ok, but I have forgotten what to do."), s("Great, but I need another machete."), s("I've run out of Charcoal."), s("I've run out of Papyrus.")])).await;
                        if my_menu == 0 {
                            Functions::say_3(player, n, &arr!([s("Terrible, I lost my map of the Kharazi Jungle.")])).await;
                            self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::LOST_KHARAZI_JUNGLE_MAP).await;
                        } else if my_menu == 1 {
                            Functions::say_3(player, n, &arr!([s("It's Ok, but I have forgotten what to do.")])).await;
                            self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::FORGOTTEN_WHAT_TO_DO).await;
                        } else if my_menu == 2 {
                            Functions::say_3(player, n, &arr!([s("I need another machete.")])).await;
                            self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::ANOTHER_MACHETE).await;
                        } else if my_menu == 3 {
                            Functions::say_3(player, n, &arr!([s("I've run out of Charcoal.")])).await;
                            self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::CHARCOAL).await;
                        } else if my_menu == 4 {
                            Functions::say_3(player, n, &arr!([s("I've run out of Papyrus.")])).await;
                            self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::PAPYRUS).await;
                        }
                    }
                    LegendsQuestSirRadimusErkleRadimusInHouse::FORGOTTEN_WHAT_TO_DO => {
                        Functions::npcsay(player, n, &arr!([s("Tut! How forgetful!"), s("You need to find a way into the Kharazi jungle, "), s("Then you need to explore and map that entire area."), s("While you're there, you need to make contact with any jungle natives."), s("Bring back a tribal gift from the natives"), s("so that we can display it in the Legends Guild."), s("I hope that answers your question!")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::RADIMUS_SCROLLS.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::RADIMUS_SCROLLS_COMPLETE.id(), &Optional::of(&Some(false))) {
                            self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::SAME_MENU_HAS_SCROLLS).await;
                        } else {
                            self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::SAME_MENU_NO_SCROLLS).await;
                        }
                    }
                    LegendsQuestSirRadimusErkleRadimusInHouse::ANOTHER_MACHETE => {
                        Functions::npcsay(player, n, &arr!([s("Well, just get another one from the cupboard.")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::RADIMUS_SCROLLS.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::RADIMUS_SCROLLS_COMPLETE.id(), &Optional::of(&Some(false))) {
                            self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::SAME_MENU_HAS_SCROLLS).await;
                        } else {
                            self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::SAME_MENU_NO_SCROLLS).await;
                        }
                    }
                    LegendsQuestSirRadimusErkleRadimusInHouse::CHARCOAL => {
                        Functions::npcsay(player, n, &arr!([s("Well, get some more!"), s("Be proactive and get some more from somewhere.")])).await;
                        Functions::mes(&arr!([s("Sir Radimus mutters under his breath.")]));
                        Functions::delay_1(2).await;
                        Functions::npcsay(player, n, &arr!([s("It's hardly legendary if you fail a quest"), s("because you can't find some charcoal!")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::RADIMUS_SCROLLS.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::RADIMUS_SCROLLS_COMPLETE.id(), &Optional::of(&Some(false))) {
                            self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::SAME_MENU_HAS_SCROLLS).await;
                        } else {
                            self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::SAME_MENU_NO_SCROLLS).await;
                        }
                    }
                    LegendsQuestSirRadimusErkleRadimusInHouse::PAPYRUS => {
                        Functions::npcsay(player, n, &arr!([s("Well, get some more!"), s("Be proactive and try to find some!")])).await;
                        Functions::mes(&arr!([s("Sir Radimus mutters under his breath.")]));
                        Functions::delay_1(2).await;
                        Functions::npcsay(player, n, &arr!([s("It's hardly legendary if you fail a quest"), s("because you can't find some papyrus!")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::RADIMUS_SCROLLS.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::RADIMUS_SCROLLS_COMPLETE.id(), &Optional::of(&Some(false))) {
                            self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::SAME_MENU_HAS_SCROLLS).await;
                        } else {
                            self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::SAME_MENU_NO_SCROLLS).await;
                        }
                    }
                    LegendsQuestSirRadimusErkleRadimusInHouse::IVE_COMPLETED_QUEST => {
                        Functions::npcsay(player, n, &arr!([s("Well, if you have, show me the gift the Kharazi people gave you !"), s("Becoming a legend is more than just fighting you know."), s("It also requires some carefull diplomacy and problem solving."), s("Also complete the map of Kharazi jungle"), s("and we will admit you to the Guild.")])).await;
                        self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::SAME_MENU_HAS_SCROLLS).await;
                    }
                    LegendsQuestSirRadimusErkleRadimusInHouse::LOST_KHARAZI_JUNGLE_MAP => {
                        Functions::npcsay(player, n, &arr!([s("That is awful, well, luckily I have a copy here."), s("But I need to charge you a copy fee of 30 gold pieces.")])).await;
                        if Functions::ifheld_3(player, ItemId::COINS.id(), 30) {
                            Functions::npcsay(player, n, &arr!([s("Do you agree to pay?")])).await;
                            let pay: i32 = Functions::multi_3(player, n, &arr!([s("Yes, I'll pay for it."), s("No, I won't pay for it.")])).await;
                            if pay == 0 {
                                player.message(&s("You hand over 30 gold coins."));
                                player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 30));
                                Functions::give(player, ItemId::RADIMUS_SCROLLS.id(), 1);
                                Functions::npcsay(player, n, &arr!([s("Ok, please don't lose this one..")])).await;
                            } else if pay == 1 {
                                Functions::npcsay(player, n, &arr!([s("Well, that's your decision, of course... "), s("but you won't be able to complete the quest without it."), s("Excuse, me now won't you, I have other business to attend to.")])).await;
                                self.radimus_in_house_dialogue(player, n, LegendsQuestSirRadimusErkleRadimusInHouse::SAME_MENU_NO_SCROLLS).await;
                            }
                        } else {
                            Functions::npcsay(player, n, &arr!([s("It looks as if you don't have the funds for it at the moment."), s("How irritating...")])).await;
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn do_combat_odyssey(&self, player: &Player, npc: &Npc) -> bool {
        return false;
    }
    pub fn block_use_npc(&self, player: &Player, n: &Npc, item: &Item) -> bool {
        return n.get_id() == NpcId::SIR_RADIMUS_ERKLE_HOUSE.id() && (item.get_catalog_id() == ItemId::RADIMUS_SCROLLS_COMPLETE.id() || item.get_catalog_id() == ItemId::GILDED_TOTEM_POLE.id() || item.get_catalog_id() == ItemId::TOTEM_POLE.id());
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, n: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::SIR_RADIMUS_ERKLE_HOUSE.id() && item.get_catalog_id() == ItemId::GILDED_TOTEM_POLE.id() {
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 11 {
                    Functions::npcsay(player, n, &arr!([s("Go through to the main Legends Guild and I will join you.")])).await;
                    return;
                }
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 10 {
                    Functions::npcsay(player, n, &arr!([player.get_text(&s("LegendsQuestSirRadimusErkleThisIsTrulyAmazing"))])).await;
                    if !player.get_carried_items().has_catalog_id_2(ItemId::RADIMUS_SCROLLS_COMPLETE.id(), &Optional::of(&Some(false))) {
                        Functions::npcsay(player, n, &arr!([s("However, I need you to complete the map of the ,"), s("Kharazi Jungle before your quest is complete.")])).await;
                    } else {
                        Functions::mes_2(n, &arr!([s("Radimus Erkle orders some guards to take the totem pole,")]));
                        Functions::delay_1(2).await;
                        Functions::mes_2(n, &arr!([s("into the main Legends Hall.")]));
                        Functions::delay_1(2).await;
                        player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                        Functions::npcsay(player, n, &arr!([s("That will take pride of place in the Legends Guild "), s("As a reminder of your quest to gain entry."), s("And so that many other great adventurers can admire your bravery."), s("Well, it seems that you have completed the tasks I set you."), s("That map of the Kharazi jungle will be very helpful in future."), s("Congratulations, welcome to the Legends Guild."), s("Go through to the main Legends Guild building "), s("and I will join you shortly.")])).await;
                        player.update_quest_stage(ServerConstantsQuests::LEGENDS_QUEST, 11);
                    }
                } else {
                    player.message(&s("You have not completed this quest - submitting bug abuse."));
                }
            } else if n.get_id() == NpcId::SIR_RADIMUS_ERKLE_HOUSE.id() && item.get_catalog_id() == ItemId::TOTEM_POLE.id() {
                Functions::npcsay(player, n, &arr!([s("Hmmm, well, it is very impressive."), s("Especially since it looks very heavy..."), s("However, it lacks a certain authenticity,"), s("my guess is that you made it."), s("But I'm not sure why."), s("We would like to have a really nice display object"), s("to put on display in the Legends Guild main hall."), s("Do you think you could get something more authentic ?")])).await;
            } else if n.get_id() == NpcId::SIR_RADIMUS_ERKLE_HOUSE.id() && item.get_catalog_id() == ItemId::RADIMUS_SCROLLS_COMPLETE.id() {
                Functions::npcsay(player, n, &arr!([player.get_text(&s("LegendsQuestSirRadimusErkleWellDoneVeryWellDone")), s("However, you'll probably need it while you search"), s("for natives of the Kharazi tribe in the Kharazi jungle."), s("Remember, we want a very special token of friendship from them."), s("To place in the Legends Guild."), s("I'll take the map off your hands once we get the "), s("proof that you have met the natives.")])).await;
            }
        })
    }
}

class! {
    pub LegendsQuestSirRadimusErkleRadimusInGuild(LegendsQuestSirRadimusErkleRadimusInGuildFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.LegendsQuestSirRadimusErkle$RadimusInGuild" [] {
        outer: LegendsQuestSirRadimusErkle,
    }
    methods {
    }
}

impl LegendsQuestSirRadimusErkleRadimusInGuild {
    pub const SKILL_MENU_ONE: i32 = 0;
    pub const SKILL_MENU_TWO: i32 = 1;
    pub const SKILL_MENU_THREE: i32 = 2;
    pub const SKILL_MENU_FOUR: i32 = 3;
    pub fn new(outer: &LegendsQuestSirRadimusErkle) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}

class! {
    pub LegendsQuestSirRadimusErkleRadimusInHouse(LegendsQuestSirRadimusErkleRadimusInHouseFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.LegendsQuestSirRadimusErkle$RadimusInHouse" [] {
        outer: LegendsQuestSirRadimusErkle,
    }
    methods {
    }
}

impl LegendsQuestSirRadimusErkleRadimusInHouse {
    pub const WHATS_INVOLVED: i32 = 0;
    pub const MAYBE_SOME_OTHER_TIME: i32 = 1;
    pub const WHO_ARE_YOU: i32 = 2;
    pub const SAME_MENU_HAS_SCROLLS: i32 = 3;
    pub const FORGOTTEN_WHAT_TO_DO: i32 = 4;
    pub const ANOTHER_MACHETE: i32 = 5;
    pub const CHARCOAL: i32 = 6;
    pub const PAPYRUS: i32 = 7;
    pub const IVE_COMPLETED_QUEST: i32 = 8;
    pub const SAME_MENU_NO_SCROLLS: i32 = 9;
    pub const LOST_KHARAZI_JUNGLE_MAP: i32 = 10;
    pub fn new(outer: &LegendsQuestSirRadimusErkle) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
