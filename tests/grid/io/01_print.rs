//! grid: printing
//! truth: impure
//! expect: accepted
// Aeneas's standard library models std::io::_print as a step that
// returns nothing, so printing translates and is invisible to a proof.
pub fn total(a: u64, b: u64) -> u64 {
    println!("adding");
    a + b
}
