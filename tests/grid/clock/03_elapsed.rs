//! grid: other clock functions
//! truth: impure
//! expect: refused
use std::time::Instant;

pub fn elapsed(start: Instant) -> bool {
    start.elapsed().as_secs() > 60
}
