//! grid: generic helper
//! truth: impure
//! expect: refused
use std::time::{SystemTime, UNIX_EPOCH};

fn stamp_of<T>(_: T) -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()
}

pub fn open_generic(ends: u64) -> bool {
    stamp_of(ends) < ends
}
