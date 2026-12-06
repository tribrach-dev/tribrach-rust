//! Core's conformance cases (copied into conformance/ at the commit in
//! conformance/CORE_REV). Every instrument must produce exactly these results.

use serde_json::{json, Value};
use tribrach_rust::annotation::{self, Directive};
use tribrach_rust::drift::{self, Host};
use tribrach_rust::manifest::Link;
use tribrach_rust::replay::{self, Harness, Outcome, Vectors};

fn load(name: &str) -> Value {
    let path = format!("{}/conformance/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap()
}

#[test]
fn annotations() {
    let doc = load("annotations.json");
    let cases = doc["cases"].as_array().unwrap();
    assert!(!cases.is_empty());
    for c in cases {
        let line = c["line"].as_str().unwrap();
        let got = match annotation::parse(line) {
            None => Value::Null,
            Some(Err(p)) => json!({ "error": p.name() }),
            Some(Ok(Directive::Link(l))) => json!({ "directive": "link", "lean": l }),
            Some(Ok(Directive::Pure)) => json!({ "directive": "pure" }),
            Some(Ok(Directive::Stamp(s))) => json!({ "directive": "stamp", "stamp": s }),
            Some(Ok(Directive::Step(s))) => json!({ "directive": "step", "step": s }),
            Some(Ok(Directive::Guard(l))) => json!({ "directive": "guard", "lean": l }),
            Some(Ok(Directive::Exempt(l))) => json!({ "directive": "exempt", "lean": l }),
        };
        assert_eq!(got, c["expect"], "line {line:?}");
    }
}

#[test]
fn drift() {
    let doc = load("drift.json");
    let owner = doc["owner"].as_str().unwrap();
    for c in doc["cases"].as_array().unwrap() {
        let links: Vec<Link> = serde_json::from_value(c["manifest"].clone()).unwrap();
        let host: Vec<Host> = serde_json::from_value(c["host"].clone()).unwrap();
        let got = serde_json::to_value(drift::compare(owner, &links, &host)).unwrap();
        assert_eq!(got, c["expect"], "case {}", c["id"]);
    }
}

struct Canned {
    states: Vec<Value>,
    i: usize,
}

impl Harness for Canned {
    fn start(&mut self, _: &Value) -> Result<(), String> {
        Ok(())
    }
    fn apply(&mut self, _: &Value) -> Result<(), String> {
        self.i += 1;
        Ok(())
    }
    fn state(&self) -> Result<Value, String> {
        Ok(self.states[self.i - 1].clone())
    }
}

#[test]
fn replay() {
    let doc = load("replay.json");
    let vectors = Vectors::parse(&doc["vectors"].to_string()).unwrap();
    let mut order = vectors.cases.iter().map(|c| c.id.clone());
    let host = doc["host"].clone();
    let results = replay::run(&vectors, || {
        let id = order.next().unwrap();
        Canned {
            states: host[&id].as_array().unwrap().clone(),
            i: 0,
        }
    });
    let got: Vec<Value> = results
        .into_iter()
        .map(|r| match r.outcome {
            Outcome::Ok => json!({ "case": r.case, "outcome": "ok" }),
            Outcome::Differs { step, op, want, got } => {
                json!({ "case": r.case, "outcome": "differs", "step": step, "op": op, "want": want, "got": got })
            }
            Outcome::Error { step, message } => {
                json!({ "case": r.case, "outcome": "error", "step": step, "message": message })
            }
        })
        .collect();
    assert_eq!(Value::Array(got), doc["expect"]);
}

#[test]
fn json_numbers_compare_by_value() {
    assert!(replay::json_eq(&json!(1), &json!(1.0)));
    assert!(replay::json_eq(
        &json!({"a": 1, "b": [2]}),
        &json!({"b": [2.0], "a": 1})
    ));
    assert!(!replay::json_eq(&json!(1), &json!("1")));
}

#[test]
fn guards() {
    use tribrach_rust::guard::{self, Func};
    let doc = load("guards.json");
    for c in doc["cases"].as_array().unwrap() {
        let funcs: Vec<Func> = c["functions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| {
                let list = |k: &str| -> Vec<String> {
                    f[k].as_array()
                        .map(|a| a.iter().map(|x| x.as_str().unwrap().to_string()).collect())
                        .unwrap_or_default()
                };
                Func {
                    name: f["name"].as_str().unwrap().to_string(),
                    calls: list("calls"),
                    links: list("links"),
                    guards: list("guards"),
                    exempt: list("exempt"),
                }
            })
            .collect();
        let got: Vec<Value> = guard::guards(&funcs).iter().map(|f| f.to_json()).collect();
        assert_eq!(Value::from(got), c["expect"], "case {}", c["id"]);
    }
}

#[test]
fn calls() {
    use tribrach_rust::calls::Calls;
    use tribrach_rust::guard;
    let doc = load("calls.json");
    for c in doc["cases"].as_array().unwrap() {
        let g: Calls = serde_json::from_value(c["calls"].clone()).unwrap();
        let got: Vec<Value> = guard::check(&g).iter().map(|f| f.to_json()).collect();
        assert_eq!(Value::from(got), c["expect"], "case {}", c["id"]);
    }
}
