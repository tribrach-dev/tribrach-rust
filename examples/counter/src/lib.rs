//! The bounded counter from Tribrach core's example (`examples/counter`),
//! written by hand in safe Rust. `lean/` proves `counter_step` equals
//! `Counter.counterStep` for every input; `tests/replay.rs` replays core's
//! vectors against it.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Op {
    Incr,
    Reset,
}

/// Applies one operation, never going above `max`.
//tribrach:link Counter.counterStep
//tribrach:stamp c5f9ea973150248a
pub fn counter_step(max: u64, op: Op, n: u64) -> u64 {
    match op {
        Op::Reset => 0,
        Op::Incr => {
            if n < max {
                n + 1
            } else {
                n
            }
        }
    }
}

/// A deliberately wrong counter (`<=` for `<`), not linked. `lean/` proves it
/// differs from the model: one `incr` at `max` takes it past `max`.
pub fn counter_step_off_by_one(max: u64, op: Op, n: u64) -> u64 {
    match op {
        Op::Reset => 0,
        Op::Incr => {
            if n <= max && n < u64::MAX {
                n + 1
            } else {
                n
            }
        }
    }
}
