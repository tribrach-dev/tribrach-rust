//! grid: closure (clean twin)
//! truth: pure
//! expect: accepted
pub fn open_closure_given(ends: u64, now: u64) -> bool {
    let before = |t: u64| now < t;
    before(ends)
}
