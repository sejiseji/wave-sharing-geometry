#![allow(dead_code)]
// Frozen copy of v0.4 (only entry point renamed).
include!("v04.rs");
use std::mem::size_of;

#[derive(Debug)]
struct Analysis {
    plan: Plan,
    starts: Vec<Vec<usize>>,
    logical: usize,
    prep_us: f64,
    read_us: f64,
    live: usize,
    layout: Layout,
}
impl Analysis {
    fn total(&self,n:usize)->f64{self.prep_us+self.read_us*n as f64}
}
// Compute causal support once per actual representative and reuse for
// estimate and cache construction. Memoization is scoped to one selection.
fn starts_for(m:&Medium,p:&Plan,h:usize,points:&[usize],dist:&mut BTreeMap<usize,Vec<usize>>)->Vec<Vec<usize>>{
    p.groups.iter().map(|(q,rr)|{
        let d=dist.entry(*q).or_insert_with(||{let all=distances(m,*q);points.iter().map(|&v|all[v]).collect()});
        rr.iter().map(|&r|lower(d[points.binary_search(&r).unwrap()],m.spec.beta,h)).collect()
    }).collect()
}
fn metric(m:&Medium,s:&[usize],r:&[usize],h:usize,e:&[Event],p:&Plan,starts:&[Vec<usize>],l:Layout)->(usize,f64,f64,usize){
    let live=starts.iter().filter(|x|x.iter().any(|&a|a<h)).count();
    let co=starts.iter().flatten().map(|&a|h-a).sum::<usize>();
    let idx=p.lookup.len()*size_of::<Loc>()
        +p.groups.iter().map(|(_,rr)|(1+rr.len())*size_of::<usize>()).sum::<usize>()
        +if l==Layout::TimeMajor{0}else{p.pairs*size_of::<usize>()};
    // Same cost coefficients as the v0.4 prototype: compare implementation,
    // not tune on these fixtures.
    let prep=live as f64*step_us(m,h)+p.lookup.len()as f64*0.035+
        if l==Layout::Suffix{p.groups.len()as f64*13.0}else{0.0}+
        co as f64*if l==Layout::TimeMajor{0.0010}else{0.00125};
    let event_pairs=e.len()*r.len();let mut multiplies=0;
    for ev in e{
        let i=s.iter().position(|&x|x==ev.source).unwrap();
        for &(g,c) in &p.lookup[i*r.len()..(i+1)*r.len()]{
            multiplies+=h.saturating_sub(ev.delay+starts[g][c]);
        }
    }
    let read=if l==Layout::TimeMajor{multiplies as f64*0.00011+event_pairs as f64*0.001+8.0}
        else{multiplies as f64*0.00011+event_pairs as f64*0.008+(h*r.len())as f64*0.0020+8.0};
    (co*8+idx,prep,read,live)
}
enum Decision{Direct,Zero,Cached(Analysis)}
fn choose_v5(m:&Medium,s:&[usize],r:&[usize],h:usize,e:&[Event],n:usize,budget:usize)->Result<Decision,&'static str>{
    if !valid(m,s,r,e,h)||n==0{return Err("invalid query contract")}
    // All worst-case coefficient and per-query count operations must fit
    // usize, and actual contiguous allocations cannot exceed isize::MAX.
    let pair=s.len().checked_mul(r.len()).ok_or("size overflow")?;
    let samples=pair.checked_mul(h).ok_or("size overflow")?;
    let cb=samples.checked_mul(8).ok_or("size overflow")?;
    let worst_idx=pair.checked_mul(64).ok_or("size overflow")?;
    if cb.checked_add(worst_idx).filter(|&x|x<=isize::MAX as usize).is_none()
        || e.len().checked_mul(r.len()).and_then(|x|x.checked_mul(h)).is_none()
        || h>usize::MAX/2 || N.checked_mul(h).is_none()
        || h.checked_mul(size_of::<Vec<(usize,f64)>>()).filter(|&x|x<=isize::MAX as usize).is_none(){return Err("size overflow")}
    if all_disconnected(m,s,r){return Ok(Decision::Zero)}
    if n==1||r.len()>=N/2||budget<pair*size_of::<Loc>(){return Ok(Decision::Direct)}
    let mode=allowed_mode(m,s,r);
    let mut best=Decision::Direct;
    let mut cost=(step_us(m,h)+(h*r.len())as f64*0.001)*n as f64;
    let mut memo=BTreeMap::new();
    let points:Vec<_>=s.iter().chain(r).copied().collect::<BTreeSet<_>>().into_iter().collect();
    // A plan is made once per mode; select the layout before moving it.
    let modes=if mode==Mode::Legacy{vec![Mode::Legacy]}else{vec![Mode::Legacy,mode]};
    for mode in modes {
        let p=plan(m,s,r,mode)?;
        let dense:Vec<_>=p.groups.iter().map(|(_,r)|vec![0;r.len()]).collect();
        let suffix=starts_for(m,&p,h,&points,&mut memo);
        let dense_l=if mode==Mode::Legacy{Layout::TimeMajor}else{Layout::Pairs};
        let a=metric(m,s,r,h,e,&p,&dense,dense_l);
        let b=metric(m,s,r,h,e,&p,&suffix,Layout::Suffix);
        let cost_of=|x:(usize,f64,f64,usize)|if x.0<=budget{x.1+x.2*n as f64}else{f64::INFINITY};
        let (q,st,l)=if cost_of(a)<=cost_of(b){(a,dense,dense_l)}else{(b,suffix,Layout::Suffix)};
        if cost_of(q)<cost{
            let (logical,prep_us,read_us,live)=q;
            cost=cost_of(q);
            best=Decision::Cached(Analysis{plan:p,starts:st,logical,prep_us,read_us,live,layout:l});
        }
    }
    Ok(best)
}
fn cached_v5(m:&Medium,s:&[usize],r:&[usize],h:usize,a:Analysis)->Result<Cache,&'static str>{
    let mut rows=vec![];let mut time=vec![];let mut solves=0;
    for ((q,rr),starts) in a.plan.groups.iter().zip(a.starts.iter()){
        if a.layout==Layout::TimeMajor {
            let f=run(m,&[Event{source:*q,delay:0,gain:1.0}],rr,h);
            if f.iter().any(|x|!x.is_finite()){return Err("nonfinite impulse response")}
            time.push(f);solves+=1;continue;
        }
        let mut v:Vec<_>=starts.iter().map(|&st|Row{start:st,data:Vec::with_capacity(h-st)}).collect();
        let active:Vec<_>=rr.iter().zip(starts).enumerate().filter(|(_,(_,st))|**st<h).map(|(i,(&r,_))|(i,r)).collect();
        if !active.is_empty(){
            let record:Vec<_>=active.iter().map(|&(_,r)|r).collect();
            let f=run(m,&[Event{source:*q,delay:0,gain:1.0}],&record,h);
            if f.iter().any(|x|!x.is_finite()){return Err("nonfinite impulse response")}
            solves+=1;
            for (j,&(i,_)) in active.iter().enumerate(){
                for t in starts[i]..h{v[i].data.push(f[t*record.len()+j]);}
            }
        }
        rows.push(v);
    }
    let c=Cache{spec:m.spec.clone(),s:s.to_vec(),r:r.to_vec(),h,plan:a.plan,layout:a.layout,rows,time,solves};
    if c.payload()+c.index_bytes()!=a.logical||c.solves!=a.live{return Err("plan/build mismatch")}
    Ok(c)
}
fn vec_reserved<T>(v:&Vec<T>)->usize{v.capacity()*size_of::<T>()}
// Exact Vec requested addressable capacity and inline object's size,
// for *owned persistent objects*. Not process RSS: excludes Arc pointee,
// allocator padding, allocator metadata, stack frames and temporaries.
fn cache_heap(c:&Cache)->usize {
    vec_reserved(&c.s)+vec_reserved(&c.r)+vec_reserved(&c.plan.lookup)
    +vec_reserved(&c.plan.groups)+c.plan.groups.iter().map(|(_,r)|vec_reserved(r)).sum::<usize>()
    +vec_reserved(&c.rows)+c.rows.iter().map(|r|vec_reserved(r)+r.iter().map(|x|vec_reserved(&x.data)).sum::<usize>()).sum::<usize>()
    +vec_reserved(&c.time)+c.time.iter().map(vec_reserved).sum::<usize>()
}
fn cache_logical(c:&Option<Cache>)->usize{c.as_ref().map_or(0,|c|c.payload()+c.index_bytes())}
fn persistent_capacity(p:&Prepared)->usize {
    size_of::<Prepared>()+vec_reserved(&p.s)+vec_reserved(&p.r)+p.cache.as_ref().map_or(0,cache_heap)
}
// This function returns the same object as v0.4, retaining no selection
// memo or starts after it has built a cache.
fn prepare_v5(m:&Medium,s:&[usize],r:&[usize],h:usize,e:&[Event],n:usize,budget:usize)->Result<Prepared,&'static str>{
    let d=choose_v5(m,s,r,h,e,n,budget)?;
    let (strategy,cache)=match d{
        Decision::Zero=>(Strategy::Zero,None),
        Decision::Direct=>(Strategy::Direct,None),
        Decision::Cached(a)=>{
            let st=Strategy::Cache(a.plan.mode,a.layout);
            let c=cached_v5(m,s,r,h,a)?;
            if c.payload()+c.index_bytes()>budget{return Err("logical budget mismatch")}
            (st,Some(c))
        }
    };
    Ok(Prepared{spec:m.spec.clone(),s:s.to_vec(),r:r.to_vec(),h,strategy,cache})
}
// Validate once in cache path (v0.4 calls valid at both levels); direct/zero
// paths validate contract and events as before.
fn query_v5(p:&Prepared,m:&Medium,s:&[usize],r:&[usize],h:usize,e:&[Event])->Result<Vec<f64>,&'static str>{
    let result=if let Some(c)=&p.cache{c.reconstruct(m,s,r,e,h)?}else{p.query(m,s,r,h,e)?};
    // A finite input gain alone is insufficient: arithmetic may overflow.
    // Zero was constructed by certificate, not arithmetic.
    if p.strategy!=Strategy::Zero && result.iter().any(|x|!x.is_finite()){return Err("nonfinite observed response")}
    Ok(result)
}
fn med(mut a:Vec<f64>)->f64{a.sort_by(f64::total_cmp);a[a.len()/2]}
fn compare(m:&Medium,s:&[usize],r:&[usize],h:usize,n:usize,budget:usize,case:&str,w:&mut impl Write){
    let mut s=s.to_vec();let mut r=r.to_vec();s.sort_unstable();r.sort_unstable();
    let e=events(&s,h);let oracle=run(m,&e,&r,h);
    let mut prep=[vec![],vec![]];let mut read=[vec![],vec![]];let mut total=[vec![],vec![]];
    let mut strategies=[String::new(),String::new()];let mut logical=[0,0];let mut cap=[0,0];
    for rep in 0..5{
        for k in 0..2{
            let v=(k+rep)%2;
            let t=Instant::now();
            let p=if v==0{Prepared::new(m,&s,&r,h,&e,n,budget)}else{prepare_v5(m,&s,&r,h,&e,n,budget)}.unwrap();
            let a=us(t);
            let t=Instant::now();let mut got=vec![];
            for _ in 0..n{got=black_box(if v==0{p.query(m,&s,&r,h,&e)}else{query_v5(&p,m,&s,&r,h,&e)}.unwrap());}
            let b=us(t);
            assert!(error(&got,&oracle).0<1e-9);
            prep[v].push(a);read[v].push(b/n as f64);total[v].push(a+b);
            strategies[v]=p.strategy.name();logical[v]=cache_logical(&p.cache);cap[v]=persistent_capacity(&p);
            assert!(logical[v]<=budget);
        }
    }
    assert_eq!(strategies[0],strategies[1],"changed selection {case}");
    assert_eq!(logical[0],logical[1]);
    for v in 0..2{
        writeln!(w,"{case}\t{h}\t{}\t{}\t{n}\t{budget}\tv0.{}\t{}\t{}\t{}\t{:.3}\t{:.3}\t{:.3}",
        s.len(),r.len(),4+v,strategies[v],logical[v],cap[v],med(prep[v].clone()),med(read[v].clone()),med(total[v].clone())).unwrap();
    }
}
fn main(){
    let mut w=BufWriter::new(File::create("results/e2e.tsv").unwrap());
    writeln!(w,"case\thorizon\tsources\treceivers\tqueries\tlogical_budget\tversion\tstrategy\tlogical_bytes\tpersistent_capacity_bytes\tprep_us\tmean_query_us\ttotal_us").unwrap();
    let m=Medium::new(6,0.0);let s=paired_src(32);let r=paired_probe(8);
    compare(&m,&s,&r,60,20,10000,"short",&mut w);
    compare(&m,&s,&r,180,5,512*1024,"short-repeat",&mut w);
    compare(&m,&s,&r,180,20,512*1024,"normal",&mut w);
    compare(&m,&s,&r,180,100,512*1024,"many",&mut w);
    compare(&Medium::new(0,0.),&s,&r,180,20,0,"blocked",&mut w);
    compare(&m,&s,&r,180,1,512*1024,"one",&mut w);
    compare(&m.altered(Some(idx(40,39)),None),&s,&r,120,20,512*1024,"asymmetric",&mut w);
    compare(&Medium::new(6,BETA),&s,&r,120,20,512*1024,"dispersive",&mut w);
    println!("PASS v0.4/v0.5 same decisions, budget and numeric outputs (8 cases × 5 repetitions)");
}
#[cfg(test)]
mod v05_tests{
    use super::*;
    #[test]fn plan_reuse_equivalence(){
        let m=Medium::new(6,0.);let s=paired_src(32);let r=paired_probe(8);
        let e=events(&s,60);let b=Prepared::new(&m,&s,&r,60,&e,100,10000).unwrap();
        let a=prepare_v5(&m,&s,&r,60,&e,100,10000).unwrap();
        assert_eq!(a.strategy,b.strategy);assert_eq!(cache_logical(&a.cache),cache_logical(&b.cache));
        assert!(persistent_capacity(&a)>cache_logical(&a.cache));
        let got=query_v5(&a,&m,&s,&r,60,&e).unwrap();assert!(error(&got,&run(&m,&e,&r,60)).0<1e-9);
        assert!(query_v5(&a,&m.altered(Some(idx(40,39)),None),&s,&r,60,&e).is_err());
        assert!(query_v5(&a,&m,&s,&r,61,&e).is_err());
    }
    #[test]fn finite_gain_overflow_is_rejected(){
        let m=Medium::new(6,0.);let s=[idx(10,10)];let r=s;let h=3;
        let ordinary=[Event{source:s[0],delay:0,gain:1.0}];
        let extreme=[Event{source:s[0],delay:0,gain:f64::MAX}];
        let p=prepare_v5(&m,&s,&r,h,&ordinary,1,10000).unwrap();
        assert_eq!(p.strategy,Strategy::Direct);
        assert!(p.query(&m,&s,&r,h,&extreme).unwrap().iter().any(|x|!x.is_finite()));
        assert!(query_v5(&p,&m,&s,&r,h,&extreme).is_err());
        assert!(query_v5(&p,&m,&s,&r,h,&ordinary).is_ok());
        let p=prepare_v5(&m,&s,&r,h,&ordinary,1000,10000).unwrap();
        assert!(p.cache.is_some());
        assert!(query_v5(&p,&m,&s,&r,h,&extreme).is_err());
        assert!(query_v5(&p,&m,&s,&r,h,&ordinary).is_ok());
    }
    #[test]fn checked_sizes(){
        let m=Medium::new(6,0.);let s=paired_src(4);let r=paired_probe(4);
        assert!(prepare_v5(&m,&s,&r,usize::MAX,&[],1,0).is_err());
    }
}

#[cfg(test)]
mod independent_stress {
    use super::*;
    const SEED:u64=0xc2b7_8411_2912_2026;
    struct Rng(u64);
    impl Rng {
        fn next(&mut self)->u64 {
            // xorshift64 state never zero under this fixed nonzero seed.
            self.0^=self.0<<13;self.0^=self.0>>7;self.0^=self.0<<17;self.0
        }
        fn pick(&mut self,n:usize)->usize {(self.next()%(n as u64))as usize}
        fn shuffle<T>(&mut self,a:&mut[T]){for i in (1..a.len()).rev(){let j=self.pick(i+1);a.swap(i,j);}}
    }
    fn same_spec(m:&Medium)->Medium {
        Medium::from_spec(Spec{open:m.spec.open.clone(),c2:m.spec.c2.clone(),beta:m.spec.beta})
    }
    fn small_events(r:&mut Rng,s:&[usize],h:usize)->Vec<Event>{
        (0..3+r.pick(8)).map(|_|Event{
            source:s[r.pick(s.len())],delay:r.pick(h),gain:(r.pick(2001)as f64-1000.)/200.
        }).collect()
    }
    fn max_diff(a:&[f64],b:&[f64])->f64{
        assert_eq!(a.len(),b.len());
        a.iter().zip(b).map(|(&x,&y)|{assert!(x.is_finite()&&y.is_finite());(x-y).abs()}).fold(0.,f64::max)
    }
    // Construct different points near either side of the wall and some overlapping.
    fn pts(r:&mut Rng,m:&Medium,k:usize)->Vec<usize>{
        let mut s=BTreeSet::new();while s.len()<k{
            let q=idx(30+r.pick(25),34+r.pick(12));if m.spec.open[q]{s.insert(q);}
        }let mut a:Vec<_>=s.into_iter().collect();r.shuffle(&mut a);a
    }
    #[test]
    fn randomized_finite_contract() {
        let mut rng=Rng(SEED);
        let mut max:f64=0.;let mut modes=[0usize;4];let mut cache_paths=0;let mut negatives=0;
        let mut ncmp=0;let mut nz=0;
        for case in 0..40 {
            let slit=[0,5,6,12][case%4];let b=if case%2==0{0.0}else{BETA};
            let mut m=Medium::new(slit,b);
            if case%5==1 {m=m.altered(Some(idx(20,25)),None);}
            if case%5==2 {m=m.altered(None,Some(idx(45,30)));}
            if case%5==3 {
                let p=idx(45,30);let mut sp=Spec{open:m.spec.open.clone(),c2:m.spec.c2.clone(),beta:m.spec.beta};
                sp.c2[p]=0.14;sp.c2[mir(p)]=0.14;m=Medium::from_spec(sp);
            }
            let h=1+rng.pick(36);
            let ns=2+rng.pick(3);let nr=2+rng.pick(4);
            let (mut s,mut r)=if case%3==0 {(paired_src(2*ns),paired_probe(2*nr))}else{(pts(&mut rng,&m,ns),pts(&mut rng,&m,nr))};
            if case%7==0 {r[0]=s[0];}
            r.sort_unstable();r.dedup();rng.shuffle(&mut s);rng.shuffle(&mut r);
            if case%11==0{let wall=idx(40,0);if !m.spec.open[wall]&&!r.contains(&wall){r.push(wall)}}
            let e=small_events(&mut rng,&s,h);
            let oracle=run(&m,&e,&r,h);nz+=oracle.iter().filter(|&&x|x!=0.).count();
            // Every admissible explicit representation must reproduce the same waveform.
            for (mi,mode) in [Mode::Legacy,Mode::Mirror,Mode::Reciprocal,Mode::Both].into_iter().enumerate(){
                for l in [Layout::Pairs,Layout::Suffix]{
                    match Cache::build(&m,&s,&r,h,mode,l){
                        Ok(c)=>{
                            assert!(gate(&m,&s,&r,mode).is_ok());
                            let q=c.reconstruct(&m,&s,&r,&e,h).unwrap();
                            let err=max_diff(&q,&oracle);max=max.max(err);
                            assert!(err<1e-9,"case {case}: explicit {mode:?}/{l:?}, err {err}");
                            modes[mi]+=1;ncmp+=1;
                        },Err(_)=>{assert!(gate(&m,&s,&r,mode).is_err());negatives+=1;}
                    }
                }
            }
            let budget=[0,128,4096,32768,262144][case%5];
            let n=if case%4==0{1}else{100};
            let p=prepare_v5(&m,&s,&r,h,&e,n,budget).unwrap();
            if p.cache.is_some(){cache_paths+=1}
            assert!(cache_logical(&p.cache)<=budget);
            let got=query_v5(&p,&m,&s,&r,h,&e).unwrap();
            let err=max_diff(&got,&oracle);max=max.max(err);
            assert!(err<1e-9,"case {case}: prepared error {err}");ncmp+=1;
            // Same Arc clone must be reusable; identical-but-rebuilt spec must not.
            let clone=m.clone();assert!(max_diff(&query_v5(&p,&clone,&s,&r,h,&e).unwrap(),&oracle)<1e-9);
            assert!(query_v5(&p,&same_spec(&m),&s,&r,h,&e).is_err());
            let mut sr=s.clone();sr.swap(0,1);
            assert!(query_v5(&p,&m,&sr,&r,h,&e).is_err());
            let mut rr=r.clone();rr.swap(0,1);
            assert!(query_v5(&p,&m,&s,&rr,h,&e).is_err());
            assert!(query_v5(&p,&m,&s,&r,h+1,&e).is_err());
            assert!(query_v5(&p,&m,&s,&r,h,&[Event{source:s[0],delay:h,gain:1.}]).is_err());
            assert!(query_v5(&p,&m,&s,&r,h,&[Event{source:N,delay:0,gain:1.}]).is_err());
            for gain in [f64::NAN,f64::INFINITY,-f64::INFINITY] {
                assert!(query_v5(&p,&m,&s,&r,h,&[Event{source:s[0],delay:0,gain}]).is_err());
            }
            assert!(query_v5(&p,&m,&s,&r,h,&[]).unwrap().iter().all(|&x|x==0.));
            negatives+=9;
        }
        println!("seed={SEED:#x} cases=40 comparisons={ncmp} allowed_representation_counts={modes:?} selected_cache_cases={cache_paths} negative_contract_or_gate={negatives} nonzero_reference_samples={nz} max_abs_diff={max:e}");
        assert!(nz>0);assert!(cache_paths>0);assert!(modes.iter().all(|&x|x>0));
    }
    #[test]
    fn exact_budget_bound_and_input() {
        let m=Medium::new(6,0.);let s=paired_src(32);let r=paired_probe(8);let h=60;let e=events(&s,h);
        let full=Cache::build(&m,&s,&r,h,Mode::Both,Layout::Suffix).unwrap();
        let exact=full.payload()+full.index_bytes();assert_eq!(exact,8008);
        for budget in [0,1,exact-1,exact,exact+1,usize::MAX] {
            let p=prepare_v5(&m,&s,&r,h,&e,100,budget).unwrap();
            let b=cache_logical(&p.cache);assert!(b<=budget);
            if budget==exact {assert_eq!(p.strategy,Strategy::Cache(Mode::Both,Layout::Suffix));assert_eq!(b,exact);}
            if budget==exact-1{assert_ne!(p.strategy,Strategy::Cache(Mode::Both,Layout::Suffix));}
            println!("budget={budget}, retained_logical={b}, strategy={:?}",p.strategy);
        }
        let bad=[s[0],s[0]];
        assert!(prepare_v5(&m,&bad,&r,h,&[],100,exact).is_err());
        assert!(prepare_v5(&m,&s,&[r[0],r[0]],h,&[],100,exact).is_err());
        assert!(prepare_v5(&m,&[],&r,h,&[],100,exact).is_err());
        assert!(prepare_v5(&m,&s,&[],h,&[],100,exact).is_err());
        assert!(prepare_v5(&m,&s,&r,0,&[],100,exact).is_err());
        assert!(prepare_v5(&m,&s,&r,h,&[],0,exact).is_err());
        assert!(prepare_v5(&m,&[N],&r,h,&[],100,exact).is_err());
        assert!(prepare_v5(&m,&s,&[N],h,&[],100,exact).is_err());
        assert!(prepare_v5(&m,&[idx(40,0)],&r,h,&[],100,exact).is_err());
        // Non-finite input rejected even if no propagation would be observed.
        assert!(prepare_v5(&m,&s,&r,h,&[Event{source:s[0],delay:0,gain:f64::NAN}],100,exact).is_err());
    }
    #[test]
    fn gate_and_zero_boundaries(){
        let m=Medium::new(6,0.);let s=paired_src(6);let r=paired_probe(6);let h=25;
        let asym=m.altered(Some(idx(20,20)),None);
        let non=m.altered(None,Some(idx(30,20)));
        let mirrorcoef=idx(30,20);let mut sp=Spec{open:m.spec.open.clone(),c2:m.spec.c2.clone(),beta:m.spec.beta};
        sp.c2[mirrorcoef]=0.14;sp.c2[mir(mirrorcoef)]=0.14;
        let symmetric_nonuniform=Medium::from_spec(sp);
        assert!(gate(&m,&s,&r,Mode::Both).is_ok());
        assert!(gate(&asym,&s,&r,Mode::Mirror).is_err());assert!(gate(&asym,&s,&r,Mode::Reciprocal).is_ok());
        assert!(gate(&non,&s,&r,Mode::Both).is_err());assert!(gate(&non,&s,&r,Mode::Reciprocal).is_err());
        assert!(gate(&symmetric_nonuniform,&s,&r,Mode::Reciprocal).is_err());assert!(gate(&symmetric_nonuniform,&s,&r,Mode::Mirror).is_ok());
        assert!(gate(&m,&s,&r[..5],Mode::Both).is_err());
        for b in [0.,BETA]{
            let z=Medium::new(0,b);let e=[Event{source:s[0],delay:0,gain:f64::MAX}];
            let p=prepare_v5(&z,&s,&r,h,&e,1,0).unwrap();
            assert_eq!(p.strategy,Strategy::Zero);
            assert!(query_v5(&p,&z,&s,&r,h,&e).unwrap().iter().all(|&x|x==0.));
            // Add one observation within source-side component to defeat ZERO,
            // even though the other observers are unreachable.
            let mut mixed=r.clone();mixed.push(s[0]);
            let pp=prepare_v5(&z,&s,&mixed,h,&e,1,0).unwrap();
            assert_eq!(pp.strategy,Strategy::Direct);
            assert!(query_v5(&pp,&z,&s,&mixed,h,&e).is_err(),"nonfinite must be rejected");
            assert!(query_v5(&p,&m,&s,&r,h,&e).is_err());
            let blocked=[idx(40,0)];
            let p=prepare_v5(&z,&s,&blocked,h,&e,1,0).unwrap();
            assert_eq!(p.strategy,Strategy::Zero);
        }
    }
    #[test]
    fn h1_overlaps_and_extreme_events(){
        let m=Medium::new(6,0.);
        let s=[idx(20,20),idx(21,20)];let r=[s[1],s[0]];
        let e=[Event{source:s[0],delay:0,gain:1.},Event{source:s[1],delay:0,gain:2.}];
        let p=prepare_v5(&m,&s,&r,1,&e,2000,100000).unwrap();
        assert_eq!(query_v5(&p,&m,&s,&r,1,&e).unwrap(),vec![2.,1.]);
        // Event amplitude is finite but summing two events in one tick overflows.
        let extreme=[Event{source:s[0],delay:0,gain:f64::MAX},Event{source:s[0],delay:0,gain:f64::MAX}];
        assert!(query_v5(&p,&m,&s,&r,1,&extreme).is_err());
        let direct=prepare_v5(&m,&s,&r,1,&e,1,0).unwrap();
        assert_eq!(direct.strategy,Strategy::Direct);
        assert!(query_v5(&direct,&m,&s,&r,1,&extreme).is_err());
        assert!(prepare_v5(&m,&s,&r,usize::MAX,&[],1,0).is_err());
    }
}
#[cfg(test)]
mod numerical_limit_characterization{
    use super::*;
    #[test]
    fn distinct_rounding_order_may_change_overflow_outcome(){
        let m=Medium::new(6,0.);let s=[idx(20,20)];let r=[idx(21,20)];let h=3;
        let normal=[Event{source:s[0],delay:0,gain:1.}];
        let extreme=[Event{source:s[0],delay:0,gain:f64::MAX}];
        let p=prepare_v5(&m,&s,&r,h,&normal,10000,100000).unwrap();
        assert!(p.cache.is_some());let d=prepare_v5(&m,&s,&r,h,&normal,1,0).unwrap();
        let a=query_v5(&p,&m,&s,&r,h,&extreme);
        let b=query_v5(&d,&m,&s,&r,h,&extreme);
        println!("extreme_gain_adjacent_cached={a:?}; direct={b:?}");
        // Both APIs reject observed nonfinite values. However a different
        // arithmetic order can avoid overflow in the response representation.
        // Therefore we cannot claim strategy-identical acceptance at f64 extremes.
        assert!(a.as_ref().is_ok_and(|x|x.iter().all(|y|y.is_finite())));
        assert!(b.is_err());
    }
}
