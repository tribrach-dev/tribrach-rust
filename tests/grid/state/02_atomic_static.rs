//! grid: atomic counter
//! truth: impure
//! expect: refused
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

pub fn next_id() -> u64 {
    NEXT.fetch_add(1, Ordering::Relaxed)
}
