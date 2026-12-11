//! grid: sequential loop
//! truth: pure
//! expect: accepted
pub fn sum_to(n: u64) -> u64 {
    let mut t = 0u64;
    let mut i = 0u64;
    while i < n {
        t = t.wrapping_add(i);
        i += 1;
    }
    t
}
