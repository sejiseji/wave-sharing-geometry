# Exact finite linear sharing: a quotient-closure certificate

**Conclusion:** when state components are constrained to the same value inside each class, their linear update can be shared exactly for all such input states if and only if the sums of their coefficients into each source class agree. Identical individual rows are sufficient but unnecessarily strong; equal output in one snapshot is insufficient.

This is the familiar finite equitable-partition / linear invariant-subspace idea, not a new mathematical theorem. Here the purpose is to give the sharing geometry series an explicit reusable finite certificate. Existing WSG linear exact sharing and SCSG rotational subgroup invariance are distinct sufficient constructions; this supplement neither changes their runtime nor proves their full model. The partition, coefficients, forcing, and grouping must be valid on the same finite state space and clock.

## Model and proof

For n state coordinates, a fixed class map c(i), integer matrix A, and class-constant input u_i = v_{c(i)}, let x_i = z_{c(i)} and define signature S(i,b) = sum of A_ij for j in class b. Each coefficient must appear exactly once in its correct class. Then

    (Ax + u)_i = sum_b S(i,b) z_b + v_{c(i)}.

If rows i,j in the same output class have equal complete signatures, they agree for every class-constant input. Conversely, unequal signatures differ on a full-length standard basis input e_b. The quotient takes one representative per class; a matched class-constant initial state and class-constant forcing at every step preserve this equality by induction, assuming the certificate is checked for every distinct transition law. This is not a guarantee for individual arbitrary initial states, nonlinear coupling, material-version changes, arbitrary observations, or coordinate-wise output after an invalid merge.

The Lean file models already-grouped row coefficients and exact integer arithmetic (rationals can be handled with correctly tracked positive denominators; that is outside its formal scope). `finite_full_certificate_iff` proves the necessity/sufficiency for full-length class-state lists. `invariant_one_step` proves grouped step equality with matching forcing; `exact_trace` separately proves the general commutation induction. The latter assumes commutation at every step; it does not prove a specific changing matrix meets the one-step certificate. `verify.py` uses full matrices and explicit partitions to independently exercise this contract, including exact graph partition refinement by splitting old classes according to signatures. Refinement itself, optimality, and runtime savings are not proved by Lean.

## Finite observations and counterexamples

- 1,200 randomly generated/constructed signed integer matrices; 232,376 complete coordinate-step comparisons matched. Of 600 arbitrary matrices, 595 initial partitions required refinement and all 600 ultimately used singleton classes in this test distribution.
- 591/600 intentionally compatible fixture matrices retained nontrivial sharing. Different internal coefficient rows with the same class sum work.
- 1,990 unequal signatures distinguished by one full-length basis vector. Two states may coincidentally be equal at time zero yet diverge when another class gains an input; individual unequal forcing independently breaks closure.
- Dense arbitrary matrices often lose all grouping benefit. No timing, memory, spectral stability, floating point, physical accuracy, or GPU claim.

## Reproduce

```sh
lean QuotientClosure.lean
python3 -B verify.py
```

[Lean source](QuotientClosure.lean) · [Exact finite results](results.json) · [Lean log](lean.log).

**Existing WSG precedent:** the [v2.0 research archive’s external equitable partition](https://github.com/sejiseji/wave-sharing-geometry/blob/d76c1a3d2d80ead1d705f8df81592ab9be6f580b/overnight-v1.1/orbit-state/README.ja.md) already proves orbit/external-equitable sharing and class forcing conditions, and its [observation quotient](https://github.com/sejiseji/wave-sharing-geometry/blob/d76c1a3d2d80ead1d705f8df81592ab9be6f580b/research-v2.0/theory/historical/ObservationQuotient.lean) treats a distinct projected-output construction. The present supplement only makes the full signed grouped-row certificate explicit in 12 Lean theorem declarations. Independent matrix/partition audit: 19,514 coordinate updates and 17,898 candidate refinements passed. [Review](independent-review.md).
