// Translated from com.openrsc.server.external.CertDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub CertDef(CertDefFields): Obj, "com.openrsc.server.external.CertDef" [] {
        cert_id: i32,
        item_id: i32,
        name: Str,
        from_cert_opt: Str,
        to_cert_opt: Str,
    }
    methods {
    }
}

impl CertDef {
    pub fn get_cert_id(&self) -> i32 {
        return self.f().cert_id.get();
    }
    pub fn get_item_id(&self) -> i32 {
        return self.f().item_id.get();
    }
    pub fn get_name(&self) -> Str {
        return self.f().name.get();
    }
    pub fn get_from_cert_opt(&self) -> Str {
        return self.f().from_cert_opt.get();
    }
    pub fn get_to_cert_opt(&self) -> Str {
        return self.f().to_cert_opt.get();
    }
}
