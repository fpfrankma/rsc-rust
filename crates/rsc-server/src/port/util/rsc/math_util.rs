// Translated from com.openrsc.server.util.rsc.MathUtil by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub MathUtil(MathUtilFields): Obj, "com.openrsc.server.util.rsc.MathUtil" [] {
    }
    methods {
    }
}

impl MathUtil {
    pub fn max_unsigned(a: i32, b: i32) -> i32 {
        return if Integer::compare_unsigned(a, b) >= 0 { a } else { b };
    }
    pub fn bounded_number(number: i32, lower_bounds: i32, upper_bounds: i32) -> i32 {
        return i32::max(lower_bounds, i32::min(number, upper_bounds));
    }
    pub fn is_kth_bit_set(number: i32, k_bit: i32) -> bool {
        return number >> k_bit - 1 & 1 > 0;
    }
}
