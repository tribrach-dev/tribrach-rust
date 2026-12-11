//! grid: reading a file
//! truth: impure
//! expect: refused
pub fn size(path: &str) -> usize {
    std::fs::read_to_string(path).map(|s| s.len()).unwrap_or(0)
}
