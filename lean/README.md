# Lean 4 verification for `quantum-fisher-neuralese`

Kernel-only Lean 4 model contribution (182-theorem suite snapshot) for the algebraic core of this repository.
Mirror/audit: https://github.com/song-nguyet/neuralese-lean-verify

## Run
```sh
cd lean
lake build
```

No `sorry`, no custom axiom, no native evaluation axiom; expected axioms are only `propext`, `Classical.choice`, `Quot.sound`.

## Key theorem names
bell_trace, bell_zz_correlation, bell_chsh_value, bell_chsh_violates_classical_bound, bell_coherence, dephase_bell_eq, dephased_trace, dephased_zz_correlation, dephased_chsh_value, dephased_chsh_sq

## Scope
Reduced algebraic model; not a proof of equivalence to the full implementation or empirical claims. See AUDIT.md in neuralese-lean-verify.
