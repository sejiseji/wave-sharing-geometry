# WSG core API (v1.0-rc.1)
A standard-library-only research API for finite, fixed, linear scalar wave responses on undirected weighted graphs. Not a production hazard or safety system.

- Model::new(vertex_count, edges, beta): zero-based vertices; provide each undirected edge once as (u,v,weight). Reject loops, duplicates, invalid/nonfinite/nonpositive edge weights, invalid beta and insufficient conservative spectral stability bound. Absent edges are omitted.
- Model::prepare(sources, receivers, horizon, automorphisms, strategy, logical_budget, expected_queries): duplicate IDs are rejected within either set; order is retained. Horizon and expected queries are positive. Each supplied automorphism is a vertex permutation; invalid permutations, weight/edge mismatch and group limits are rejected. Query sets need not be closed under generators. Representatives may belong to the valid orbit on the full vertex set.
- Event { source, delay, gain }: declared source, integer delay within the horizon, finite gain; t=0 follows injection into zero prior states.
- Prepared::query(model, events): time-major output[t * receivers.len() + j]. Clones of the same Model are valid; a separately constructed model, even if equal by value, is stale. Reprepare on geometry, boundary, point-set or horizon changes.
- Model::direct(sources,receivers,horizon,events): convenience direct computation.
- Prepared::stats(): strategy and resource counts.

Strategies: Direct (time-domain solve), Zero (only under proven lack of support within the finite horizon for all declared pairs), Dense (all pair traces), Support (strict zero prefix removal), Quotient (representatives), Composed (representatives plus causal restriction), Auto (heuristic candidate selection, conservative direct route for full-field-like queries). Explicit cache requests violating budget or limits return errors. The actual chosen strategy is reported. Auto does not guarantee the fastest algorithm.

The logical cache budget covers coefficients, representative rows and indices, not the graph, allocator, scratch or outputs. Owned reserved capacities and explicitly requested numeric work arrays are reported separately; neither is a peak RSS guarantee. Conservative size and combined-work guards reject pathological inputs, but do not guarantee wall-clock time or untrusted-service safety. Use only trusted, controlled research inputs. Extreme finite gains can cause method-dependent rejection when floating-point intermediates overflow, even if another method returns finite data. Nonfinite observed results are invalid.

Run from the release directory:
- cargo run --manifest-path quickstart/Cargo.toml --release --offline --locked --bin wsg-quickstart
- cargo run --manifest-path quickstart/Cargo.toml --release --offline --locked --bin hide_and_seek -- open
- cargo run --manifest-path quickstart/Cargo.toml --release --offline --locked --bin hide_and_seek -- closed

These are a synthetic ring and a fictional game signal rule, not physical acoustic or tsunami models. Both compare against the direct method; the game example verifies strict zero behind a closed barrier and rejection of a stale cache.
