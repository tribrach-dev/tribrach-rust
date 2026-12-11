//! grid: pure loop over a slice (plain code, for scale)
//! truth: pure
//! expect: accepted
pub fn open_count(ends: &[u64], now: u64) -> u32 {
    let mut n = 0;
    let mut i = 0;
    while i < ends.len() {
        if now < ends[i] {
            n += 1;
        }
        i += 1;
    }
    n
}
