//! grid: closure
//! truth: impure
//! expect: refused
use std::time::{SystemTime, UNIX_EPOCH};

pub fn open_closure(ends: u64) -> bool {
    let now = || SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    now() < ends
}
