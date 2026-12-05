//! Command tribrach-rust checks a Rust crate against the Lean model.
//!
//!     tribrach-rust check  [--crate dir] [--manifest path]
//!     tribrach-rust stamp  [--crate dir] [--manifest path] [-n]
//!     tribrach-rust aeneas [--crate dir] --lean path [--write]
//!
//! `check` reads the `//tribrach:` directives in the crate and compares the
//! linked functions with the manifest (links and drift). `stamp` writes the
//! manifest's stamp next to each linked function once it has been checked
//! against the model (vectors replayed or the proof rebuilt); with -n it only
//! lists stale stamps. `aeneas` regenerates the crate's Lean with Charon +
//! Aeneas and fails if the committed file differs or contains axioms.
//! Exit codes: 0 clean, 1 findings, 2 usage or I/O errors.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use tribrach_rust::drift::{self, Host, Outcome};
use tribrach_rust::manifest::Manifest;
use tribrach_rust::{aeneas, scan, OWNER};

const USAGE: &str =
    "usage: tribrach-rust check|stamp|aeneas [--crate dir] [--manifest path] [--lean path] [-n] [--write]";

struct Args {
    cmd: String,
    krate: PathBuf,
    manifest: Option<PathBuf>,
    lean: Option<PathBuf>,
    dry_run: bool,
    write: bool,
}

fn parse_args() -> Result<Args, String> {
    let mut it = std::env::args().skip(1);
    let cmd = it.next().ok_or(USAGE)?;
    let mut a = Args {
        cmd,
        krate: ".".into(),
        manifest: None,
        lean: None,
        dry_run: false,
        write: false,
    };
    while let Some(x) = it.next() {
        match x.as_str() {
            "--crate" => a.krate = it.next().ok_or(USAGE)?.into(),
            "--manifest" => a.manifest = Some(it.next().ok_or(USAGE)?.into()),
            "--lean" => a.lean = Some(it.next().ok_or(USAGE)?.into()),
            "-n" => a.dry_run = true,
            "--write" => a.write = true,
            _ => return Err(format!("unknown argument {x:?}\n{USAGE}")),
        }
    }
    Ok(a)
}

/// The manifest given, else the nearest `tribrach.manifest.json` at or
/// above the crate.
fn find_manifest(a: &Args) -> Result<PathBuf, String> {
    if let Some(m) = &a.manifest {
        return Ok(m.clone());
    }
    let start = a
        .krate
        .canonicalize()
        .map_err(|e| format!("{}: {e}", a.krate.display()))?;
    let mut dir: Option<&Path> = Some(&start);
    while let Some(d) = dir {
        let p = d.join("tribrach.manifest.json");
        if p.exists() {
            return Ok(p);
        }
        dir = d.parent();
    }
    Err(format!(
        "TRR0200 no tribrach.manifest.json at or above {}; export one from Lean (Tribrach.Export) or pass --manifest",
        a.krate.display()
    ))
}

fn load(a: &Args) -> Result<(Manifest, scan::Scan), String> {
    let m = Manifest::read(&find_manifest(a)?).map_err(|e| format!("TRR0200 {e}"))?;
    let s = scan::scan_crate(&a.krate)?;
    Ok((m, s))
}

fn hosts(s: &scan::Scan) -> Vec<Host> {
    s.linked
        .iter()
        .map(|l| Host {
            symbol: l.symbol.clone(),
            lean: l.lean.clone(),
            stamp: l.stamp.clone(),
        })
        .collect()
}

fn check(a: &Args) -> Result<bool, String> {
    let (m, s) = load(a)?;
    let mut clean = true;
    for i in &s.issues {
        println!("{}:{}: {} {}", i.file.display(), i.line, i.code, i.message);
        clean = false;
    }
    let at = |sym: &str| {
        s.linked
            .iter()
            .find(|l| l.symbol == sym)
            .map(|l| format!("{}:{}: ", l.file.display(), l.link_line))
            .unwrap_or_default()
    };
    for f in drift::compare(OWNER, &m.links, &hosts(&s)) {
        let want = f.want.clone().unwrap_or_default();
        let (code, msg) = match f.outcome {
            Outcome::Ok => continue,
            Outcome::Drift => ("TRR0201", format!("{} changed since `{}` was last checked (manifest stamp {want}); fix: check the Rust against the model (replay the vectors or rebuild the proof), then tribrach-rust stamp", f.lean, f.symbol)),
            Outcome::Unstamped => ("TRR0202", format!("`{}` links {} with no recorded stamp; fix: check it against the model, then tribrach-rust stamp (writes {want})", f.symbol, f.lean)),
            Outcome::Unknown => ("TRR0203", format!("the manifest has no {OWNER} link for {}; fix: add one in the Lean export, or correct the name", f.lean)),
            Outcome::SymbolMismatch => ("TRR0204", format!("the manifest links {} to `{want}`, not `{}`; fix: move the annotation or update the Lean export", f.lean, f.symbol)),
            Outcome::Missing => ("TRR0205", format!("the manifest links {} to `{}`, which has no //tribrach:link {}; fix: annotate it", f.lean, f.symbol, f.lean)),
        };
        println!("{}{code} {msg}", at(&f.symbol));
        clean = false;
    }
    if clean {
        println!("ok: {} linked function(s) match the manifest", s.linked.len());
    }
    Ok(clean)
}

fn stamp(a: &Args) -> Result<bool, String> {
    let (m, s) = load(a)?;
    let mut stale = 0;
    let mut edits: std::collections::BTreeMap<PathBuf, Vec<(usize, Option<usize>, String)>> = Default::default();
    for l in &s.linked {
        let Some(link) = m.owned(OWNER).find(|x| x.lean == l.lean && x.symbol == l.symbol) else {
            continue;
        };
        if l.stamp.as_deref() == Some(link.stamp.as_str()) {
            continue;
        }
        stale += 1;
        println!("{}:{}: {} -> {}", l.file.display(), l.link_line, l.symbol, link.stamp);
        edits
            .entry(l.file.clone())
            .or_default()
            .push((l.link_line, l.stamp_line, link.stamp.clone()));
    }
    if a.dry_run {
        return Ok(stale == 0);
    }
    for (file, es) in edits {
        let text = std::fs::read_to_string(&file).map_err(|e| e.to_string())?;
        let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
        let mut es = es;
        es.sort_by_key(|y| std::cmp::Reverse(y.0));
        for (link_line, stamp_line, st) in es {
            let indent: String = lines[link_line - 1].chars().take_while(|c| c.is_whitespace()).collect();
            let new = format!("{indent}//tribrach:stamp {st}");
            match stamp_line {
                Some(sl) => lines[sl - 1] = new,
                None => lines.insert(link_line, new),
            }
        }
        let mut out = lines.join("\n");
        if text.ends_with('\n') {
            out.push('\n');
        }
        std::fs::write(&file, out).map_err(|e| e.to_string())?;
    }
    Ok(true)
}

fn run_aeneas(a: &Args) -> Result<bool, String> {
    let lean = a
        .lean
        .as_ref()
        .ok_or("aeneas needs --lean path (the committed generated file)")?;
    let problems = aeneas::check(&a.krate, lean, a.write)?;
    for p in &problems {
        println!("{} {}", p.code, p.message);
    }
    if problems.is_empty() {
        println!("ok: {} is current and has no axioms", lean.display());
    }
    Ok(problems.is_empty())
}

fn main() -> ExitCode {
    let a = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let r = match a.cmd.as_str() {
        "check" => check(&a),
        "stamp" => stamp(&a),
        "aeneas" => run_aeneas(&a),
        _ => Err(USAGE.to_string()),
    };
    match r {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}
