//! Exact structural partial checkpoint replay for a finite immutable timeline.
//! Intended as a private child module of the runtime. It is not an approximate
//! predictor and assumes the checkpoint and complete actual input history have
//! already been authenticated by the caller.
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct PartialWork {
    /// Dense coefficient positions inspected while preparing this plan:
    /// all target positions and A/B positions in selected destination rows.
    /// Excludes mask/list management, allocation, model/shape validation.
    pub(super) plan_entries: usize,
    /// Number of selected nonzero A/B/target coefficients visited in execution,
    /// including coefficients whose vector element is zero. Not FLOPs.
    pub(super) execute_entries: usize,
    /// Number of state and final target row values produced.
    /// Excludes initial checkpoint coordinates and separate A/B accumulation.
    pub(super) rows: usize,
}

type Row = Vec<(usize, Rat)>;
struct StepRow {
    index: usize,
    a: Row,
    b: Row,
}
struct Step {
    t: usize,
    rows: Vec<StepRow>,
}

pub(super) struct PartialPlan<'m> {
    // A prepared plan borrows its exact model, avoiding accidental reuse
    // against a different dynamics object, even if dimensions agree.
    model: &'m Model,
    from: usize,
    at: usize,
    initial: Vec<usize>,
    steps: Vec<Step>,
    target: Vec<Row>,
    work: PartialWork,
}

fn count(v: &mut usize, added: usize) -> Result<()> {
    *v = v.checked_add(added).ok_or(Error::SizeLimit)?;
    Ok(())
}

fn validate_plan(model: &Model, from: usize, at: usize, target: &Matrix) -> Result<()> {
    if from > at || at > model.h() || target.cols != model.n[at] {
        return Err(Error::Shape);
    }
    if target.rows.checked_mul(target.cols).ok_or(Error::SizeLimit)? != target.data.len() {
        return Err(Error::Shape);
    }
    Ok(())
}

// Preserve increasing column order, as in the dense reference, so each row
// has the same intermediate checked-rational accumulation order.
fn scan_row(m: &Matrix, i: usize, work: &mut PartialWork) -> Result<Row> {
    count(&mut work.plan_entries, m.cols)?;
    let mut result = Vec::new();
    for j in 0..m.cols {
        let v = m.at(i, j);
        if !v.is_zero() {
            result.push((j, v));
        }
    }
    count(&mut work.execute_entries, result.len())?;
    Ok(result)
}

/// Prepare a reusable plan once. Returned plan can execute many sessions
/// of the same immutable model, time window and target; provenance of
/// checkpoint/input history remains a separate caller obligation.
pub(super) fn prepare_partial<'m>(
    model: &'m Model,
    from: usize,
    at: usize,
    target: &Matrix,
) -> Result<PartialPlan<'m>> {
    validate_plan(model, from, at, target)?;

    let mut work = PartialWork::default();
    let mut need = vec![false; model.n[at]];
    let mut observations = Vec::with_capacity(target.rows);
    count(&mut work.rows, target.rows)?;
    for i in 0..target.rows {
        let row = scan_row(target, i, &mut work)?;
        for &(j, _) in &row { need[j] = true }
        observations.push(row);
    }

    // At t=at retain coordinates used by target. A selected destination
    // row at t+1 depends on every nonzero A_t entry in that row and the
    // corresponding known B_t input row. This follows actual coefficients,
    // not locality, geometry or graph distance, and can overapproximate
    // algebraic support when terms cancel.
    let mut steps = Vec::with_capacity(at - from);
    for t in (from..at).rev() {
        let mut previous_need = vec![false; model.n[t]];
        let mut rows = Vec::new();
        for (index, selected) in need.into_iter().enumerate() {
            if !selected { continue }
            let a = scan_row(&model.a[t], index, &mut work)?;
            let b = scan_row(&model.b[t], index, &mut work)?;
            for &(j, _) in &a { previous_need[j] = true }
            rows.push(StepRow { index, a, b });
        }
        count(&mut work.rows, rows.len())?;
        steps.push(Step { t, rows });
        need = previous_need;
    }
    steps.reverse();
    let initial = need.into_iter().enumerate()
        .filter_map(|(i, selected)| selected.then_some(i)).collect();
    Ok(PartialPlan { model, from, at, initial, steps, target: observations, work })
}

fn dot_state(row: &Row, values: &[Option<Rat>], visited: &mut usize) -> Result<Rat> {
    count(visited, row.len())?;
    let mut result = Rat::ZERO;
    for &(j, w) in row {
        // An omitted state is never implicitly zero. A missing dependency
        // is an internal plan error rather than silent corruption.
        let x = values.get(j).and_then(|v| *v).ok_or(Error::FactorMismatch)?;
        result = result.plus(w.times(x)?)?;
    }
    Ok(result)
}
fn dot_input(row: &Row, values: &[Rat], visited: &mut usize) -> Result<Rat> {
    count(visited, row.len())?;
    let mut result = Rat::ZERO;
    for &(j, w) in row {
        let x = *values.get(j).ok_or(Error::Shape)?;
        result = result.plus(w.times(x)?)?;
    }
    Ok(result)
}

impl PartialPlan<'_> {
    pub(super) fn work(&self) -> PartialWork { self.work }

    /// x is the full state at 'from'. history spans exactly [0, at),
    /// with each input dimension checked even if earlier than 'from'.
    /// On error no caller state is changed; successful return is target*x_at
    /// plus the number of nonzero coefficients actually visited.
    pub(super) fn execute(&self, x: &[Rat], history: &[Vec<Rat>]) -> Result<(Vec<Rat>, usize)> {
        if x.len() != self.model.n[self.from] || history.len() != self.at ||
            history.iter().zip(&self.model.m).any(|(u, &m)| u.len() != m) {
            return Err(Error::Shape);
        }
        let mut cur = vec![None; self.model.n[self.from]];
        for &i in &self.initial { cur[i] = Some(x[i]); }
        let mut visited = 0usize;
        for step in &self.steps {
            let mut next = vec![None; self.model.n[step.t+1]];
            for row in &step.rows {
                let a = dot_state(&row.a, &cur, &mut visited)?;
                let b = dot_input(&row.b, &history[step.t], &mut visited)?;
                next[row.index] = Some(a.plus(b)?);
            }
            cur = next;
        }
        let mut y = Vec::with_capacity(self.target.len());
        for row in &self.target {
            y.push(dot_state(row, &cur, &mut visited)?);
        }
        if visited != self.work.execute_entries {
            return Err(Error::FactorMismatch);
        }
        Ok((y, visited))
    }
}

/// Estimate the plan/execute metrics by actually preparing and dropping a
/// plan; if this is followed by partial_replay, preparation happens twice.
/// Prefer prepare_partial().work() + prepared.execute() when dispatching.
#[allow(dead_code)]
pub(super) fn partial_work(model: &Model, from: usize, at: usize, target: &Matrix) -> Result<PartialWork> {
    Ok(prepare_partial(model, from, at, target)?.work())
}

#[allow(dead_code)]
pub(super) fn partial_replay(
    model: &Model, from: usize, x: &[Rat], at: usize, history: &[Vec<Rat>], target: &Matrix,
) -> Result<(Vec<Rat>, usize)> {
    prepare_partial(model, from, at, target)?.execute(x, history)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn r(n: i128) -> Rat { Rat::new(n, 1).unwrap() }
    fn ref_mv(m: &Matrix, x: &[Rat]) -> Vec<Rat> {
        assert_eq!(m.cols(), x.len());
        let mut v = Vec::new();
        for i in 0..m.rows() {
            let mut s = Rat::ZERO;
            for j in 0..x.len() {
                s = s.plus(m.get(i,j).unwrap().times(x[j]).unwrap()).unwrap();
            }
            v.push(s);
        }
        v
    }
    fn ref_step(model: &Model, t: usize, x: &[Rat], u: &[Rat]) -> Vec<Rat> {
        ref_mv(&model.a[t], x).into_iter().zip(ref_mv(&model.b[t], u))
            .map(|(a,b)| a.plus(b).unwrap()).collect()
    }
    fn gen(seed: &mut u64, m: usize, n: usize) -> Matrix {
        Matrix::new(m,n,(0..m*n).map(|_|{
            *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let k = (*seed >> 32) % 7;
            if k < 3 { Rat::ZERO } else { Rat::new(k as i128-5, 2).unwrap() }
        }).collect()).unwrap()
    }
    #[test]
    fn exact_variable_shape_all_checkpoint_windows() {
        let mut seed=42;
        let mut checks=0;
        for case in 0..64 {
            let h=1+case%5;
            let dims:Vec<_>=(0..=h).map(|t|(case*3+t*5)%7).collect();
            let inputs:Vec<_>=(0..h).map(|t|(case*5+t*3)%4).collect();
            let a=(0..h).map(|t|gen(&mut seed,dims[t+1],dims[t])).collect();
            let b=(0..h).map(|t|gen(&mut seed,dims[t+1],inputs[t])).collect();
            let c=dims.iter().map(|&n|Matrix::zeros(0,n).unwrap()).collect();
            let model=Model::new(a,b,c).unwrap();
            let mut states=vec![(0..dims[0]).map(|i|r(i as i128-2)).collect::<Vec<_>>()];
            let history:Vec<_>=inputs.iter().map(|&m|(0..m).map(|j|r(j as i128-1)).collect::<Vec<_>>()).collect();
            for t in 0..h {
                states.push(ref_step(&model,t,&states[t],&history[t]));
            }
            for at in 0..=h {
                let target=gen(&mut seed,(case+at)%4,dims[at]);
                for from in 0..=at {
                    let prepared=prepare_partial(&model,from,at,&target).unwrap();
                    let work=partial_work(&model,from,at,&target).unwrap();
                    assert_eq!(prepared.work(),work);
                    let (out,visited)=partial_replay(&model,from,&states[from],at,&history[..at],&target).unwrap();
                    assert_eq!(out,ref_mv(&target,&states[at]));
                    assert_eq!(visited,work.execute_entries);
                    let other=prepared.execute(&states[from],&history[..at]).unwrap();
                    assert_eq!(other,(out,visited));
                    checks+=1;
                }
            }
        }
        assert_eq!(checks,694);
    }
    #[test]
    fn nonlocal_nonzero_pattern_preserved_and_metrics() {
        let mut a=Matrix::zeros(8,8).unwrap();
        a.set(0,7,r(2)); a.set(0,1,r(-1));
        let mut b=Matrix::zeros(8,1).unwrap(); b.set(0,0,r(3));
        let model=Model::new(vec![a],vec![b],vec![Matrix::zeros(0,8).unwrap();2]).unwrap();
        let target=Matrix::new(1,8,vec![r(1),r(0),r(0),r(0),r(0),r(0),r(0),r(0)]).unwrap();
        let x=vec![r(0),r(4),r(999),r(999),r(999),r(999),r(999),r(9)];
        let (v,w)=partial_replay(&model,0,&x,1,&[vec![r(5)]],&target).unwrap();
        assert_eq!(v,vec![r(29)]); assert_eq!(w,4);
        assert_eq!(partial_work(&model,0,1,&target).unwrap(),PartialWork{plan_entries:17,execute_entries:4,rows:2});
    }
    #[test]
    fn empty_dimensions_and_history_validation() {
        let model=Model::new(vec![Matrix::zeros(0,2).unwrap(),Matrix::zeros(1,0).unwrap()],
            vec![Matrix::zeros(0,1).unwrap(),Matrix::new(1,1,vec![r(2)]).unwrap()],
            vec![Matrix::zeros(0,2).unwrap(),Matrix::zeros(0,0).unwrap(),Matrix::zeros(0,1).unwrap()]).unwrap();
        let x=vec![r(3),r(4)];
        let target=Matrix::new(1,1,vec![r(3)]).unwrap();
        let history=vec![vec![r(8)],vec![r(5)]];
        assert_eq!(partial_replay(&model,0,&x,2,&history,&target).unwrap(),(vec![r(30)],2));
        let z=Matrix::zeros(3,0).unwrap();
        assert_eq!(partial_replay(&model,0,&x,1,&history[..1],&z).unwrap(),(vec![r(0);3],0));
        let none=Matrix::zeros(0,1).unwrap();
        assert_eq!(partial_replay(&model,0,&x,2,&history,&none).unwrap(),(vec![],0));
        assert_eq!(partial_replay(&model,1,&[],2,&history,&target).unwrap(),(vec![r(30)],2));
        for (from,at) in [(2,1),(0,usize::MAX)] {
            assert_eq!(partial_replay(&model,from,&x,at,&history,&target),Err(Error::Shape));
        }
        assert_eq!(partial_replay(&model,0,&[],2,&history,&target),Err(Error::Shape));
        assert_eq!(partial_replay(&model,0,&x,2,&history[..1],&target),Err(Error::Shape));
        assert_eq!(partial_replay(&model,0,&x,2,&[vec![],vec![r(5)]],&target),Err(Error::Shape));
        assert_eq!(partial_replay(&model,1,&[],2,&[vec![],vec![r(5)]],&target),Err(Error::Shape));
        assert_eq!(partial_replay(&model,0,&x,2,&history,&Matrix::zeros(1,2).unwrap()),Err(Error::Shape));
    }
    #[test]
    fn selected_overflow_rejected_unselected_overflow_not_computed() {
        let a=Matrix::new(2,2,vec![r(1),r(0),r(0),r(2)]).unwrap();
        let model=Model::new(vec![a],vec![Matrix::zeros(2,0).unwrap()],vec![Matrix::zeros(0,2).unwrap();2]).unwrap();
        let x=vec![r(3),r(NUM_MAX)];
        let first=Matrix::new(1,2,vec![r(1),r(0)]).unwrap();
        let last=Matrix::new(1,2,vec![r(0),r(1)]).unwrap();
        let hist=[vec![]];
        assert_eq!(partial_replay(&model,0,&x,1,&hist,&first).unwrap(),(vec![r(3)],2));
        assert_eq!(partial_replay(&model,0,&x,1,&hist,&last),Err(Error::NumeratorLimit));
        assert_eq!(partial_replay(&model,0,&x,0,&[],&last).unwrap(),(vec![x[1]],1));
    }
    #[test]
    fn omitted_state_is_not_zero() {
        let row=vec![(0,r(1))];
        assert_eq!(dot_state(&row,&[None],&mut 0usize),Err(Error::FactorMismatch));
    }
}
