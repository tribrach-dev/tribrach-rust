//! grid: write through a shared Cell
//! truth: impure
//! expect: refused
use std::cell::Cell;

// The signature takes &Cell, a shared reference, but the call writes.
pub fn bump(c: &Cell<u64>) -> u64 {
    c.set(c.get() + 1);
    c.get()
}
