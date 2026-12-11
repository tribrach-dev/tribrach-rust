//! grid: function value
//! truth: impure
//! expect: refused
use std::time::SystemTime;

pub fn open_via_value(ends: SystemTime) -> bool {
    let f: fn() -> SystemTime = SystemTime::now;
    f() < ends
}
