//! The card network. Moving money back is guarded: every caller must reach
//! the agreed decision (`crate::step`) first.

/// What the network was asked to do, in order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Movement {
    Reversal(usize),
    Credit(usize),
}

#[derive(Debug)]
pub struct Network {
    pub sent: Vec<Movement>,
}

// No Default impl: Vec's is opaque to Aeneas.
#[allow(clippy::new_without_default)]
impl Network {
    pub fn new() -> Network {
        Network { sent: Vec::new() }
    }

    /// Reverses payment `id` at the card network.
    //tribrach:guard Refunds.agreedStep
    pub fn reverse(&mut self, id: usize) {
        self.sent.push(Movement::Reversal(id));
    }

    /// Issues a credit for payment `id`.
    //tribrach:guard Refunds.agreedStep
    pub fn credit(&mut self, id: usize) {
        self.sent.push(Movement::Credit(id));
    }
}
