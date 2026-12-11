//! grid: channel
//! truth: impure
//! expect: refused
use std::sync::mpsc;

pub fn relay(n: u64) -> u64 {
    let (tx, rx) = mpsc::channel();
    tx.send(n).unwrap();
    rx.recv().unwrap()
}
