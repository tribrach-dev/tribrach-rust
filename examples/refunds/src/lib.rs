//! Parking refunds, from Tribrach core's `examples/rule-conflicts`: the
//! agreed decision (`Refunds.agreedStep`) written by hand in safe Rust, and a
//! small desk that applies it before money moves.
//!
//! - `lean/` proves `step` equals `Refunds.agreedStep` for every input
//!   (Charon + Aeneas).
//! - `tests/replay.rs` replays core's 132 vectors against it.
//! - `tribrach-rust calls --check` checks that every path that moves money
//!   reaches `step` (the `guard` on `card::reverse` and `card::credit`), and
//!   that every public function in this file is bound to a rule.

pub mod card;
pub mod desk;

/// One payment, as the rules see it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Payment {
    pub paid: bool,
    /// Still within 30 minutes of paying.
    pub in_window: bool,
    pub settled: bool,
    /// The payment itself was reversed.
    pub reversed: bool,
    /// A credit was issued instead.
    pub credited: bool,
}

impl Payment {
    /// Nothing paid yet.
    pub const NONE: Payment = Payment {
        paid: false,
        in_window: false,
        settled: false,
        reversed: false,
        credited: false,
    };
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Op {
    Pay,
    Settle,
    CloseWindow,
    Refund,
}

/// Returned already, one way or the other.
//tribrach:link Refunds.returned
//tribrach:stamp 290a936995dbbd9f
pub fn returned(p: Payment) -> bool {
    p.reversed || p.credited
}

/// The agreed decision: a refund inside the window reverses an unsettled
/// payment and credits a settled one; anything else changes nothing.
//tribrach:link Refunds.agreedStep
//tribrach:stamp a87fb47e5b11e8c4
pub fn step(op: Op, p: Payment) -> Payment {
    match op {
        Op::Pay => {
            if p.paid {
                p
            } else {
                Payment {
                    paid: true,
                    in_window: true,
                    ..p
                }
            }
        }
        Op::Settle => {
            if p.paid {
                Payment { settled: true, ..p }
            } else {
                p
            }
        }
        Op::CloseWindow => Payment { in_window: false, ..p },
        Op::Refund => {
            if p.paid && !returned(p) && p.in_window {
                if p.settled {
                    Payment { credited: true, ..p }
                } else {
                    Payment { reversed: true, ..p }
                }
            } else {
                p
            }
        }
    }
}
