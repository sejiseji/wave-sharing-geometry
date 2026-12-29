//! Internal AOWS-019/OC-OP11 conservative coordinate-box admission.
//! All caller data here are PRIVATE state invariants derived and maintained by
//! Session. No public constructor for arbitrary state/error bounds. A Session
//! must enforce opaque timeline/epoch identity and transactional update.
//! Arithmetic is checked exact Rat, no floats or unchecked wrap.
use super::*;
use std::cmp::Ordering;

fn abs_rat(x:Rat)->Result<Rat>{
    let (n,d)=x.parts();
    Rat::new(n.checked_abs().ok_or(Error::Overflow)?,d)
}

pub(super) fn abs_vector(x:&[Rat])->Result<Vec<Rat>>{
    x.iter().copied().map(abs_rat).collect()
}

fn nonnegative(x:&[Rat])->Result<()>{
    if x.iter().any(|r|r.parts().0<0){Err(Error::FactorMismatch)}else{Ok(())}
}

/// Exact comparison without cross-products that might overflow on two legal Rat.
/// Euclidean/continued-fraction comparison on nonnegative fractions.
fn cmp_nonnegative(a:Rat,b:Rat)->Result<Ordering>{
    let (mut n1,mut d1)=a.parts();
    let (mut n2,mut d2)=b.parts();
    if n1<0||n2<0||d1<=0||d2<=0{return Err(Error::FactorMismatch)}
    let mut reversed=false;
    loop{
        let q1=n1/d1;let q2=n2/d2;
        let r1=n1%d1;let r2=n2%d2;
        let mut ord=q1.cmp(&q2);
        if ord==Ordering::Equal{
            if r1==0||r2==0{
                ord=r1.cmp(&r2);
            }else{
                // Equal integer parts: compare reciprocals of the fractional parts.
                (n1,d1)=(d1,r1);(n2,d2)=(d2,r2);
                reversed=!reversed;continue
            }
        }
        return Ok(if reversed{ord.reverse()}else{ord})
    }
}

fn abs_dense_mv(a:&Matrix,x:&[Rat])->Result<Vec<Rat>>{
    if a.cols!=x.len(){return Err(Error::Shape)}
    nonnegative(x)?;
    let mut out=vec![Rat::ZERO;a.rows];
    for(i,v)in out.iter_mut().enumerate(){
        for(j,&b)in x.iter().enumerate(){
            if !b.is_zero()&&!a.at(i,j).is_zero(){
                *v=v.plus(abs_rat(a.at(i,j))?.times(b)?)?;
            }
        }
    }
    Ok(out)
}

fn abs_sparse_mv(a:&Sparse,x:&[Rat])->Result<Vec<Rat>>{
    if a.cols!=x.len(){return Err(Error::Shape)}
    nonnegative(x)?;
    let mut out=Vec::with_capacity(a.rows.len());
    for row in &a.rows{
        let mut v=Rat::ZERO;
        for &(j,w) in row{
            if !x[j].is_zero(){v=v.plus(abs_rat(w)?.times(x[j])?)?}
        }
        out.push(v);
    }
    Ok(out)
}

fn add(a:Vec<Rat>,b:Vec<Rat>)->Result<Vec<Rat>>{
    if a.len()!=b.len(){return Err(Error::Shape)}
    a.into_iter().zip(b).map(|(x,y)|x.plus(y)).collect()
}

/// From internally trusted |x_t|≤bound and the actual common input u_t:
/// |x_{t+1}|≤|A_t| bound+|B_t u_t|.
/// This stores a full-width bound vector, not a hidden state reconstruction.
pub(super) fn advance_state_bound(model:&Model,t:usize,bound:&[Rat],u:&[Rat])->Result<Vec<Rat>>{
    let a=model.a.get(t).ok_or(Error::Shape)?;
    let b=model.b.get(t).ok_or(Error::Shape)?;
    // Evaluate actual known input term before taking abs, preserving exact cancellation.
    add(abs_dense_mv(a,bound)?,abs_vector(&dense_mv(b,u)?)?)
}

/// Propagate an existing coordinate error under the plan's exact factors.
pub(super) fn propagate_error(plan:&Plan,t:usize,err:&[Rat])->Result<Vec<Rat>>{
    abs_sparse_mv(plan.a.get(t).ok_or(Error::Shape)?,err)
}
pub(super) fn observation_error(plan:&Plan,t:usize,err:&[Rat])->Result<Vec<Rat>>{
    abs_sparse_mv(plan.c.get(t).ok_or(Error::Shape)?,err)
}

/// Compare current known exact projection against its estimate within a certified bound.
/// Checked subtraction may itself refuse, which is fail closed.
pub(super) fn within_error(actual:&[Rat],estimate:&[Rat],err:&[Rat])->Result<bool>{
    if actual.len()!=estimate.len()||actual.len()!=err.len(){return Err(Error::Shape)}
    nonnegative(err)?;
    for ((&a,&z),&e) in actual.iter().zip(estimate).zip(err){
        if cmp_nonnegative(abs_rat(a.minus(z)?)?,e)?==Ordering::Greater{return Ok(false)}
    }
    Ok(true)
}

fn aligned(old:&Plan,new:&Plan,t:usize)->Result<()>{
    // ObservationPlan wraps a distinct Arc<Model> per C. Dynamics and dims
    // must be structurally equal here; opaque Timeline identity is checked by Session.
    if old.origin.n!=new.origin.n||old.origin.a!=new.origin.a||old.origin.b!=new.origin.b{
        return Err(Error::WrongOrigin)
    }
    if t>old.origin.h(){return Err(Error::Shape)}
    Ok(())
}

/// All tol rows map exactly, in order, to selected observations t..=H of plan.
/// This conservative bound iterates |F| b and then |D| b, not the potentially
/// tighter joint |D Φ E P| β+|D Φ M| ε; it may therefore reject usable switches.
pub(super) fn check_future(plan:&Plan,t:usize,err:&[Rat],tol:&[Vec<Rat>])->Result<()>{
    if t>plan.origin.h()||tol.len()!=plan.origin.h()-t+1{return Err(Error::Shape)}
    nonnegative(err)?;
    if plan.dims.get(t).copied()!=Some(err.len()){return Err(Error::Shape)}
    let mut e=err.to_vec();
    for (i,threshold) in tol.iter().enumerate(){
        nonnegative(threshold)?;
        let obs=observation_error(plan,t+i,&e)?;
        if obs.len()!=threshold.len(){return Err(Error::Shape)}
        for (&b,&tau) in obs.iter().zip(threshold){
            if cmp_nonnegative(b,tau)?==Ordering::Greater{return Err(Error::FactorMismatch)}
        }
        if t+i<plan.origin.h(){e=propagate_error(plan,t+i,&e)?}
    }
    Ok(())
}

/// Exact-factor switch from an *approximate* old coordinate still transports error.
pub(super) fn rebind_error(old:&Plan,new:&Plan,t:usize,err:&[Rat])->Result<Vec<Rat>>{
    aligned(old,new,t)?;
    let ob=old.basis(t).ok_or(Error::FactorMismatch)?;
    let nb=new.basis(t).ok_or(Error::FactorMismatch)?;
    let piv=old.pivots(t).ok_or(Error::FactorMismatch)?;
    let m=factor(nb,ob,piv)?;
    abs_dense_mv(&m,err)
}

/// Choose M = R_new restricted to old RREF pivot columns.
/// E = R_new-M R_old, zhat_new=M zhat_old (center=0, P=I),
/// err_new=|E| bound+|M| old_err. Assert every remaining observation fits tau.
/// A residual of zero is exact only if the transported previous error is also zero.
/// Returns no update until all arithmetic and all selected observation checks pass.
pub(super) fn approximate_switch(old:&Plan,new:&Plan,t:usize,z:&[Rat],old_err:&[Rat],state_bound:&[Rat],tol:&[Vec<Rat>])->Result<(Vec<Rat>,Vec<Rat>)>{
    aligned(old,new,t)?;
    let ob=old.basis(t).ok_or(Error::FactorMismatch)?;
    let nb=new.basis(t).ok_or(Error::FactorMismatch)?;
    let piv=old.pivots(t).ok_or(Error::FactorMismatch)?;
    check_rref(ob,piv)?;
    if nb.cols!=ob.cols||z.len()!=ob.rows||old_err.len()!=ob.rows||state_bound.len()!=ob.cols{
        return Err(Error::Shape)
    }
    nonnegative(old_err)?;nonnegative(state_bound)?;
    let m=nb.select(&(0..nb.rows).collect::<Vec<_>>(),piv);
    let mr=m.mul(ob)?;
    let mut e=Matrix::zeros(nb.rows,nb.cols)?;
    for i in 0..e.rows{for j in 0..e.cols{e.set(i,j,nb.at(i,j).minus(mr.at(i,j))?)}}
    let new_err=add(abs_dense_mv(&e,state_bound)?,abs_dense_mv(&m,old_err)?)?;
    let next=dense_mv(&m,z)?;
    check_future(new,t,&new_err,tol)?;
    Ok((next,new_err))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn q(n:i128)->Rat{Rat::new(n,1).unwrap()}
    fn f(n:i128,d:i128)->Rat{Rat::new(n,d).unwrap()}
    fn m(h:usize,w:usize,v:&[i128])->Matrix{Matrix::new(h,w,v.iter().copied().map(q).collect()).unwrap()}
    fn plans(a:Vec<Matrix>,b:Vec<Matrix>,co:Vec<Matrix>,cn:Vec<Matrix>)->(Plan,Plan){
        let old=Model::new(a.clone(),b.clone(),co).unwrap();
        let new=Model::new(a,b,cn).unwrap();
        (Plan::new(&old,Strategy::RowSpace).unwrap(),Plan::new(&new,Strategy::RowSpace).unwrap())
    }

    #[test]
    fn incompatible_same_rank_and_future_gain(){
        // Switching from x1 to x2, M=0. Current x2 error ≤ 0.01, later amplified to 1.
        let (old,new)=plans(vec![m(2,2,&[1,0,0,100])],vec![Matrix::zeros(2,0).unwrap()],
            vec![m(1,2,&[1,0]);2],vec![m(1,2,&[0,1]);2]);
        let z=vec![q(5)];let bound=vec![q(5),f(1,100)];let eps=vec![q(0)];
        assert_eq!(approximate_switch(&old,&new,0,&z,&eps,&bound,&[vec![f(1,100)],vec![f(1,10)]]),Err(Error::FactorMismatch));
        let (new_z,new_e)=approximate_switch(&old,&new,0,&z,&eps,&bound,&[vec![f(1,100)],vec![q(1)]]).unwrap();
        assert_eq!(new_z,vec![q(0)]);assert_eq!(new_e,vec![f(1,100)]);
        assert_eq!(propagate_error(&new,0,&new_e).unwrap(),vec![q(1)]);
        assert_eq!(advance_state_bound(&old.origin,0,&bound,&[]).unwrap(),vec![q(5),q(1)]);
    }

    #[test]
    fn old_error_and_unknown_coordinate_transport(){
        // Rnew=[1,1], old=[1,0]; selected pivot 0 implies M=1.
        let (old,new)=plans(vec![],vec![],vec![m(1,2,&[1,0])],vec![m(1,2,&[1,1])]);
        let (z,e)=approximate_switch(&old,&new,0,&[q(5)],&[f(1,10)],&[q(6),f(1,5)],&[vec![f(3,10)]]).unwrap();
        assert_eq!(z,vec![q(5)]);assert_eq!(e,vec![f(3,10)]);
        assert_eq!(approximate_switch(&old,&new,0,&[q(5)],&[f(1,10)],&[q(6),f(1,5)],&[vec![f(2,10)]]),Err(Error::FactorMismatch));
        assert!(within_error(&[f(53,10)],&z,&e).unwrap());
        assert!(!within_error(&[f(54,10)],&z,&e).unwrap());
        // exact row-space factor can rotate/scale old error via its matrix despite E=0.
        let (_,compatible)=plans(vec![],vec![],vec![m(1,2,&[1,0])],vec![m(1,2,&[3,0])]);
        assert_eq!(rebind_error(&old,&compatible,0,&[f(1,10)]).unwrap(),vec![f(1,10)]);
        assert_eq!(observation_error(&compatible,0,&[f(1,10)]).unwrap(),vec![f(3,10)]);
    }

    #[test]
    fn state_bound_common_input_cancellation(){
        let model=Model::new(vec![m(2,2,&[-2,1,0,1])],vec![m(2,2,&[3,-3,-1,1])],
            vec![Matrix::zeros(0,2).unwrap();2]).unwrap();
        assert_eq!(advance_state_bound(&model,0,&[q(1),q(2)],&[q(5),q(5)]).unwrap(),vec![q(4),q(2)]);
        assert_eq!(advance_state_bound(&model,0,&[q(-1),q(2)],&[q(5),q(5)]),Err(Error::FactorMismatch));
        assert_eq!(advance_state_bound(&model,1,&[q(1),q(2)],&[q(5),q(5)]),Err(Error::Shape));
    }

    #[test]
    fn tolerance_and_model_shape_fail(){
        let (old,new)=plans(vec![],vec![],vec![m(1,2,&[1,0])],vec![m(1,2,&[0,1])]);
        assert_eq!(approximate_switch(&old,&new,0,&[q(1)],&[q(0)],&[q(1),q(1)],&[]),Err(Error::Shape));
        assert_eq!(approximate_switch(&old,&new,0,&[q(1)],&[q(0)],&[q(1),q(1)],&[vec![]]),Err(Error::Shape));
        assert_eq!(approximate_switch(&old,&new,0,&[q(1)],&[q(0)],&[q(1),q(1)],&[vec![q(-1)]]),Err(Error::FactorMismatch));
        assert_eq!(approximate_switch(&old,&new,1,&[q(1)],&[q(0)],&[q(1),q(1)],&[]),Err(Error::Shape));
        let (_,bad)=plans(vec![m(2,2,&[1,0,0,1])],vec![Matrix::zeros(2,0).unwrap()],vec![m(1,2,&[1,0]);2],vec![m(1,2,&[0,1]);2]);
        assert_eq!(approximate_switch(&old,&bad,0,&[q(1)],&[q(0)],&[q(1),q(1)],&[vec![q(9)]]),Err(Error::WrongOrigin));
    }

    #[test]
    fn zero_rank_and_checked_fraction_comparison(){
        let (old,new)=plans(vec![],vec![],vec![Matrix::zeros(0,2).unwrap()],vec![Matrix::zeros(0,2).unwrap()]);
        assert_eq!(approximate_switch(&old,&new,0,&[],&[],&[q(2),q(3)],&[vec![]]).unwrap(),(vec![],vec![]));
        // Legal rationals whose cross-products would exceed i128.
        let a=f((1i128<<109)+1,(1i128<<61)-1);
        let b=f((1i128<<109)+1,(1i128<<61)-3);
        assert_eq!(cmp_nonnegative(a,b).unwrap(),Ordering::Less);
        assert_eq!(cmp_nonnegative(b,b).unwrap(),Ordering::Equal);
        assert_eq!(cmp_nonnegative(b,a).unwrap(),Ordering::Greater);
        // Many independent small fraction comparisons against safe cross-products.
        for n1 in 0..14 {for d1 in 1..10 {for n2 in 0..14 {for d2 in 1..10{
            assert_eq!(cmp_nonnegative(f(n1,d1),f(n2,d2)).unwrap(),(n1*d2).cmp(&(n2*d1)));
        }}}}
    }
}
