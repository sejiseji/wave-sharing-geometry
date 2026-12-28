# WSG Core — 1.0.0-rc.1 (private candidate)

A standard-library-only Rust library for sharing finite scalar wave responses on
an immutable weighted undirected graph. The candidate is not a released package
(`publish = false`). License and publication approval are unresolved. It is a
research implementation, not a physical safety, warning, forecast, or engineering
certification tool.

## Example

```rust
use wsg_core::{Event, Model, Strategy};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let model = Model::new(4, &[(0,1,0.1), (1,2,0.1), (2,3,0.1)], 0.0)?;
    let sources = [0, 3];
    let receivers = [1, 2];
    let reverse = vec![3, 2, 1, 0];
    let prepared = model.prepare(
        &sources, &receivers, 12, &[reverse],
        Strategy::Composed, 1_000_000, 20,
    )?;
    let events = [Event { source: 0, delay: 0, gain: 1.0 }];
    let observed = prepared.query(&model, &events)?;
    let direct = model.direct(&sources, &receivers, 12, &events)?;
    assert_eq!(observed.len(), 12 * receivers.len());
    assert!(observed.iter().zip(direct).all(|(a,b)| (a-b).abs() < 1e-10));
    println!("{:?}", prepared.stats());
    Ok(())
}
```

The linear response starts at tick `0`: a unit impulse with delay 0 produces
its initial unit sample at the source at tick 0. Output is time-major,
`samples[t * receivers.len() + j]`, with the caller's original receiver order.

## Numerical model and scope

For a vertex i, L(u)i = sum over adjacent j of w(i,j) × (u(j)-u(i)).
Given zero initial history, the update is

```
u_next = 2*u - u_old + L(u) - beta*L(L(u)) + f[t]
```

Weights must be finite and strictly positive; unordered duplicate edges,
self loops, and out-of-range vertices are errors. There is exactly one
symmetric weight per undirected edge. A graph can have isolated vertices and
disconnected components. All graph data is immutable inside the model.

beta is finite and nonnegative. With weighted degree d(i), the ideal
symmetric Laplacian satisfies lambda_max(-L) ≤ 2 max_i d(i). The library
requires a conservative sufficient bound lambda + beta lambda² < 4,
using upward rounding of nonnegative additions/multiplications. This is a
strict sufficient gate, not a sharp characterization and not a floating-point
stability proof. A finite fixed discrete operator is not a model validation
against water, elastic waves, acoustic data, weather, fluid dynamics or
natural hazards.

The support radius is 1 edge per step if beta=0, otherwise 2 edges.
For a pair at graph distance d, a=min(horizon,ceil(d/radius)); use a=horizon
when disconnected. No sample before a can be nonzero in the exact model
and no amplitude threshold/truncation is used. This is **not** a physical
wave travel-time estimate. A positive support bound does not certify
nonzero arrival at that bound.

Every supplied generator must be a permutation preserving the actual weighted
edge set, with weights equal as f64 bit patterns. The library computes the
generated closure (including the identity and thus inverses in a finite
permutation group) under explicit caps. Hashes accelerate duplicate search
but full permutation equality is always used. A canonical pair is selected
from the joint orbit under the certified group and source/receiver exchange.
The symmetric exact operator licenses scalar impulse-response reciprocity.
Arbitrary changes of receiver/source type, directed edges, absorbing
and frequency-dependent boundaries, moving obstacles, or nonlinear operations
are not licensed by this contract.

The physical medium and source/receiver sets, their order and time horizon
are fixed per Prepared. A clone of the same Model shares identity; a newly
constructed model, even if bitwise-identical in geometry, is stale. Replacement
is rejected; rebuild explicitly. Different events, delays and gains within
the validated fixed contract can be queried without rebuilding.

## Strategies

| Variant | Meaning |
|---|---|
| Direct | Recompute the full finite graph state for the requested events. |
| Zero | Only when a multi-source graph support traversal certifies that all pairs have a≥horizon. |
| Dense | Full unit responses for each original pair, no quotient or support removal. |
| Support | Original pairs, exact causal zero prefix omitted. |
| Quotient | Certified group + reciprocity pair equivalence; full representative responses. |
| Composed | Both quotient and support; skip representatives whose entire group is outside the horizon. |
| Auto | Conservative comparison of direct, dense, support, quotient, composed, with the zero certificate taking precedence. |

Invalid automorphism inputs are rejected even for Direct. The empty generator
list still supplies the identity and the weighted-graph scalar reciprocity.
Unclosed source/receiver sets are permitted; representatives may lie outside
the designated source/receiver lists but remain actual graph vertices.

Auto's estimated work model assumes one zero-delay impulse per declared source
per query. It compares approximate deterministic operation counts with
expected_queries; it does not calibrate platform timings or know future
events. Single-use, dense receive set (at least ceil(vertex_count/2)),
oversized pair or assumed query workload, and very small logical budget are
conservative Direct choices after the zero check. Cache candidates exceeding
their sample/operation/budget caps are discarded. The selected
strategy is not guaranteed to be fastest, nor to make every future event list
legal. Explicit strategies are available for measured experiments. Rebuild if
the expected workload changes enough to justify a new strategy.

## Resource contract

- logical_bytes: retained f64 response entries plus explicit row records
  (four usize: source, receiver, start, offset) and pair-to-row (usize)
  index entries. It excludes input lists, the sorted source lookup,
  graph/model, capacities and allocator overhead. This is the budget
  used by prepare; Direct and Zero have zero logical cache bytes.
- retained_capacity_bytes: size_of Prepared plus owned Vec capacities in
  bytes, including source/receiver lists, sorted source lookup, and retained
  cache vectors. Shared Arc graph allocation and allocator bookkeeping are
  excluded. This is requested addressable capacity, not process RSS.
- working_bytes_upper_bound: requested query array byte upper bound at the
  maximum allowed event count. Direct includes five state/scratch f64 arrays,
  output, event-sort index array; pair-cache includes two output-sized arrays;
  Zero includes output only. Use query_workspace_bytes(event_count) for a
  specific event count.
- cache_build_workspace_bytes_upper_bound: requested five numeric kernel
  arrays when there is at least one solve; the final cache pool is separate.
  Temporary plan keys, group permutations, BFS buffers, validation arrays,
  allocator overhead, stack, graph and other process memory are **not**
  included in either workspace field.
- representative_pairs and solves: stored canonical pair count and number
  of unit-response solves during preparation; Direct has no preparation solves.
- omitted_samples: number of discarded zero samples on the representative
  rows relative to full horizon on those rows (not on all original pairs).

Limits (all exported as constants) protect finite combinations; they are
conservative operation-count caps, not measured time, whole-process RAM,
or hard denial-of-service protection.

| Limit | Value |
|---|---:|
| Vertices | 65,536 |
| Undirected edges | 262,144 |
| Horizon | 16,384 |
| Requested cached pairs | 1,000,000 |
| Output / cache samples (each) | 16,777,216 |
| Events | 1,000,000 |
| Generators / group elements | 16 / 128 |
| Total permutation entries | 2,097,152 |
| Solver work per direct query or cache preparation | 1,000,000,000 |
| Representative BFS work | 64,000,000 |
| Pair×group orbit visits | 32,000,000 |
| Cached query terms (event remaining time×receivers) | 100,000,000 |
| Group certification/composition work | 64,000,000 |

Solver work is a finite conservative count of vertex and edge traversals, plus
live representative row visits and stored values for cache construction.
BFS work uses distinct representative source count × (V+2E); the zero test
is one multi-source traversal. The group work includes permutation
certification, composition, hash scanning and exact vector comparisons.
These caps do not guarantee constant time per operation. Allocation
requests use checked sizes and fallible Vec reservation where applicable;
allocator/global process failure is not promised recoverable. Do not expose
this research library directly as an untrusted-input network service or
treat the logical budget as a physical RAM ceiling.

Finite event gains and returned response observations are checked. Nonfinite
unit responses (where recorded) or query observations produce Error.
Intermediate unobserved values are not exhaustively checked. Arithmetic
ordering may cause a finite extreme input to be accepted by one strategy
and rejected by another (see finite_gain_overflow_and_strategy_limit).
Equivalence concerns the exact linear discrete algebra; numerical agreement
was measured for finite normal-sized fixtures only. No universal f64 relative
or absolute accuracy bound is asserted.

## Reproduce

```sh
cargo test --offline
cargo test --release --offline -- --nocapture
```

No external crates. rust-version 1.86 declared (f64::next_up and other standard
library APIs); validation machine compiler 1.101.0. Tests include graph and
stability gates, output layout, generated group closure, nonuniform weights,
zero/causal boundaries including beta, budget and stale identity, extreme
input behavior and combined-work caps. An independently implemented small dense
matrix oracle tests 40 seed-fixed graphs × 6 strategies, 240 comparisons. The
maximum observed absolute error was 3.552713678800501e-14. This is not
an error bound for untested cases.

Do not publish, distribute, or use as an operational forecasting system without
explicit release and application-specific review.
