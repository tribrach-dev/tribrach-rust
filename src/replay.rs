//! Replaying vectors (`tribrach.vectors.v1`) against host code (core:
//! replay.json).
//!
//! A [`Harness`] wraps the Rust implementation. [`run`] applies each case's
//! operations from its start state and compares the host state with the
//! expected state after every step, stopping a case at the first difference.

use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Clone, Deserialize)]
pub struct Vectors {
    pub format: String,
    pub model: String,
    pub cases: Vec<Case>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Case {
    pub id: String,
    pub start: Value,
    pub ops: Vec<Value>,
    pub states: Vec<Value>,
}

impl Vectors {
    pub fn read(path: &std::path::Path) -> Result<Vectors, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Vectors::parse(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn parse(text: &str) -> Result<Vectors, String> {
        let v: Vectors = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if v.format != "tribrach.vectors.v1" {
            return Err(format!("format {:?}, want \"tribrach.vectors.v1\"", v.format));
        }
        for c in &v.cases {
            if c.ops.len() != c.states.len() {
                return Err(format!(
                    "case {}: {} ops but {} states",
                    c.id,
                    c.ops.len(),
                    c.states.len()
                ));
            }
        }
        Ok(v)
    }
}

/// The host implementation under test. `apply` gets the whole operation
/// object (`{"op": name, ...}`); [`op_name`] reads its name.
pub trait Harness {
    fn start(&mut self, state: &Value) -> Result<(), String>;
    fn apply(&mut self, op: &Value) -> Result<(), String>;
    fn state(&self) -> Result<Value, String>;
}

/// The `op` field of an operation object.
pub fn op_name(op: &Value) -> Option<&str> {
    op.get("op").and_then(Value::as_str)
}

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Ok,
    /// The first step (1-based) where the host state differs.
    Differs {
        step: usize,
        op: Value,
        want: Value,
        got: Value,
    },
    /// The harness failed (unknown operation, unreadable state).
    Error {
        step: usize,
        message: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct CaseResult {
    pub case: String,
    pub outcome: Outcome,
}

/// JSON equality: object key order is ignored and numbers compare by value
/// (`1` equals `1.0`).
pub fn json_eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => match (x.as_i64(), y.as_i64(), x.as_u64(), y.as_u64()) {
            (Some(i), Some(j), _, _) => i == j,
            (_, _, Some(i), Some(j)) => i == j,
            _ => x.as_f64() == y.as_f64(),
        },
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| json_eq(p, q)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| json_eq(v, w)))
        }
        _ => a == b,
    }
}

/// Replays every case with a fresh harness from `make`.
pub fn run<H: Harness>(vectors: &Vectors, mut make: impl FnMut() -> H) -> Vec<CaseResult> {
    vectors
        .cases
        .iter()
        .map(|c| CaseResult {
            case: c.id.clone(),
            outcome: run_case(c, &mut make()),
        })
        .collect()
}

fn run_case(c: &Case, h: &mut impl Harness) -> Outcome {
    if let Err(message) = h.start(&c.start) {
        return Outcome::Error { step: 0, message };
    }
    for (i, (op, want)) in c.ops.iter().zip(&c.states).enumerate() {
        let step = i + 1;
        if let Err(message) = h.apply(op) {
            return Outcome::Error { step, message };
        }
        let got = match h.state() {
            Ok(g) => g,
            Err(message) => return Outcome::Error { step, message },
        };
        if !json_eq(&got, want) {
            return Outcome::Differs {
                step,
                op: op.clone(),
                want: want.clone(),
                got,
            };
        }
    }
    Outcome::Ok
}

/// Replays a vectors file in a test and panics with a report naming each
/// failing case, step, operation and both states.
pub fn assert_vectors<H: Harness>(path: impl AsRef<std::path::Path>, make: impl FnMut() -> H) {
    let path = path.as_ref();
    let v = Vectors::read(path).unwrap_or_else(|e| panic!("TRR0400 can't read vectors: {e}"));
    let mut report = Vec::new();
    for r in run(&v, make) {
        match r.outcome {
            Outcome::Ok => {}
            Outcome::Differs { step, op, want, got } => report.push(format!(
                "TRR0401 {} ({}): case {} differs at step {step} after {op}: model {want}, host {got}; \
                 fix the Rust code (or the model), rerun the vectors, then `tribrach-rust stamp`",
                path.display(),
                v.model,
                r.case
            )),
            Outcome::Error { step, message } => report.push(format!(
                "TRR0402 {}: case {} step {step}: {message}",
                path.display(),
                r.case
            )),
        }
    }
    assert!(report.is_empty(), "{}", report.join("\n"));
}
