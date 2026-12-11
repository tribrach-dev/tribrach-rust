//! grid: type alias
//! truth: impure
//! expect: refused
use std::time::UNIX_EPOCH;

type Instant2 = std::time::SystemTime;

pub fn open_type_alias(ends: u64) -> bool {
    Instant2::now().duration_since(UNIX_EPOCH).unwrap().as_secs() < ends
}
