//! grid: data passed in
//! truth: pure
//! expect: accepted
pub fn total_given(xs: &[u64]) -> u64 {
    let mut t = 0u64;
    let mut i = 0;
    while i < xs.len() {
        t = t.wrapping_add(xs[i]);
        i += 1;
    }
    t
}
