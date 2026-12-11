//! grid: static mut write
//! truth: impure
//! expect: refused
static mut TOTAL: u64 = 0;

pub fn add(n: u64) -> u64 {
    unsafe {
        TOTAL += n;
        TOTAL
    }
}
