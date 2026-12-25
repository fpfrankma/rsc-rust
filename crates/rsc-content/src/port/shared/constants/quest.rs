// Translated from com.openrsc.server.plugins.shared.constants.Quest by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Quest(QuestFields): Obj, "com.openrsc.server.plugins.shared.constants.Quest" [] {
        id: Option<i32>,
        name: Str,
        reward: QuestReward,
    }
    methods {
    }
}

impl Quest {
    #[allow(non_snake_case)]
    pub fn nameMap() -> &'static Field<Map<Str, Quest>> {
        Self::class_init();
        static_field!(Map<Str, Quest> = Map::<Str, Quest>::new())
    }
    #[allow(non_snake_case)]
    pub fn BLACK_KNIGHTS_FORTRESS() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::BLACK_KNIGHTS_FORTRESS))
    }
    #[allow(non_snake_case)]
    pub fn COOKS_ASSISTANT() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::COOKS_ASSISTANT))
    }
    #[allow(non_snake_case)]
    pub fn DEMON_SLAYER() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::DEMON_SLAYER))
    }
    #[allow(non_snake_case)]
    pub fn DORICS_QUEST() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::DORICS_QUEST))
    }
    #[allow(non_snake_case)]
    pub fn THE_RESTLESS_GHOST() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::THE_RESTLESS_GHOST))
    }
    #[allow(non_snake_case)]
    pub fn GOBLIN_DIPLOMACY() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::GOBLIN_DIPLOMACY))
    }
    #[allow(non_snake_case)]
    pub fn ERNEST_THE_CHICKEN() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::ERNEST_THE_CHICKEN))
    }
    #[allow(non_snake_case)]
    pub fn IMP_CATCHER() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::IMP_CATCHER))
    }
    #[allow(non_snake_case)]
    pub fn PIRATES_TREASURE() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::PIRATES_TREASURE))
    }
    #[allow(non_snake_case)]
    pub fn PRINCE_ALI_RESCUE() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::PRINCE_ALI_RESCUE))
    }
    #[allow(non_snake_case)]
    pub fn ROMEO_N_JULIET() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::ROMEO_N_JULIET))
    }
    #[allow(non_snake_case)]
    pub fn SHEEP_SHEARER() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::SHEEP_SHEARER))
    }
    #[allow(non_snake_case)]
    pub fn SHIELD_OF_ARRAV() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::SHIELD_OF_ARRAV))
    }
    #[allow(non_snake_case)]
    pub fn THE_KNIGHTS_SWORD() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::THE_KNIGHTS_SWORD))
    }
    #[allow(non_snake_case)]
    pub fn VAMPIRE_SLAYER() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::VAMPIRE_SLAYER))
    }
    #[allow(non_snake_case)]
    pub fn WITCHS_POTION() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::WITCHS_POTION))
    }
    #[allow(non_snake_case)]
    pub fn DRAGON_SLAYER() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::DRAGON_SLAYER))
    }
    #[allow(non_snake_case)]
    pub fn WITCHS_HOUSE() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::WITCHS_HOUSE))
    }
    #[allow(non_snake_case)]
    pub fn LOST_CITY() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::LOST_CITY))
    }
    #[allow(non_snake_case)]
    pub fn HEROS_QUEST() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::HEROS_QUEST))
    }
    #[allow(non_snake_case)]
    pub fn DRUIDIC_RITUAL() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::DRUIDIC_RITUAL))
    }
    #[allow(non_snake_case)]
    pub fn MERLINS_CRYSTAL() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::MERLINS_CRYSTAL))
    }
    #[allow(non_snake_case)]
    pub fn SCORPION_CATCHER() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::SCORPION_CATCHER))
    }
    #[allow(non_snake_case)]
    pub fn FAMILY_CREST() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::FAMILY_CREST))
    }
    #[allow(non_snake_case)]
    pub fn TRIBAL_TOTEM() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::TRIBAL_TOTEM))
    }
    #[allow(non_snake_case)]
    pub fn FISHING_CONTEST() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::FISHING_CONTEST))
    }
    #[allow(non_snake_case)]
    pub fn MONKS_FRIEND() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::MONKS_FRIEND))
    }
    #[allow(non_snake_case)]
    pub fn TEMPLE_OF_IKOV() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::TEMPLE_OF_IKOV))
    }
    #[allow(non_snake_case)]
    pub fn CLOCK_TOWER() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::CLOCK_TOWER))
    }
    #[allow(non_snake_case)]
    pub fn THE_HOLY_GRAIL() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::THE_HOLY_GRAIL))
    }
    #[allow(non_snake_case)]
    pub fn FIGHT_ARENA() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::FIGHT_ARENA))
    }
    #[allow(non_snake_case)]
    pub fn TREE_GNOME_VILLAGE() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::TREE_GNOME_VILLAGE))
    }
    #[allow(non_snake_case)]
    pub fn THE_HAZEEL_CULT() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::THE_HAZEEL_CULT))
    }
    #[allow(non_snake_case)]
    pub fn SHEEP_HERDER() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::SHEEP_HERDER))
    }
    #[allow(non_snake_case)]
    pub fn PLAGUE_CITY() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::PLAGUE_CITY))
    }
    #[allow(non_snake_case)]
    pub fn SEA_SLUG() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::SEA_SLUG))
    }
    #[allow(non_snake_case)]
    pub fn WATERFALL_QUEST() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::WATERFALL_QUEST))
    }
    #[allow(non_snake_case)]
    pub fn BIOHAZARD() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::BIOHAZARD))
    }
    #[allow(non_snake_case)]
    pub fn JUNGLE_POTION() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::JUNGLE_POTION))
    }
    #[allow(non_snake_case)]
    pub fn GRAND_TREE() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::GRAND_TREE))
    }
    #[allow(non_snake_case)]
    pub fn SHILO_VILLAGE() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::SHILO_VILLAGE))
    }
    #[allow(non_snake_case)]
    pub fn UNDERGROUND_PASS() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::UNDERGROUND_PASS))
    }
    #[allow(non_snake_case)]
    pub fn OBSERVATORY_QUEST() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::OBSERVATORY_QUEST))
    }
    #[allow(non_snake_case)]
    pub fn TOURIST_TRAP() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::TOURIST_TRAP))
    }
    #[allow(non_snake_case)]
    pub fn WATCHTOWER() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::WATCHTOWER))
    }
    #[allow(non_snake_case)]
    pub fn DWARF_CANNON() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::DWARF_CANNON))
    }
    #[allow(non_snake_case)]
    pub fn MURDER_MYSTERY() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::MURDER_MYSTERY))
    }
    #[allow(non_snake_case)]
    pub fn DIGSITE() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::DIGSITE))
    }
    #[allow(non_snake_case)]
    pub fn GERTRUDES_CAT() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::GERTRUDES_CAT))
    }
    #[allow(non_snake_case)]
    pub fn LEGENDS_QUEST() -> &'static Field<Quest> {
        Self::class_init();
        static_field!(Quest = Quest::new(&SharedConstantsQuests::LEGENDS_QUEST))
    }
    fn class_init() {
        once! {
            Quest::nameMap().get().put(&SharedConstantsQuests::NONE, &Quest::new_3(&SharedConstantsQuests::NONE, Some(-1), &QuestReward::NONE().get()));
        }
    }
    pub fn new_3(name: &Str, id: Option<i32>, reward: &QuestReward) -> Self {
        let this = Self::create();
        this.init_3(name, id, reward);
        this
    }
    pub fn init_3(&self, name: &Str, id: Option<i32>, reward: &QuestReward) {
        self.f().name.set(name.clone());
        self.f().id.set(id);
        self.f().reward.set(reward.clone());
    }
    pub fn new(name: &Str) -> Self {
        let this = Self::create();
        this.init(name);
        this
    }
    pub fn init(&self, name: &Str) {
        self.init_3(name, Some(-1), &QuestReward::NONE().get());
    }
    pub fn id(&self) -> Option<i32> {
        if !self.name().is_null() {
            return Quest::of_(&self.name()).f().id.get();
        } else {
            return self.f().id.get();
        }
        unreachable!()
    }
    pub fn name(&self) -> Str {
        return self.f().name.get();
    }
    pub fn reward(&self) -> QuestReward {
        if !self.name().is_null() {
            return Quest::of_(&self.name()).f().reward.get();
        } else {
            return self.f().reward.get();
        }
        unreachable!()
    }
    pub fn of_(name: &Str) -> Quest {
        if Quest::nameMap().get().contains_key(&name.to_upper_case()) {
            return Quest::nameMap().get().get(&name.to_upper_case());
        } else {
            return Quest::nameMap().get().get(&SharedConstantsQuests::NONE);
        }
        unreachable!()
    }
    pub fn init_(map_quests: &Map<Str, Entry<Option<i32>, QuestReward>>) {
        if Quest::nameMap().get().size() > 1 {
            Quest::nameMap().get().clear();
            Quest::nameMap().get().put(&SharedConstantsQuests::NONE, &Quest::new_3(&SharedConstantsQuests::NONE, Some(-1), &QuestReward::NONE().get()));
        }
        for quest in map_quests.entry_set().each() {
            Quest::add_quest(&quest.get_key(), quest.get_value().get_key(), &quest.get_value().get_value());
        }
    }
    pub fn add_quest(name: &Str, id: Option<i32>, reward: &QuestReward) {
        let lookup: Quest = Quest::of_(name);
        if lookup.is_null() {
            return;
        }
        if !name.equals(&SharedConstantsQuests::NONE) && lookup.id().unwrap() != -1 {
            throw(Throwable::new("IllegalArgumentException", &cat!("duplicate name: ", name).obj().text()));
        }
        Quest::nameMap().get().put(name, &Quest::new_3(name, id, reward));
    }
}
