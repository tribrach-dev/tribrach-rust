//! Finding `//tribrach:` directives in a crate's sources and the functions
//! they annotate.
//!
//! Directives sit in the comment block directly above a function, with doc
//! comments and attributes. A function's symbol is its path from the crate
//! root: `crate_name::module::function`, or `crate_name::module::Type::method`
//! inside an `impl Type` block. Modules come from file paths under `src/`;
//! inline `mod name { … }` blocks are not followed yet.

use crate::annotation::{self, Directive};
use std::path::{Path, PathBuf};

/// A function with a `//tribrach:link`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Linked {
    pub symbol: String,
    pub lean: String,
    pub stamp: Option<String>,
    pub file: PathBuf,
    /// 1-based line of the `//tribrach:link` directive.
    pub link_line: usize,
    /// 1-based line of the `//tribrach:stamp` directive, if any.
    pub stamp_line: Option<usize>,
}

/// A directive the scanner could not use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    pub code: &'static str,
    pub file: PathBuf,
    pub line: usize,
    pub message: String,
}

#[derive(Debug, Default)]
pub struct Scan {
    pub linked: Vec<Linked>,
    pub issues: Vec<Issue>,
}

/// The crate name from `Cargo.toml` (`[package] name`, with `-` as `_`).
pub fn crate_name(root: &Path) -> Result<String, String> {
    let path = root.join("Cargo.toml");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut in_package = false;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_package = t == "[package]";
        } else if in_package {
            if let Some(v) = t
                .strip_prefix("name")
                .map(str::trim_start)
                .and_then(|r| r.strip_prefix('='))
            {
                return Ok(v.trim().trim_matches('"').replace('-', "_"));
            }
        }
    }
    Err(format!("{}: no [package] name", path.display()))
}

/// The module path of a source file relative to `src/`.
pub(crate) fn module_path(rel: &Path) -> Vec<String> {
    let mut parts: Vec<String> = rel.iter().map(|p| p.to_string_lossy().into_owned()).collect();
    if let Some(last) = parts.pop() {
        let stem = last.trim_end_matches(".rs");
        if !matches!(stem, "lib" | "main" | "mod") {
            parts.push(stem.to_string());
        }
    }
    parts
}

pub(crate) fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = entries.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            if p.file_name().is_some_and(|n| n != "bin") {
                rust_files(&p, out);
            }
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p);
        }
    }
}

/// The name in a function declaration line, if it is one.
fn fn_name(line: &str) -> Option<&str> {
    let mut rest = line.trim_start();
    for kw in [
        "pub(crate)",
        "pub(super)",
        "pub(self)",
        "pub",
        "const",
        "async",
        "unsafe",
    ] {
        if let Some(r) = rest.strip_prefix(kw) {
            if r.starts_with([' ', '\t']) {
                rest = r.trim_start();
            }
        }
    }
    if let Some(r) = rest.strip_prefix("extern") {
        rest = r.trim_start();
        if rest.starts_with('"') {
            rest = rest[1..].split_once('"')?.1.trim_start();
        }
    }
    let r = rest.strip_prefix("fn")?;
    if !r.starts_with([' ', '\t']) {
        return None;
    }
    let r = r.trim_start();
    let end = r.find(|c: char| !(c.is_alphanumeric() || c == '_')).unwrap_or(r.len());
    (end > 0).then(|| &r[..end])
}

/// `impl Type {`, `impl<T> Type<T> {` or `impl Trait for Type {` at the
/// start of a line: the type's name.
fn impl_type(line: &str) -> Option<String> {
    let mut r = line.strip_prefix("impl")?;
    if r.starts_with('<') {
        let mut depth = 0;
        let end = r
            .char_indices()
            .find(|&(_, c)| {
                depth += match c {
                    '<' => 1,
                    '>' => -1,
                    _ => 0,
                };
                depth == 0
            })?
            .0;
        r = &r[end + 1..];
    } else if !r.starts_with([' ', '\t']) {
        return None;
    }
    let head = r.split('{').next()?.split(" where").next()?.trim();
    let ty = head.rsplit(" for ").next()?.trim();
    let name = ty.split('<').next()?.trim().rsplit("::").next()?.to_string();
    (!name.is_empty()).then_some(name)
}

struct Pending {
    lean: Option<(String, usize)>,
    stamp: Option<(String, usize)>,
    first_line: usize,
}

/// Scans `root/src` (a crate directory with `Cargo.toml`).
pub fn scan_crate(root: &Path) -> Result<Scan, String> {
    let krate = crate_name(root)?;
    let src = root.join("src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    let mut scan = Scan::default();
    for file in files {
        let rel = file.strip_prefix(&src).unwrap_or(&file);
        let mut path = vec![krate.clone()];
        path.extend(module_path(rel));
        let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        scan_file(&text, &path, &file, &mut scan);
    }
    Ok(scan)
}

/// Scans one file's text; `module` is its module path from the crate root.
pub fn scan_file(text: &str, module: &[String], file: &Path, scan: &mut Scan) {
    let mut pending: Option<Pending> = None;
    let mut current_impl: Option<String> = None;
    let issue = |code, line, message: String| Issue {
        code,
        file: file.to_path_buf(),
        line,
        message,
    };
    for (i, raw) in text.lines().enumerate() {
        let n = i + 1;
        let line = raw.trim_start();
        if raw.starts_with('}') {
            current_impl = None;
        }
        if let Some(t) = impl_type(raw) {
            current_impl = Some(t);
        }
        if line.starts_with("//") && !line.starts_with("///") && !line.starts_with("//!") {
            match annotation::parse(line) {
                None => {}
                Some(Err(p)) => scan.issues.push(issue(
                    "TRR0101",
                    n,
                    format!(
                        "can't read the directive ({}): `{}`; fix it to one of link, pure, stamp, step, guard, exempt",
                        p.name(),
                        line
                    ),
                )),
                Some(Ok(d)) => {
                    let p = pending.get_or_insert(Pending {
                        lean: None,
                        stamp: None,
                        first_line: n,
                    });
                    match d {
                        Directive::Link(lean) => {
                            if let Some((prev, _)) = &p.lean {
                                scan.issues.push(issue(
                                    "TRR0103",
                                    n,
                                    format!("a function links two Lean definitions ({prev} and {lean}); link one per function"),
                                ));
                            } else {
                                p.lean = Some((lean, n));
                            }
                        }
                        Directive::Stamp(s) => p.stamp = Some((s, n)),
                        Directive::Pure | Directive::Step(_) | Directive::Guard(_) | Directive::Exempt(_) => {}
                    }
                }
            }
            continue;
        }
        if line.starts_with("///") || line.starts_with("//!") || line.starts_with("#[") || line.starts_with("#![") {
            continue;
        }
        let Some(p) = pending.take() else { continue };
        let Some(name) = fn_name(line) else {
            scan.issues.push(issue(
                "TRR0102",
                p.first_line,
                "a `//tribrach:` directive isn't directly above a function; move it into the function's comment block"
                    .into(),
            ));
            continue;
        };
        match p.lean {
            None => {
                if let Some((_, sl)) = p.stamp {
                    scan.issues.push(issue(
                        "TRR0104",
                        sl,
                        format!(
                            "`{name}` has a stamp but no link; add `//tribrach:link <LeanName>` or remove the stamp"
                        ),
                    ));
                }
            }
            Some((lean, ll)) => {
                let mut sym = module.to_vec();
                if raw.starts_with([' ', '\t']) {
                    if let Some(t) = &current_impl {
                        sym.push(t.clone());
                    }
                }
                sym.push(name.to_string());
                scan.linked.push(Linked {
                    symbol: sym.join("::"),
                    lean,
                    stamp: p.stamp.as_ref().map(|(s, _)| s.clone()),
                    file: file.to_path_buf(),
                    link_line: ll,
                    stamp_line: p.stamp.map(|(_, l)| l),
                });
            }
        }
    }
    if let Some(p) = pending {
        scan.issues.push(issue(
            "TRR0102",
            p.first_line,
            "a `//tribrach:` directive at the end of the file annotates nothing".into(),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(text: &str) -> Scan {
        let mut s = Scan::default();
        scan_file(text, &["k".into(), "m".into()], Path::new("m.rs"), &mut s);
        s
    }

    #[test]
    fn finds_functions_and_methods() {
        let s = run("/// Doc.\n//tribrach:link A.step\n//tribrach:stamp 0123456789abcdef\n#[inline]\npub fn step(n: u64) -> u64 { n }\n\nimpl<T> Box2<T> {\n    //tribrach:link A.get\n    pub(crate) fn get(&self) {}\n}\n//tribrach:link A.free\nfn free() {}\n");
        assert!(s.issues.is_empty(), "{:?}", s.issues);
        let got: Vec<_> = s
            .linked
            .iter()
            .map(|l| (l.symbol.as_str(), l.lean.as_str(), l.stamp.is_some()))
            .collect();
        assert_eq!(
            got,
            vec![
                ("k::m::step", "A.step", true),
                ("k::m::Box2::get", "A.get", false),
                ("k::m::free", "A.free", false)
            ]
        );
    }

    #[test]
    fn reports_misplaced_and_broken_directives() {
        let s = run("//tribrach:link A.x\nconst X: u8 = 1;\n//tribrach:stamp 0123456789abcdef\nfn y() {}\n//tribrach:lnk A.z\nfn z() {}\n//tribrach:link A.a\n//tribrach:link A.b\nfn w() {}\n");
        let codes: Vec<_> = s.issues.iter().map(|i| i.code).collect();
        assert_eq!(codes, vec!["TRR0102", "TRR0104", "TRR0101", "TRR0103"]);
    }
}
