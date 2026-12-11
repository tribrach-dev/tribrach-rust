//! grid: lock
//! truth: impure
//! expect: refused
use std::sync::Mutex;

pub fn locked(m: &Mutex<u64>) -> u64 {
    *m.lock().unwrap()
}
