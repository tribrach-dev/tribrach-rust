//! The command against a small crate in a temporary directory: a drifted
//! stamp fails `check` with TRR0201, `stamp -n` lists it, `stamp` fixes it.

use std::path::{Path, PathBuf};
use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_tribrach-rust"))
}

fn fixture(stamp: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("tribrach-rust-cli-{}-{stamp}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src/inner")).unwrap();
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"demo-crate\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("src/inner/mod.rs"),
        format!("/// Steps.\n//tribrach:link M.step\n//tribrach:stamp {stamp}\npub fn step(n: u64) -> u64 {{ n }}\n\n//tribrach:link M.other\npub fn other() {{}}\n"),
    )
    .unwrap();
    std::fs::write(
        dir.join("tribrach.manifest.json"),
        r#"{"format": "tribrach.manifest.v1", "package": "demo", "links": [
          {"lean": "M.step", "owner": "tribrach.rust", "symbol": "demo_crate::inner::step", "stamp": "0123456789abcdef"},
          {"lean": "M.other", "owner": "tribrach.rust", "symbol": "demo_crate::inner::other", "stamp": "2222222222222222"},
          {"lean": "M.step", "owner": "tribrach.go", "symbol": "example.com/p.Step", "stamp": "0123456789abcdef"}]}"#,
    )
    .unwrap();
    dir
}

fn run(args: &[&str], dir: &Path) -> (i32, String) {
    let out = bin().args(args).arg("--crate").arg(dir).output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn drift_is_found_and_stamped_deliberately() {
    let dir = fixture("1111111111111111");
    let (code, out) = run(&["check"], &dir);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("TRR0201") && out.contains("M.step"), "{out}");
    assert!(out.contains("TRR0202") && out.contains("M.other"), "{out}");

    let (code, out) = run(&["stamp", "-n"], &dir);
    assert_eq!(code, 1, "{out}");
    assert_eq!(out.lines().count(), 2, "{out}");

    assert_eq!(run(&["stamp"], &dir).0, 0);
    let src = std::fs::read_to_string(dir.join("src/inner/mod.rs")).unwrap();
    assert!(
        src.contains("//tribrach:link M.step\n//tribrach:stamp 0123456789abcdef\n"),
        "{src}"
    );
    assert!(
        src.contains("//tribrach:link M.other\n//tribrach:stamp 2222222222222222\n"),
        "{src}"
    );
    let (code, out) = run(&["check"], &dir);
    assert_eq!(code, 0, "{out}");
    assert_eq!(run(&["stamp", "-n"], &dir).0, 0);
}

#[test]
fn a_matching_stamp_is_not_drift() {
    let dir = fixture("0123456789abcdef");
    let (code, out) = run(&["check"], &dir);
    assert_eq!(code, 1, "{out}"); // M.other is still unstamped
    assert!(!out.contains("TRR0201"), "{out}");
}

/// `calls` on the catalogue example: clean as written, TRR0501 once the
/// shared check is dropped from one path, and a TRR0503 warning (not a
/// failure, as in the extension) for an exemption that excuses nothing.
fn example_copy(name: &str) -> PathBuf {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/catalog-trust");
    let dir = std::env::temp_dir().join(format!("tribrach-rust-calls-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::copy(src.join("Cargo.toml"), dir.join("Cargo.toml")).unwrap();
    for f in ["lib.rs", "trust.rs"] {
        std::fs::copy(src.join("src").join(f), dir.join("src").join(f)).unwrap();
    }
    dir
}

fn edit(dir: &Path, from: &str, to: &str) {
    let p = dir.join("src/lib.rs");
    let s = std::fs::read_to_string(&p).unwrap();
    assert!(s.contains(from), "{from} not in {s}");
    std::fs::write(&p, s.replacen(from, to, 1)).unwrap();
}

#[test]
fn every_path_applies_the_rule() {
    let dir = example_copy("ok");
    let (code, out) = run(&["calls", "--check"], &dir);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("ok: every path"), "{out}");

    let (code, out) = run(&["calls"], &dir);
    assert_eq!(code, 0, "{out}");
    let doc: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(doc["format"], "tribrach.calls.v1");
    assert_eq!(doc["language"], "rust");
    let f = doc["functions"].as_array().unwrap();
    let down = f
        .iter()
        .find(|f| f["id"].as_str().unwrap().ends_with("Catalog::downloadable"))
        .unwrap();
    let calls: Vec<&str> = down["calls"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap())
        .collect();
    assert!(
        calls.contains(&"src/trust.rs#catalog_trust::trust::trusted"),
        "{calls:?}"
    );
}

#[test]
fn one_path_forgets_the_check() {
    let dir = example_copy("forgets");
    edit(&dir, "filter(|e| trusted(e))", "filter(|_| true)");
    let (code, out) = run(&["calls", "--check"], &dir);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("TRR0501") && out.contains("Catalog::downloadable"),
        "{out}"
    );
}

#[test]
fn an_exemption_that_excuses_nothing() {
    let dir = example_copy("unused");
    edit(
        &dir,
        "    pub fn new(",
        "    //tribrach:exempt CatalogTrust.trusted\n    pub fn new(",
    );
    let (code, out) = run(&["calls", "--check"], &dir);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("TRR0503") && out.contains("Catalog::new"), "{out}");
}

fn surface_crate(tag: &str, body: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("tribrach-rust-surface-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"surface\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    std::fs::write(dir.join("src/lib.rs"), body).unwrap();
    dir
}

const LINKED: &str = "//tribrach:link Refund.decide\npub fn decide(n: u64) -> u64 { n }\n\n";

#[test]
fn every_public_function_bound() {
    let dir = surface_crate(
        "bound",
        &format!("{LINKED}fn helper() {{}}\npub(crate) fn inside() {{}}\npub struct S;\nimpl Clone for S {{ fn clone(&self) -> S {{ S }} }}\n//tribrach:exempt Refund.decide\npub fn version() -> u32 {{ 1 }}\n"),
    );
    let (code, out) = run(&["calls", "--check"], &dir);
    assert_eq!(code, 0, "{out}");
    assert!(!out.contains("TRR0503"), "{out}");
}

#[test]
fn a_new_public_function_is_unbound() {
    let dir = surface_crate(
        "unbound",
        &format!("{LINKED}pub struct Admin;\nimpl Admin {{\n    pub fn refund_now(&self, n: u64) -> u64 {{ decide(n) }}\n}}\n"),
    );
    let (code, out) = run(&["calls", "--check"], &dir);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("TRR0506") && out.contains("Admin::refund_now"), "{out}");
}
