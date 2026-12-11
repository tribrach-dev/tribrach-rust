//! grid: first element of a set
//! truth: impure
//! expect: refused
use std::collections::HashSet;

pub fn any(s: &HashSet<u64>) -> u64 {
    s.iter().next().copied().unwrap_or(0)
}
