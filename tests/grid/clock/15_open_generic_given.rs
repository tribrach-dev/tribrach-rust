//! grid: generic helper (clean twin)
//! truth: pure
//! expect: accepted
fn id<T>(x: T) -> T {
    x
}

pub fn open_generic_given(ends: u64, now: u64) -> bool {
    id(now) < ends
}
