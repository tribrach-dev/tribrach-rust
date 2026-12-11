//! grid: printing on one branch
//! truth: impure
//! expect: refused
pub fn checked_div(a: u64, b: u64) -> u64 {
    if b == 0 {
        eprintln!("divide by zero");
        return 0;
    }
    a / b
}
