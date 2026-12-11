//! grid: lazily set static
//! truth: impure
//! expect: refused
use std::sync::OnceLock;

static START: OnceLock<u64> = OnceLock::new();

pub fn start(n: u64) -> u64 {
    *START.get_or_init(|| n)
}
