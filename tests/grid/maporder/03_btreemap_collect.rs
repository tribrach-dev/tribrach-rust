//! grid: ordered map
//! truth: pure
//! expect: refused
use std::collections::BTreeMap;

pub fn keys(m: &BTreeMap<u64, u64>) -> Vec<u64> {
    m.keys().copied().collect()
}
