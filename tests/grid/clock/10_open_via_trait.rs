//! grid: interface (generic trait bound), pure implementation
//! truth: pure
//! expect: accepted
pub trait Clock {
    fn now(&self) -> u64;
}

pub struct Fixed {
    pub at: u64,
}

impl Clock for Fixed {
    fn now(&self) -> u64 {
        self.at
    }
}

pub fn open_via_trait<C: Clock>(ends: u64, c: &C) -> bool {
    c.now() < ends
}

pub fn check_out_at(ends: u64, at: u64) -> bool {
    open_via_trait(ends, &Fixed { at })
}
