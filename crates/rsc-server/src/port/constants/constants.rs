// Translated from com.openrsc.server.constants.Constants by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Constants(ConstantsFields): Obj, "com.openrsc.server.constants.Constants" [] {
        server: Server,
        skills: ConstantsSkills,
        poison: Poison,
        retreats: Retreats,
        minigames: Minigames,
        quests: ServerConstantsQuests,
        spell_damages: SpellDamages,
        starter_items: Array<i32>,
    }
    methods {
    }
}

impl Constants {
    pub const CRUMBLE_UNDEAD_MAX: i32 = 8;
    pub const REGION_SIZE: i32 = 48;
    pub const MAX_CLAN_SIZE: i32 = 200;
    pub const MAX_PARTY_SIZE: i32 = 5;
    pub const GLORY_TELEPORT_LIMIT: i32 = 30;
    pub const MAX_HEIGHT: i32 = 4032;
    pub const MAX_WIDTH: i32 = 1008;
    pub const AVATAR_WIDTH: i32 = 64;
    pub const AVATAR_HEIGHT: i32 = 102;
    pub const PKBOT_EASY_RETREATS: i32 = 20;
    pub const PKBOT_MEDIUM_RETREATS: i32 = 25;
    pub const PKBOT_HARD_RETREATS: i32 = 30;
    pub const PKBOT_EXPERT_RETREATS: i32 = 35;
    pub const PKBOT_SUPER_EXPERT_RETREATS: i32 = 40;
    #[allow(non_snake_case)]
    pub fn UNDEAD_NPCS() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([15, 53, 80, 178, 664, 41, 52, 68, 180, 214, 319, 40, 45, 46, 50, 179, 195, 516, 542]))
    }
    #[allow(non_snake_case)]
    pub fn ARMOR_NPCS() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([66, 102, 189, 277, 322, 401324, 323, 632, 633]))
    }
    #[allow(non_snake_case)]
    pub fn objectsProjectileClipAllowed() -> &'static Field<Array<Str>> {
        static_field!(Array<Str> = arr!([s("gravestone"), s("sign"), s("broken pillar"), s("bone"), s("animalskull"), s("skull"), s("egg"), s("eggs"), s("ladder"), s("torch"), s("rock"), s("treestump"), s("railing"), s("railings"), s("gate"), s("fence"), s("table"), s("smashed chair"), s("smashed table"), s("longtable"), s("fence"), s("wooden gate"), s("metal gate"), s("chair")]))
    }
    #[allow(non_snake_case)]
    pub fn reportReasons() -> &'static Field<Map<Option<i32>, Str>> {
        static_field!(Map<Option<i32>, Str> = {
    let it = Map::<Option<i32>, Str>::new();
    it.put(&Some(1), &s("Buying or selling an account"));
    it.put(&Some(2), &s("Encouraging rule-breaking"));
    it.put(&Some(3), &s("Staff impersonation"));
    it.put(&Some(4), &s("Macroing or use of bots"));
    it.put(&Some(5), &s("Scamming"));
    it.put(&Some(6), &s("Exploiting a bug"));
    it.put(&Some(7), &s("Seriously offensive language"));
    it.put(&Some(8), &s("Solicitation"));
    it.put(&Some(9), &s("Disruptive behaviour"));
    it.put(&Some(10), &s("Offensive account name"));
    it.put(&Some(11), &s("Real-life threats"));
    it.put(&Some(12), &s("Asking for or providing contact information"));
    it.put(&Some(13), &s("Breaking real-world laws"));
    it.put(&Some(14), &s("Advertising websites"));
    it.put(&Some(1 + 32), &s("Offensive language"));
    it.put(&Some(2 + 32), &s("Item scamming"));
    it.put(&Some(3 + 32), &s("Password scamming"));
    it.put(&Some(4 + 32), &s("Bug abuse"));
    it.put(&Some(5 + 32), &s("Jagex Staff impersonation"));
    it.put(&Some(6 + 32), &s("Account sharing/trading"));
    it.put(&Some(7 + 32), &s("Macroing"));
    it.put(&Some(8 + 32), &s("Mutiple logging in"));
    it.put(&Some(9 + 32), &s("Encouraging others to break rules"));
    it.put(&Some(10 + 32), &s("Misuse of customer support"));
    it.put(&Some(11 + 32), &s("Advertising / website"));
    it.put(&Some(12 + 32), &s("Real world item trading"));
    it.put(&Some(0 + 64), &s("Non-vulgar insult such as 'idiot', 'noob', 'loser', etc..."));
    it.put(&Some(1 + 64), &s("Swearing, profanity, or racial abuse directed at me personally"));
    it.put(&Some(2 + 64), &s("I overheard the player being abusive to someone else"));
    it.put(&Some(3 + 64), &s("Trade scam - lied about trade to steal items from me"));
    it.put(&Some(4 + 64), &s("Asking players for their password / trying to steal accounts"));
    it.put(&Some(5 + 64), &s("Attempting to buy/sell a RuneScape account"));
    it.put(&Some(6 + 64), &s("Impersonating Jagex Staff"));
    it.put(&Some(7 + 64), &s("Advertising scam website"));
    it.put(&Some(8 + 64), &s("Other"));
    it
})
    }
    #[allow(non_snake_case)]
    pub fn spellMap() -> &'static Field<Map<Spells, Option<i32>>> {
        static_field!(Map<Spells, Option<i32>> = {
    let it = Map::<Spells, Option<i32>>::new();
    it.put(&Spells::WIND_STRIKE, &Some(0));
    it.put(&Spells::CONFUSE, &Some(1));
    it.put(&Spells::WATER_STRIKE, &Some(2));
    it.put(&Spells::ENCHANT_LVL1_AMULET, &Some(3));
    it.put(&Spells::EARTH_STRIKE, &Some(4));
    it.put(&Spells::WEAKEN, &Some(5));
    it.put(&Spells::FIRE_STRIKE, &Some(6));
    it.put(&Spells::BONES_TO_BANANAS, &Some(7));
    it.put(&Spells::WIND_BOLT, &Some(8));
    it.put(&Spells::CURSE, &Some(9));
    it.put(&Spells::LOW_LEVEL_ALCHEMY, &Some(10));
    it.put(&Spells::WATER_BOLT, &Some(11));
    it.put(&Spells::VARROCK_TELEPORT, &Some(12));
    it.put(&Spells::ENCHANT_LVL2_AMULET, &Some(13));
    it.put(&Spells::EARTH_BOLT, &Some(14));
    it.put(&Spells::LUMBRIDGE_TELEPORT, &Some(15));
    it.put(&Spells::TELEKINETIC_GRAB, &Some(16));
    it.put(&Spells::FIRE_BOLT, &Some(17));
    it.put(&Spells::FALADOR_TELEPORT, &Some(18));
    it.put(&Spells::CRUMBLE_UNDEAD, &Some(19));
    it.put(&Spells::WIND_BLAST, &Some(20));
    it.put(&Spells::SUPERHEAT_ITEM, &Some(21));
    it.put(&Spells::CAMELOT_TELEPORT, &Some(22));
    it.put(&Spells::WATER_BLAST, &Some(23));
    it.put(&Spells::ENCHANT_LVL3_AMULET, &Some(24));
    it.put(&Spells::IBAN_BLAST, &Some(25));
    it.put(&Spells::ARDOUGNE_TELEPORT, &Some(26));
    it.put(&Spells::EARTH_BLAST, &Some(27));
    it.put(&Spells::HIGH_LEVEL_ALCHEMY, &Some(28));
    it.put(&Spells::CHARGE_WATER_ORB, &Some(29));
    it.put(&Spells::ENCHANT_LVL4_AMULET, &Some(30));
    it.put(&Spells::WATCHTOWER_TELEPORT, &Some(31));
    it.put(&Spells::FIRE_BLAST, &Some(32));
    it.put(&Spells::CLAWS_OF_GUTHIX, &Some(33));
    it.put(&Spells::SARADOMIN_STRIKE, &Some(34));
    it.put(&Spells::FLAMES_OF_ZAMORAK, &Some(35));
    it.put(&Spells::CHARGE_EARTH_ORB, &Some(36));
    it.put(&Spells::WIND_WAVE, &Some(37));
    it.put(&Spells::CHARGE_FIRE_ORB, &Some(38));
    it.put(&Spells::WATER_WAVE, &Some(39));
    it.put(&Spells::CHARGE_AIR_ORB, &Some(40));
    it.put(&Spells::VULNERABILITY, &Some(41));
    it.put(&Spells::ENCHANT_LVL5_AMULET, &Some(42));
    it.put(&Spells::EARTH_WAVE, &Some(43));
    it.put(&Spells::ENFEEBLE, &Some(44));
    it.put(&Spells::FIRE_WAVE, &Some(45));
    it.put(&Spells::STUN, &Some(46));
    it.put(&Spells::CHARGE, &Some(47));
    it
})
    }
    pub fn new(server: &Server) -> Self {
        let this = Self::create();
        this.init(server);
        this
    }
    pub fn init(&self, server: &Server) {
        self.f().starter_items.set(arr!([ItemId::BRONZE_AXE.id(), ItemId::TINDERBOX.id(), ItemId::COOKEDMEAT.id()]));
        self.f().server.set(server.clone());
        self.f().skills.set(ConstantsSkills::new(self));
        self.f().poison.set(Poison::new(self));
        self.f().retreats.set(Retreats::new(self));
        self.f().minigames.set(Minigames::new(self));
        self.f().quests.set(ServerConstantsQuests::new(self));
        self.f().spell_damages.set(SpellDamages::new());
    }
    pub fn get_skills(&self) -> ConstantsSkills {
        return self.f().skills.get();
    }
    pub fn get_poison(&self) -> Poison {
        return self.f().poison.get();
    }
    pub fn get_retreats(&self) -> Retreats {
        return self.f().retreats.get();
    }
    pub fn get_spell_damages(&self) -> SpellDamages {
        return self.f().spell_damages.get();
    }
    pub fn spell_to_enum(id: i32) -> Spells {
        let itr: Iter<Entry<Spells, Option<i32>>> = Constants::spellMap().get().entry_set().iterator();
        let mut found: bool = false;
        let mut spell: Spells = null();
        while itr.has_next() && !found {
            let entry: Entry<Spells, Option<i32>> = itr.next();
            if entry.get_value().unwrap() == id {
                spell = entry.get_key();
                found = true;
            }
        }
        return spell;
    }
}
