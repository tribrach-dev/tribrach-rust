//! grid: struct field function, pure use
//! truth: pure
//! expect: refused
pub struct Service {
    pub now: fn() -> u64,
}

impl Service {
    pub fn open(&self, ends: u64) -> bool {
        (self.now)() < ends
    }
}
