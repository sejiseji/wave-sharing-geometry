//! Internal, single-call selector for prepared observation-contract routes.
//!
//! This is only a checked cost comparison. The parent runtime has to validate
//! scope, epochs, factorization, checkpoints/history and approximation bounds,
//! and construct a candidate *only* once the concrete route's prerequisites have
//! been satisfied. The prepared payload should contain the resulting verified
//! artifacts. No public caller-supplied admission flag/certificate exists here.
//! Selection is not execution and cannot create missing state. A local scope
//! token rejects a candidate accidentally retained from an earlier dispatch.
//! Revalidate any actual computation/commit failures in the runtime; do not
//! mutate its live state before a selected route has completed successfully.
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Route {
    ExactRebind,
    PartialReplay,
    DirectReplay,
    BoundedRebind,
    ApproxRebind,
}
impl Route {
    fn priority(self) -> u8 {
        // Deterministic tie ordering: exact routes before approximate. Among
        // exact paths, rebind, partial replay, direct replay is a convention.
        match self {
            Self::ExactRebind => 0,
            Self::PartialReplay => 1,
            Self::DirectReplay => 2,
            Self::BoundedRebind => 3,
            Self::ApproxRebind => 4,
        }
    }
}

/// A checked dimension/work proxy in a single common unit. It is not an
/// elapsed-time or resource upper bound. Include costs still to execute;
/// preparation already performed for admission is sunk and should be tracked
/// separately if comparing total dispatch work.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct WorkEstimate {
    pub(super) prepare: u64,
    pub(super) fixed: u64,
    pub(super) steps: u64,
    pub(super) per_step: u64,
}
impl WorkEstimate {
    pub(super) fn checked_total(self) -> Option<u64> {
        self.prepare
            .checked_add(self.fixed)?
            .checked_add(self.steps.checked_mul(self.per_step)?)
    }
}

/// Allocate once inside each dispatch call; do not persist a scope or candidate
/// beyond the call. Arc identity is unique while candidates exist (a non-ZST
/// allocation; no generation arithmetic, integer wrap, or raw pointers).
pub(super) struct DispatchScope(Arc<u8>);
impl DispatchScope {
    pub(super) fn new() -> Self {
        Self(Arc::new(0))
    }
}

/// This wrapper is not a mathematical proof. Its constructor is confined to
/// the runtime parent module, which alone prepares admissible values. It is
/// deliberately not Clone; choose consumes values, and the unselected
/// payloads are dropped.
pub(super) struct ValidatedCandidate<T> {
    scope: Arc<u8>,
    route: Route,
    work: u64,
    prepared: T,
}
impl<T> ValidatedCandidate<T> {
    /// Only call after admission in the actual, current runtime. Unavailable
    /// modes must not call this at all. Invalid/overflowed estimates are omitted,
    /// not saturated or interpreted as cheap routes.
    pub(super) fn new(
        scope: &DispatchScope,
        route: Route,
        estimate: WorkEstimate,
        prepared: T,
    ) -> Option<Self> {
        Some(Self {
            scope: Arc::clone(&scope.0),
            route,
            work: estimate.checked_total()?,
            prepared,
        })
    }
}

pub(super) struct Selected<T> {
    pub(super) route: Route,
    pub(super) work: u64,
    pub(super) prepared: T,
}

/// Returns None if no actually prepared, in-scope candidate is within the
/// requested work proxy budget. Never creates an implicit direct fallback.
/// Ties on identical route+work preserve insertion order.
pub(super) fn choose<T>(
    scope: &DispatchScope,
    candidates: impl IntoIterator<Item = ValidatedCandidate<T>>,
    max_work: u64,
) -> Option<Selected<T>> {
    let mut best: Option<ValidatedCandidate<T>> = None;
    for candidate in candidates {
        if !Arc::ptr_eq(&scope.0, &candidate.scope) || candidate.work > max_work {
            continue;
        }
        let score = (candidate.work, candidate.route.priority());
        let improves = best
            .as_ref()
            .map(|b| score < (b.work, b.route.priority()))
            .unwrap_or(true);
        if improves {
            best = Some(candidate);
        }
    }
    best.map(|c| Selected { route: c.route, work: c.work, prepared: c.prepared })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn candidate<'a>(scope: &DispatchScope, route: Route, work: u64, payload: &'a str)
        -> ValidatedCandidate<&'a str>
    {
        ValidatedCandidate::new(scope, route, WorkEstimate { fixed: work,
            ..WorkEstimate::default() }, payload).unwrap()
    }

    #[test]
    fn missing_routes_are_not_invented() {
        let scope = DispatchScope::new();
        // All cases model upstream route admission: omitted modes are not
        // candidates and cannot be selected by the cost routine.
        let c = vec![candidate(&scope, Route::PartialReplay, 90, "checkpoint+causal plan")];
        let s = choose(&scope, c, u64::MAX).unwrap();
        assert_eq!((s.route, s.work, s.prepared),
            (Route::PartialReplay, 90, "checkpoint+causal plan"));
        // Even when direct would be cheaper/have a bigger budget, if full state
        // is missing it isn't admitted; chooser must not assume it.
        let unavailable: Vec<ValidatedCandidate<&str>> = vec![];
        assert!(choose(&scope, unavailable, u64::MAX).is_none());
    }

    #[test]
    fn stale_scope_cannot_beat_current_candidate() {
        let prior = DispatchScope::new();
        let current = DispatchScope::new();
        let c = vec![candidate(&prior, Route::ExactRebind, 0, "stale"),
            candidate(&current, Route::ApproxRebind, 2, "fresh")];
        let s = choose(&current, c, 5).unwrap();
        assert_eq!(s.prepared, "fresh");
        let stale = vec![candidate(&prior, Route::DirectReplay, 1, "old full-state plan")];
        assert!(choose(&current, stale, u64::MAX).is_none());
    }

    #[test]
    fn checks_overflow_on_product_and_addition() {
        let scope = DispatchScope::new();
        let estimates = [
            WorkEstimate { steps: 2, per_step: u64::MAX, ..WorkEstimate::default() },
            WorkEstimate { fixed: 1, prepare: u64::MAX, ..WorkEstimate::default() },
            WorkEstimate { fixed: u64::MAX, steps: 1, per_step: 1, prepare: 0 },
        ];
        for e in estimates {
            assert!(ValidatedCandidate::new(&scope, Route::PartialReplay, e, "overflow").is_none());
        }
        let boundary = WorkEstimate { steps: 1, per_step: u64::MAX, ..WorkEstimate::default() };
        let c = ValidatedCandidate::new(&scope, Route::ExactRebind, boundary, "boundary").unwrap();
        assert_eq!(choose(&scope, [c], u64::MAX).unwrap().work, u64::MAX);
        assert_eq!(WorkEstimate { steps: 0, per_step: u64::MAX,
            ..WorkEstimate::default() }.checked_total(), Some(0));
    }

    #[test]
    fn budget_and_route_safety_ties() {
        let scope = DispatchScope::new();
        let routes = [Route::ApproxRebind, Route::BoundedRebind, Route::DirectReplay, Route::PartialReplay, Route::ExactRebind];
        for expected in routes {
            // Remove all routes above expected's tie priority; reverse input order.
            let cs = routes.into_iter().filter(|r|r.priority() >= expected.priority())
                .map(|r| candidate(&scope, r, 8, "admitted"));
            let s = choose(&scope, cs, 8).unwrap();
            assert_eq!(s.route, expected);
        }
        let cs = routes.into_iter().map(|r|candidate(&scope, r, 8, "exceeds"));
        assert!(choose(&scope, cs, 7).is_none());
        let c = [candidate(&scope, Route::ExactRebind, 0, "zero")];
        assert_eq!(choose(&scope,c,0).unwrap().work,0);
    }

    #[test]
    fn checked_cost_not_fixed_mode_preference() {
        let scope=DispatchScope::new();
        let partial = ValidatedCandidate::new(&scope, Route::PartialReplay, WorkEstimate {
            prepare: 9, fixed: 7, steps: 12, per_step: 3 }, "partial").unwrap();
        let direct = ValidatedCandidate::new(&scope, Route::DirectReplay, WorkEstimate {
            prepare: 0, fixed: 2, steps: 4, per_step: 10 }, "direct").unwrap();
        let e = candidate(&scope,Route::ExactRebind,100,"exact");
        let s=choose(&scope,[partial,direct,e],u64::MAX).unwrap();
        assert_eq!((s.route,s.work,s.prepared),(Route::DirectReplay,42,"direct"));
    }

    #[test]
    fn identical_route_tie_preserves_first_payload() {
        let scope=DispatchScope::new();
        let s=choose(&scope,[candidate(&scope,Route::PartialReplay,17,"first"),
            candidate(&scope,Route::PartialReplay,17,"second")],u64::MAX).unwrap();
        assert_eq!(s.prepared,"first");
    }
}
