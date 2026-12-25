// Translated from com.openrsc.server.plugins.shared.QuestRewardRegistrar by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub QuestRewardRegistrar(QuestRewardRegistrarFields): AbstractRegistrar, "com.openrsc.server.plugins.shared.QuestRewardRegistrar" [] {
        map_quests: Map<Str, Entry<Option<i32>, QuestReward>>,
    }
    methods {
        ABSTRACT_REGISTRAR_INIT_: fn(&Obj, &Server) = |this, server| QuestRewardRegistrar::of(this).init_(server);
    }
}

impl QuestRewardRegistrar {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractRegistrar::init(self);
        self.f().map_quests.set(Map::<Str, Entry<Option<i32>, QuestReward>>::new());
    }
    pub fn init_(&self, server: &Server) {
        let divided_good_evil: bool = false;
        let award_influence: bool = false;
        let mut rewards_list: List<XPReward> = null();
        let mut skill_rewards_add: Array<XPReward> = null();
        let mut quest_num: i32 = -1;
        rewards_list = List::<XPReward>::new();
        if award_influence {
            rewards_list.add(&XPReward::new(&Skill::THIEVING().get(), 400, 300));
            rewards_list.add(&XPReward::new(&Skill::INFLUENCE().get(), 300, 200));
        }
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::BLACK_KNIGHTS_FORTRESS, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(3, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&Skill::COOKING().get(), 1000, 200));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::COOKS_ASSISTANT, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(1, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        if award_influence {
            rewards_list.add(&XPReward::new(&Skill::INFLUENCE().get(), 400, 300));
        }
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::DEMON_SLAYER, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(3, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&Skill::MINING().get(), 700, 300));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::DORICS_QUEST, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(1, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&(if divided_good_evil { Skill::PRAYGOOD().get() } else { Skill::PRAYER().get() }), 2000, 250));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::THE_RESTLESS_GHOST, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(1, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&Skill::CRAFTING().get(), 500, 60));
        if award_influence {
            rewards_list.add(&XPReward::new(&Skill::INFLUENCE().get(), 200, 300));
        }
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::GOBLIN_DIPLOMACY, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(5, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        if award_influence {
            rewards_list.add(&XPReward::new(&Skill::INFLUENCE().get(), 900, 300));
        }
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::ERNEST_THE_CHICKEN, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(4, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&(if divided_good_evil { Skill::GOODMAGIC().get() } else { Skill::MAGIC().get() }), 1500, 400));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::IMP_CATCHER, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(1, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::PIRATES_TREASURE, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(2, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        if award_influence {
            rewards_list.add(&XPReward::new(&Skill::INFLUENCE().get(), 200, 200));
        }
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::PRINCE_ALI_RESCUE, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(3, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        if award_influence {
            rewards_list.add(&XPReward::new(&Skill::INFLUENCE().get(), 1200, 400));
        }
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::ROMEO_N_JULIET, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(5, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&Skill::CRAFTING().get(), 500, 100));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::SHEEP_SHEARER, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(1, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::SHIELD_OF_ARRAV, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(1, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&Skill::SMITHING().get(), 1400, 1500));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::THE_KNIGHTS_SWORD, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(1, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&Skill::ATTACK().get(), 1300, 600));
        if award_influence {
            rewards_list.add(&XPReward::new(&Skill::INFLUENCE().get(), 400, 300));
        }
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::VAMPIRE_SLAYER, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(3, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&(if divided_good_evil { Skill::EVILMAGIC().get() } else { Skill::MAGIC().get() }), 900, 200));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::WITCHS_POTION, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(1, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        Collections::add_all(&rewards_list, &arr!([XPReward::new(&Skill::STRENGTH().get(), 2600, 1200), XPReward::new(&Skill::DEFENSE().get(), 2600, 1200)]));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::DRAGON_SLAYER, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(2, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&Skill::HITS().get(), 1300, 600));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::WITCHS_HOUSE, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(4, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::LOST_CITY, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(3, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        Collections::add_all(&rewards_list, &arr!([XPReward::new(&Skill::STRENGTH().get(), 300, 200), XPReward::new(&Skill::DEFENSE().get(), 300, 200), XPReward::new(&Skill::HITS().get(), 300, 200), XPReward::new(&Skill::ATTACK().get(), 300, 200), XPReward::new(&Skill::RANGED().get(), 300, 200), XPReward::new(&Skill::HERBLAW().get(), 300, 200), XPReward::new(&Skill::FISHING().get(), 300, 200), XPReward::new(&Skill::COOKING().get(), 300, 200), XPReward::new(&Skill::FIREMAKING().get(), 300, 200), XPReward::new(&Skill::WOODCUTTING().get(), 300, 200), XPReward::new(&Skill::MINING().get(), 300, 200), XPReward::new(&Skill::SMITHING().get(), 300, 200)]));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::HEROS_QUEST, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(1, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&Skill::HERBLAW().get(), 1000, 0));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::DRUIDIC_RITUAL, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(4, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::MERLINS_CRYSTAL, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(6, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&Skill::STRENGTH().get(), 1500, 500));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::SCORPION_CATCHER, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(1, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::FAMILY_CREST, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(1, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&Skill::THIEVING().get(), 800, 300));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::TRIBAL_TOTEM, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(1, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&Skill::FISHING().get(), 900, 300));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::FISHING_CONTEST, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(1, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&Skill::WOODCUTTING().get(), 500, 500));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::MONKS_FRIEND, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(1, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        Collections::add_all(&rewards_list, &arr!([XPReward::new(&Skill::RANGED().get(), 2000, 1000), XPReward::new(&Skill::FLETCHING().get(), 2000, 1000)]));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::TEMPLE_OF_IKOV, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(1, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::CLOCK_TOWER, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(1, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        Collections::add_all(&rewards_list, &arr!([XPReward::new(&(if divided_good_evil { Skill::PRAYEVIL().get() } else { Skill::PRAYER().get() }), 1000, 1000), XPReward::new(&Skill::DEFENSE().get(), 1200, 1200)]));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::THE_HOLY_GRAIL, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(2, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        Collections::add_all(&rewards_list, &arr!([XPReward::new(&Skill::ATTACK().get(), 700, 800), XPReward::new(&Skill::THIEVING().get(), 700, 800)]));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::FIGHT_ARENA, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(2, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&Skill::ATTACK().get(), 800, 900));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::TREE_GNOME_VILLAGE, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(2, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&Skill::THIEVING().get(), 2000, 200));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::THE_HAZEEL_CULT, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(1, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::SHEEP_HERDER, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(4, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&Skill::MINING().get(), 700, 300));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::PLAGUE_CITY, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(1, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&Skill::FISHING().get(), 700, 800));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::SEA_SLUG, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(1, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        Collections::add_all(&rewards_list, &arr!([XPReward::new(&Skill::STRENGTH().get(), 1000, 900), XPReward::new(&Skill::ATTACK().get(), 1000, 900)]));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::WATERFALL_QUEST, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(1, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&Skill::THIEVING().get(), 2000, 200));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::BIOHAZARD, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(3, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&Skill::HERBLAW().get(), 1600, 500));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::JUNGLE_POTION, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(1, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        Collections::add_all(&rewards_list, &arr!([XPReward::new(&Skill::AGILITY().get(), 1600, 1200), XPReward::new(&Skill::ATTACK().get(), 1600, 1200), XPReward::new(&(if divided_good_evil { Skill::GOODMAGIC().get() } else { Skill::MAGIC().get() }), 600, 200)]));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::GRAND_TREE, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(5, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&Skill::CRAFTING().get(), 500, 500));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::SHILO_VILLAGE, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(2, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        Collections::add_all(&rewards_list, &arr!([XPReward::new(&Skill::AGILITY().get(), 2000, 200), XPReward::new(&Skill::ATTACK().get(), 2000, 200)]));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::UNDERGROUND_PASS, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(5, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        Collections::add_all(&rewards_list, &arr!([XPReward::new(&Skill::NONE().get(), 500, 100), XPReward::new(&Skill::CRAFTING().get(), 1000, 400)]));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::OBSERVATORY_QUEST, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(2, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&Skill::NONE().get(), 600, 600));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::TOURIST_TRAP, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(2, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&(if divided_good_evil { Skill::EVILMAGIC().get() } else { Skill::MAGIC().get() }), 1000, 1000));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::WATCHTOWER, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(4, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&Skill::CRAFTING().get(), 1000, 200));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::DWARF_CANNON, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(1, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&Skill::CRAFTING().get(), 750, 150));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::MURDER_MYSTERY, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(3, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        Collections::add_all(&rewards_list, &arr!([XPReward::new(&Skill::MINING().get(), 1200, 1200), XPReward::new(&Skill::HERBLAW().get(), 500, 500)]));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::DIGSITE, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(2, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&Skill::COOKING().get(), 700, 180));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::GERTRUDES_CAT, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(1, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&Skill::NONE().get(), 600, 600));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::LEGENDS_QUEST, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(4, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::RUNE_MYSTERIES, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(1, &rewards_list.to_array_in(&skill_rewards_add))));
        rewards_list = List::<XPReward>::new();
        rewards_list.add(&XPReward::new(&Skill::COOKING().get(), 200, 100));
        rewards_list.add(&XPReward::new(&Skill::CRAFTING().get(), 200, 75));
        skill_rewards_add = Array::<XPReward>::new(rewards_list.size());
        self.f().map_quests.get().put(&SharedConstantsQuests::PEELING_THE_ONION, &Entry::<Option<i32>, QuestReward>::new_object_object(&Some({ quest_num += 1; quest_num }), &QuestReward::new(2, &rewards_list.to_array_in(&skill_rewards_add))));
        Quest::init_(&self.f().map_quests.get());
    }
    pub fn clone_qp(&self, target_map: &Map<Option<i32>, Option<i32>>) {
        for entry in self.f().map_quests.get().entry_set().each() {
            let entry_reward: Entry<Option<i32>, QuestReward> = entry.get_value();
            target_map.put(&entry_reward.get_key(), &Some(entry_reward.get_value().get_quest_points()));
        }
    }
}
