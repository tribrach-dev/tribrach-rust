//! grid: command-line arguments
//! truth: impure
//! expect: refused
pub fn arg_count() -> usize {
    std::env::args().count()
}
