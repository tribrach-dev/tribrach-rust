//! grid: thread-local cell
//! truth: impure
//! expect: refused
use std::cell::Cell;

thread_local! {
    static SEEN: Cell<u64> = Cell::new(0);
}

pub fn seen() -> u64 {
    SEEN.with(|s| {
        s.set(s.get() + 1);
        s.get()
    })
}
