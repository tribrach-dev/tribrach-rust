import Aeneas
import RefundsRs
import Policy

/-!
# The Rust refund decision equals the agreed one

`RefundsRs` is what Charon + Aeneas make from `../src`. Here
`refunds_rs.step` is proved equal to `Refunds.agreedStep` (core's
`examples/rule-conflicts`, proved there to follow every agreed rule) for
every payment and operation: it never panics, and it returns the agreed
next state. `refunds_rs.returned` is proved equal to `Refunds.returned`.

The proof is by cases on the five flags and the operation, so a change to
either side that makes them differ on any of the 128 inputs fails the build.
-/

open Aeneas Aeneas.Std Result

namespace RefundsProof

def toState (p : refunds_rs.Payment) : Refunds.State :=
  { paid := p.paid, inWindow := p.in_window, settled := p.settled,
    reversed := p.reversed, credited := p.credited }

def toOp : refunds_rs.Op → Refunds.Op
  | .Pay => .pay
  | .Settle => .settle
  | .CloseWindow => .closeWindow
  | .Refund => .refund

theorem returned_eq (p : refunds_rs.Payment) :
    refunds_rs.returned p = ok (Refunds.returned (toState p)) := by
  rcases p with ⟨paid, inWindow, settled, reversed, credited⟩
  cases reversed <;> simp [refunds_rs.returned, Refunds.returned, toState]

theorem step_eq (op : refunds_rs.Op) (p : refunds_rs.Payment) :
    ∃ q, refunds_rs.step op p = ok q ∧
      toState q = Refunds.agreedStep (toOp op) (toState p) := by
  rcases p with ⟨paid, inWindow, settled, reversed, credited⟩
  cases op <;> cases paid <;> cases inWindow <;> cases settled <;> cases reversed <;>
    cases credited <;>
    simp [refunds_rs.step, refunds_rs.returned, Refunds.agreedStep, Refunds.model,
      Refunds.returned, toState, toOp]

end RefundsProof
