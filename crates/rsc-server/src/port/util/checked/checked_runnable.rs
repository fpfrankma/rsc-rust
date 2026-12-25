// Translated from com.openrsc.server.util.checked.CheckedRunnable by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub CheckedRunnable "com.openrsc.server.util.checked.CheckedRunnable" [] }

impl CheckedRunnable {
    pub fn run(&self) {
        match self.find::<fn(&Obj)>(CHECKED_RUNNABLE_RUN) {
            Some(found) => found(self.obj_ref()),
            None => missing("util.checked.CheckedRunnable.run()"),
        }
    }
}
