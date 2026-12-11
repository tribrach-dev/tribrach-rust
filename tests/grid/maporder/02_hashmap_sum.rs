//! grid: order-free map loop
//! truth: pure
//! expect: refused
use std::collections::HashMap;

pub fn total(m: &HashMap<u64, u64>) -> u64 {
    let mut t = 0u64;
    for v in m.values() {
        t = t.wrapping_add(*v);
    }
    t
}
