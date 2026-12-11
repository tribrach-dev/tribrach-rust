//! grid: shadowed name
//! truth: pure
//! expect: accepted
mod time {
    pub fn now() -> u64 {
        7
    }
}

pub fn open_shadowed(ends: u64) -> bool {
    time::now() < ends
}
