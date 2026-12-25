//! The definitions' fields by the names in the original's files. Written by tools/translate.

use crate::prelude::*;

impl Fill for CertDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "certID" => self.f().cert_id.set(value.get()),
            "itemID" => self.f().item_id.set(value.get()),
            "name" => self.f().name.set(value.get()),
            "fromCertOpt" => self.f().from_cert_opt.set(value.get()),
            "toCertOpt" => self.f().to_cert_opt.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(CertDef);

impl Fill for CerterDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "certs" => self.f().certs.set(value.get()),
            "type" => self.f().type_.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(CerterDef);

impl Fill for DoorDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "command1" => self.f().command1.set(value.get()),
            "command2" => self.f().command2.set(value.get()),
            "doorType" => self.f().door_type.set(value.get()),
            "unknown" => self.f().unknown.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(DoorDef);

impl Fill for EntityDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "description" => self.f().description.set(value.get()),
            "name" => self.f().name.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(EntityDef);

impl Fill for FiremakingDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "exp" => self.f().exp.set(value.get()),
            "length" => self.f().length.set(value.get()),
            "level" => self.f().level.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(FiremakingDef);

impl Fill for GameObjectDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "command1" => self.f().command1.set(value.get()),
            "command2" => self.f().command2.set(value.get()),
            "height" => self.f().height.set(value.get()),
            "objectModel" => self.f().object_model.set(value.get()),
            "type" => self.f().type_.set(value.get()),
            "width" => self.f().width.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(GameObjectDef);

impl Fill for ItemArrowHeadDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "arrowID" => self.f().arrow_id.set(value.get()),
            "exp" => self.f().exp.set(value.get()),
            "requiredLvl" => self.f().required_lvl.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(ItemArrowHeadDef);

impl Fill for ItemBowStringDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "bowID" => self.f().bow_id.set(value.get()),
            "exp" => self.f().exp.set(value.get()),
            "requiredLvl" => self.f().required_lvl.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(ItemBowStringDef);

impl Fill for ItemCookingDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "burnedId" => self.f().burned_id.set(value.get()),
            "cookedId" => self.f().cooked_id.set(value.get()),
            "exp" => self.f().exp.set(value.get()),
            "requiredLvl" => self.f().required_lvl.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(ItemCookingDef);

impl Fill for ItemCraftingDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "exp" => self.f().exp.set(value.get()),
            "itemID" => self.f().item_id.set(value.get()),
            "requiredLvl" => self.f().required_lvl.set(value.get()),
            "gemID" => self.f().gem_id.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(ItemCraftingDef);

impl Fill for ItemDartTipDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "dartID" => self.f().dart_id.set(value.get()),
            "exp" => self.f().exp.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(ItemDartTipDef);

impl Fill for ItemGemDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "exp" => self.f().exp.set(value.get()),
            "gemID" => self.f().gem_id.set(value.get()),
            "requiredLvl" => self.f().required_lvl.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(ItemGemDef);

impl Fill for ItemHerbDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "potionId" => self.f().potion_id.set(value.get()),
            "requiredLvl" => self.f().required_lvl.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(ItemHerbDef);

impl Fill for ItemHerbSecond {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "exp" => self.f().exp.set(value.get()),
            "potionID" => self.f().potion_id.set(value.get()),
            "requiredLvl" => self.f().required_lvl.set(value.get()),
            "secondID" => self.f().second_id.set(value.get()),
            "unfinishedID" => self.f().unfinished_id.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(ItemHerbSecond);

impl Fill for ItemLogCutDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "longbowExp" => self.f().longbow_exp.set(value.get()),
            "longbowID" => self.f().longbow_id.set(value.get()),
            "longbowLvl" => self.f().longbow_lvl.set(value.get()),
            "shaftAmount" => self.f().shaft_amount.set(value.get()),
            "shaftLvl" => self.f().shaft_lvl.set(value.get()),
            "shortbowExp" => self.f().shortbow_exp.set(value.get()),
            "shortbowID" => self.f().shortbow_id.set(value.get()),
            "shortbowLvl" => self.f().shortbow_lvl.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(ItemLogCutDef);

impl Fill for ItemPerfectCookingDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "requiredLvl" => self.f().required_lvl.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(ItemPerfectCookingDef);

impl Fill for ItemSmeltingDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "barId" => self.f().bar_id.set(value.get()),
            "exp" => self.f().exp.set(value.get()),
            "reqOres" => self.f().req_ores.set(value.get()),
            "requiredLvl" => self.f().required_lvl.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(ItemSmeltingDef);

impl Fill for ItemSmithingDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "amount" => self.f().amount.set(value.get()),
            "bars" => self.f().bars.set(value.get()),
            "itemID" => self.f().item_id.set(value.get()),
            "level" => self.f().level.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(ItemSmithingDef);

impl Fill for ItemUnIdentHerbDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "exp" => self.f().exp.set(value.get()),
            "requiredLvl" => self.f().required_lvl.set(value.get()),
            "newId" => self.f().new_id.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(ItemUnIdentHerbDef);

impl Fill for NPCDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "aggressive" => self.f().aggressive.set(value.get()),
            "attack" => self.f().attack.set(value.get()),
            "attackable" => self.f().attackable.set(value.get()),
            "members" => self.f().members.set(value.get()),
            "bottomColour" => self.f().bottom_colour.set(value.get()),
            "camera1" => self.f().camera1.set(value.get()),
            "camera2" => self.f().camera2.set(value.get()),
            "command1" => self.f().command1.set(value.get()),
            "command2" => self.f().command2.set(value.get()),
            "defense" => self.f().defense.set(value.get()),
            "ranged" => self.f().ranged.set(value.get()),
            "hairColour" => self.f().hair_colour.set(value.get()),
            "hits" => self.f().hits.set(value.get()),
            "respawnTime" => self.f().respawn_time.set(value.get()),
            "skinColour" => self.f().skin_colour.set(value.get()),
            "sprites" => self.f().sprites.set(value.get()),
            "strength" => self.f().strength.set(value.get()),
            "combatLevel" => self.f().combat_level.set(value.get()),
            "topColour" => self.f().top_colour.set(value.get()),
            "walkModel" => self.f().walk_model.set(value.get()),
            "combatModel" => self.f().combat_model.set(value.get()),
            "combatSprite" => self.f().combat_sprite.set(value.get()),
            "roundMode" => self.f().round_mode.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(NPCDef);

impl Fill for ObjectFishDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "exp" => self.f().exp.set(value.get()),
            "fishId" => self.f().fish_id.set(value.get()),
            "requiredLevel" => self.f().required_level.set(value.get()),
            "lowRate" => self.f().low_rate.set(value.get()),
            "highRate" => self.f().high_rate.set(value.get()),
            "rate" => self.f().rate.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(ObjectFishDef);

impl Fill for ObjectFishingDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "baitId" => self.f().bait_id.set(value.get()),
            "defs" => self.f().defs.set(value.get()),
            "netId" => self.f().net_id.set(value.get()),
            "cascade" => self.f().cascade.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(ObjectFishingDef);

impl Fill for ObjectHarvestingDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(ObjectHarvestingDef);

impl Fill for ObjectMiningDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "exp" => self.f().exp.set(value.get()),
            "requiredLvl" => self.f().required_lvl.set(value.get()),
            "respawnTime" => self.f().respawn_time.set(value.get()),
            "oreId" => self.f().ore_id.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(ObjectMiningDef);

impl Fill for ObjectRunecraftDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(ObjectRunecraftDef);

impl Fill for ObjectWoodcuttingDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "exp" => self.f().exp.set(value.get()),
            "fell" => self.f().fell.set(value.get()),
            "logId" => self.f().log_id.set(value.get()),
            "requiredLevel" => self.f().required_level.set(value.get()),
            "respawnTime" => self.f().respawn_time.set(value.get()),
            "lowBronze" => self.f().low_bronze.set(value.get()),
            "highBronze" => self.f().high_bronze.set(value.get()),
            "rateBronze" => self.f().rate_bronze.set(value.get()),
            "lowIron" => self.f().low_iron.set(value.get()),
            "highIron" => self.f().high_iron.set(value.get()),
            "rateIron" => self.f().rate_iron.set(value.get()),
            "lowSteel" => self.f().low_steel.set(value.get()),
            "highSteel" => self.f().high_steel.set(value.get()),
            "rateSteel" => self.f().rate_steel.set(value.get()),
            "lowBlack" => self.f().low_black.set(value.get()),
            "highBlack" => self.f().high_black.set(value.get()),
            "rateBlack" => self.f().rate_black.set(value.get()),
            "lowMithril" => self.f().low_mithril.set(value.get()),
            "highMithril" => self.f().high_mithril.set(value.get()),
            "rateMithril" => self.f().rate_mithril.set(value.get()),
            "lowAdamantite" => self.f().low_adamantite.set(value.get()),
            "highAdamantite" => self.f().high_adamantite.set(value.get()),
            "rateAdamantite" => self.f().rate_adamantite.set(value.get()),
            "lowRune" => self.f().low_rune.set(value.get()),
            "highRune" => self.f().high_rune.set(value.get()),
            "rateRune" => self.f().rate_rune.set(value.get()),
            "lowDragon" => self.f().low_dragon.set(value.get()),
            "highDragon" => self.f().high_dragon.set(value.get()),
            "rateDragon" => self.f().rate_dragon.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(ObjectWoodcuttingDef);

impl Fill for Point {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "x" => self.f().x.set(value.get()),
            "y" => self.f().y.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(Point);

impl Fill for PrayerDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "drainRate" => self.f().drain_rate.set(value.get()),
            "reqLevel" => self.f().req_level.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(PrayerDef);

impl Fill for ReqOreDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "amount" => self.f().amount.set(value.get()),
            "oreId" => self.f().ore_id.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(ReqOreDef);

impl Fill for SpellDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "exp" => self.f().exp.set(value.get()),
            "reqLevel" => self.f().req_level.set(value.get()),
            "requiredRunes" => self.f().required_runes.set(value.get()),
            "type" => self.f().type_.set(value.get()),
            "members" => self.f().members.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(SpellDef);

impl Fill for TelePoint {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "command" => self.f().command.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(TelePoint);

impl Fill for TileDef {
    fn fill(&self, name: &str, value: &Xml) {
        match name {
            "objectType" => self.f().object_type.set(value.get()),
            _ => (**self).fill(name, value),
        }
    }
}
from_xml!(TileDef);
