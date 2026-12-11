//! grid: method on a value
//! truth: impure
//! expect: refused
use std::time::{SystemTime, UNIX_EPOCH};

pub struct Booking {
    pub ends: u64,
}

impl Booking {
    fn is_open_now(&self) -> bool {
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() < self.ends
    }
}

pub fn open_method(b: &Booking) -> bool {
    b.is_open_now()
}
