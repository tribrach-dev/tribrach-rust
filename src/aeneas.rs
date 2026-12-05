//! Translating a crate to Lean with Charon + Aeneas, so linked functions can
//! be proved equal to their Lean definitions.
//!
//! The generated file is committed and never edited. [`check`] regenerates it
//! and reports a stale file (TRR0302) and every `axiom` Aeneas emitted
//! (TRR0301): code it could not translate, such as library calls with no
//! model (iterator adapters, closures passed to `Option::map_or`, `String`
//! comparison, `HashMap`). Nothing can be proved through an axiom, so a
//! proved crate has none.

use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub code: &'static str,
    pub message: String,
}

fn run(cmd: &mut Command, what: &str) -> Result<(), String> {
    let out = cmd.output().map_err(|e| {
        format!(
            "TRR0303 can't run {what}: {e}; install Charon and Aeneas from the Aeneas release named in AENEAS_RELEASE"
        )
    })?;
    if !out.status.success() {
        return Err(format!(
            "TRR0303 {what} failed:\n{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(())
}

/// Runs Charon and Aeneas on the crate in `crate_dir`, writing into `out`.
/// Returns the generated Lean file.
pub fn generate(crate_dir: &Path, out: &Path) -> Result<PathBuf, String> {
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let llbc = out.join("crate.llbc");
    run(
        Command::new("charon")
            .args(["cargo", "--preset=aeneas", "--dest-file"])
            .arg(&llbc)
            .current_dir(crate_dir),
        "charon",
    )?;
    run(
        Command::new("aeneas")
            .args(["-backend", "lean"])
            .arg(&llbc)
            .arg("-dest")
            .arg(out),
        "aeneas",
    )?;
    let mut lean: Vec<PathBuf> = std::fs::read_dir(out)
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "lean"))
        .collect();
    lean.sort();
    match lean.as_slice() {
        [one] => Ok(one.clone()),
        _ => Err(format!("TRR0303 aeneas wrote {} Lean files, want 1", lean.len())),
    }
}

/// The names of the `axiom`s in a generated Lean file.
pub fn axioms(lean: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut lines = lean.lines().peekable();
    while let Some(line) = lines.next() {
        let Some(rest) = line.strip_prefix("axiom") else {
            continue;
        };
        let mut rest = rest.trim().to_string();
        if rest.is_empty() {
            rest = lines.peek().map(|l| l.trim().to_string()).unwrap_or_default();
        }
        if let Some(name) = rest.split_whitespace().next() {
            out.push(name.to_string());
        }
    }
    out
}

/// Problems with a generated file's contents (`committed`) given a fresh
/// translation (`fresh`) of the same crate.
pub fn compare(committed: Option<&str>, fresh: &str, committed_path: &Path) -> Vec<Problem> {
    let mut out = Vec::new();
    if committed != Some(fresh) {
        out.push(Problem {
            code: "TRR0302",
            message: format!(
                "{} is not what Charon + Aeneas make from the Rust today; fix: tribrach-rust aeneas --write, then rebuild the proofs",
                committed_path.display()
            ),
        });
    }
    for name in axioms(fresh) {
        out.push(Problem {
            code: "TRR0301",
            message: format!(
                "Aeneas left `{name}` as an axiom, so no proof can see inside it; fix: rewrite the code it comes from in the \
                 translatable subset (plain loops, no iterator adapters, closures, String or HashMap)"
            ),
        });
    }
    out
}

/// Regenerates the crate's Lean and compares it with `lean_file`. With
/// `write`, replaces `lean_file` instead of reporting it stale.
pub fn check(crate_dir: &Path, lean_file: &Path, write: bool) -> Result<Vec<Problem>, String> {
    let tmp = std::env::temp_dir().join(format!("tribrach-rust-aeneas-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let generated = generate(crate_dir, &tmp)?;
    let fresh = std::fs::read_to_string(&generated).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_dir_all(&tmp);
    if write {
        std::fs::write(lean_file, &fresh).map_err(|e| format!("{}: {e}", lean_file.display()))?;
    }
    let committed = std::fs::read_to_string(lean_file).ok();
    Ok(compare(committed.as_deref(), &fresh, lean_file))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_axioms() {
        let lean = "def f := 1\naxiom core.option.Option.map_or\n  {T : Type} : T\naxiom\n  std.collections.hash.map.HashMap.get : Nat\n";
        assert_eq!(
            axioms(lean),
            vec!["core.option.Option.map_or", "std.collections.hash.map.HashMap.get"]
        );
    }

    #[test]
    fn reports_stale_and_axioms() {
        let codes = |c: Option<&str>, f: &str| {
            compare(c, f, Path::new("X.lean"))
                .into_iter()
                .map(|p| p.code)
                .collect::<Vec<_>>()
        };
        assert_eq!(codes(Some("a"), "a"), Vec::<&str>::new());
        assert_eq!(codes(Some("a"), "b"), vec!["TRR0302"]);
        assert_eq!(codes(None, "axiom x : Nat"), vec!["TRR0302", "TRR0301"]);
    }
}
