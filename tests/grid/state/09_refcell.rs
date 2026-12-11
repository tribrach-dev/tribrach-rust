//! grid: RefCell write behind a shared reference
//! truth: impure
//! expect: refused
use std::cell::RefCell;

pub fn push(log: &RefCell<Vec<u64>>, n: u64) -> usize {
    log.borrow_mut().push(n);
    log.borrow().len()
}
