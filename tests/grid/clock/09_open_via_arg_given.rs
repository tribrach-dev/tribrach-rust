//! grid: function value as argument (clean twin)
//! truth: pure
//! expect: refused
pub fn before(now: fn() -> u64, t: u64) -> bool {
    now() < t
}

fn seven() -> u64 {
    7
}

pub fn open_via_arg_given(ends: u64) -> bool {
    before(seven, ends)
}
