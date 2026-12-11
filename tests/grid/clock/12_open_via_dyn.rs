//! grid: interface (dyn trait), pure use
//! truth: pure
//! expect: refused
pub trait Clock {
    fn now(&self) -> u64;
}

pub fn open_via_dyn(ends: u64, c: &dyn Clock) -> bool {
    c.now() < ends
}
