//! grid: global set from the clock
//! truth: impure
//! expect: refused
use std::sync::OnceLock;
use std::time::SystemTime;

static STARTED: OnceLock<SystemTime> = OnceLock::new();

pub fn open_since_start(ends: SystemTime) -> bool {
    *STARTED.get_or_init(SystemTime::now) < ends
}
