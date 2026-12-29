//! Direct-reference regression for certified suffixes, coordinate support and
//! bounded caller-owned contract cache.
use std::sync::Arc;
use wsg_dynamic_observation::{Model,Matrix,Rat,Timeline,ObservationCache,Strategy,Session,DynamicError,Error};
use wsg_dynamic_observation::runtime::{Runtime,Retention,SwitchOptions,Policy};
fn r(n:i128,d:i128)->Rat{Rat::new(n,d).unwrap()}
fn m(rows:usize,cols:usize,ns:&[i128])->Matrix{Matrix::new(rows,cols,ns.iter().map(|&v|r(v,1)).collect()).unwrap()}
fn zero(rows:usize,cols:usize)->Matrix{Matrix::zeros(rows,cols).unwrap()}
fn sensor(n:usize,j:usize)->Matrix{
    let mut d=vec![Rat::ZERO;n];d[j]=Rat::ONE;Matrix::new(1,n,d).unwrap()
}
fn mv(a:&Matrix,x:&[Rat])->Vec<Rat>{
    assert_eq!(a.cols(),x.len());
    (0..a.rows()).map(|i|(0..a.cols()).fold(Rat::ZERO,|b,j|b.plus(a.get(i,j).unwrap().times(x[j]).unwrap()).unwrap())).collect()
}
fn plus(a:Vec<Rat>,b:Vec<Rat>)->Vec<Rat>{
    a.into_iter().zip(b).map(|(a,b)|a.plus(b).unwrap()).collect()
}
fn tline()->Arc<Timeline>{
    Timeline::new(Model::new(vec![m(2,2,&[1,1,0,1]);3],vec![m(2,1,&[0,1]);3],vec![zero(0,2);4]).unwrap())
}
#[test]
fn suffix_validity_and_timeline_atomicity(){
    let t=tline();let p=t.compile(vec![sensor(2,0);4]).unwrap();
    let x=vec![r(2,1),r(3,1)];
    let future=t.compile_at(2,vec![sensor(2,1);2],Strategy::Coordinate).unwrap();
    assert_eq!(future.valid_from(),2);
    assert_eq!(future.rank_at(0),None);assert_eq!(future.basis(1),None);
    assert_eq!(future.rank_at(2),Some(1));assert_eq!(future.rank_at(4),None);
    assert!(Runtime::start(future.clone(),&x,Retention::Replay).is_err());
    assert!(matches!(Session::start(future.clone(),&x,true),Err(DynamicError::InvalidTime)));
    let mut rt=Runtime::start(p.clone(),&x,Retention::Replay).unwrap();
    let old=rt.observe().unwrap(); let gen=rt.generation();
    for policy in [Policy::RebindOnly,Policy::DirectReplayOnly,Policy::PartialReplayOnly,Policy::ApproxOnly,Policy::AutoExact,Policy::AutoBounded]{
        assert!(rt.switch(future.clone(),SwitchOptions{policy,tolerance:Rat::ZERO,max_work:u64::MAX}).is_err());
        assert_eq!(rt.observe().unwrap(),old);assert_eq!(rt.generation(),gen);assert_eq!(rt.time(),0);
    }
    let (mut sess,ck)=Session::start(p,&x,true).unwrap();
    assert_eq!(sess.try_switch(future.clone()),Err(DynamicError::InvalidTime));
    for _ in 0..2{rt.advance(&[Rat::ONE]).unwrap();sess.advance(&[Rat::ONE]).unwrap()}
    let foreign=tline().compile_at(2,vec![sensor(2,1);2],Strategy::Coordinate).unwrap();
    assert!(rt.switch(foreign,SwitchOptions::default()).is_err());
    rt.switch(future.clone(),SwitchOptions::default()).unwrap();
    sess.switch_with_checkpoint(future,&ck).unwrap();
    assert_eq!(rt.observe().unwrap().values,vec![r(5,1)]);
    assert_eq!(sess.observe().unwrap(),vec![r(5,1)]);
    rt.advance(&[Rat::ONE]).unwrap();assert_eq!(rt.observe().unwrap().values,vec![r(6,1)]);
    assert_eq!(t.compile_at(4,vec![],Strategy::RowSpace).unwrap_err(),DynamicError::InvalidTime);
    assert_eq!(t.compile_at(2,vec![zero(0,1),zero(0,2)],Strategy::Coordinate).unwrap_err(),DynamicError::Computation(Error::Shape));
}
#[test]
fn cache_exact_keys_lru_and_payload(){
    let t=tline();let mut cache=ObservationCache::new(t.clone(),2).unwrap();
    let c=vec![sensor(2,0);4];
    let a=cache.compile_at(0,c.clone(),Strategy::Coordinate).unwrap();
    let b=cache.compile_at(0,c.clone(),Strategy::RowSpace).unwrap();
    let ah=cache.compile_at(0,c.clone(),Strategy::Coordinate).unwrap();
    assert!(Arc::ptr_eq(&a,&ah));assert!(!Arc::ptr_eq(&a,&b));
    let s=cache.stats();assert_eq!((s.hits,s.misses,s.entries,s.evictions),(1,2,2,0));
    assert_eq!(s.shared_dynamics_entries,18); // three 2x2 A plus three 2x1 B
    assert_eq!(s.cached_observation_entries,16);
    assert_eq!(a.shared_dynamics_entries(),18);assert_eq!(a.observation_entries(),8);
    let later=cache.compile_at(1,c[1..].to_vec(),Strategy::Coordinate).unwrap();
    assert_eq!(later.valid_from(),1);assert_eq!(cache.stats().evictions,1);
    let a2=cache.compile_at(0,c.clone(),Strategy::Coordinate).unwrap();assert!(Arc::ptr_eq(&a,&a2));
    let b2=cache.compile_at(0,c.clone(),Strategy::RowSpace).unwrap();assert!(!Arc::ptr_eq(&b,&b2));
    assert!(cache.compile_at(1,vec![],Strategy::Coordinate).is_err());assert_eq!(cache.stats().entries,2);
    let mut other=ObservationCache::new(tline(),2).unwrap();
    let foreign=other.compile_at(0,c.clone(),Strategy::Coordinate).unwrap();assert!(!Arc::ptr_eq(&foreign,&a));
    let mut disabled=ObservationCache::new(t,0).unwrap();
    let first=disabled.compile_at(0,c.clone(),Strategy::Full).unwrap();
    let second=disabled.compile_at(0,c,Strategy::Full).unwrap();
    assert!(!Arc::ptr_eq(&first,&second));assert_eq!(disabled.stats().entries,0);
    cache.clear();assert_eq!(cache.stats().cached_owned_payload_bytes,0);
    assert_eq!(cache.stats().shared_dynamics_entries,18);
}
#[test]
fn coordinate_solves_recorded_rref_denominator_limit(){
    const S:usize=12; const N:usize=2*S; const H:usize=8;
    let mut a=vec![Rat::ZERO;N*N];let mut b=vec![Rat::ZERO;N*2];
    for i in 0..S{
        a[i*N+i]=r(2,1);
        for j in [i.checked_sub(1),if i+1<S{Some(i+1)}else{None}].into_iter().flatten(){
            a[i*N+i]=a[i*N+i].minus(r(1,8)).unwrap();
            a[i*N+j]=r(1,8);
        }
        a[i*N+i+S]=r(-1,1);a[(i+S)*N+i]=Rat::ONE;
    }
    b[2*2]=Rat::ONE;b[9*2+1]=Rat::ONE;
    let a=Matrix::new(N,N,a).unwrap();let b=Matrix::new(N,2,b).unwrap();
    let t=Timeline::new(Model::new(vec![a.clone();H],vec![b.clone();H],vec![zero(0,N);H+1]).unwrap());
    let mut n=0;
    for (at,points,window) in [(0,vec![4],8),(4,vec![3],2),(7,vec![3,4],1)]{
        let cols=(0..=H).map(|u|{
            if u<at||u>at+window{return zero(0,N)}
            let mut d=vec![Rat::ZERO;points.len()*N];for(i,&j) in points.iter().enumerate(){d[i*N+j]=Rat::ONE}
            Matrix::new(points.len(),N,d).unwrap()
        }).collect::<Vec<_>>();
        assert_eq!(t.compile(cols.clone()).unwrap_err(),DynamicError::Computation(Error::DenominatorLimit));
        let coord=t.compile_at(at,cols[at..].to_vec(),Strategy::Coordinate).unwrap();
        let full=t.compile_at(at,cols[at..].to_vec(),Strategy::Full).unwrap();
        assert_eq!(full.rank_at(at),Some(N));
        let base=(0..S).map(|i|r(i as i128-5,16)).collect::<Vec<_>>();
        let mut x=base.iter().chain(&base).copied().collect::<Vec<_>>();
        let start=t.compile_at(0,vec![zero(0,N);H+1],Strategy::Coordinate).unwrap();
        let mut rc=Runtime::start(start.clone(),&x,Retention::Replay).unwrap();
        let mut rf=Runtime::start(start,&x,Retention::Replay).unwrap();
        for u in 0..=H{
            if u==at{rc.switch(coord.clone(),SwitchOptions::default()).unwrap();rf.switch(full.clone(),SwitchOptions::default()).unwrap();}
            let y=mv(&cols[u],&x);
            assert_eq!(rc.observe().unwrap().values,y);assert_eq!(rf.observe().unwrap().values,y);n+=y.len();
            if u<H{let input=vec![r(1,32),r(-1,32)];x=plus(mv(&a,&x),mv(&b,&input));
                rc.advance(&input).unwrap();rf.advance(&input).unwrap();}
        }
    }
    assert_eq!(n,16);println!("3 legacy denominator-limit negative contracts passed coordinate/full reference, {n} observations");
}
fn rng(s:&mut u64)->u64{*s=s.wrapping_mul(6364136223846793005).wrapping_add(1);*s>>32}
fn random_matrix(s:&mut u64,rows:usize,cols:usize)->Matrix{
    Matrix::new(rows,cols,(0..rows*cols).map(|_|r((rng(s)%5) as i128-2,2)).collect()).unwrap()
}
#[test]
fn varying_dimensions_all_suffix_strategies_with_direct_reference(){
    let mut s=0xcafe_1234u64;let h=4;let mut observations=0;let mut switches=0;let mut zeros=0;
    for _ in 0..80 {
        let ns=(0..=h).map(|_|(rng(&mut s)%4)as usize).collect::<Vec<_>>();
        let ms=(0..h).map(|_|(rng(&mut s)%3)as usize).collect::<Vec<_>>();
        let a=(0..h).map(|t|random_matrix(&mut s,ns[t+1],ns[t])).collect::<Vec<_>>();
        let b=(0..h).map(|t|random_matrix(&mut s,ns[t+1],ms[t])).collect::<Vec<_>>();
        let t=Timeline::new(Model::new(a.clone(),b.clone(),ns.iter().map(|&n|zero(0,n)).collect()).unwrap());
        let mut x=(0..ns[0]).map(|_|r((rng(&mut s)%7) as i128-3,2)).collect::<Vec<_>>();
        let initial=t.compile_at(0,ns.iter().map(|&n|zero(0,n)).collect(),Strategy::Coordinate).unwrap();
        let mut session=Runtime::start(initial,&x,Retention::Replay).unwrap();
        for at in 0..=h{
            let cols=(at..=h).map(|u|{let rows=(rng(&mut s)%4)as usize; random_matrix(&mut s,rows,ns[u])}).collect::<Vec<_>>();
            let truth=mv(&cols[0],&x);
            for strategy in [Strategy::Coordinate,Strategy::Full,Strategy::RowSpace]{
                let q=t.compile_at(at,cols.clone(),strategy).unwrap();
                if at>0{assert_eq!(q.rank_at(at-1),None)}
                if q.rank_at(at)==Some(0){zeros+=1}
                session.switch(q,SwitchOptions::default()).unwrap();
                let obs=session.observe().unwrap();assert_eq!(obs.values,truth);assert!(obs.abs_error.iter().all(|v|v.is_zero()));
                observations+=truth.len();switches+=1;
            }
            if at<h{
                let v=(0..ms[at]).map(|_|r((rng(&mut s)%7) as i128-3,2)).collect::<Vec<_>>();
                x=plus(mv(&a[at],&x),mv(&b[at],&v));session.advance(&v).unwrap();
            }
        }
    }
    assert!(zeros>0);assert_eq!(switches,1200);println!("80 varying-dimension systems: {switches} suffix switches, {observations} exact observations ({zeros} zero-rank plans)");
}
