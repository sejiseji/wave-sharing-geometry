// A non-local Padé-type *discrete* scalar wave, benign artificial periodic ring.
// Verified coefficients via a posteriori residual, not physical water validation.
#![forbid(unsafe_code)]
use std::{time::Instant,fs,fmt::Write};
#[cfg(not(feature="small-oracle"))] const N:usize=512;
#[cfg(feature="small-oracle")] const N:usize=24;
const W:f64=0.25;
#[cfg(not(feature="small-oracle"))] const H:usize=64;
#[cfg(feature="small-oracle")] const H:usize=12;
const NR:usize=4;
const NS:usize=8;
const TOLS:[f64;2]=[1e-6,1e-3];
#[derive(Clone,Copy,Debug)]
struct I {lo:f64,hi:f64}
impl I {
    fn checked(lo:f64,hi:f64)->Self{assert!(lo.is_finite()&&hi.is_finite()&&lo<=hi,"interval overflow or nonfinite");Self{lo,hi}}
    fn p(x:f64)->Self{Self::checked(x,x)}
    fn rat(p:f64,q:f64)->Self{let x=p/q;assert!(x.is_finite());Self::checked(x.next_down(),x.next_up())}
    fn add(self,b:Self)->Self{Self::checked((self.lo+b.lo).next_down(),(self.hi+b.hi).next_up())}
    fn sub(self,b:Self)->Self{Self::checked((self.lo-b.hi).next_down(),(self.hi-b.lo).next_up())}
    fn mul(self,b:Self)->Self{
        let v=[self.lo*b.lo,self.lo*b.hi,self.hi*b.lo,self.hi*b.hi];
        assert!(v.iter().all(|x|x.is_finite()));
        Self::checked(v.iter().copied().fold(f64::INFINITY,f64::min).next_down(),v.iter().copied().fold(f64::NEG_INFINITY,f64::max).next_up())
    }
    fn abs(self)->f64{assert!(self.lo.is_finite()&&self.hi.is_finite()&&self.lo<=self.hi);self.lo.abs().max(self.hi.abs())}
}
fn upadd(a:f64,b:f64)->f64{assert!(a.is_finite()&&b.is_finite()&&a>=0.&&b>=0.);let x=(a+b).next_up();assert!(x.is_finite());x}
fn upmul(a:f64,b:f64)->f64{assert!(a.is_finite()&&b.is_finite()&&a>=0.&&b>=0.);let x=(a*b).next_up();assert!(x.is_finite());x}
fn lap(a:&[f64],i:usize)->f64{2.*a[i]-a[(i+N-1)%N]-a[(i+1)%N]}
fn ilap(a:&[f64],i:usize)->I{I::p(a[i]).mul(I::p(2.)).sub(I::p(a[(i+N-1)%N])).sub(I::p(a[(i+1)%N]))}
fn sym(x:&mut [f64]){for i in 1..N/2{let z=(x[i]+x[N-i])*0.5;x[i]=z;x[N-i]=z;}}
/// Optimized O(N) cyclic tridiagonal solver using Sherman-Morrison;
/// constant factorization shared by all trial models. A residual certificate
/// below checks the returned inverse application, not the solver internals.
struct Cyclic {inv:Vec<f64>,c:Vec<f64>,z:Vec<f64>,factor_den:f64}
impl Cyclic {
    fn new()->Self {
        let b: f64=9./5.;let k: f64=-2./5.;let gamma=-b;
        let mut inv=vec![0.;N];let mut c=vec![0.;N];
        for i in 0..N{
            let d=if i==0{b-gamma}else if i==N-1{b-k*k/gamma}else{b};
            inv[i]=1./(d-if i==0{0.}else{k*c[i-1]});c[i]=if i==N-1{0.}else{k*inv[i]};
        }
        let mut s=Self{inv,c,z:vec![0.;N],factor_den:0.};
        let mut rhs=vec![0.;N];rhs[0]=gamma;rhs[N-1]=k;
        let mut z=vec![0.;N];s.tri(&rhs,&mut z);
        s.factor_den=1.+z[0]+k*z[N-1]/gamma;s.z=z;s
    }
    fn tri(&self,b:&[f64],out:&mut[f64]){
        let k=-2./5.;
        out[0]=b[0]*self.inv[0];
        for i in 1..N{out[i]=(b[i]-k*out[i-1])*self.inv[i];}
        for i in (0..N-1).rev(){out[i]-=self.c[i]*out[i+1];}
    }
    fn solve(&self,b:&[f64],out:&mut[f64]){
        self.tri(b,out);
        let factor=(out[0]+(-2./5.)*out[N-1]/(-9./5.))/self.factor_den;
        for i in 0..N{out[i]-=factor*self.z[i];}
    }
}
// Exact continuum-symbol-inspired finite matrix:
// L=2I-S-S^T, M=I+2L/5, B=wL/6+5wL M^-1/6.
// Additional local symmetric nonnegative stiffness eps (u[0]-u[1])^2.
// λ(B) in [0, (w*4)*(1+4/15)/(1+8/5)]=[0,19/39]; λ(defect)≤2eps.
// eps<=1/16, so Q=2I-B-defect eigenvalues in [-2,2], including DC endpoint.
// True wave recurrence with exact dyadic forcing gains. No physical claim.
fn local_defect(eps:f64,z:&[f64],i:usize)->f64{
    if i==0{eps*(z[0]-z[1])}else if i==1{eps*(z[1]-z[0])}else{0.}
}
fn idefect(eps:f64,z:&[f64],i:usize)->I{
    if i==0{I::p(eps).mul(I::p(z[0]).sub(I::p(z[1])))}
    else if i==1{I::p(eps).mul(I::p(z[1]).sub(I::p(z[0])))}
    else{I::p(0.)}
}
fn forcing(events:&[(usize,usize,i32)])->Vec<Vec<f64>>{
    let mut raw=vec![vec![0i32;N];H];
    for &(x,t,g) in events{raw[t][x]=raw[t][x].checked_add(g).unwrap();}
    // Input fixtures are bounded dyadic integers, convert exactly.
    raw.into_iter().map(|z|z.into_iter().map(|x|f64::from(x)/8.).collect()).collect()
}
struct Trace{obs:Vec<f64>,residual:Vec<f64>,numeric_bound:Vec<f64>}
fn advance(solver:&Cyclic,eps:f64,events:&[(usize,usize,i32)],targets:&[usize],cert:bool,symmetric:bool)->Trace{
    assert!(eps>=0.&&eps<=1./16.);
    assert!(!symmetric||eps==0.);
    let f=forcing(events);
    let mut hist=vec![0.;H*targets.len()];
    let mut residual=vec![0.;H];let mut numeric_bound=vec![0.;H];
    let mut old=vec![0.;N];let mut curr=f[0].clone();let mut next=vec![0.;N];let mut x=vec![0.;N];
    let mut acc=0.;
    for t in 0..H{
        for (j,&r) in targets.iter().enumerate(){hist[t*targets.len()+j]=curr[r];assert!(curr[r].is_finite());}
        if t+1==H {break}
        solver.solve(&curr,&mut x);
        if symmetric{sym(&mut x);}
        for i in 0..N{
            next[i]=2.*curr[i]-old[i]-W/6.*lap(&curr,i)-5.*W/6.*lap(&x,i)-local_defect(eps,&curr,i)+f[t+1][i];
            assert!(next[i].is_finite());
        }
        if symmetric{sym(&mut next);}
        if cert {
            // True B uses exact M^-1 curr. Approx x is enclosed by
            // ||M^-1||2 <= 1 and ||L||2 <= 4. Use L1 residuals to
            // upper bound the 2-norm, then outward-rounded Duhamel.
            let mut mres=0.;let mut qres=0.;
            let w1=I::rat(1.,24.);let w2=I::rat(5.,24.);
            let md=I::rat(9.,5.);let mo=I::rat(2.,5.);
            for i in 0..N{
                let a=md.mul(I::p(x[i])).sub(mo.mul(I::p(x[(i+N-1)%N]).add(I::p(x[(i+1)%N])))).sub(I::p(curr[i]));
                let z=I::p(curr[i]).mul(I::p(2.)).sub(w1.mul(ilap(&curr,i))).sub(w2.mul(ilap(&x,i)))
                    .sub(idefect(eps,&curr,i)).sub(I::p(old[i])).sub(I::p(next[i])).add(I::p(f[t+1][i]));
                mres=upadd(mres,a.abs());qres=upadd(qres,z.abs());
            }
            residual[t]=upadd(qres,upmul((5f64/6.).next_up(),mres));
            acc=upadd(acc,residual[t]);
            numeric_bound[t+1]=upadd(numeric_bound[t],acc);
        }
        std::mem::swap(&mut old,&mut curr);std::mem::swap(&mut curr,&mut next);
    }
    Trace{obs:hist,residual,numeric_bound}
}
#[derive(Clone,Copy)]
struct Ev{source:usize,delay:usize,num:i32}
fn locations(mode:&str)->([usize;NS],[usize;NR]){
    match mode{
        "far"=>([100,104,108,112,286,290,294,298],[101,111,287,297]),
        "mixed"=>([2,4,8,12,286,290,294,298],[1,10,287,297]),
        _=>panic!()
    }
}
fn inputs(q:usize)->Vec<Ev>{
    let mut e=vec![];
    for k in 0..3{
        let s=(q*3+k*5)%NS;let delay=(q*2+k*7)%(H/3);
        let num=if (q+k)%2==0 {4}else{-3};
        for (j,w) in [2,-3,1].into_iter().enumerate(){e.push(Ev{source:s,delay:delay+j,num:num*w});}
    }
    e.sort_by_key(|e|e.delay);e
}
fn offset(from:usize,to:usize)->usize{(to+N-from)%N}
struct Base{offsets:Vec<usize>,slot:Vec<usize>,obs:Vec<f64>,residual:Vec<f64>}
impl Base{
    fn new(solver:&Cyclic,s:&[usize],r:&[usize])->Self{
        let mut offsets=vec![];
        for &p in s.iter().chain(r){for &q in &[0,1]{offsets.push(offset(p,q));}}
        for &p in s{for &q in r{offsets.push(offset(p,q));}}
        offsets.sort_unstable();offsets.dedup();
        let mut slot=vec![usize::MAX;N];
        for (i,&x) in offsets.iter().enumerate(){slot[x]=i;}
        let tr=advance(solver,0.,&[(0,0,8)],&offsets,true,true);
        Self{offsets,slot,obs:tr.obs,residual:tr.residual}
    }
    fn value(&self,age:usize,off:usize)->f64{
        let i=self.slot[off];assert!(i!=usize::MAX);self.obs[age*self.offsets.len()+i]
    }
    fn cert(&self,x:usize,eps:f64)->Vec<f64>{
        let mut a=vec![0.;H];let mut acc=0.;
        for t in 1..H{
            let p=self.value(t-1,offset(x,0));let q=self.value(t-1,offset(x,1));
            let d=I::p(p).sub(I::p(q)).abs();
            // Difference-A residual, same symmetric translated approximate
            // trajectory, exact local edge update coefficient.
            let rr=upadd(self.residual[t-1],upmul(2.*eps,d));
            acc=upadd(acc,rr);a[t]=upadd(a[t-1],acc);
        }a
    }
    fn bytes(&self)->usize{self.offsets.len()*8+self.slot.len()*8+self.obs.len()*8+self.residual.len()*8}
}
struct Patch<'a>{base:&'a Base,source:Vec<Vec<f64>>,recv:Vec<Vec<f64>>}
impl<'a> Patch<'a>{
    fn new(base:&'a Base,s:&[usize],r:&[usize],eps:f64)->Self{
        Self{base,source:s.iter().map(|&x|base.cert(x,eps)).collect(),recv:r.iter().map(|&x|base.cert(x,eps)).collect()}
    }
    fn bytes(&self)->usize{(self.source.len()+self.recv.len())*H*8}
}
struct Actual{values:Vec<f64>,bound:Vec<f64>}
impl Actual {
    fn new(solver:&Cyclic,eps:f64,s:&[usize],r:&[usize])->Self{
        let mut values=vec![0.;NS*NR*H];let mut bound=vec![0.;NR*H];
        // Reciprocity: solve from fewer receivers. Numeric residual bound covers
        // the approximate receiver-origin trajectory; use exact true reciprocity.
        for (j,&p) in r.iter().enumerate(){
            let tr=advance(solver,eps,&[(p,0,8)],s,true,false);
            for t in 0..H{
                bound[t*NR+j]=tr.numeric_bound[t];
                for i in 0..NS{values[(t*NS+i)*NR+j]=tr.obs[t*NS+i];}
            }
        }
        Self{values,bound}
    }
    fn bytes(&self)->usize{(self.values.len()+self.bound.len())*8}
}
struct Out{values:Vec<f64>,bound:Vec<f64>,fallback_values:usize,fallback_solves:usize,unresolved:usize,accepted_nonzero:usize}
fn interval_delta(sum:I,nom:f64)->f64{I::p(nom).sub(sum).abs()}
fn compose(ev:&[Ev],coeff:impl Fn(usize,usize,usize)->(f64,f64))->Out{
    let mut out=Out{values:vec![0.;H*NR],bound:vec![0.;H*NR],fallback_values:0,fallback_solves:0,unresolved:0,accepted_nonzero:0};
    for t in 0..H{for r in 0..NR{
        let index=t*NR+r;let mut round=I::p(0.);let mut bound=0.;
        for e in ev{if e.delay>t{continue}
            let age=t-e.delay;let (x,b)=coeff(e.source,r,age);let gain=f64::from(e.num)/8.;
            out.values[index]+=gain*x;round=round.add(I::p(gain).mul(I::p(x)));bound=upadd(bound,upmul(gain.abs(),b));
        }
        out.bound[index]=upadd(bound,interval_delta(round,out.values[index]));
    }}out
}
fn actual_query(a:&Actual,ev:&[Ev],tol:f64)->Out{
    let mut o=compose(ev,|s,r,t|(a.values[(t*NS+s)*NR+r],a.bound[t*NR+r]));
    o.unresolved=o.bound.iter().filter(|&&x|x>tol).count();o
}
fn direct_query(solver:&Cyclic,s:&[usize],r:&[usize],eps:f64,e:&[Ev],cert:bool,tol:f64)->Out{
    let ev=e.iter().map(|e|(s[e.source],e.delay,e.num)).collect::<Vec<_>>();
    let z=advance(solver,eps,&ev,r,cert,false);
    let bound=z.numeric_bound.iter().flat_map(|&x|[x;NR]).collect::<Vec<_>>();
    let unresolved=if cert{bound.iter().filter(|&&x|x>tol).count()}else{H*NR};
    Out{values:z.obs,bound,fallback_values:0,fallback_solves:0,unresolved,accepted_nonzero:0}
}
fn patch_query(solver:&Cyclic,p:&Patch,s:&[usize],r:&[usize],eps:f64,e:&[Ev],tol:f64)->Out{
    // Base is exactly symmetric as represented, since each stored trajectory
    // is symmetrized before forming the independently enclosed residual.
    let mut o=compose(e,|i,j,t|(p.base.value(t,offset(s[i],r[j])),p.source[i][t].min(p.recv[j][t])));
    o.fallback_values=o.bound.iter().filter(|&&b|b>tol).count();
    o.accepted_nonzero=o.values.iter().zip(&o.bound).filter(|(&x,&b)|b<=tol&&x.abs()>b+1e-10).count();
    if o.fallback_values>0{
        let direct=direct_query(solver,s,r,eps,e,true,tol);o.fallback_solves=1;
        for i in 0..o.values.len(){
            if o.bound[i]>tol{o.values[i]=direct.values[i];o.bound[i]=direct.bound[i];}
        }
    }
    o.unresolved=o.bound.iter().filter(|&&x|x>tol).count();
    o
}
fn timed<T>(f:impl FnOnce()->T)->(T,f64){let now=Instant::now();let x=f();std::hint::black_box(&x);(x,now.elapsed().as_secs_f64()*1e3)}
fn verify(refs:&[Out],tests:&[Out],tol:f64)->(f64,f64,usize,usize,usize,usize){
    let mut err:f64=0.;let mut bound:f64=0.;let mut unresolved=0;let mut fall=0;let mut solves=0;let mut accepted_nonzero=0;
    for (r,o) in refs.iter().zip(tests){
        for (&x,(&y,&b)) in r.values.iter().zip(o.values.iter().zip(&o.bound)){
            assert!(x.is_finite()&&y.is_finite()&&b.is_finite());
            let d=(x-y).abs();
            // refs are a separate certified numerical solution, not exact
            // truth. Compare interval overlap rather than assuming exact ref.
            err=err.max(d);bound=bound.max(b);
        }
        for i in 0..o.values.len(){
            let diff=I::p(r.values[i]).sub(I::p(o.values[i])).abs();
            assert!(diff<=upadd(r.bound[i],o.bound[i]),"incompatible certified intervals {diff:e} {} {}",r.bound[i],o.bound[i]);
        }
        assert_eq!(o.unresolved,o.bound.iter().filter(|&&b|b>tol).count());
        unresolved+=o.unresolved;fall+=o.fallback_values;solves+=o.fallback_solves;accepted_nonzero+=o.accepted_nonzero;
    }
    (err,bound,unresolved,fall,solves,accepted_nonzero)
}
fn run(mode:&str,qc:usize,tol:f64,rep:usize)->String{
    let (s,r)=locations(mode);let (solver,solver_ms)=timed(Cyclic::new);
    let epss=[1./256.,1./64.,1./32.,1./16.];
    let ins=(0..qc).map(inputs).collect::<Vec<_>>();
    let (base,base_ms)=timed(||Base::new(&solver,&s,&r));
    let (patch,patch_ms)=timed(||epss.iter().map(|&e|Patch::new(&base,&s,&r,e)).collect::<Vec<_>>());
    let (actual,actual_ms)=timed(||epss.iter().map(|&e|Actual::new(&solver,e,&s,&r)).collect::<Vec<_>>());
    let do_plain=||epss.iter().flat_map(|&eps|ins.iter().map(|e|direct_query(&solver,&s,&r,eps,e,false,tol)).collect::<Vec<_>>()).collect::<Vec<_>>();
    let do_direct=||epss.iter().flat_map(|&eps|ins.iter().map(|e|direct_query(&solver,&s,&r,eps,e,true,tol)).collect::<Vec<_>>()).collect::<Vec<_>>();
    let do_actual=||actual.iter().flat_map(|a|ins.iter().map(|e|actual_query(a,e,tol)).collect::<Vec<_>>()).collect::<Vec<_>>();
    let do_patch=||epss.iter().zip(&patch).flat_map(|(&eps,p)|ins.iter().map(|e|patch_query(&solver,p,&s,&r,eps,e,tol)).collect::<Vec<_>>()).collect::<Vec<_>>();
    let ((plain,tplain),(direct,td),(ac,ta),(pa,tp))=match rep%3{
        0=>{let a=timed(do_plain);let b=timed(do_direct);let c=timed(do_actual);let d=timed(do_patch);(a,b,c,d)},
        1=>{let d=timed(do_patch);let c=timed(do_actual);let a=timed(do_plain);let b=timed(do_direct);(a,b,c,d)},
        _=>{let c=timed(do_actual);let b=timed(do_direct);let d=timed(do_patch);let a=timed(do_plain);(a,b,c,d)}
    };
    for (a,b) in plain.iter().zip(&direct){assert_eq!(a.values,b.values);}
    assert!(direct.iter().all(|x|x.unresolved==0));
    let (ae,ab,au,_,_,_)=verify(&direct,&ac,tol);
    let (pe,pb,pu,pf,ps,pn)=verify(&direct,&pa,tol);
    let nonzero=direct.iter().flat_map(|a|a.values.iter()).filter(|&&x|x.abs()>1e-10).count();assert!(nonzero>0);
    assert!(au==0&&pu==0,"tolerance too strict for fixture");
    let ac_b=actual.iter().map(Actual::bytes).sum::<usize>();let pa_b=base.bytes()+patch.iter().map(Patch::bytes).sum::<usize>();
    let dir_b=direct.iter().flat_map(|a|a.bound.iter()).copied().fold(0.,f64::max);
    format!("{mode},{qc},{tol:e},{rep},{solver_ms:.6},{base_ms:.6},{patch_ms:.6},{actual_ms:.6},{tplain:.6},{td:.6},{ta:.6},{tp:.6},{:.6},{:.6},{:.6},{:.6},{ac_b},{pa_b},{nonzero},{pn},{pf},{ps},{au},{pu},{ae:e},{pe:e},{dir_b:e},{ab:e},{pb:e}",solver_ms+tplain,solver_ms+td,solver_ms+actual_ms+ta,solver_ms+base_ms+patch_ms+tp)
}
#[cfg(not(feature="small-oracle"))]
fn main(){
    // Check cyclic solver with an independent residual at benign input.
    let solver=Cyclic::new();let rhs=(0..N).map(|i|((i*137%37)as f64-17.)/32.).collect::<Vec<_>>();
    let mut x=vec![0.;N];solver.solve(&rhs,&mut x);
    for i in 0..N{let res=I::p(x[i]).add(I::rat(2.,5.).mul(ilap(&x,i))).sub(I::p(rhs[i])).abs();assert!(res<1e-12);}
    // Sample operators, exact dense nonlocal B only has strict zero support
    // before t1 (apart from special cancellation). Small-rational audit separate.
    let mut csv=String::from("mode,queries,tol,rep,solver_ms,base_ms,cert_prep_ms,actual_prep_ms,plain_query_ms,direct_query_ms,actual_query_ms,patch_query_ms,plain_total_ms,direct_total_ms,actual_total_ms,patch_total_ms,actual_B,base_patch_B,nonzero_output,accepted_nonzero,fall_values,fall_solves,actual_unresolved,patch_unresolved,actual_max_discrepancy,patch_max_discrepancy,direct_max_bound,actual_max_bound,patch_max_bound\n");
    for mode in ["far","mixed"]{for qc in [1,4,16]{for tol in TOLS{for rep in 0..3{
        let line=run(mode,qc,tol,rep);println!("{line}");writeln!(csv,"{line}").unwrap();
    }}}}
    fs::write(std::env::args().nth(1).unwrap_or("results/nonlocal-run1.csv".to_owned()),csv).unwrap();
}

#[cfg(feature="small-oracle")]
fn main(){
    if std::env::args().any(|a|a=="--interval-fixtures"){
        // Include arbitrary finite represented operands, subnormal products,
        // underflow to signed zero, cancellation, and non-point intervals.
        let tiny=f64::from_bits(1);let normal=f64::MIN_POSITIVE;
        let pairs=[(I::p(tiny),I::p(0.5)),(I::p(-tiny),I::p(0.5)),
            (I::p(normal),I::p(0.25)),(I::checked(-tiny,tiny),I::checked(-0.5,0.5)),
            (I::p(1.),I::p(-1.)),(I::checked(-3.125,7.25),I::checked(-1.1,2.3)),
            (I::p(1e100),I::p(1e-100)),(I::p(-0.),I::p(0.))];
        println!("op,a_lo,a_hi,b_lo,b_hi,lo,hi");
        for (a,b) in pairs{for (op,x) in [("add",a.add(b)),("sub",a.sub(b)),("mul",a.mul(b))]{
            println!("{op},{},{},{},{},{},{}",a.lo.to_bits(),a.hi.to_bits(),b.lo.to_bits(),b.hi.to_bits(),x.lo.to_bits(),x.hi.to_bits());
        }}
        // This is a fixture-only test binary, so overflow must terminate the
        // calculation (panic), never return an uncertified finite bound.
        assert!(std::panic::catch_unwind(||I::p(f64::MAX).add(I::p(f64::MAX))).is_err());
        assert!(std::panic::catch_unwind(||I::p(f64::NAN)).is_err());
        assert!(std::panic::catch_unwind(||upmul(f64::MAX,2.)).is_err());
        return
    }
    let solver=Cyclic::new();
    let s=[2,4,6,8,12,14,16,18];let r=[1,7,13,19];let eps=1./32.;
    let ev=[Ev{source:0,delay:0,num:8},Ev{source:2,delay:3,num:-4},Ev{source:5,delay:5,num:2}];
    let tol=1e-3;
    let base=Base::new(&solver,&s,&r);let p=Patch::new(&base,&s,&r,eps);let actual=Actual::new(&solver,eps,&s,&r);
    let direct=direct_query(&solver,&s,&r,eps,&ev,true,tol);let a=actual_query(&actual,&ev,tol);
    let z=patch_query(&solver,&p,&s,&r,eps,&ev,tol);
    let raw=compose(&ev,|i,j,t|(base.value(t,offset(s[i],r[j])),p.source[i][t].min(p.recv[j][t])));
    assert!(direct.unresolved+a.unresolved+z.unresolved==0);
    println!("t,receiver,direct,direct_B,actual,actual_B,raw_proxy,raw_proxy_B,hybrid,hybrid_B");
    for t in 0..H{for j in 0..NR{let i=t*NR+j;
        println!("{t},{},{:.17e},{:.17e},{:.17e},{:.17e},{:.17e},{:.17e},{:.17e},{:.17e}",r[j],direct.values[i],direct.bound[i],a.values[i],a.bound[i],raw.values[i],raw.bound[i],z.values[i],z.bound[i]);
    }}
}

#[cfg(test)]
mod peer_fixtures {
 use super::*;
 #[test]
 fn alternate_exact_fixtures(){
    let solver=Cyclic::new();
    let s=[0,1,3,5,9,12,17,23];let r=[0,1,8,23];
    let cases=[
      (0.,vec![Ev{source:0,delay:0,num:7},Ev{source:1,delay:0,num:-5},Ev{source:0,delay:0,num:2},Ev{source:7,delay:11,num:-3}]),
      (1./16.,vec![Ev{source:0,delay:0,num:8},Ev{source:1,delay:0,num:-8},Ev{source:7,delay:2,num:3},Ev{source:2,delay:5,num:-2}]),
      (f64::from_bits(1),vec![Ev{source:0,delay:0,num:8},Ev{source:1,delay:3,num:-4},Ev{source:7,delay:1,num:1}]),
      (1./32.,vec![Ev{source:0,delay:0,num:1<<30},Ev{source:0,delay:0,num:-(1<<30)},Ev{source:1,delay:1,num:-1}]),
    ];
    let base=Base::new(&solver,&s,&r);
    let strict=Patch::new(&base,&s,&r,1./16.);let refused=patch_query(&solver,&strict,&s,&r,1./16.,&cases[1].1,0.);assert!(refused.fallback_solves==1&&refused.unresolved>0);println!("STRICT,{}",refused.unresolved);
    for (k,(eps,ev)) in cases.iter().enumerate(){
      let p=Patch::new(&base,&s,&r,*eps);let a=Actual::new(&solver,*eps,&s,&r);
      let direct=direct_query(&solver,&s,&r,*eps,ev,true,1e-12);
      let actual=actual_query(&a,ev,1e-12);
      let raw=compose(ev,|i,j,t|(base.value(t,offset(s[i],r[j])),p.source[i][t].min(p.recv[j][t])));
      let hybrid=patch_query(&solver,&p,&s,&r,*eps,ev,1e-12);
      for t in 0..H {for j in 0..NR{
        let i=t*NR+j;
        for (name,x) in [("direct",&direct),("actual",&actual),("raw",&raw),("hybrid",&hybrid)]{
          println!("VAL,{k},{t},{},{name},{},{},{}",r[j],x.values[i].to_bits(),x.bound[i].to_bits(),x.unresolved);
        }
      }}
    }
 }
 #[test]
 fn independent_rounding_corners(){
   let mut st:u64=0x9348a4db9287fa12;
   fn rand(s:&mut u64)->u64{*s ^= *s<<13;*s ^= *s>>7;*s ^= *s<<17;*s}
   for k in 0..256{
     // Exact represented broad but finite intervals; exponents include subnormals.
     let bits=[rand(&mut st),rand(&mut st),rand(&mut st),rand(&mut st)];
     let v:Vec<f64>=bits.iter().enumerate().map(|(i,b)|{
       let e=if k%7==0{0}else{(k*73+i*131)%1020};
       f64::from_bits((b&0x800f_ffff_ffff_ffff)|((e as u64)<<52))
     }).collect();
     let a=I::checked(v[0].min(v[1]),v[0].max(v[1]));let b=I::checked(v[2].min(v[3]),v[2].max(v[3]));
     for (name,x) in [("add",a.add(b)),("sub",a.sub(b)),("mul",a.mul(b))]{
       println!("INT,{name},{},{},{},{},{},{}",a.lo.to_bits(),a.hi.to_bits(),b.lo.to_bits(),b.hi.to_bits(),x.lo.to_bits(),x.hi.to_bits());
     }
   }
   // Fail closed at MAX even for exactly representable MAX where outward neighbor is inf.
   assert!(std::panic::catch_unwind(||I::p(f64::MAX).add(I::p(0.))).is_err());
   assert!(std::panic::catch_unwind(||I::rat(1.,0.)).is_err());
   assert!(std::panic::catch_unwind(||I::checked(2.,1.)).is_err());
 }
}
