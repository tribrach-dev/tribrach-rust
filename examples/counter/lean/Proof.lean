import Aeneas
import CounterRs
import Counter

/-!
# The Rust counter equals the model

`CounterRs` is what Charon + Aeneas make from `../src/lib.rs`. Here
`counter_rs.counter_step` is proved equal to `Counter.counterStep` for every
`u64` input: it never panics, and it returns the model's next state. That is
stronger than replaying vectors, which check one `max` on a small domain.

The negative half: `counter_step_off_by_one` is proved to differ from the
model, at `incr` from `max`.
-/

open Aeneas Aeneas.Std Result

namespace CounterProof

def toOp : counter_rs.Op → Counter.CounterOp
  | .Incr => .incr
  | .Reset => .reset

theorem counter_step_eq (max : Std.U64) (op : counter_rs.Op) (n : Std.U64) :
    counter_rs.counter_step max op n ⦃ r =>
      r.val = Counter.counterStep max.val (toOp op) n.val ⦄ := by
  unfold counter_rs.counter_step
  cases op with
  | Reset => simp [toOp, Counter.counterStep]
  | Incr =>
    simp only [toOp, Counter.counterStep]
    split
    · step as ⟨ m, hm ⟩
      simp_all
    · simp_all

theorem off_by_one_differs :
    counter_rs.counter_step_off_by_one 3#u64 .Incr 3#u64 = ok 4#u64 ∧
    Counter.counterStep 3 .incr 3 = 3 := by
  constructor
  · unfold counter_rs.counter_step_off_by_one
    simp
    rfl
  · decide

end CounterProof
