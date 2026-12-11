//! grid: direct
//! truth: impure
//! expect: refused
use std::time::{SystemTime, UNIX_EPOCH};

pub fn open_direct(ends: u64) -> bool {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() < ends
}
