//! Replays core's counter vectors (max = 3) against `counter_step`.
//! testdata/ holds core's exported files from examples/export-formats.

use counter_rs::{counter_step, counter_step_off_by_one, Op};
use serde_json::Value;
use tribrach_rust::replay::{self, assert_vectors, op_name, Harness, Outcome, Vectors};

struct Counter {
    step: fn(u64, Op, u64) -> u64,
    n: u64,
}

impl Harness for Counter {
    fn start(&mut self, s: &Value) -> Result<(), String> {
        self.n = s.as_u64().ok_or("start state is not a natural number")?;
        Ok(())
    }
    fn apply(&mut self, op: &Value) -> Result<(), String> {
        let op = match op_name(op) {
            Some("incr") => Op::Incr,
            Some("reset") => Op::Reset,
            other => return Err(format!("unknown operation {other:?}")),
        };
        self.n = (self.step)(3, op, self.n);
        Ok(())
    }
    fn state(&self) -> Result<Value, String> {
        Ok(Value::from(self.n))
    }
}

#[test]
fn matches_model() {
    assert_vectors("testdata/counter.vectors.json", || Counter {
        step: counter_step,
        n: 0,
    });
}

/// One case per valid state and operation: passing them all means
/// `counter_step` agrees with the model on its whole domain for max = 3.
#[test]
fn matches_model_on_every_input() {
    assert_vectors("testdata/counter.all.vectors.json", || Counter {
        step: counter_step,
        n: 0,
    });
}

/// The wrong counter fails the same vectors, at `incr` from 3.
#[test]
fn off_by_one_is_caught() {
    let v = Vectors::read(std::path::Path::new("testdata/counter.vectors.json")).unwrap();
    let r = replay::run(&v, || Counter {
        step: counter_step_off_by_one,
        n: 0,
    });
    assert_eq!(
        r[0].outcome,
        Outcome::Differs {
            step: 4,
            op: serde_json::json!({"op": "incr"}),
            want: 3.into(),
            got: 4.into()
        }
    );
}
