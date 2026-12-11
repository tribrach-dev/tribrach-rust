//! grid: map iteration into a list
//! truth: impure
//! expect: refused
use std::collections::HashMap;

pub fn keys(m: &HashMap<u64, u64>) -> Vec<u64> {
    m.keys().copied().collect()
}
