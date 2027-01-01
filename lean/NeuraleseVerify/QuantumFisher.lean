import NeuraleseVerify.Basic

/-!
# Quantum-Fisher-Neuralese — exact algebraic √2 Bell/CHSH witness and dephasing

We keep the exact quadratic algebraic numbers `a + b√2` over `Rat`
(`Q2 = Rat × Rat`) so the model matches the repository's Tsirelson angle
`1/√2` without floating-point approximation:
* Bell state `|Φ+⟩`: `Tr = 1`, `<Z⊗Z> = 1`, exact CHSH = `2√2`, hence
  `(2√2)² = 8 > 4 = 2²`;
* local-`Z` dephasing channel (Kraus average over `I,Z` on each qubit):
  `Tr = 1`, `<Z⊗Z> = 1`, coherence `ρ03: 1/2 → 0`, exact CHSH = `√2`,
  hence `(√2)² = 2 < 4` (inside the classical bound);
* rational Hellinger/Fisher–Rao sphere witness.
-/

namespace Neuralese.QuantumFisher

abbrev Q2 := Rat × Rat

def qadd (x y : Q2) : Q2 := (x.1 + y.1, x.2 + y.2)
def qneg (x : Q2) : Q2 := (-x.1, -x.2)
def qmul (x y : Q2) : Q2 := (x.1*y.1 + 2*x.2*y.2, x.1*y.2 + x.2*y.1)
def q (a b : Rat) : Q2 := (a, b)

def qzero : Q2 := q 0 0
def qone : Q2 := q 1 0
def qnegOne : Q2 := q (-1) 0
def qhalf : Q2 := q (1/2) 0
def qInvSqrt2 : Q2 := q 0 (1/2)

def matAddQ (A B : List (List Q2)) : List (List Q2) :=
  (List.range 4).map fun i =>
    (List.range 4).map fun j => qadd (A.getD i [] |>.getD j qzero) (B.getD i [] |>.getD j qzero)

def matScaleQ (c : Q2) (A : List (List Q2)) : List (List Q2) :=
  (List.range 4).map fun i =>
    (List.range 4).map fun j => qmul c (A.getD i [] |>.getD j qzero)

def matMulQ (A B : List (List Q2)) : List (List Q2) :=
  (List.range 4).map fun i =>
    (List.range 4).map fun j =>
      (List.range 4).foldl (fun acc k =>
        qadd acc (qmul (A.getD i [] |>.getD k qzero) (B.getD k [] |>.getD j qzero))) qzero

def entryQ (A : List (List Q2)) (i j : Nat) : Q2 :=
  (A.getD i []).getD j qzero

def traceQ (A : List (List Q2)) : Q2 :=
  (List.range 4).foldl (fun acc i => qadd acc (entryQ A i i)) qzero

def expectQ (rho O : List (List Q2)) : Q2 := traceQ (matMulQ rho O)

def ZI : List (List Q2) :=
  [[qone, qzero, qzero, qzero],
   [qzero, qone, qzero, qzero],
   [qzero, qzero, qnegOne, qzero],
   [qzero, qzero, qzero, qnegOne]]

def XI : List (List Q2) :=
  [[qzero, qzero, qone, qzero],
   [qzero, qzero, qzero, qone],
   [qone, qzero, qzero, qzero],
   [qzero, qone, qzero, qzero]]

def IZ : List (List Q2) :=
  [[qone, qzero, qzero, qzero],
   [qzero, qnegOne, qzero, qzero],
   [qzero, qzero, qone, qzero],
   [qzero, qzero, qzero, qnegOne]]

def IX : List (List Q2) :=
  [[qzero, qone, qzero, qzero],
   [qone, qzero, qzero, qzero],
   [qzero, qzero, qzero, qone],
   [qzero, qzero, qone, qzero]]

def ZZ : List (List Q2) := matMulQ ZI IZ

def rhoBell : List (List Q2) :=
  [[qhalf, qzero, qzero, qhalf],
   [qzero, qzero, qzero, qzero],
   [qzero, qzero, qzero, qzero],
   [qhalf, qzero, qzero, qhalf]]

/-- Local-`Z` dephasing: the four-Kraus average over `Z_A, Z_B` (both
commute with the task observable `Z⊗Z`). -/
def dephase (rho : List (List Q2)) : List (List Q2) :=
  let za := matMulQ (matMulQ ZI rho) ZI
  let zb := matMulQ (matMulQ IZ rho) IZ
  let zz := matMulQ (matMulQ ZZ rho) ZZ
  matScaleQ (q (1/4) 0) (matAddQ (matAddQ rho za) (matAddQ zb zz))

def rhoDephased : List (List Q2) := dephase rhoBell

/-- Tsirelson-optimal observable `B0=(Z+X)/√2`, `B1=(Z−X)/√2` on qubit B. -/
def B0 : List (List Q2) := matScaleQ qInvSqrt2 (matAddQ IZ IX)
def B1 : List (List Q2) := matScaleQ qInvSqrt2 (matAddQ IZ (matScaleQ qnegOne IX))

def bellOperator : List (List Q2) :=
  matAddQ (matMulQ ZI (matAddQ B0 B1))
    (matMulQ XI (matAddQ B0 (matScaleQ qnegOne B1)))

def chsh (rho : List (List Q2)) : Q2 := expectQ rho bellOperator

/-- Squared algebraic norm `a² + 2b²` of `a + b√2`. -/
def sqQ2 (x : Q2) : Rat := x.1^2 + 2 * x.2^2

theorem bell_trace : traceQ rhoBell = qone := by decide +kernel
theorem bell_zz_correlation : expectQ rhoBell ZZ = qone := by decide +kernel
theorem bell_chsh_value : chsh rhoBell = q 0 2 := by decide +kernel
theorem bell_chsh_violates_classical_bound : sqQ2 (chsh rhoBell) > 4 := by decide +kernel
theorem bell_coherence : entryQ rhoBell 0 3 = qhalf := by decide +kernel

theorem dephase_bell_eq : rhoDephased =
    [[qhalf, qzero, qzero, qzero],
     [qzero, qzero, qzero, qzero],
     [qzero, qzero, qzero, qzero],
     [qzero, qzero, qzero, qhalf]] := by decide +kernel

theorem dephased_trace : traceQ rhoDephased = qone := by decide +kernel
theorem dephased_zz_correlation : expectQ rhoDephased ZZ = qone := by decide +kernel
theorem dephased_chsh_value : chsh rhoDephased = q 0 1 := by decide +kernel
theorem dephased_chsh_sq : sqQ2 (chsh rhoDephased) = 2 := by decide +kernel
theorem dephased_chsh_within_classical_bound : sqQ2 (chsh rhoDephased) ≤ 4 := by decide +kernel
theorem dephased_coherence_vanishes : entryQ rhoDephased 0 3 = qzero := by decide +kernel
theorem dephase_idempotent : dephase rhoDephased = rhoDephased := by decide +kernel
theorem dephase_preserves_zz : expectQ rhoDephased ZZ = expectQ rhoBell ZZ := by decide +kernel

/-- Rational Hellinger/Fisher–Rao sphere witness: `a=(2/3,2/3,1/3)`,
`b=(1/3,2/3,2/3)`, both unit vectors with inner product `8/9`,
squared Hellinger distance `2 - 2·(8/9) = 2/9`. -/
def ha : List Rat := [2/3, 2/3, 1/3]
def hb : List Rat := [1/3, 2/3, 2/3]
def dotL (u v : List Rat) : Rat :=
  (List.zip u v).foldl (fun acc p => acc + p.1 * p.2) 0
def normSqL (u : List Rat) : Rat := dotL u u

theorem hellinger_a_unit : normSqL ha = 1 := by decide +kernel
theorem hellinger_b_unit : normSqL hb = 1 := by decide +kernel
theorem hellinger_affinity : dotL ha hb = 8/9 := by decide +kernel
theorem hellinger_sq_distance : 2 - 2 * dotL ha hb = 2/9 := by decide +kernel

/-- Ring laws for the exact quadratic-number algebra `ℚ[√2]`. -/
theorem qadd_comm (x y : Q2) : qadd x y = qadd y x := by
  simp [qadd]; grind

theorem qadd_assoc (x y z : Q2) : qadd (qadd x y) z = qadd x (qadd y z) := by
  simp [qadd]; grind

theorem qmul_comm (x y : Q2) : qmul x y = qmul y x := by
  simp [qmul]; grind

theorem qmul_assoc (x y z : Q2) : qmul (qmul x y) z = qmul x (qmul y z) := by
  simp [qmul]; grind

theorem qmul_one (x : Q2) : qmul x qone = x := by
  cases x with
  | mk a b => simp [qmul, qone, q]; grind

theorem qadd_zero (x : Q2) : qadd x qzero = x := by
  cases x with | mk a b => simp [qadd, qzero, q]; grind

theorem qadd_neg (x : Q2) : qadd x (qneg x) = qzero := by
  cases x with | mk a b => simp [qadd, qneg, qzero, q]; grind

theorem qmul_add_distrib (x y z : Q2) :
    qmul x (qadd y z) = qadd (qmul x y) (qmul x z) := by
  cases x <;> cases y <;> cases z <;> simp [qmul, qadd] <;> grind

theorem qmul_zero (x : Q2) : qmul x qzero = qzero := by
  cases x with | mk a b => simp [qmul, qzero, q]; grind

end Neuralese.QuantumFisher
