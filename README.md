# tribrach-rust

The Rust instrument for [Tribrach](https://github.com/tribrach-dev/tribrach).
Pre-alpha; nothing is released yet.

It reads the manifest and vectors a project exports from Lean
(`Tribrach.Export` in core) and checks Rust code against them, like
tribrach-go and tribrach-swift do. It adds one thing the other instruments
can't: a **proof** that a linked Rust function equals its Lean definition, for
every input, through [Charon + Aeneas](https://github.com/AeneasVerif/aeneas)
(safe Rust → pure Lean 4).

## Annotate

```rust
/// Applies one operation, never going above `max`.
//tribrach:link Counter.counterStep
//tribrach:stamp c5f9ea973150248a
pub fn counter_step(max: u64, op: Op, n: u64) -> u64 { … }
```

- `//tribrach:link <LeanName>` links the function to a Lean definition.
- `//tribrach:stamp` records the Lean stamp the function was last checked
  against. `tribrach-rust stamp` writes it; don't edit it by hand.
- `//tribrach:pure` and `//tribrach:step` are read as core defines them.
- `//tribrach:guard <LeanName>` marks a function that reads data the rule
  governs; `//tribrach:exempt <LeanName>` excuses one caller of it (say why
  in the doc comment). See "One rule, every path" below.

Directives go in the comment block directly above the function, with its doc
comments and attributes. Symbols are paths from the crate root:
`crate_name::module::function` or `crate_name::module::Type::method` (inside
`impl Type`). Modules come from file paths under `src/`; inline `mod x { … }`
blocks aren't followed yet. The manifest owner id is `tribrach.rust`.

## Check, stamp, prove

```sh
cargo install --git https://github.com/tribrach-dev/tribrach-rust tribrach-rust

tribrach-rust check  [--crate dir] [--manifest path]   # links and drift
tribrach-rust stamp  [--crate dir] [--manifest path] [-n]
tribrach-rust aeneas [--crate dir] --lean path [--write]
```

- `check` finds the nearest `tribrach.manifest.json` at or above the crate.
- `stamp` records the manifest's stamp once the function has been checked
  against the model: vectors replayed, or the proof rebuilt. With `-n` it
  changes nothing and exits 1 if a stamp is stale.
- `aeneas` runs Charon and Aeneas (from the release in `AENEAS_RELEASE`, with
  its pinned Rust nightly installed through rustup) and compares the result
  with the committed Lean file. It fails if the file is stale or if Aeneas
  left any `axiom`: code it couldn't translate, which no proof can see
  inside. `--write` replaces the file.

## One rule, every path

```sh
tribrach-rust calls [--crate dir] [--out path] [--check]
```

`calls` lists the crate's functions, their `//tribrach:` comments and the
crate functions each one calls, in core's `tribrach.calls.v1` format (the same
format every language's extractor writes, so one checker serves them all).
With `--check` it also applies core's every-path rule: each function that
calls a `guard` function directly must reach a function linked to the same
Lean name through the calls it makes, unless it is linked itself, is a guard
itself (a wrapper) or is exempt.

Calls are followed statically: paths through `crate`, `self`, `super` and
`use` imports, `Self::` and `self.method()`, and a method name that only one
crate function has. Calls through closures, trait objects or function values
are listed as not followed (TRR0504), since one of them may apply the check.
Calls into other crates are ignored. Precision is `static-calls`.

It also applies core's rule that every public function is bound. In a file
that holds a linked function, each public function (a bare `pub fn`, or a
`pub fn` in an inherent `impl`) must be linked itself, or exempt from a rule
linked in that file (TRR0506). Calling the linked function is not enough,
because replay only runs linked functions. `pub(crate)`, private functions
and trait-impl methods are not public here.


```rust
use tribrach_rust::replay::{assert_vectors, op_name, Harness};

impl Harness for Counter {
    fn start(&mut self, s: &Value) -> Result<(), String> { … }
    fn apply(&mut self, op: &Value) -> Result<(), String> { … } // op_name(op) == Some("incr")
    fn state(&self) -> Result<Value, String> { … }
}

#[test]
fn matches_model() {
    assert_vectors("testdata/counter.vectors.json", || Counter::default());
}
```

## Prove

A proof project is a small Lake package next to the crate (see
`examples/counter/lean`). It requires Aeneas's Lean library at the release in
`AENEAS_RELEASE` and the project's Lean model, holds the generated file, and
states the theorem in Aeneas's style:

```lean
theorem counter_step_eq (max : Std.U64) (op : counter_rs.Op) (n : Std.U64) :
    counter_rs.counter_step max op n ⦃ r =>
      r.val = Counter.counterStep max.val (toOp op) n.val ⦄
```

That says the Rust never panics and returns the model's answer, for every
input. Aeneas pins its own Lean version; the release in `AENEAS_RELEASE` must
pin the same Lean as core (today v4.36.0), and CI checks it (TRR0304).
Aeneas brings Mathlib, which core doesn't need; `lake exe cache get` fetches
it prebuilt.

What Aeneas translates: structs, enums, `Option`, `Result`, arrays, `Vec`,
slices, `while` and `for` loops, `&mut` parameters, checked and saturating
arithmetic, wide integer casts, trait generics. What it leaves as axioms (so
`aeneas` refuses it): iterator adapters (`filter`, `map`, `sum`), closures
passed to library calls (`Option::map_or`), `String` comparison, `HashMap`.
Async code, I/O and databases stay outside the proved core, as a shell around
it. Integer overflow panics in Rust and fails in Aeneas, so a proof over
fixed-width arithmetic either states a bound or uses arithmetic that can't
overflow.

[`tests/grid/GRID.md`](tests/grid/GRID.md) is the stress grid shared with
tribrach-go and tribrach-swift: one small crate per way of reaching an effect
(the clock, randomness, I/O, shared state, concurrency, map order), each
labelled pure or impure, translated by Charon + Aeneas. Almost every impure
case is refused. The one gap is printing: Aeneas's standard library models
`println!` as a step with no result, so it translates (while `eprintln!` is
left as an axiom). The price is pure cases that are refused too: function
pointers, `dyn` trait calls, a struct field holding a function, `format!`,
`Arc`, `DefaultHasher` and any `HashMap` or `BTreeMap` use. Writes through
`&mut` are not effects here, since Aeneas returns the new value.
`tests/grid/grid.py` regenerates it and CI checks it.

## Diagnostics

Every diagnostic names the Lean definition, the reason and the fix.

| Code | Meaning |
| --- | --- |
| TRR0001 | A conformance file differs from core at `conformance/CORE_REV` |
| TRR0101 | A directive can't be read |
| TRR0102 | A directive isn't directly above a function |
| TRR0103 | A function links two Lean definitions |
| TRR0104 | A stamp without a link |
| TRR0200 | No manifest, it can't be read, or the exported one is stale |
| TRR0201 | Drift: the Lean definition changed since the recorded stamp |
| TRR0202 | A link with no recorded stamp |
| TRR0203 | The manifest has no Rust link for this Lean name |
| TRR0204 | The manifest links this Lean name to another symbol |
| TRR0205 | The manifest links a symbol that isn't annotated |
| TRR0301 | Aeneas left code as an axiom: nothing can be proved through it |
| TRR0302 | The committed generated Lean is not what Aeneas makes today |
| TRR0303 | Charon or Aeneas can't run or failed |
| TRR0304 | Aeneas, core and the proofs don't use one Lean version |
| TRR0601 | `tests/grid/GRID.md` is out of date with what Aeneas accepts |
| TRR0400 | Vectors can't be read |
| TRR0401 | Replay: the host state differs from the model's at a step |
| TRR0402 | Replay: the harness failed (unknown operation, bad state) |
| TRR0501 | A function reads guarded data without reaching the rule's linked function |
| TRR0502 | A guard names a Lean definition no function links |
| TRR0503 | An exemption excuses nothing (a warning) |
| TRR0504 | Calls the extractor couldn't follow (a note) |
| TRR0505 | A `guard`/`link`/`exempt` comment can't be read, or two functions share an id |
| TRR0506 | A public function sits next to linked code but no rule covers it |

## Example

`examples/counter` is core's bounded counter in Rust:

- `src/lib.rs`: `counter_step`, linked and stamped, and
  `counter_step_off_by_one`, a deliberately wrong version.
- `tests/replay.rs`: core's vectors (`testdata/`, from core's
  `examples/export-formats`), including the exhaustive set; the wrong
  version fails them at `incr` from 3.
- `lean/`: `CounterRs.lean` (generated), `Proof.lean` (the Rust equals
  `Counter.counterStep` for every `u64` input; the wrong version provably
  differs) and `Export.lean` (writes `../tribrach.manifest.json`).

`examples/catalog-trust` is the every-path example: `Catalog::entries` is a
guard for `CatalogTrust.trusted`, `downloadable` applies `trusted` (linked),
and `count` is exempt. `calls --check` passes it; CI also drops the check
from `downloadable` in a copy and expects TRR0501.

`tests/fixtures/untranslatable` is a crate `aeneas` must refuse (TRR0301).

## Conformance

`conformance/` holds core's `annotations.json`, `drift.json`,
`replay.json`, `guards.json` and `calls.json` at the commit in `conformance/CORE_REV`; `cargo test` runs them
and CI checks the copy.
