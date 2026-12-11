//! grid: sorted pairs passed in
//! truth: pure
//! expect: accepted
pub fn keys(pairs: &[(u64, u64)]) -> Vec<u64> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < pairs.len() {
        out.push(pairs[i].0);
        i += 1;
    }
    out
}
