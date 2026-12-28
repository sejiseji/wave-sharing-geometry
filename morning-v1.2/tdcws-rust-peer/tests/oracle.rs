use std::sync::Arc;
use tdcws::{direct,observe,Schedule,Error};

type Mat=[[i128;2];2];
fn mat(m:usize)->Mat{std::array::from_fn(|i|std::array::from_fn(|j|((m>>(2*i+j))&1) as i128))}
fn sched(ms:&[Mat])->Arc<Schedule>{
    let edges=ms.iter().map(|m|(0..2).flat_map(|i|(0..2).filter_map(move |j|(m[i][j]!=0).then_some((i,j,m[i][j] as i64*4)))).collect()).collect();
    Schedule::new(2,edges).unwrap()
}
// Exact actual values for integer A, independent of author's numerator recurrence.
fn exact(ms:&[Mat],s:usize,d:usize)->Vec<[i128;2]> {
    let(mut prev,mut cur)=([0,0],std::array::from_fn(|i|i128::from(i==s)));
    let mut out=vec![cur];
    for m in &ms[d..]{
        let next=std::array::from_fn(|i|m[i][0]*cur[0]+m[i][1]*cur[1]-prev[i]);
        prev=cur;cur=next;out.push(cur);
    }out
}
fn verify(a:&[Mat],b:&[Mat]) {
    let (old,new)=(sched(b),sched(a));
    let keys=(0..=a.len()).flat_map(|d|(0..2).map(move|s|(s,d))).collect::<Vec<_>>();
    let cache=direct(&old,&keys).unwrap();
    let (updated,stats)=cache.update(&old,&new).unwrap();
    let fresh=direct(&new,&keys).unwrap();
    let mut queries=keys.iter().flat_map(|&(s,d)|(d..=a.len()).flat_map(move|t|(0..2).map(move|r|(s,d,r,t)))).collect::<Vec<_>>();
    queries.reverse();queries.push(queries[0]);
    let observed=observe(&new,&queries).unwrap();
    for (&(s,d,r,t),&x) in queries.iter().zip(&observed){assert_eq!(x,exact(a,s,d)[t-d][r]*4i128.pow((t-d) as u32));}
    let(mut samples,mut dirty,mut changed,mut rn,mut rz)=(0,0,0,0,0);
    for &(s,d) in &keys {
        let (baseline,target)=(exact(b,s,d),exact(a,s,d));
        let(mut mask,mut prior)=([false;2],[false;2]);
        for t in d..=a.len(){
            let age=t-d;
            for r in 0..2{
                let scale=4i128.pow(age as u32);
                assert_eq!(cache.get(s,d,r,t),Some(baseline[age][r]*scale));
                assert_eq!(updated.get(s,d,r,t),Some(target[age][r]*scale));
                assert_eq!(fresh.get(s,d,r,t),Some(target[age][r]*scale));
                samples+=1;
                changed+=usize::from(target[age][r]!=baseline[age][r]);
                if mask[r]{dirty+=1;}else if baseline[age][r]==0{rz+=1}else{rn+=1}
            }
            if t<a.len(){
                let next=std::array::from_fn(|i|prior[i]||(0..2).any(|j|(mask[j]&&a[t][i][j]!=0)||(baseline[age][j]!=0&&a[t][i][j]!=b[t][i][j])));
                prior=mask;mask=next;
            }
        }
    }
    assert_eq!((stats.samples,stats.possible_changed,stats.changed,stats.reused_nonzero,stats.reused_zero,stats.recomputed_rows),(samples,dirty,changed,rn,rz,dirty));
    assert_eq!(updated.logical_value_bytes(),samples*16);
    assert_eq!(stats.delta_entries,a.iter().zip(b).map(|(x,y)|(0..2).flat_map(|i|(0..2).map(move|j|usize::from(x[i][j]!=y[i][j]))).sum::<usize>()).sum::<usize>());
}
#[test]
fn exhaustive_3840_schedules_92160_coefficients(){
    let mut pairs=0;
    for x in 0..16{for y in 0..16{
        let b=[mat(x),mat(y)];
        for q in 0..2{for j in 0..4{
            let mut masks=[x,y];masks[q]^=1<<j;let a=[mat(masks[0]),mat(masks[1])];
            verify(&a,&b);pairs+=1;
            if [x,y][q]>>j&1!=0{
                let mut a=b;a[q][j/2][j%2]=-1;verify(&a,&b);pairs+=1;
            }
        }}
        for a in [b,[mat(y),mat(x)],[mat(x^15),mat(y^15)]]{verify(&a,&b);pairs+=1;}
    }}
    assert_eq!(pairs,3840);
}
#[test]
fn revision_identity_and_chain(){
    let old=sched(&[mat(1),mat(2)]);
    let equal_but_other=sched(&[mat(1),mat(2)]);
    let a=sched(&[mat(3),mat(4)]);
    let b=sched(&[mat(7),mat(8)]);
    let c=direct(&old,&[(0,0),(0,1),(0,2)]).unwrap();
    assert!(matches!(c.update(&equal_but_other,&a),Err(Error::WrongOrigin)));
    let (ca,_)=c.update(&old,&a).unwrap();
    assert!(matches!(ca.update(&old,&b),Err(Error::WrongOrigin)));
    let (cb,_)=ca.update(&a,&b).unwrap();
    let fresh=direct(&b,&[(0,0),(0,1),(0,2)]).unwrap();
    for d in 0..=2{for t in d..=2{for r in 0..2{assert_eq!(cb.get(0,d,r,t),fresh.get(0,d,r,t));}}}
    assert_eq!(c.get(0,0,0,0),Some(1));assert_eq!(c.get(0,2,0,1),None);
    assert_eq!(c.get(1,0,0,0),None);assert_eq!(c.get(0,0,2,0),None);
    let diffn=Schedule::new(1,vec![vec![],vec![]]).unwrap();
    let diffh=Schedule::new(2,vec![]).unwrap();
    assert!(matches!(c.update(&old,&diffn),Err(Error::Incompatible)));
    assert!(matches!(c.update(&old,&diffh),Err(Error::Incompatible)));
}
#[test]
fn directed_fraction_memory_and_launch_time(){
    let b=Schedule::new(3,vec![vec![],vec![],vec![]]).unwrap();
    let a=Schedule::new(3,vec![vec![(1,0,1)],vec![(2,1,1)],vec![]]).unwrap();
    let keys=[(0,0),(0,1),(2,0)];
    let base=direct(&b,&keys).unwrap();
    let (c,_)=base.update(&b,&a).unwrap();
    assert_eq!(c.get(0,0,2,2),Some(1)); // 1/16
    assert_eq!(c.get(2,0,0,2),Some(0)); // nonreciprocal
    assert_eq!(c.get(0,0,1,1),Some(1)); // 1/4
    assert_eq!(c.get(0,1,1,2),Some(0)); // age1 but other launch
    assert_eq!(c.get(0,0,0,2),Some(-16)); // -1 memory
    assert_eq!(c.get(0,0,1,3),Some(-16)); // age3 memory term
}
#[test]
fn malformed_and_overflow_rollback(){
    assert!(Schedule::new(0,vec![]).is_err());
    assert!(Schedule::new(4097,vec![]).is_err());
    assert!(Schedule::new(1,vec![vec![];33]).is_err());
    assert!(Schedule::new(1,vec![vec![(0,0,0)]]).is_err());
    assert!(Schedule::new(1,vec![vec![(0,0,17)]]).is_err());
    assert!(Schedule::new(1,vec![vec![(1,0,1)]]).is_err());
    assert!(Schedule::new(1,vec![vec![(0,0,1),(0,0,2)]]).is_err());
    let old=Schedule::new(2,vec![vec![];32]).unwrap();
    assert!(matches!(direct(&old,&[(2,0)]),Err(Error::BadKey)));
    assert!(matches!(direct(&old,&[(0,33)]),Err(Error::BadKey)));
    assert!(matches!(direct(&old,&[(0,0),(0,0)]),Err(Error::Duplicate)));
    let base=direct(&old,&[(0,0)]).unwrap();
    let explosive=Schedule::new(2,vec![vec![(0,0,16),(0,1,16),(1,0,16),(1,1,16)];32]).unwrap();
    assert!(matches!(direct(&explosive,&[(0,0)]),Err(Error::Overflow)));
    assert!(matches!(base.update(&old,&explosive),Err(Error::Overflow)));
    let (same,stats)=base.update(&old,&old).unwrap();
    assert_eq!(stats.changed,0);
    assert_eq!(same.get(0,0,0,2),Some(-16));assert_eq!(base.get(0,0,0,2),Some(-16));
}
#[test]
fn documented_checked_intermediate_order_counterexample(){
    // Every exact output fits i128, but direct scatter visits columns 0,2,1
    // while dirty-row gathering uses 0,1,2. In the final row two large
    // positives overflow if added first; cancelling early is safe.
    let full=vec![(0,0,16),(0,1,16),(0,2,16),(1,0,16),(1,1,16),(1,2,16),(2,0,16),(2,1,16),(2,2,16)];
    let mut b=vec![vec![(0,0,16),(1,0,16),(2,0,16)]];
    let mut equalize=full.clone();
    equalize[5].2=15;equalize[8].2=15;
    b.push(equalize);
    for _ in 0..20 {b.push(full.clone());}
    b.push(vec![(0,0,16),(2,0,16),(1,1,16)]);
    b.push(vec![]);
    assert_eq!(b.len(),24);
    let mut a=b.clone();
    a[23]=vec![(0,0,3),(0,1,-3),(0,2,3)];
    let old=Schedule::new(3,b).unwrap();
    let new=Schedule::new(3,a).unwrap();
    let baseline=direct(&old,&[(0,0)]).unwrap();
    let (updated,_)=baseline.update(&old,&new).unwrap();
    // Independent closed recurrence for the equal current values.
    let(mut prev,mut cur)=(16i128,752i128);
    for _ in 0..20{let next=48*cur-16*prev;prev=cur;cur=next;}
    let v=16*cur-16*prev;
    let expected=3*v-16*cur;
    assert_eq!(updated.get(0,0,0,24),Some(expected));
    assert!(matches!(direct(&new,&[(0,0)]),Err(Error::Overflow)));
}
