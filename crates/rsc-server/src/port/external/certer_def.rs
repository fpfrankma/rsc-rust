// Translated from com.openrsc.server.external.CerterDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub CerterDef(CerterDefFields): Obj, "com.openrsc.server.external.CerterDef" [] {
        certs: Array<CertDef>,
        type_: Str,
    }
    methods {
    }
}

impl CerterDef {
    pub fn get_cert_id(&self, index: i32) -> i32 {
        if index < 0 || index >= self.f().certs.get().len() {
            return -1;
        }
        return self.f().certs.get().at(index).get_cert_id();
    }
    pub fn get_cert_names(&self) -> Array<Str> {
        let names: Array<Str> = Array::<Str>::new(self.f().certs.get().len());
        {
            let mut i: i32 = 0;
            while i < self.f().certs.get().len() {
                names.set(i, self.f().certs.get().at(i).get_name());
                i += 1;
            }
        }
        return names.clone();
    }
    pub fn get_from_cert_opts(&self) -> Array<Str> {
        let opts: Array<Str> = Array::<Str>::new(self.f().certs.get().len());
        {
            let mut i: i32 = 0;
            while i < self.f().certs.get().len() {
                opts.set(i, self.f().certs.get().at(i).get_from_cert_opt());
                i += 1;
            }
        }
        return opts.clone();
    }
    pub fn get_to_cert_opts(&self) -> Array<Str> {
        let opts: Array<Str> = Array::<Str>::new(self.f().certs.get().len());
        {
            let mut i: i32 = 0;
            while i < self.f().certs.get().len() {
                opts.set(i, self.f().certs.get().at(i).get_to_cert_opt());
                i += 1;
            }
        }
        return opts.clone();
    }
    pub fn get_item_id(&self, index: i32) -> i32 {
        if index < 0 || index >= self.f().certs.get().len() {
            return -1;
        }
        return self.f().certs.get().at(index).get_item_id();
    }
    pub fn get_type(&self) -> Str {
        return self.f().type_.get();
    }
}
