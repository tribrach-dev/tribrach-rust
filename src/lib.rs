//! The Rust instrument for [Tribrach](https://github.com/tribrach-dev/tribrach).
//!
//! It reads the formats core exports (manifest, vectors) and checks Rust code
//! against them: links and drift ([`scan`], [`drift`]), replay ([`replay`]),
//! proofs through Charon + Aeneas ([`aeneas`]), and the call graph
//! ([`calls`]) the every-path check reads ([`guard`]). Behaviour shared with other
//! instruments follows core's conformance cases (`conformance/`).

pub mod aeneas;
pub mod annotation;
pub mod calls;
pub mod drift;
pub mod guard;
pub mod manifest;
pub mod replay;
pub mod scan;

/// The instrument id this package owns in manifests.
pub const OWNER: &str = "tribrach.rust";
