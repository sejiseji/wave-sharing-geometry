use std::{collections::{BTreeMap,BTreeSet},sync::Arc,time::Instant,fs::File,io::{BufWriter,Write},hint::black_box};
const W:usize=104;const H:usize=80;const N:usize=W*H;const T:usize=180;
const C2:f64=0.16;const BETA:f64=0.025;
fn idx(x:usize,y:usize)->usize{y*W+x}
fn mir(p:usize)->usize{idx(p%W,H-1-p/W)}
#[derive(Debug)]
struct Spec{open:Vec<bool>,c2:Vec<f64>,beta:f64}
#[derive(Clone)]
struct Medium{spec:Arc<Spec>,neighbors:Vec<[usize;4]>}
impl Medium{
    fn from_spec(spec:Spec)->Self{
        assert!(spec.c2.iter().all(|&a|a>=0.0&&8.0*a+64.0*spec.beta<4.0)&&spec.beta>=0.0);
        let mut neighbors=vec![[0;4];N];
        for y in 0..H{for x in 0..W{
            let p=idx(x,y);let xy=[(x.saturating_sub(1),y),((x+1).min(W-1),y),(x,y.saturating_sub(1)),(x,(y+1).min(H-1))];
            neighbors[p]=xy.map(|(xx,yy)|{let q=idx(xx,yy);if spec.open[p]&&spec.open[q]{q}else{p}});
        }}
        Self{spec:Arc::new(spec),neighbors}
    }
    fn new(slit:usize,beta:f64)->Self{
        let mut open=vec![true;N];
        for y in 0..H{if y<H/2-slit/2||y>=H/2-slit/2+slit{open[idx(40,y)]=false;}}
        Self::from_spec(Spec{open,c2:vec![C2;N],beta})
    }
    fn altered(&self,wall:Option<usize>,coef:Option<usize>)->Self{
        let mut s=Spec{open:self.spec.open.clone(),c2:self.spec.c2.clone(),beta:self.spec.beta};
        if let Some(p)=wall{s.open[p]=!s.open[p];}
        if let Some(p)=coef{s.c2[p]=0.14;}
        Self::from_spec(s)
    }
    fn lap(&self,u:&[f64],r:&mut[f64]){
        for p in 0..N{let [a,b,c,d]=self.neighbors[p];r[p]=u[a]+u[b]+u[c]+u[d]-4.0*u[p];}
    }
}
#[derive(Clone,Copy,Debug)]
struct Event{source:usize,delay:usize,gain:f64}
fn run(m:&Medium,events:&[Event],record:&[usize])->Vec<f64>{
    let mut old=vec![0.0;N];let mut u=vec![0.0;N];let mut next=vec![0.0;N];
    let mut lap=vec![0.0;N];let mut lap2=vec![0.0;N];
    let mut bytime=vec![Vec::<(usize,f64)>::new();T];
    for e in events{assert!(e.source<N&&m.spec.open[e.source]&&e.delay<T&&e.gain.is_finite());bytime[e.delay].push((e.source,e.gain));}
    let mut out=Vec::with_capacity(T*record.len());
    for events in &bytime{
        m.lap(&u,&mut lap);if m.spec.beta!=0.0{m.lap(&lap,&mut lap2);}
        for p in 0..N{next[p]=2.0*u[p]-old[p]+m.spec.c2[p]*lap[p]-m.spec.beta*lap2[p];}
        for &(p,g)in events{next[p]+=g;}
        for &p in record{out.push(next[p]);}
        std::mem::swap(&mut old,&mut u);std::mem::swap(&mut u,&mut next);
    }out
}
fn pulse(s:usize,offset:usize,scale:f64)->Vec<Event>{
    (0..21).map(|i|{let z=(i as f64-10.0)/3.5;Event{source:s,delay:offset+i,gain:scale*(1.0-z*z)*(-0.5*z*z).exp()}}).collect()
}
fn events(s:&[usize])->Vec<Event>{
    s.iter().enumerate().flat_map(|(i,&s)|pulse(s,(8+i*7)%100,1.0/(1+i)as f64)).collect()
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
enum Mode{Legacy,Mirror,Reciprocal,Both}
impl Mode{
    fn mirror(self)->bool{matches!(self,Self::Mirror|Self::Both)}
    fn rec(self)->bool{matches!(self,Self::Reciprocal|Self::Both)}
    fn name(self)->&'static str{match self{Self::Legacy=>"legacy",Self::Mirror=>"mirror",Self::Reciprocal=>"reciprocal",Self::Both=>"both"}}
}
type Pair=(usize,usize);
type Loc=(usize,usize);
fn distinct(s:&[usize])->bool{s.iter().copied().collect::<BTreeSet<_>>().len()==s.len()}
fn closed(s:&[usize])->bool{
    let a:BTreeSet<_>=s.iter().copied().collect();a.iter().all(|&p|a.contains(&mir(p)))
}
fn mirror_gate(m:&Medium,s:&[usize],r:&[usize])->Result<(),&'static str>{
    if !closed(s){return Err("source support not mirror closed");}
    if !closed(r){return Err("receiver support not mirror closed");}
    for p in 0..N{
        let q=mir(p);
        if mir(q)!=p||m.spec.open[p]!=m.spec.open[q]{return Err("obstacle geometry breaks mirror");}
        if m.spec.c2[p].to_bits()!=m.spec.c2[q].to_bits(){return Err("coefficient breaks mirror");}
        let [a,b,c,d]=m.neighbors[p];let expected=[mir(a),mir(b),mir(d),mir(c)];
        if m.neighbors[q]!=expected{return Err("neighbor-slot mapping not an automorphism");}
    }Ok(())
}
fn reciprocity_gate(m:&Medium)->Result<(),&'static str>{
    // Sufficient gate, not claimed necessary: a constant scalar post-multiplier,
    // symmetric unit-edge graph Laplacian, uniform beta, matching source/readout.
    if m.spec.c2.iter().any(|&a|a.to_bits()!=m.spec.c2[0].to_bits()){return Err("nonuniform coefficient: symmetric operator not certified");}
    for p in 0..N{for &q in &m.neighbors[p]{
        if q!=p&&m.neighbors[p].iter().filter(|&&x|x==q).count()!=m.neighbors[q].iter().filter(|&&x|x==p).count(){return Err("graph edge multiplicity not symmetric");}
    }}Ok(())
}
fn input_gate(m:&Medium,s:&[usize],r:&[usize])->Result<(),&'static str>{
    if s.is_empty()||r.is_empty()||!distinct(s)||!distinct(r){return Err("empty or duplicate source/receiver IDs");}
    if s.iter().any(|&p|p>=N||!m.spec.open[p])||r.iter().any(|&p|p>=N){return Err("source or receiver outside valid domain");}
    Ok(())
}
fn gate(m:&Medium,s:&[usize],r:&[usize],mode:Mode)->Result<(),&'static str>{
    input_gate(m,s,r)?;
    if mode.mirror(){mirror_gate(m,s,r)?;}
    if mode.rec(){reciprocity_gate(m)?;}
    // Reciprocity's receiver-as-source path excludes blocked receiving sites.
    // Blocked receivers have zero response, but this version conservatively
    // avoids introducing an alternate special case.
    if mode.rec()&&r.iter().any(|&p|!m.spec.open[p]){return Err("reciprocity requires open receivers");}
    Ok(())
}
fn rep_set(s:&[usize],mode:Mode)->BTreeSet<usize>{
    s.iter().map(|&p|if mode.mirror(){p.min(mir(p))}else{p}).collect()
}
#[derive(Debug)]
struct Plan{mode:Mode,groups:Vec<(usize,Vec<usize>)>,lookup:Vec<Loc>,pairs:usize}
fn plan(m:&Medium,s:&[usize],r:&[usize],mode:Mode)->Result<Plan,&'static str>{
    gate(m,s,r,mode)?;
    let ss=rep_set(s,mode);let rr=rep_set(r,mode);
    let reps=if mode.rec()&&rr.len()<ss.len(){rr}else{ss};
    let mut keys=Vec::<Pair>::with_capacity(s.len()*r.len());
    let mut g=BTreeMap::<usize,BTreeSet<usize>>::new();
    for &x in s{for &y in r{
        let mut allowed=vec![(x,y)];
        if mode.mirror(){allowed.push((mir(x),mir(y)));}
        if mode.rec(){let inv=allowed.iter().map(|&(a,b)|(b,a)).collect::<Vec<_>>();allowed.extend(inv);}
        let key=allowed.into_iter().filter(|(a,_)|reps.contains(a)).min().ok_or("no certified representative")?;
        keys.push(key);g.entry(key.0).or_default().insert(key.1);
    }}
    let groups:Vec<_>=g.into_iter().map(|(s,v)|(s,v.into_iter().collect::<Vec<_>>())).collect();
    let loc:BTreeMap<_,_>=groups.iter().enumerate().flat_map(|(i,(s,v))|v.iter().enumerate().map(move|(j,r)|((*s,*r),(i,j)))).collect();
    let lookup=keys.iter().map(|k|loc[k]).collect();
    let pairs=loc.len();
    Ok(Plan{mode,groups,lookup,pairs})
}
struct Legacy{identity:Arc<Spec>,s:Vec<usize>,r:Vec<usize>,fields:Vec<Vec<f64>>}
fn build_legacy(m:&Medium,s:&[usize],r:&[usize])->Result<Legacy,&'static str>{
    input_gate(m,s,r)?;
    Ok(Legacy{identity:m.spec.clone(),s:s.to_vec(),r:r.to_vec(),fields:s.iter().map(|&p|run(m,&[Event{source:p,delay:0,gain:1.0}],r)).collect()})
}
fn validate_events(s:&[usize],e:&[Event])->bool{e.iter().all(|e|s.contains(&e.source)&&e.delay<T&&e.gain.is_finite())}
impl Legacy{
    fn reconstruct(&self,m:&Medium,s:&[usize],r:&[usize],events:&[Event])->Result<Vec<f64>,&'static str>{
        if !Arc::ptr_eq(&self.identity,&m.spec)||self.s!=s||self.r!=r||!validate_events(s,events){return Err("legacy cache contract changed");}
        let p=r.len();let mut out=vec![0.0;T*p];
        for e in events{let i=s.iter().position(|&x|x==e.source).unwrap();
            let n=(T-e.delay)*p;let off=e.delay*p;
            for (&v,x)in self.fields[i][..n].iter().zip(&mut out[off..]){*x+=v*e.gain;}
        }Ok(out)
    }
}
struct Shared{identity:Arc<Spec>,s:Vec<usize>,r:Vec<usize>,plan:Plan,fields:Vec<Vec<f64>>}
fn build_shared(m:&Medium,s:&[usize],r:&[usize],mode:Mode)->Result<Shared,&'static str>{
    let plan=plan(m,s,r,mode)?;
    let fields=plan.groups.iter().map(|(q,record)|{
        let step_major=run(m,&[Event{source:*q,delay:0,gain:1.0}],record);
        let cols=record.len();let mut pair_major=vec![0.0;step_major.len()];
        // Blocked transpose makes each shared waveform contiguous in time.
        for tt in (0..T).step_by(16){for cc in (0..cols).step_by(32){
            for t in tt..(tt+16).min(T){for c in cc..(cc+32).min(cols){
                pair_major[c*T+t]=step_major[t*cols+c];
            }}
        }}
        pair_major
    }).collect();
    Ok(Shared{identity:m.spec.clone(),s:s.to_vec(),r:r.to_vec(),plan,fields})
}
impl Shared{
    fn value(&self,si:usize,ri:usize,t:usize)->f64{
        let (gi,ci)=self.plan.lookup[si*self.r.len()+ri];
        self.fields[gi][ci*T+t]
    }
    fn reconstruct(&self,m:&Medium,s:&[usize],r:&[usize],events:&[Event])->Result<Vec<f64>,&'static str>{
        if !Arc::ptr_eq(&self.identity,&m.spec)||self.s!=s||self.r!=r||!validate_events(s,events){return Err("shared cache contract changed");}
        let p=r.len();let mut pair_out=vec![0.0;T*p];
        // Factor lookup once per (source, receiver, event), no per-tick
        // indirection. Both contribution and accumulator are contiguous.
        for e in events{
            let i=s.iter().position(|&x|x==e.source).unwrap();
            let lookup=&self.plan.lookup[i*p..(i+1)*p];let count=T-e.delay;
            for (ri,&(g,c)) in lookup.iter().enumerate(){
                let data=&self.fields[g][c*T..c*T+count];
                let dst=&mut pair_out[ri*T+e.delay..(ri+1)*T];
                for (&v,x) in data.iter().zip(dst){*x+=v*e.gain;}
            }
        }
        // Return exactly the same time-major observation order as v0.2.
        let mut out=vec![0.0;T*p];
        for tt in (0..T).step_by(16){for rr in (0..p).step_by(32){
            for t in tt..(tt+16).min(T){for q in rr..(rr+32).min(p){
                out[t*p+q]=pair_out[q*T+t];
            }}
        }}
        Ok(out)
    }
}
enum SafeCache{Legacy(Legacy),Shared(Shared)}
fn safe_build(m:&Medium,s:&[usize],r:&[usize],mode:Mode)->Result<(SafeCache,Option<&'static str>),&'static str>{
    input_gate(m,s,r)?;
    match build_shared(m,s,r,mode){
        Ok(c)=>Ok((SafeCache::Shared(c),None)),
        Err(e)=>Ok((SafeCache::Legacy(build_legacy(m,s,r)?),Some(e)))
    }
}
impl SafeCache{
    fn reconstruct_or_direct(&self,m:&Medium,s:&[usize],r:&[usize],e:&[Event])->Result<(Vec<f64>,bool),&'static str>{
        input_gate(m,s,r)?;if !validate_events(s,e){return Err("invalid event");}
        let q=match self{Self::Legacy(c)=>c.reconstruct(m,s,r,e),Self::Shared(c)=>c.reconstruct(m,s,r,e)};
        Ok(match q{Ok(v)=>(v,false),Err(_)=>(run(m,e,r),true)})
    }
}
fn error(a:&[f64],b:&[f64])->(f64,f64){
    assert_eq!(a.len(),b.len());let mut mx:f64=0.0;let mut ss=0.0;
    for (&a,&b)in a.iter().zip(b){assert!(a.is_finite()&&b.is_finite());mx=mx.max((a-b).abs());ss+=(a-b).powi(2);}
    (mx,(ss/a.len()as f64).sqrt())
}
fn compare_pairs(c:&Shared,b:&Legacy)->f64{
    let mut mx:f64=0.;
    for i in 0..b.s.len(){for j in 0..b.r.len(){for t in 0..T{
        mx=mx.max((c.value(i,j,t)-b.fields[i][t*b.r.len()+j]).abs());
    }}}mx
}
fn paired_src(k:usize)->Vec<usize>{
    assert!(k%2==0);
    let mut a=Vec::new();for y in [10,18,26,33,39]{for x in [8,12,16,20,24,28,32,36]{
        a.push(idx(x,y));a.push(mir(idx(x,y)));
    }}
    a.truncate(k);a
}
fn paired_probe(n:usize)->Vec<usize>{
    let mut a=Vec::new();for x in [52,60,68,76]{for y in [18,26,34]{
        a.push(idx(x,y));a.push(mir(idx(x,y)));
    }}a.truncate(n);a
}
fn us(t:Instant)->f64{t.elapsed().as_secs_f64()*1e6}
fn bench(m:&Medium,s:&[usize],r:&[usize],case:&str,modes:&[Mode],out:&mut impl Write){
    let e=events(s);
    let baseline=run(m,&e,r);
    let oracle=build_legacy(m,s,r).unwrap();
    let baseerr=error(&baseline,&oracle.reconstruct(m,s,r,&e).unwrap()).0;assert!(baseerr<1e-9);
    for rep in 0..3{
        let t=Instant::now();let d=black_box(run(m,&e,r));let direct=us(t);assert!(error(&baseline,&d).0==0.0);
        let iter:Vec<_>=if rep%2==0{modes.to_vec()}else{modes.iter().rev().copied().collect()};
        for mode in iter{
            let (prep,read,nsolve,pairs,payload,mapbytes,pairerr,obs);
            if mode==Mode::Legacy{
                let t=Instant::now();let c=black_box(build_legacy(m,s,r).unwrap());prep=us(t);
                let t=Instant::now();obs=black_box(c.reconstruct(m,s,r,&e).unwrap());read=us(t);
                nsolve=s.len();pairs=s.len()*r.len();payload=c.fields.iter().map(|v|v.len()*8).sum::<usize>();mapbytes=0;pairerr=0.;
            }else{
                let t=Instant::now();let c=black_box(build_shared(m,s,r,mode).unwrap());prep=us(t);
                let t=Instant::now();obs=black_box(c.reconstruct(m,s,r,&e).unwrap());read=us(t);
                nsolve=c.plan.groups.len();pairs=c.plan.pairs;payload=c.fields.iter().map(|v|v.len()*8).sum::<usize>();mapbytes=c.plan.lookup.len()*std::mem::size_of::<Loc>();
                pairerr=compare_pairs(&c,&oracle);assert!(pairerr<1e-9,"pair mismatch {pairerr}");
                assert_eq!(c.plan.mode,mode);
            }
            let (mx,rms)=error(&baseline,&obs);assert!(mx<1e-9);
            writeln!(out,"{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.3}\t{:.3}\t{:.3}\t{:.12e}\t{:.12e}\t{:.12e}\t{}",case,m.spec.beta,s.len(),r.len(),mode.name(),rep,nsolve,pairs,payload,mapbytes,direct,prep,read,mx,rms,pairerr,T*r.len()).unwrap();
            if rep==0{println!("{case} {} solves {nsolve} pairs {pairs} payload {payload} B (+ map {mapbytes}) prep {prep:.1}us read {read:.1}us pair {pairerr:.2e} obs {mx:.2e}",mode.name());}
        }
    }
}
fn negative_cases(m:&Medium,out:&mut impl Write){
    let s=paired_src(8);let r=paired_probe(8);let e=events(&s);
    let mut r_bad=r.clone();r_bad.pop();
    let mut s_bad=s.clone();s_bad.pop();
    let wall=m.altered(Some(idx(40,39)),None);let coeff=m.altered(None,Some(idx(25,31)));
    let old=Medium::new(5,m.spec.beta);
    for (name,mm,ss,rr,mode)in [
        ("odd_slit_5",&old,&s,&r,Mode::Both),
        ("asymmetric_obstacle",&wall,&s,&r,Mode::Both),
        ("asymmetric_coefficient",&coeff,&s,&r,Mode::Both),
        ("receiver_missing_mirror",m,&s,&r_bad,Mode::Both),
        ("source_missing_mirror",m,&s_bad,&r,Mode::Both),
        ("reciprocity_nonsymmetric_coefficient",&coeff,&s,&r,Mode::Reciprocal),
    ]{
        let ev=events(ss);let (cache,reason)=safe_build(mm,ss,rr,mode).unwrap();
        assert!(matches!(cache,SafeCache::Legacy(_)));assert!(reason.is_some());
        let (got,stale)=cache.reconstruct_or_direct(mm,ss,rr,&ev).unwrap();
        assert!(!stale);let er=error(&got,&run(mm,&ev,rr)).0;assert!(er<1e-9);
        writeln!(out,"{name}\tlegacy\t{}\t{er:.12e}",reason.unwrap()).unwrap();
    }
    let mut dup=r.clone();dup.push(r[0]);assert!(safe_build(m,&s,&dup,Mode::Both).is_err());
    writeln!(out,"duplicate_receiver\treject\tduplicate IDs\tNA").unwrap();
    let mut dup_s=s.clone();dup_s.push(s[0]);assert!(safe_build(m,&dup_s,&r,Mode::Both).is_err());
    writeln!(out,"duplicate_source\treject\tduplicate IDs\tNA").unwrap();
    let(c,_)=safe_build(m,&s,&r,Mode::Both).unwrap();assert!(matches!(c,SafeCache::Shared(_)));
    for (name,mm) in [("stale_medium_wall",&wall),("stale_medium_coefficient",&coeff)]{
        let (got,stale)=c.reconstruct_or_direct(mm,&s,&r,&e).unwrap();
        assert!(stale);let er=error(&got,&run(mm,&e,&r)).0;assert_eq!(er,0.0);
        writeln!(out,"{name}\tdirect\tcache identity mismatch\t{er:.12e}").unwrap();
    }
    let (got,stale)=c.reconstruct_or_direct(m,&s,&r_bad,&e).unwrap();assert!(stale);assert_eq!(error(&got,&run(m,&e,&r_bad)).0,0.);
    writeln!(out,"stale_receiver_set\tdirect\tcache receiver mismatch\t0").unwrap();
    let ev_new=events(&s_bad);let (got,stale)=c.reconstruct_or_direct(m,&s_bad,&r,&ev_new).unwrap();assert!(stale);assert_eq!(error(&got,&run(m,&ev_new,&r)).0,0.);
    writeln!(out,"stale_source_set\tdirect\tcache source mismatch\t0").unwrap();
    // Independent reciprocity remains valid in an asymmetric but symmetric graph.
    let c=build_shared(&wall,&s,&r,Mode::Reciprocal).unwrap();let o=build_legacy(&wall,&s,&r).unwrap();let er=compare_pairs(&c,&o);assert!(er<1e-9);
    writeln!(out,"asymmetric_wall_reciprocity_only\tallowed\tsymmetric operator independent of mirror\t{er:.12e}").unwrap();
}
fn main(){
    let mut f=BufWriter::new(File::create("results/bench.tsv").unwrap());
    writeln!(f,"case\tbeta\tsources\treceivers\tmode\trep\tsolves\tpairs\tresponse_B\tlookup_B\tdirect_us\tprecompute_us\treconstruct_us\tmax_obs_error\trms_obs_error\tmax_pair_error\tobs_count").unwrap();
    let m=Medium::new(6,0.0);let md=Medium::new(6,BETA);
    let ms=[Mode::Legacy,Mode::Mirror,Mode::Reciprocal,Mode::Both];
    bench(&m,&paired_src(8),&paired_probe(24),"8src24recv",&ms,&mut f);
    bench(&m,&paired_src(32),&paired_probe(8),"32src8recv",&ms,&mut f);
    bench(&md,&paired_src(32),&paired_probe(8),"32src8recv-disp",&ms,&mut f);
    let s=paired_src(16);bench(&m,&s,&s,"16same",&ms,&mut f);
    let s=paired_src(2);let r:Vec<_>=(0..N).collect();
    bench(&m,&s,&r,"2src-full",&[Mode::Legacy,Mode::Mirror],&mut f);
    let mut f=BufWriter::new(File::create("results/negative.tsv").unwrap());writeln!(f,"case\tbehavior\treason\tmax_abs_error").unwrap();negative_cases(&m,&mut f);
    println!("PASS negative cases");
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn mirror_plan(){let m=Medium::new(6,0.0);let s=paired_src(8);let r=paired_probe(24);let p=plan(&m,&s,&r,Mode::Mirror).unwrap();assert_eq!(p.groups.len(),4);assert_eq!(p.pairs,96);}
    #[test]fn transpose_plan(){let m=Medium::new(6,0.0);let s=paired_src(32);let r=paired_probe(8);let p=plan(&m,&s,&r,Mode::Reciprocal).unwrap();assert_eq!(p.groups.len(),8);assert_eq!(p.pairs,256);let p=plan(&m,&s,&r,Mode::Both).unwrap();assert_eq!(p.groups.len(),4);assert_eq!(p.pairs,128);}
    #[test]fn triangular_plan(){let m=Medium::new(6,0.0);let s=paired_src(16);let p=plan(&m,&s,&s,Mode::Reciprocal).unwrap();assert_eq!(p.pairs,136);let p=plan(&m,&s,&s,Mode::Both).unwrap();assert_eq!(p.groups.len(),8);assert_eq!(p.pairs,72);}
    #[test]fn disabled_mirror(){let m=Medium::new(5,0.0);let s=paired_src(8);let r=paired_probe(24);assert!(plan(&m,&s,&r,Mode::Mirror).is_err());assert!(plan(&m,&s,&r,Mode::Reciprocal).is_ok());}
    #[test]fn negative_all(){let m=Medium::new(6,0.0);negative_cases(&m,&mut Vec::new());}
    #[test]fn direct_equal(){let m=Medium::new(6,BETA);let s=paired_src(4);let r=paired_probe(8);let e=events(&s);let a=run(&m,&e,&r);let o=build_legacy(&m,&s,&r).unwrap();for mode in [Mode::Mirror,Mode::Reciprocal,Mode::Both]{let c=build_shared(&m,&s,&r,mode).unwrap();assert!(compare_pairs(&c,&o)<1e-9);assert!(error(&a,&c.reconstruct(&m,&s,&r,&e).unwrap()).0<1e-9);}}
}
