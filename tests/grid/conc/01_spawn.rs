//! grid: thread
//! truth: impure
//! expect: refused
pub fn twice(n: u64) -> u64 {
    std::thread::spawn(move || n * 2).join().unwrap()
}
