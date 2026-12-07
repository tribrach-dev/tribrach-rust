//! Replays core's refund vectors (examples/rule-conflicts,
//! exported/refunds.vectors.json): four stories plus one case for each of the
//! 128 states and operations, so passing them all means `step` agrees with
//! `Refunds.agreedStep` everywhere.

use refunds_rs::{step, Op, Payment};
use serde_json::{json, Value};
use tribrach_rust::replay::{self, assert_vectors, op_name, Harness, Outcome, Vectors};

const VECTORS: &str = "testdata/refunds.vectors.json";

struct Host {
    step: fn(Op, Payment) -> Payment,
    p: Payment,
}

fn flag(s: &Value, k: &str) -> Result<bool, String> {
    s[k].as_bool().ok_or(format!("state has no boolean {k}"))
}

impl Harness for Host {
    fn start(&mut self, s: &Value) -> Result<(), String> {
        self.p = Payment {
            paid: flag(s, "paid")?,
            in_window: flag(s, "inWindow")?,
            settled: flag(s, "settled")?,
            reversed: flag(s, "reversed")?,
            credited: flag(s, "credited")?,
        };
        Ok(())
    }
    fn apply(&mut self, op: &Value) -> Result<(), String> {
        let op = match op_name(op) {
            Some("pay") => Op::Pay,
            Some("settle") => Op::Settle,
            Some("closeWindow") => Op::CloseWindow,
            Some("refund") => Op::Refund,
            other => return Err(format!("unknown operation {other:?}")),
        };
        self.p = (self.step)(op, self.p);
        Ok(())
    }
    fn state(&self) -> Result<Value, String> {
        let p = self.p;
        Ok(json!({"paid": p.paid, "inWindow": p.in_window, "settled": p.settled,
                  "reversed": p.reversed, "credited": p.credited}))
    }
}

#[test]
fn matches_the_agreed_decision_everywhere() {
    assert_vectors(VECTORS, || Host { step, p: Payment::NONE });
}

/// The decision before the rules were fixed: a refund in the window always
/// reverses, settled or not. Replay catches it at the settled refund.
fn reverses_settled(op: Op, p: Payment) -> Payment {
    match op {
        Op::Refund if p.paid && !p.reversed && !p.credited && p.in_window => Payment { reversed: true, ..p },
        _ => step(op, p),
    }
}

#[test]
fn reversing_a_settled_payment_is_caught() {
    let v = Vectors::read(std::path::Path::new(VECTORS)).unwrap();
    let r = replay::run(&v, || Host {
        step: reverses_settled,
        p: Payment::NONE,
    });
    let failed: Vec<&str> = r
        .iter()
        .filter(|c| !matches!(c.outcome, Outcome::Ok))
        .map(|c| c.case.as_str())
        .collect();
    assert!(failed.contains(&"refund-after-settlement-is-a-credit"), "{failed:?}");
}
