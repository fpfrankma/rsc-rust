// Translated from com.openrsc.server.util.PidShuffler by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PidShuffler(PidShufflerFields): Obj, "com.openrsc.server.util.PidShuffler" [] {
    }
    methods {
    }
}

impl PidShuffler {
    #[allow(non_snake_case)]
    pub fn random() -> &'static Field<Random> {
        static_field!(Random = null())
    }
    #[allow(non_snake_case)]
    pub fn pidProcessingOrder() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = null())
    }
    pub fn init_() {
        PidShuffler::pidProcessingOrder().set(Array::<i32>::new(EntityList::DEFAULT_CAPACITY));
        {
            let mut i: i32 = 0;
            while i < PidShuffler::pidProcessingOrder().get().len() {
                PidShuffler::pidProcessingOrder().get().set(i, i);
                i += 1;
            }
        }
        PidShuffler::shuffle();
    }
    pub fn shuffle() {
        if PidShuffler::random().get().is_null() {
            PidShuffler::random().set(Random::new());
        }
        {
            let mut i: i32 = PidShuffler::pidProcessingOrder().get().len();
            while i > 1 {
                PidShuffler::swap(&PidShuffler::pidProcessingOrder().get(), i - 1, PidShuffler::random().get().below(i));
                i -= 1;
            }
        }
    }
    pub fn swap(array: &Array<i32>, i: i32, j: i32) {
        let temp: i32 = array.at(i);
        array.set(i, array.at(j));
        array.set(j, temp);
    }
}
