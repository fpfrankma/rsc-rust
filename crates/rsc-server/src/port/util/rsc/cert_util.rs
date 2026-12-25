// Translated from com.openrsc.server.util.rsc.CertUtil by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub CertUtil(CertUtilFields): Obj, "com.openrsc.server.util.rsc.CertUtil" [] {
    }
    methods {
    }
}

impl CertUtil {
    pub fn is_cert(catalog_id: i32) -> bool {
        let cert_ids: Array<i32> = arr!([ItemId::IRON_ORE_CERTIFICATE.id(), ItemId::COAL_CERTIFICATE.id(), ItemId::MITHRIL_ORE_CERTIFICATE.id(), ItemId::SILVER_CERTIFICATE.id(), ItemId::GOLD_CERTIFICATE.id(), ItemId::IRON_BAR_CERTIFICATE.id(), ItemId::STEEL_BAR_CERTIFICATE.id(), ItemId::MITHRIL_BAR_CERTIFICATE.id(), ItemId::SILVER_BAR_CERTIFICATE.id(), ItemId::GOLD_BAR_CERTIFICATE.id(), ItemId::LOBSTER_CERTIFICATE.id(), ItemId::RAW_LOBSTER_CERTIFICATE.id(), ItemId::SWORDFISH_CERTIFICATE.id(), ItemId::RAW_SWORDFISH_CERTIFICATE.id(), ItemId::BASS_CERTIFICATE.id(), ItemId::RAW_BASS_CERTIFICATE.id(), ItemId::SHARK_CERTIFICATE.id(), ItemId::RAW_SHARK_CERTIFICATE.id(), ItemId::YEW_LOGS_CERTIFICATE.id(), ItemId::MAPLE_LOGS_CERTIFICATE.id(), ItemId::WILLOW_LOGS_CERTIFICATE.id(), ItemId::DRAGON_BONE_CERTIFICATE.id(), ItemId::LIMPWURT_ROOT_CERTIFICATE.id(), ItemId::PRAYER_POTION_CERTIFICATE.id(), ItemId::SUPER_ATTACK_POTION_CERTIFICATE.id(), ItemId::SUPER_DEFENSE_POTION_CERTIFICATE.id(), ItemId::SUPER_STRENGTH_POTION_CERTIFICATE.id()]);
        return DataConversions::in_array(&cert_ids, catalog_id);
    }
}
