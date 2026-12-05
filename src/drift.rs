//! Comparing host links with the manifest (core: drift.json).

use crate::manifest::Link;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Host {
    pub symbol: String,
    pub lean: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stamp: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    Ok,
    Drift,
    Unstamped,
    Unknown,
    SymbolMismatch,
    Missing,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    pub lean: String,
    pub symbol: String,
    pub outcome: Outcome,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub want: Option<String>,
}

/// One finding per host link and per manifest link nobody annotates,
/// sorted by Lean name, then symbol.
pub fn compare(owner: &str, links: &[Link], host: &[Host]) -> Vec<Finding> {
    let mut mine: BTreeMap<(&str, &str), &Link> = BTreeMap::new();
    let mut symbols: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for l in links.iter().filter(|l| l.owner == owner) {
        mine.insert((&l.lean, &l.symbol), l);
        symbols.entry(&l.lean).or_default().insert(&l.symbol);
    }
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for h in host {
        let key = (h.lean.as_str(), h.symbol.as_str());
        let f = |outcome, want: Option<&str>| Finding {
            lean: h.lean.clone(),
            symbol: h.symbol.clone(),
            outcome,
            want: want.map(str::to_string),
        };
        if let Some(l) = mine.get(&key) {
            seen.insert(key);
            out.push(match &h.stamp {
                None => f(Outcome::Unstamped, Some(&l.stamp)),
                Some(s) if *s != l.stamp => f(Outcome::Drift, Some(&l.stamp)),
                Some(_) => f(Outcome::Ok, None),
            });
        } else if let Some(first) = symbols.get(h.lean.as_str()).and_then(|s| s.iter().next()) {
            out.push(f(Outcome::SymbolMismatch, Some(first)));
        } else {
            out.push(f(Outcome::Unknown, None));
        }
    }
    for (key, l) in &mine {
        if !seen.contains(key) {
            out.push(Finding {
                lean: l.lean.clone(),
                symbol: l.symbol.clone(),
                outcome: Outcome::Missing,
                want: None,
            });
        }
    }
    out.sort_by(|a, b| (&a.lean, &a.symbol).cmp(&(&b.lean, &b.symbol)));
    out
}
