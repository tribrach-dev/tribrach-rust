//! grid: aliased import
//! truth: impure
//! expect: refused
use std::time::SystemTime as Clock;
use std::time::UNIX_EPOCH;

pub fn open_aliased(ends: u64) -> bool {
    Clock::now().duration_since(UNIX_EPOCH).unwrap().as_secs() < ends
}
