//! grid: address as entropy
//! truth: impure
//! expect: refused
// Stack addresses change from run to run (ASLR).
pub fn salt() -> usize {
    let x = 0u8;
    &x as *const u8 as usize
}
