// Translated from com.openrsc.server.constants.Skill by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Skill(SkillFields): Obj, "com.openrsc.server.constants.Skill" [] {
        id: Option<i32>,
        name: Str,
    }
    methods {
    }
}

impl Skill {
    #[allow(non_snake_case)]
    pub fn nameMap() -> &'static Field<Map<Str, Skill>> {
        Self::class_init();
        static_field!(Map<Str, Skill> = Map::<Str, Skill>::new())
    }
    #[allow(non_snake_case)]
    pub fn NONE() -> &'static Field<Skill> {
        Self::class_init();
        static_field!(Skill = Skill::new(&ConstantsSkills::NONE))
    }
    #[allow(non_snake_case)]
    pub fn ATTACK() -> &'static Field<Skill> {
        Self::class_init();
        static_field!(Skill = Skill::new(&ConstantsSkills::ATTACK))
    }
    #[allow(non_snake_case)]
    pub fn DEFENSE() -> &'static Field<Skill> {
        Self::class_init();
        static_field!(Skill = Skill::new(&ConstantsSkills::DEFENSE))
    }
    #[allow(non_snake_case)]
    pub fn STRENGTH() -> &'static Field<Skill> {
        Self::class_init();
        static_field!(Skill = Skill::new(&ConstantsSkills::STRENGTH))
    }
    #[allow(non_snake_case)]
    pub fn HITS() -> &'static Field<Skill> {
        Self::class_init();
        static_field!(Skill = Skill::new(&ConstantsSkills::HITS))
    }
    #[allow(non_snake_case)]
    pub fn RANGED() -> &'static Field<Skill> {
        Self::class_init();
        static_field!(Skill = Skill::new(&ConstantsSkills::RANGED))
    }
    #[allow(non_snake_case)]
    pub fn PRAYGOOD() -> &'static Field<Skill> {
        Self::class_init();
        static_field!(Skill = Skill::new(&ConstantsSkills::PRAYGOOD))
    }
    #[allow(non_snake_case)]
    pub fn PRAYEVIL() -> &'static Field<Skill> {
        Self::class_init();
        static_field!(Skill = Skill::new(&ConstantsSkills::PRAYEVIL))
    }
    #[allow(non_snake_case)]
    pub fn PRAYER() -> &'static Field<Skill> {
        Self::class_init();
        static_field!(Skill = Skill::new(&ConstantsSkills::PRAYER))
    }
    #[allow(non_snake_case)]
    pub fn GOODMAGIC() -> &'static Field<Skill> {
        Self::class_init();
        static_field!(Skill = Skill::new(&ConstantsSkills::GOODMAGIC))
    }
    #[allow(non_snake_case)]
    pub fn EVILMAGIC() -> &'static Field<Skill> {
        Self::class_init();
        static_field!(Skill = Skill::new(&ConstantsSkills::EVILMAGIC))
    }
    #[allow(non_snake_case)]
    pub fn MAGIC() -> &'static Field<Skill> {
        Self::class_init();
        static_field!(Skill = Skill::new(&ConstantsSkills::MAGIC))
    }
    #[allow(non_snake_case)]
    pub fn COOKING() -> &'static Field<Skill> {
        Self::class_init();
        static_field!(Skill = Skill::new(&ConstantsSkills::COOKING))
    }
    #[allow(non_snake_case)]
    pub fn WOODCUTTING() -> &'static Field<Skill> {
        Self::class_init();
        static_field!(Skill = Skill::new(&ConstantsSkills::WOODCUTTING))
    }
    #[allow(non_snake_case)]
    pub fn FLETCHING() -> &'static Field<Skill> {
        Self::class_init();
        static_field!(Skill = Skill::new(&ConstantsSkills::FLETCHING))
    }
    #[allow(non_snake_case)]
    pub fn FISHING() -> &'static Field<Skill> {
        Self::class_init();
        static_field!(Skill = Skill::new(&ConstantsSkills::FISHING))
    }
    #[allow(non_snake_case)]
    pub fn FIREMAKING() -> &'static Field<Skill> {
        Self::class_init();
        static_field!(Skill = Skill::new(&ConstantsSkills::FIREMAKING))
    }
    #[allow(non_snake_case)]
    pub fn CRAFTING() -> &'static Field<Skill> {
        Self::class_init();
        static_field!(Skill = Skill::new(&ConstantsSkills::CRAFTING))
    }
    #[allow(non_snake_case)]
    pub fn SMITHING() -> &'static Field<Skill> {
        Self::class_init();
        static_field!(Skill = Skill::new(&ConstantsSkills::SMITHING))
    }
    #[allow(non_snake_case)]
    pub fn MINING() -> &'static Field<Skill> {
        Self::class_init();
        static_field!(Skill = Skill::new(&ConstantsSkills::MINING))
    }
    #[allow(non_snake_case)]
    pub fn HERBLAW() -> &'static Field<Skill> {
        Self::class_init();
        static_field!(Skill = Skill::new(&ConstantsSkills::HERBLAW))
    }
    #[allow(non_snake_case)]
    pub fn AGILITY() -> &'static Field<Skill> {
        Self::class_init();
        static_field!(Skill = Skill::new(&ConstantsSkills::AGILITY))
    }
    #[allow(non_snake_case)]
    pub fn THIEVING() -> &'static Field<Skill> {
        Self::class_init();
        static_field!(Skill = Skill::new(&ConstantsSkills::THIEVING))
    }
    #[allow(non_snake_case)]
    pub fn RUNECRAFT() -> &'static Field<Skill> {
        Self::class_init();
        static_field!(Skill = Skill::new(&ConstantsSkills::RUNECRAFT))
    }
    #[allow(non_snake_case)]
    pub fn INFLUENCE() -> &'static Field<Skill> {
        Self::class_init();
        static_field!(Skill = Skill::new(&ConstantsSkills::INFLUENCE))
    }
    fn class_init() {
        once! {
            Skill::nameMap().get().put(&ConstantsSkills::NONE, &Skill::new_2(&ConstantsSkills::NONE, Some(-1)));
        }
    }
    pub fn new_2(name: &Str, id: Option<i32>) -> Self {
        let this = Self::create();
        this.init_2(name, id);
        this
    }
    pub fn init_2(&self, name: &Str, id: Option<i32>) {
        self.f().name.set(name.clone());
        self.f().id.set(id);
    }
    pub fn new(name: &Str) -> Self {
        let this = Self::create();
        this.init(name);
        this
    }
    pub fn init(&self, name: &Str) {
        self.init_2(name, Some(-1));
    }
    pub fn id(&self) -> Option<i32> {
        if !self.name().is_null() {
            return Skill::of_(&self.name()).f().id.get();
        } else {
            return self.f().id.get();
        }
        unreachable!()
    }
    pub fn name(&self) -> Str {
        return self.f().name.get();
    }
    pub fn of_(name: &Str) -> Skill {
        return Skill::nameMap().get().get_or_default(name, &Skill::nameMap().get().get(&ConstantsSkills::NONE));
    }
    pub fn init_(map_skills: &Map<Str, Option<i32>>) {
        if Skill::nameMap().get().size() > 1 {
            throw(Throwable::new("RuntimeException", &s("Skill enum already initialized").obj().text()));
        }
        for skill in map_skills.entry_set().each() {
            Skill::add_skill(&skill.get_key(), skill.get_value());
        }
    }
    pub fn add_skill(name: &Str, id: Option<i32>) {
        let lookup: Skill = Skill::of_(name);
        if !name.equals(&ConstantsSkills::NONE) && lookup.id().unwrap() != -1 {
            throw(Throwable::new("IllegalArgumentException", &cat!("duplicate name: ", name).obj().text()));
        }
        Skill::nameMap().get().put(name, &Skill::new_2(name, id));
    }
    pub fn max_id(named_set: &Array<Str>) -> i32 {
        let mut max: i32 = -1;
        for name in named_set.each() {
            max = i32::max(max, Skill::of_(&name).id().unwrap());
        }
        return max;
    }
}
