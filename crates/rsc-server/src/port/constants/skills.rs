// Translated from com.openrsc.server.constants.Skills by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ConstantsSkills(ConstantsSkillsFields): Obj, "com.openrsc.server.constants.Skills" [] {
        global_level_limit: i32,
        experience_curves: Map<SkillDefEXPCURVE, Array<i32>>,
        skills: List<SkillDef>,
        map_skills: Map<Str, Option<i32>>,
        constants: Constants,
    }
    methods {
    }
}

impl ConstantsSkills {
    pub const CONTROLLED_MODE: i32 = 0;
    pub const AGGRESSIVE_MODE: i32 = 1;
    pub const ACCURATE_MODE: i32 = 2;
    pub const DEFENSIVE_MODE: i32 = 3;
    pub const NONE: Str = s("NONE");
    pub const ATTACK: Str = s("ATTACK");
    pub const DEFENSE: Str = s("DEFENSE");
    pub const STRENGTH: Str = s("STRENGTH");
    pub const HITS: Str = s("HITS");
    pub const RANGED: Str = s("RANGED");
    pub const PRAYGOOD: Str = s("PRAYGOOD");
    pub const PRAYEVIL: Str = s("PRAYEVIL");
    pub const PRAYER: Str = s("PRAYER");
    pub const GOODMAGIC: Str = s("GOODMAGIC");
    pub const EVILMAGIC: Str = s("EVILMAGIC");
    pub const MAGIC: Str = s("MAGIC");
    pub const COOKING: Str = s("COOKING");
    pub const WOODCUTTING: Str = s("WOODCUTTING");
    pub const FLETCHING: Str = s("FLETCHING");
    pub const FISHING: Str = s("FISHING");
    pub const FIREMAKING: Str = s("FIREMAKING");
    pub const TAILORING: Str = s("TAILORING");
    pub const CRAFTING: Str = s("CRAFTING");
    pub const SMITHING: Str = s("SMITHING");
    pub const MINING: Str = s("MINING");
    pub const HERBLAW: Str = s("HERBLAW");
    pub const AGILITY: Str = s("AGILITY");
    pub const THIEVING: Str = s("THIEVING");
    pub const RUNECRAFT: Str = s("RUNECRAFT");
    pub const HARVESTING: Str = s("HARVESTING");
    pub const CARPENTRY: Str = s("CARPENTRY");
    pub const INFLUENCE: Str = s("INFLUENCE");
    #[allow(non_snake_case)]
    pub fn originalCurveExperienceArray() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([332, 696, 1104, 1552, 2048, 2600, 3204, 3876, 4616, 5432, 6336, 7332, 8428, 9644, 10984, 12460, 14092, 15892, 17880, 20072, 22496, 25164, 28112, 31368, 34960, 38920, 43296, 48124, 53452, 59332, 65824, 72988, 80896, 89624, 99260, 109892, 121632, 134592, 148896, 164684, 182116, 201356, 222596, 246048, 271932, 300508, 332056, 366884, 405332, 447780, 494640, 546376, 603488, 666544, 736160, 813016, 897864, 991544, 1094968, 1209152, 1335216, 1474396, 1628060, 1797712, 1985016, 2191812, 2420128, 2672204, 2950508, 3257780, 3597028, 3971580, 4385112, 4841684, 5345772, 5902324, 6516800, 7195232, 7944272, 8771272, 9684348, 10692456, 11805492, 13034376, 14391168, 15889176, 17543104, 19369180, 21385328, 23611324, 26069012, 28782516, 31778456, 35086232, 38738308, 42770516, 47222424, 52137724, 57564640, 63556436, 70171904, 77475968, 85540292, 94444024, 104274528, 115128276, 127111772, 140342616, 154950644, 171079204, 188886564, 208547476, 230254872, 254221772, 280683360, 309899312, 342156328, 377770948, 417092668, 460507296, 508441024, 561364096, 619795904, 684309760, 755538944, 834182272, 921011520, 1016878848, 1122724864, 1239588352, 1368616064, 1511074304, 1668360832, 1842019200, 2033753728, 2245445632_i64 as i32, 2479172352_i64 as i32, 2737227520_i64 as i32, 3022143744_i64 as i32, 3336716800_i64 as i32, 3684033280_i64 as i32, 4067502080_i64 as i32]))
    }
    pub fn new(constants: &Constants) -> Self {
        let this = Self::create();
        this.init(constants);
        this
    }
    pub fn init(&self, constants: &Constants) {
        self.f().constants.set(constants.clone());
        self.f().experience_curves.set(Map::<SkillDefEXPCURVE, Array<i32>>::new());
        self.f().global_level_limit.set(ConstantsSkills::originalCurveExperienceArray().get().len());
        self.f().experience_curves.get().put(&SkillDefEXPCURVE::ORIGINAL, &ConstantsSkills::originalCurveExperienceArray().get());
        self.f().skills.set(List::<SkillDef>::new());
        let mut skill_index: i32 = 0;
        self.f().skills.get().add(&SkillDef::new(&s("Attack"), &s("Attack"), 1, 99, SkillDefEXPCURVE::ORIGINAL, { let was = skill_index; skill_index += 1; was }));
        self.f().skills.get().add(&SkillDef::new(&s("Defense"), &s("Defense"), 1, 99, SkillDefEXPCURVE::ORIGINAL, { let was = skill_index; skill_index += 1; was }));
        self.f().skills.get().add(&SkillDef::new(&s("Strength"), &s("Strength"), 1, 99, SkillDefEXPCURVE::ORIGINAL, { let was = skill_index; skill_index += 1; was }));
        self.f().skills.get().add(&SkillDef::new(&s("Hits"), &s("Hits"), 10, 99, SkillDefEXPCURVE::ORIGINAL, { let was = skill_index; skill_index += 1; was }));
        self.f().skills.get().add(&SkillDef::new(&s("Ranged"), &s("Ranged"), 1, 99, SkillDefEXPCURVE::ORIGINAL, { let was = skill_index; skill_index += 1; was }));
        self.f().skills.get().add(&SkillDef::new(&s("Prayer"), &s("Prayer"), 1, 99, SkillDefEXPCURVE::ORIGINAL, { let was = skill_index; skill_index += 1; was }));
        self.f().skills.get().add(&SkillDef::new(&s("Magic"), &s("Magic"), 1, 99, SkillDefEXPCURVE::ORIGINAL, { let was = skill_index; skill_index += 1; was }));
        self.f().skills.get().add(&SkillDef::new(&s("Cooking"), &s("Cooking"), 1, 99, SkillDefEXPCURVE::ORIGINAL, { let was = skill_index; skill_index += 1; was }));
        self.f().skills.get().add(&SkillDef::new(&s("Woodcutting"), &s("Woodcut"), 1, 99, SkillDefEXPCURVE::ORIGINAL, { let was = skill_index; skill_index += 1; was }));
        self.f().skills.get().add(&SkillDef::new(&s("Fletching"), &s("Fletching"), 1, 99, SkillDefEXPCURVE::ORIGINAL, { let was = skill_index; skill_index += 1; was }));
        self.f().skills.get().add(&SkillDef::new(&s("Fishing"), &s("Fishing"), 1, 99, SkillDefEXPCURVE::ORIGINAL, { let was = skill_index; skill_index += 1; was }));
        self.f().skills.get().add(&SkillDef::new(&s("Firemaking"), &s("Firemaking"), 1, 99, SkillDefEXPCURVE::ORIGINAL, { let was = skill_index; skill_index += 1; was }));
        self.f().skills.get().add(&SkillDef::new(&s("Crafting"), &s("Crafting"), 1, 99, SkillDefEXPCURVE::ORIGINAL, { let was = skill_index; skill_index += 1; was }));
        self.f().skills.get().add(&SkillDef::new(&s("Smithing"), &s("Smithing"), 1, 99, SkillDefEXPCURVE::ORIGINAL, { let was = skill_index; skill_index += 1; was }));
        self.f().skills.get().add(&SkillDef::new(&s("Mining"), &s("Mining"), 1, 99, SkillDefEXPCURVE::ORIGINAL, { let was = skill_index; skill_index += 1; was }));
        self.f().skills.get().add(&SkillDef::new(&s("Herblaw"), &s("Herblaw"), 1, 99, SkillDefEXPCURVE::ORIGINAL, { let was = skill_index; skill_index += 1; was }));
        self.f().skills.get().add(&SkillDef::new(&s("Agility"), &s("Agility"), 1, 99, SkillDefEXPCURVE::ORIGINAL, { let was = skill_index; skill_index += 1; was }));
        self.f().skills.get().add(&SkillDef::new(&s("Thieving"), &s("Thieving"), 1, 99, SkillDefEXPCURVE::ORIGINAL, { let was = skill_index; skill_index += 1; was }));
        self.f().map_skills.set(Map::<Str, Option<i32>>::new());
        {
            let mut j: i32 = 0;
            while j < self.f().skills.get().size() {
                self.f().map_skills.get().put(&self.f().skills.get().get(j).get_long_name().to_upper_case(), &Some(j));
                j += 1;
            }
        }
        Skill::init_(&self.f().map_skills.get());
    }
    pub fn get_skill_name(&self, skill_index: i32) -> Str {
        return self.f().skills.get().get(skill_index).get_short_name();
    }
    pub fn get_skills_count(&self) -> i32 {
        return self.f().skills.get().size();
    }
    pub fn get_skill(&self, index: i32) -> SkillDef {
        return self.f().skills.get().get(index);
    }
}
