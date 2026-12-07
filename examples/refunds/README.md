# Refunds in Rust

Parking refunds from Tribrach core's
[`examples/rule-conflicts`](https://github.com/tribrach-dev/tribrach/tree/main/examples/rule-conflicts):
support and finance each wrote a fair refund rule, core found that the two
clash, and the agreed fix ("a settled payment is never reversed; its refund
is a credit") became `Refunds.agreedStep`. Core proves that the decision
follows every agreed rule on all 128 states and operations.

This crate is the host side:

| File | What it is | How it's held to the rules |
|------|------------|----------------------------|
| `src/lib.rs` | `step`, the decision, and `returned` | `//tribrach:link`; `lean/Proof.lean` proves both equal to the Lean definitions for every input (Charon + Aeneas); `tests/replay.rs` replays core's 132 vectors |
| `src/card.rs` | the card network: `reverse`, `credit` | `//tribrach:guard Refunds.agreedStep`: every caller must reach `step` first |
| `src/desk.rs` | the desk that applies an operation and moves money | `calls --check`: `apply` reaches `step` before it calls the network |

```sh
cargo test -p refunds_rs                              # replay + desk tests
tribrach-rust check --crate examples/refunds          # links match the manifest
tribrach-rust calls --check --crate examples/refunds  # every path, every public function
cd lean && lake build                                 # the proofs (and the manifest)
```

## What each layer catches

CI makes each of these changes in a copy and expects it to fail:

- **An admin shortcut** in `desk.rs` that calls `network.reverse` directly:
  `calls --check` fails with TRR0501. The compiler is happy; the path skips
  the decision.
- **A new public helper** in `lib.rs` that calls `step` but isn't linked:
  TRR0506. Replay only runs linked functions, so nothing else would test it.
- **A refund that reverses a settled payment** (the rule as first written):
  the proof no longer builds, and replay fails at
  `refund-after-settlement-is-a-credit` (`tests/replay.rs` checks this too).

The Rust compiler covers the rest for free: a new `Op` variant fails every
`match` until it is handled.

Everything in `src/` is in the subset Aeneas translates, so the shell could
be proved too. `Desk` and `Network` have `new()` rather than `Default`,
because `Vec`'s `Default` impl is opaque to Aeneas.
