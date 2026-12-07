//! One rule, every path: the findings for a `tribrach.calls.v1` call graph
//! (core: guards.json over abstract functions, calls.json over call graphs).

use crate::annotation::{self, Directive};
use crate::calls::Calls;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

/// A function as guards.json describes it.
#[derive(Debug, Clone, Default)]
pub struct Func {
    pub name: String,
    pub calls: Vec<String>,
    pub links: Vec<String>,
    pub guards: Vec<String>,
    pub exempt: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Finding {
    BadAnnotation {
        function: String,
        text: String,
        error: String,
    },
    DuplicateId {
        function: String,
    },
    ExemptUnused {
        caller: String,
        lean: String,
    },
    NoPredicate {
        lean: String,
    },
    NotFollowed {
        caller: String,
        count: usize,
    },
    UnboundPublic {
        function: String,
        file: String,
    },
    Unguarded {
        caller: String,
        source: String,
        lean: String,
    },
}

impl Finding {
    pub fn code(&self) -> &'static str {
        match self {
            Finding::BadAnnotation { .. } => "bad-annotation",
            Finding::DuplicateId { .. } => "duplicate-id",
            Finding::ExemptUnused { .. } => "exempt-unused",
            Finding::NoPredicate { .. } => "no-predicate",
            Finding::NotFollowed { .. } => "not-followed",
            Finding::UnboundPublic { .. } => "unbound-public",
            Finding::Unguarded { .. } => "unguarded",
        }
    }

    /// The finding as core's cases write it.
    pub fn to_json(&self) -> Value {
        match self {
            Finding::BadAnnotation { function, text, error } => {
                json!({"code": "bad-annotation", "function": function, "text": text, "error": error})
            }
            Finding::DuplicateId { function } => json!({"code": "duplicate-id", "function": function}),
            Finding::ExemptUnused { caller, lean } => json!({"code": "exempt-unused", "caller": caller, "lean": lean}),
            Finding::NoPredicate { lean } => json!({"code": "no-predicate", "lean": lean}),
            Finding::NotFollowed { caller, count } => json!({"code": "not-followed", "caller": caller, "count": count}),
            Finding::UnboundPublic { function, file } => {
                json!({"code": "unbound-public", "function": function, "file": file})
            }
            Finding::Unguarded { caller, source, lean } => {
                json!({"code": "unguarded", "caller": caller, "source": source, "lean": lean})
            }
        }
    }

    fn sort_key(&self) -> (&'static str, String, String, String, String) {
        let s = |x: &str| x.to_string();
        match self {
            Finding::BadAnnotation { function, text, .. } => (self.code(), s(function), s(""), s(""), s(text)),
            Finding::DuplicateId { function } => (self.code(), s(function), s(""), s(""), s("")),
            Finding::ExemptUnused { caller, lean } => (self.code(), s(caller), s(""), s(lean), s("")),
            Finding::NoPredicate { lean } => (self.code(), s(""), s(""), s(lean), s("")),
            Finding::NotFollowed { caller, .. } => (self.code(), s(caller), s(""), s(""), s("")),
            Finding::UnboundPublic { function, .. } => (self.code(), s(function), s(""), s(""), s("")),
            Finding::Unguarded { caller, source, lean } => (self.code(), s(caller), s(source), s(lean), s("")),
        }
    }
}

fn reaches(by: &BTreeMap<&str, &Func>, calls: &[String]) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut todo: Vec<&str> = calls.iter().map(String::as_str).collect();
    let mut out = BTreeSet::new();
    while let Some(n) = todo.pop() {
        let Some(f) = by.get(n) else { continue };
        if !seen.insert(n) {
            continue;
        }
        out.extend(f.links.iter().cloned());
        todo.extend(f.calls.iter().map(String::as_str));
    }
    out
}

/// guards.json: callers of a guarded source must reach a function linked to
/// its rule, be linked, be a guarded wrapper or be exempt.
pub fn guards(functions: &[Func]) -> Vec<Finding> {
    let by: BTreeMap<&str, &Func> = functions.iter().map(|f| (f.name.as_str(), f)).collect();
    let linked: BTreeSet<&String> = functions.iter().flat_map(|f| &f.links).collect();
    let guarded: BTreeSet<&String> = functions.iter().flat_map(|f| &f.guards).collect();
    let mut out: BTreeSet<Finding> = guarded
        .iter()
        .filter(|x| !linked.contains(*x))
        .map(|x| Finding::NoPredicate { lean: (*x).clone() })
        .collect();
    for c in functions {
        let mut ok: BTreeSet<String> = reaches(&by, &c.calls);
        ok.extend(c.links.iter().cloned());
        ok.extend(c.guards.iter().cloned());
        ok.extend(c.exempt.iter().cloned());
        let mut guarded_called = BTreeSet::new();
        for n in &c.calls {
            for x in by.get(n.as_str()).map(|f| f.guards.as_slice()).unwrap_or(&[]) {
                guarded_called.insert(x.clone());
                if !ok.contains(x) {
                    out.insert(Finding::Unguarded {
                        caller: c.name.clone(),
                        source: n.clone(),
                        lean: x.clone(),
                    });
                }
            }
        }
        for x in &c.exempt {
            if !guarded_called.contains(x) {
                out.insert(Finding::ExemptUnused {
                    caller: c.name.clone(),
                    lean: x.clone(),
                });
            }
        }
    }
    sorted(out.into_iter().collect())
}

fn sorted(mut v: Vec<Finding>) -> Vec<Finding> {
    v.sort_by_key(|f| f.sort_key());
    v
}

/// calls.json: the findings for one call graph.
pub fn check(doc: &Calls) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut funcs = Vec::new();
    let mut seen = BTreeSet::new();
    for f in &doc.functions {
        if !seen.insert(f.id.clone()) {
            out.push(Finding::DuplicateId { function: f.id.clone() });
            continue;
        }
        let mut g = Func {
            name: f.id.clone(),
            calls: f.calls.clone(),
            ..Func::default()
        };
        for a in &f.annotations {
            match annotation::parse(&format!("//{}", a.text)) {
                None => {}
                Some(Err(p)) => out.push(Finding::BadAnnotation {
                    function: f.id.clone(),
                    text: a.text.clone(),
                    error: p.name().to_string(),
                }),
                Some(Ok(Directive::Link(l))) => g.links.push(l),
                Some(Ok(Directive::Guard(l))) => g.guards.push(l),
                Some(Ok(Directive::Exempt(l))) => g.exempt.push(l),
                Some(Ok(_)) => {}
            }
        }
        funcs.push(g);
    }
    // Every public function is bound: in a file holding a linked function,
    // each public function is linked or exempt from a rule linked there.
    let by_id: BTreeMap<&str, &Func> = funcs.iter().map(|g| (g.name.as_str(), g)).collect();
    let mut linked_in: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    for f in &doc.functions {
        if let Some(g) = by_id.get(f.id.as_str()) {
            linked_in
                .entry(f.file.as_str())
                .or_default()
                .extend(g.links.iter().cloned());
        }
    }
    let mut surface_exempt: BTreeSet<(String, String)> = BTreeSet::new();
    let mut seen_surface = BTreeSet::new();
    for f in &doc.functions {
        if !seen_surface.insert(f.id.as_str()) || f.public != Some(true) {
            continue;
        }
        let Some(g) = by_id.get(f.id.as_str()) else { continue };
        let rules = linked_in.get(f.file.as_str()).cloned().unwrap_or_default();
        if rules.is_empty() || !g.links.is_empty() {
            continue;
        }
        let used: Vec<&String> = g.exempt.iter().filter(|x| rules.contains(*x)).collect();
        if used.is_empty() {
            out.push(Finding::UnboundPublic {
                function: f.id.clone(),
                file: f.file.clone(),
            });
        } else {
            surface_exempt.extend(used.into_iter().map(|x| (f.id.clone(), x.clone())));
        }
    }
    let found: Vec<Finding> = guards(&funcs)
        .into_iter()
        .filter(|f| !matches!(f, Finding::ExemptUnused { caller, lean } if surface_exempt.contains(&(caller.clone(), lean.clone()))))
        .collect();
    let mut unresolved: BTreeMap<&str, usize> = BTreeMap::new();
    for u in &doc.unresolved {
        *unresolved.entry(u.from.as_str()).or_default() += 1;
    }
    let callers: BTreeSet<&String> = found
        .iter()
        .filter_map(|f| match f {
            Finding::Unguarded { caller, .. } if unresolved.contains_key(caller.as_str()) => Some(caller),
            _ => None,
        })
        .collect();
    for c in callers {
        out.push(Finding::NotFollowed {
            caller: c.clone(),
            count: unresolved[c.as_str()],
        });
    }
    out.extend(found);
    sorted(out)
}
