//! grid: interface (generic trait bound), clock implementation
//! truth: impure
//! expect: refused
use std::time::{SystemTime, UNIX_EPOCH};

pub trait Clock {
    fn now(&self) -> u64;
}

pub struct Wall;

impl Clock for Wall {
    fn now(&self) -> u64 {
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()
    }
}

pub fn open_via_trait<C: Clock>(ends: u64, c: &C) -> bool {
    c.now() < ends
}

pub fn check_out(ends: u64) -> bool {
    open_via_trait(ends, &Wall)
}
