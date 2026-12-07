//! Writing a crate's call graph in core's `tribrach.calls.v1` format, so the
//! every-path check (core: calls.json) can run on Rust code.
//!
//! Each function is listed with the `//tribrach:` comments directly above it
//! and the crate functions it calls. A function's id is its file (relative
//! to the crate) and its symbol, as `check` names it:
//! `src/catalog.rs#catalogue::catalog::Catalog::entries`.
//!
//! Calls are resolved without type inference:
//! - a path call (`entries()`, `Self::entries()`, `Catalog::entries()`,
//!   `crate::a::f()`, an imported name) resolves through the module and its
//!   `use` items;
//! - a method call on `self` resolves to the impl's type; on any other value
//!   it resolves when exactly one crate function has that name. With none it
//!   is library code; with several it is listed as unresolved.
//! - a call through a variable or a closure is listed as unresolved.
//!
//! The extractor makes no decisions: [`crate::guard`] reads the graph.

use crate::scan::{crate_name, module_path, rust_files};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use syn::spanned::Spanned;
use syn::visit::Visit;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tool {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Annotation {
    pub line: usize,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Function {
    pub id: String,
    pub file: String,
    pub line: usize,
    /// `pub` with no restriction: visible outside the crate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub public: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub annotations: Vec<Annotation>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub calls: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unresolved {
    pub from: String,
    pub line: usize,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Calls {
    pub format: String,
    pub language: String,
    pub tool: Tool,
    pub precision: String,
    pub functions: Vec<Function>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unresolved: Vec<Unresolved>,
}

/// One function found in the first pass, before calls are resolved.
struct Found {
    symbol: String,
    file: String,
    line: usize,
    public: bool,
    annotations: Vec<Annotation>,
    module: Vec<String>,
    impl_type: Option<String>,
    body: syn::Block,
}

struct FileItems<'a> {
    text: &'a str,
    rel: String,
    imports: BTreeMap<String, Vec<String>>,
}

/// The call graph of the crate at `root` (a directory with `Cargo.toml`).
pub fn extract(root: &Path) -> Result<Calls, String> {
    let krate = crate_name(root)?;
    let src = root.join("src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    let mut found = Vec::new();
    let mut imports_by_module: BTreeMap<Vec<String>, BTreeMap<String, Vec<String>>> = BTreeMap::new();
    for file in &files {
        let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
        let ast = syn::parse_file(&text).map_err(|e| format!("{}: {e}", file.display()))?;
        let rel_src = file.strip_prefix(&src).unwrap_or(file);
        let mut module = vec![krate.clone()];
        module.extend(module_path(rel_src));
        let rel = file
            .strip_prefix(root)
            .unwrap_or(file)
            .to_string_lossy()
            .replace(std::path::MAIN_SEPARATOR, "/");
        let mut fi = FileItems {
            text: &text,
            rel,
            imports: BTreeMap::new(),
        };
        collect(&ast.items, &module, &krate, &mut fi, &mut found, &mut imports_by_module);
    }
    let ids: BTreeMap<String, String> = found
        .iter()
        .map(|f| (f.symbol.clone(), format!("{}#{}", f.file, f.symbol)))
        .collect();
    let mut by_name: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for s in ids.keys() {
        let name = s.rsplit("::").next().unwrap_or(s).to_string();
        by_name.entry(name).or_default().push(s.clone());
    }
    let mut functions = Vec::new();
    let mut unresolved = Vec::new();
    for f in &found {
        let id = ids[&f.symbol].clone();
        let empty = BTreeMap::new();
        let mut v = Body {
            krate: &krate,
            module: &f.module,
            impl_type: f.impl_type.as_deref(),
            imports: imports_by_module.get(&f.module).unwrap_or(&empty),
            ids: &ids,
            by_name: &by_name,
            calls: BTreeSet::new(),
            unresolved: Vec::new(),
        };
        v.visit_block(&f.body);
        for (line, reason) in v.unresolved {
            unresolved.push(Unresolved {
                from: id.clone(),
                line,
                reason,
            });
        }
        functions.push(Function {
            id,
            file: f.file.clone(),
            line: f.line,
            public: Some(f.public),
            annotations: f.annotations.clone(),
            calls: v.calls.into_iter().collect(),
        });
    }
    Ok(Calls {
        format: "tribrach.calls.v1".into(),
        language: "rust".into(),
        tool: Tool {
            name: "tribrach-rust".into(),
            version: env!("CARGO_PKG_VERSION").into(),
        },
        precision: "static-calls".into(),
        functions,
        unresolved,
    })
}

/// The `//tribrach:` comments in the block of comments (doc comments
/// included) and attributes directly above `line` (1-based, the line of
/// `fn`), as text after the `//`.
fn annotations_above(text: &str, line: usize) -> Vec<Annotation> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut n = line.saturating_sub(1);
    while n >= 1 {
        let t = lines.get(n - 1).map(|l| l.trim_start()).unwrap_or("");
        if t.starts_with("//") || t.starts_with("#[") {
            if let Some(rest) = t.strip_prefix("//") {
                if rest.starts_with("tribrach:") {
                    out.push(Annotation {
                        line: n,
                        text: rest.trim_end().to_string(),
                    });
                }
            }
            n -= 1;
        } else {
            break;
        }
    }
    out.reverse();
    out
}

fn type_name(ty: &syn::Type) -> Option<String> {
    match ty {
        syn::Type::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()),
        syn::Type::Reference(r) => type_name(&r.elem),
        _ => None,
    }
}

fn use_paths(tree: &syn::UseTree, prefix: Vec<String>, out: &mut Vec<(String, Vec<String>)>) {
    match tree {
        syn::UseTree::Path(p) => {
            let mut next = prefix;
            next.push(p.ident.to_string());
            use_paths(&p.tree, next, out);
        }
        syn::UseTree::Name(n) => {
            let mut full = prefix;
            let name = n.ident.to_string();
            if name == "self" {
                if let Some(last) = full.last().cloned() {
                    out.push((last, full));
                }
                return;
            }
            full.push(name.clone());
            out.push((name, full));
        }
        syn::UseTree::Rename(r) => {
            let mut full = prefix;
            full.push(r.ident.to_string());
            out.push((r.rename.to_string(), full));
        }
        syn::UseTree::Group(g) => {
            for t in &g.items {
                use_paths(t, prefix.clone(), out);
            }
        }
        syn::UseTree::Glob(_) => {}
    }
}

/// `crate::a`, `self::a`, `super::a` to a path from the crate root; other
/// paths are left as written (another crate's).
fn absolute(path: &[String], module: &[String], krate: &str) -> Vec<String> {
    match path.first().map(String::as_str) {
        Some("crate") => std::iter::once(krate.to_string())
            .chain(path[1..].iter().cloned())
            .collect(),
        Some("self") => module.iter().cloned().chain(path[1..].iter().cloned()).collect(),
        Some("super") => {
            let mut m = module.to_vec();
            let mut rest = path;
            while rest.first().map(String::as_str) == Some("super") {
                m.pop();
                rest = &rest[1..];
            }
            m.into_iter().chain(rest.iter().cloned()).collect()
        }
        _ => path.to_vec(),
    }
}

fn collect(
    items: &[syn::Item],
    module: &[String],
    krate: &str,
    fi: &mut FileItems,
    found: &mut Vec<Found>,
    imports_by_module: &mut BTreeMap<Vec<String>, BTreeMap<String, Vec<String>>>,
) {
    for item in items {
        if let syn::Item::Use(u) = item {
            let mut out = Vec::new();
            use_paths(&u.tree, Vec::new(), &mut out);
            for (name, path) in out {
                let abs = absolute(&path, module, krate);
                fi.imports.insert(name.clone(), abs.clone());
                imports_by_module.entry(module.to_vec()).or_default().insert(name, abs);
            }
        }
    }
    imports_by_module.entry(module.to_vec()).or_default();
    let mut add = |name: String,
                   attrs: &[syn::Attribute],
                   fn_line: usize,
                   public: bool,
                   impl_type: Option<String>,
                   body: &syn::Block| {
        let mut sym = module.to_vec();
        if let Some(t) = &impl_type {
            sym.push(t.clone());
        }
        sym.push(name);
        let _ = attrs;
        found.push(Found {
            symbol: sym.join("::"),
            file: fi.rel.clone(),
            line: fn_line,
            public,
            annotations: annotations_above(fi.text, fn_line),
            module: module.to_vec(),
            impl_type,
            body: body.clone(),
        });
    };
    let mut nested = Vec::new();
    for item in items {
        match item {
            syn::Item::Fn(f) => add(
                f.sig.ident.to_string(),
                &f.attrs,
                f.sig.fn_token.span.start().line,
                matches!(f.vis, syn::Visibility::Public(_)),
                None,
                &f.block,
            ),
            syn::Item::Impl(i) => {
                let Some(t) = type_name(&i.self_ty) else { continue };
                // A trait impl's methods are as visible as the trait; only
                // inherent `pub fn` methods count as public here.
                let inherent = i.trait_.is_none();
                for ii in &i.items {
                    if let syn::ImplItem::Fn(m) = ii {
                        add(
                            m.sig.ident.to_string(),
                            &m.attrs,
                            m.sig.fn_token.span.start().line,
                            inherent && matches!(m.vis, syn::Visibility::Public(_)),
                            Some(t.clone()),
                            &m.block,
                        );
                    }
                }
            }
            syn::Item::Mod(m) => {
                if let Some((_, inner)) = &m.content {
                    let mut sub = module.to_vec();
                    sub.push(m.ident.to_string());
                    nested.push((sub, inner.clone()));
                }
            }
            _ => {}
        }
    }
    for (sub, inner) in nested {
        let saved = std::mem::take(&mut fi.imports);
        collect(&inner, &sub, krate, fi, found, imports_by_module);
        fi.imports = saved;
    }
}

struct Body<'a> {
    krate: &'a str,
    module: &'a [String],
    impl_type: Option<&'a str>,
    imports: &'a BTreeMap<String, Vec<String>>,
    ids: &'a BTreeMap<String, String>,
    by_name: &'a BTreeMap<String, Vec<String>>,
    calls: BTreeSet<String>,
    unresolved: Vec<(usize, String)>,
}

impl Body<'_> {
    /// A path call's target: a crate function's id, another crate's path
    /// (library code), or None when it can't be told.
    fn resolve_path(&self, segs: &[String]) -> Option<String> {
        let first = segs.first()?;
        let mut candidates: Vec<Vec<String>> = Vec::new();
        if first == "Self" {
            if let Some(t) = self.impl_type {
                let mut p = self.module.to_vec();
                p.push(t.to_string());
                p.extend(segs[1..].iter().cloned());
                candidates.push(p);
            }
        } else if matches!(first.as_str(), "crate" | "self" | "super") {
            candidates.push(absolute(segs, self.module, self.krate));
        } else {
            // An imported name (`use a::f` is relative to this module or to
            // the crate), else this module or one around it (`use super::*`).
            let path: Vec<String> = match self.imports.get(first) {
                Some(full) => full.iter().cloned().chain(segs[1..].iter().cloned()).collect(),
                None => segs.to_vec(),
            };
            for n in (1..=self.module.len()).rev() {
                candidates.push(self.module[..n].iter().cloned().chain(path.iter().cloned()).collect());
            }
            candidates.push(path);
        }
        for c in &candidates {
            if let Some(id) = self.ids.get(&c.join("::")) {
                return Some(id.clone());
            }
        }
        // Not a crate function: library code, a constructor, or a local value.
        let last = candidates.first()?.join("::");
        Some(last)
    }
}

impl<'ast> Visit<'ast> for Body<'_> {
    fn visit_item(&mut self, _: &'ast syn::Item) {
        // Functions nested in a body are listed on their own, not followed here.
    }

    fn visit_expr_call(&mut self, c: &'ast syn::ExprCall) {
        match &*c.func {
            syn::Expr::Path(p) => {
                let segs: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect();
                let single_lower = segs.len() == 1
                    && segs[0].chars().next().is_some_and(|ch| ch.is_lowercase())
                    && !self.imports.contains_key(&segs[0]);
                match self.resolve_path(&segs) {
                    Some(t) if self.ids.values().any(|id| id == &t) => {
                        self.calls.insert(t);
                    }
                    _ if single_lower => {
                        // `f(x)` where f is neither a crate function nor imported:
                        // a closure or function value held in a variable.
                        self.unresolved
                            .push((c.span().start().line, "call through a variable".into()));
                    }
                    Some(t) => {
                        self.calls.insert(t);
                    }
                    None => {}
                }
            }
            _ => self
                .unresolved
                .push((c.span().start().line, "call through a value".into())),
        }
        syn::visit::visit_expr_call(self, c);
    }

    fn visit_expr_method_call(&mut self, m: &'ast syn::ExprMethodCall) {
        let name = m.method.to_string();
        let on_self = matches!(&*m.receiver, syn::Expr::Path(p) if p.path.is_ident("self"));
        let mut done = false;
        if on_self {
            if let Some(t) = self.impl_type {
                let mut p = self.module.to_vec();
                p.push(t.to_string());
                p.push(name.clone());
                if let Some(id) = self.ids.get(&p.join("::")) {
                    self.calls.insert(id.clone());
                    done = true;
                }
            }
        }
        if !done {
            match self.by_name.get(&name).map(Vec::as_slice) {
                Some([one]) => {
                    self.calls.insert(self.ids[one].clone());
                }
                Some(many) if many.len() > 1 => self.unresolved.push((
                    m.method.span().start().line,
                    format!(
                        "method {name} on a value of unknown type ({} crate methods have that name)",
                        many.len()
                    ),
                )),
                _ => {}
            }
        }
        syn::visit::visit_expr_method_call(self, m);
    }
}
