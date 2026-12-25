// Translated from com.openrsc.server.constants.Retreats by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Retreats(RetreatsFields): Obj, "com.openrsc.server.constants.Retreats" [] {
        npc_data: Map<Option<i32>, Option<i32>>,
        constants: Constants,
    }
    methods {
    }
}

impl Retreats {
    pub fn new(constants: &Constants) -> Self {
        let this = Self::create();
        this.init(constants);
        this
    }
    pub fn init(&self, constants: &Constants) {
        self.f().constants.set(constants.clone());
        self.f().npc_data.set({
            let it = Map::<Option<i32>, Option<i32>>::new();
            it.put(&Some(NpcId::THRANTAX.id()), &Some(18));
            it.put(&Some(NpcId::SOULESS_UNDEAD.id()), &Some(15));
            it.put(&Some(NpcId::DRAFT_MERCENARY_GUARD.id()), &Some(15));
            it.put(&Some(NpcId::MERCENARY_JAILDOOR.id()), &Some(15));
            it.put(&Some(NpcId::MERCENARY_LIFTPLATFORM.id()), &Some(15));
            it.put(&Some(NpcId::MERCENARY_ESCAPEGATES.id()), &Some(15));
            it.put(&Some(NpcId::MERCENARY.id()), &Some(15));
            it.put(&Some(NpcId::ROWDY_GUARD.id()), &Some(15));
            it.put(&Some(NpcId::SHANTAY_PASS_GUARD_MOVING.id()), &Some(15));
            it.put(&Some(NpcId::UGTHANKI.id()), &Some(15));
            it.put(&Some(NpcId::CHAOS_DWARF.id()), &Some(10));
            it.put(&Some(NpcId::UNICORN.id()), &Some(8));
            it.put(&Some(NpcId::BLACK_UNICORN.id()), &Some(8));
            it.put(&Some(NpcId::ROGUE.id()), &Some(8));
            it.put(&Some(NpcId::FORESTER.id()), &Some(8));
            it.put(&Some(NpcId::GOBLIN_OBSERVATORY.id()), &Some(5));
            it.put(&Some(NpcId::BEAR_LVL24.id()), &Some(5));
            it.put(&Some(NpcId::BEAR_LVL26.id()), &Some(5));
            it.put(&Some(NpcId::THIEF.id()), &Some(5));
            it.put(&Some(NpcId::THIEF_BLANKET.id()), &Some(5));
            it.put(&Some(NpcId::HEAD_THIEF.id()), &Some(5));
            it.put(&Some(NpcId::MONK.id()), &Some(5));
            it.put(&Some(NpcId::GIANT_BAT.id()), &Some(5));
            it.put(&Some(NpcId::DEATH_WING.id()), &Some(5));
            it.put(&Some(NpcId::IMP.id()), &Some(5));
            it.put(&Some(NpcId::PLATFORM_FISHERMAN_GOLDEN.id()), &Some(3));
            it.put(&Some(NpcId::PLATFORM_FISHERMAN_GRAY.id()), &Some(3));
            it.put(&Some(NpcId::PLATFORM_FISHERMAN_PURPLE.id()), &Some(3));
            it.put(&Some(NpcId::CHICKEN.id()), &Some(2));
            it.put(&Some(NpcId::FIREBIRD.id()), &Some(2));
            it.put(&Some(NpcId::OOMLIE_BIRD.id()), &Some(2));
            it.put(&Some(NpcId::SCORPION.id()), &Some(2));
            it.put(&Some(NpcId::POISON_SCORPION.id()), &Some(2));
            it.put(&Some(NpcId::KING_SCORPION.id()), &Some(2));
            it.put(&Some(NpcId::KHAZARD_SCORPION.id()), &Some(2));
            it.put(&Some(NpcId::JUNGLE_SPIDER.id()), &Some(2));
            it.put(&Some(NpcId::OTHERWORLDLY_BEING.id()), &Some(1));
            it.put(&Some(NpcId::HOBGOBLIN_LVL32.id()), &Some(1));
            it.put(&Some(NpcId::HOBGOBLIN_LVL48.id()), &Some(1));
            it.put(&Some(NpcId::ROWDY_SLAVE.id()), &Some(1));
            it.put(&Some(NpcId::HIGHWAYMAN.id()), &Some(1));
            it.put(&Some(NpcId::MUGGER.id()), &Some(1));
            it.put(&Some(NpcId::RAT_WITCHES_POTION.id()), &Some(1));
            it.put(&Some(NpcId::RAT_LVL8.id()), &Some(1));
            it.put(&Some(NpcId::RAT_LVL13.id()), &Some(1));
            it.put(&Some(NpcId::RAT_WMAZEKEY.id()), &Some(1));
            it.put(&Some(NpcId::DUNGEON_RAT.id()), &Some(1));
            it.put(&Some(NpcId::BLESSED_VERMEN.id()), &Some(1));
            it.put(&Some(NpcId::ZOMBIE_LVL19.id()), &Some(1));
            it.put(&Some(NpcId::ZOMBIE_LVL24_GEN.id()), &Some(1));
            it.put(&Some(NpcId::ZOMBIE_INVOKED.id()), &Some(1));
            it.put(&Some(NpcId::ZOMBIE_LVL32.id()), &Some(1));
            it.put(&Some(NpcId::ZOMBIE_ENTRANA.id()), &Some(1));
            it.put(&Some(NpcId::ZOMBIE_WMAZEKEY.id()), &Some(1));
            it.put(&Some(NpcId::SPIDER.id()), &Some(1));
            it.put(&Some(NpcId::GIANT_SPIDER_LVL8.id()), &Some(1));
            it.put(&Some(NpcId::GIANT_SPIDER_LVL31.id()), &Some(1));
            it.put(&Some(NpcId::DEADLY_RED_SPIDER.id()), &Some(1));
            it.put(&Some(NpcId::SHADOW_SPIDER.id()), &Some(1));
            it.put(&Some(NpcId::POISON_SPIDER.id()), &Some(1));
            it.put(&Some(NpcId::ICE_SPIDER.id()), &Some(1));
            it.put(&Some(NpcId::BANDIT_PACIFIST.id()), &Some(1));
            it.put(&Some(NpcId::NOTERAZZO.id()), &Some(1));
            it.put(&Some(NpcId::DONNY_THE_LAD.id()), &Some(1));
            it.put(&Some(NpcId::SPEEDY_KEITH.id()), &Some(1));
            it.put(&Some(NpcId::BLACK_HEATHER.id()), &Some(1));
            it.put(&Some(NpcId::WYSON_THE_GARDENER.id()), &Some(1));
            it.put(&Some(NpcId::STRAVEN.id()), &Some(1));
            it.put(&Some(NpcId::JONNY_THE_BEARD.id()), &Some(1));
            it.put(&Some(NpcId::WEAPONSMASTER.id()), &Some(1));
            it.put(&Some(NpcId::KALRAG.id()), &Some(1));
            it.put(&Some(NpcId::PKBOT.id()), &Some(Constants::PKBOT_MEDIUM_RETREATS));
            it
        });
    }
}
