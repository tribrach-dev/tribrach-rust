import Counter
import Tribrach.Export

/-!
# The Rust link

Links `Counter.counterStep` to `counter_rs::counter_step` for the Rust
instrument and writes `../tribrach.manifest.json` whenever this module is
compiled. `tribrach-rust check` compares the Rust annotation with it.
-/

open Lean Tribrach Tribrach.Export

namespace CounterRsExport

def rust : InstrumentId := ⟨"tribrach.rust"⟩

def manifest : Manifest :=
  { package := "counter-rs",
    links := [ link (lean% Counter.counterStep) rust "counter_rs::counter_step" ] }

def bundle : Bundle :=
  { manifest, manifestPath := "../tribrach.manifest.json", files := [] }

end CounterRsExport

#tribrach_export CounterRsExport.bundle
