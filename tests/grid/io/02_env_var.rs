//! grid: environment variable
//! truth: impure
//! expect: refused
pub fn limit() -> usize {
    std::env::var("LIMIT").map(|s| s.len()).unwrap_or(0)
}
