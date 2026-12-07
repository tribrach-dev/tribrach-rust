//! The refund desk: looks a payment up, asks the agreed decision what
//! happens, and moves money only as it says.

use crate::card::Network;
use crate::{step, Op, Payment};

#[derive(Debug)]
pub struct Desk {
    pub payments: Vec<Payment>,
    pub network: Network,
}

// No Default impl: Vec's is opaque to Aeneas.
#[allow(clippy::new_without_default)]
impl Desk {
    pub fn new() -> Desk {
        Desk {
            payments: Vec::new(),
            network: Network::new(),
        }
    }

    /// Applies one operation to payment `id`. A refund moves money exactly
    /// when the decision turns it into a reversal or a credit.
    pub fn apply(&mut self, id: usize, op: Op) {
        let before = self.payments[id];
        let after = step(op, before);
        if after.reversed && !before.reversed {
            self.network.reverse(id);
        }
        if after.credited && !before.credited {
            self.network.credit(id);
        }
        self.payments[id] = after;
    }

    /// Opens a new, unpaid payment and returns its id.
    pub fn open(&mut self) -> usize {
        self.payments.push(Payment::NONE);
        self.payments.len() - 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::Movement;

    #[test]
    fn a_settled_refund_is_a_credit_and_only_once() {
        let mut d = Desk::new();
        let id = d.open();
        for op in [Op::Pay, Op::Settle, Op::Refund, Op::Refund] {
            d.apply(id, op);
        }
        assert_eq!(d.network.sent, vec![Movement::Credit(id)]);
    }

    #[test]
    fn no_refund_after_the_window() {
        let mut d = Desk::new();
        let id = d.open();
        for op in [Op::Pay, Op::CloseWindow, Op::Refund] {
            d.apply(id, op);
        }
        assert!(d.network.sent.is_empty());
    }
}
