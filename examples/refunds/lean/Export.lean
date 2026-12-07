import Policy
import Tribrach.Export

/-!
# The Rust links

Links `Refunds.agreedStep` to `refunds_rs::step` and `Refunds.returned` to
`refunds_rs::returned` for the Rust instrument, and writes
`../tribrach.manifest.json` whenever this module is compiled.
`tribrach-rust check` compares the Rust annotations with it.
-/

open Lean Tribrach Tribrach.Export

namespace RefundsRsExport

def rust : InstrumentId := ⟨"tribrach.rust"⟩

def manifest : Manifest :=
  { package := "refunds-rs",
    links := [ link (lean% Refunds.agreedStep) rust "refunds_rs::step",
               link (lean% Refunds.returned) rust "refunds_rs::returned" ] }

def bundle : Bundle :=
  { manifest, manifestPath := "../tribrach.manifest.json", files := [] }

end RefundsRsExport

#tribrach_export RefundsRsExport.bundle
