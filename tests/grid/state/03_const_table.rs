//! grid: const table
//! truth: pure
//! expect: accepted
const RATES: [u64; 3] = [3, 5, 8];

pub fn rate(kind: usize) -> u64 {
    if kind < 3 { RATES[kind] } else { 0 }
}
