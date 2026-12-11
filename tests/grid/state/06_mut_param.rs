//! grid: write through &mut (in the signature)
//! truth: pure
//! expect: accepted
// The write is in the type: Aeneas returns the new value, so the
// model sees it.
pub fn reset(n: &mut u64) -> u64 {
    let old = *n;
    *n = 0;
    old
}
