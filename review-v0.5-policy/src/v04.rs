use std::{collections::{BTreeMap,BTreeSet},sync::Arc,time::Instant,fs::File,io::{BufWriter,Write},hint::black_box};
const W:usize=104;const H:usize=80;const N:usize=W*H;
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
fn run(m:&Medium,events:&[Event],record:&[usize],h:usize)->Vec<f64>{
    let mut old=vec![0.0;N];let mut u=vec![0.0;N];let mut next=vec![0.0;N];
    let mut lap=vec![0.0;N];let mut lap2=vec![0.0;N];
    let mut bytime=vec![Vec::<(usize,f64)>::new();h];
    for e in events{assert!(e.source<N&&m.spec.open[e.source]&&e.delay<h&&e.gain.is_finite());bytime[e.delay].push((e.source,e.gain));}
    let mut out=Vec::with_capacity(h*record.len());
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
fn events(s:&[usize],h:usize)->Vec<Event>{
    s.iter().enumerate().flat_map(|(i,&s)| pulse(s,(8+i*7)%h,1.0/(1+i)as f64)).filter(|e|e.delay<h).collect()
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
fn error(a:&[f64],b:&[f64])->(f64,f64){
    assert_eq!(a.len(),b.len());let mut mx:f64=0.0;let mut ss=0.0;
    for (&a,&b)in a.iter().zip(b){assert!(a.is_finite()&&b.is_finite());mx=mx.max((a-b).abs());ss+=(a-b).powi(2);}
    (mx,(ss/a.len()as f64).sqrt())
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
use std::collections::VecDeque;
fn distances(m:&Medium,s:usize)->Vec<usize>{
    let mut d=vec![usize::MAX;N];d[s]=0;
    let mut q=VecDeque::from([s]);
    while let Some(p)=q.pop_front(){
        for &v in &m.neighbors[p]{
            if d[v]==usize::MAX {d[v]=d[p]+1;q.push_back(v);}
        }
    }d
}
fn lower(d:usize,beta:f64,h:usize)->usize{
    let radius=if beta==0.0{1}else{2};
    if d==usize::MAX{h}else{d.div_ceil(radius).min(h)}
}
fn valid(m:&Medium,s:&[usize],r:&[usize],e:&[Event],h:usize)->bool{
    h>0&&input_gate(m,s,r).is_ok()&&e.iter().all(|e|s.contains(&e.source)&&e.delay<h&&e.gain.is_finite())
}
#[derive(Clone, Copy, Debug,PartialEq,Eq)]
enum Layout{TimeMajor,Pairs,Suffix}
impl Layout{fn name(self)->&'static str{match self{Self::TimeMajor=>"time",Self::Pairs=>"pairs",Self::Suffix=>"suffix"}}}
struct Row{start:usize,data:Vec<f64>}
struct Cache{
    spec:Arc<Spec>,s:Vec<usize>,r:Vec<usize>,h:usize,plan:Plan,layout:Layout,
    rows:Vec<Vec<Row>>,time:Vec<Vec<f64>>,solves:usize
}
impl Cache{
    fn build(m:&Medium,s:&[usize],r:&[usize],h:usize,mode:Mode,layout:Layout)->Result<Self,&'static str>{
        if h==0{return Err("empty horizon")}
        let p=plan(m,s,r,mode)?;
        let mut rows=vec![];let mut time=vec![];let mut solves=0;
        if matches!(layout,Layout::TimeMajor)&&mode!=Mode::Legacy{return Err("time layout requires legacy")}
        for (q,rr) in &p.groups{
            if matches!(layout,Layout::TimeMajor){
                time.push(run(m,&[Event{source:*q,delay:0,gain:1.0}],rr,h));solves+=1;continue;
            }
            let starts:Vec<_>=if matches!(layout,Layout::Suffix){
                let dist=distances(m,*q);rr.iter().map(|&r|lower(dist[r],m.spec.beta,h)).collect()
            }else{vec![0;rr.len()]};
            let mut v:Vec<_>=starts.iter().map(|&a|Row{start:a,data:Vec::with_capacity(h-a)}).collect();
            if starts.iter().any(|&a|a<h){
                // Only live representatives require a solve. Record the actual suffix.
                let active:Vec<_>=rr.iter().zip(&starts).enumerate().filter(|(_,(_,a))|**a<h).map(|(i,(&r,_))|(i,r)).collect();
                let record:Vec<_>=active.iter().map(|&(_,r)|r).collect();
                let f=run(m,&[Event{source:*q,delay:0,gain:1.0}],&record,h);solves+=1;
                for (j,&(i,_)) in active.iter().enumerate(){
                    let a=starts[i];
                    for t in a..h{v[i].data.push(f[t*record.len()+j]);}
                }
            }
            rows.push(v);
        }
        Ok(Self{spec:m.spec.clone(),s:s.to_vec(),r:r.to_vec(),h,plan:p,layout,rows,time,solves})
    }
    fn value(&self,i:usize,j:usize,t:usize)->f64{
        let (g,c)=self.plan.lookup[i*self.r.len()+j];
        if matches!(self.layout,Layout::TimeMajor){return self.time[g][t*self.plan.groups[g].1.len()+c]}
        let row=&self.rows[g][c];if t<row.start{0.0}else{row.data[t-row.start]}
    }
    fn payload(&self)->usize{8*(self.rows.iter().flatten().map(|x|x.data.len()).sum::<usize>()+self.time.iter().map(|x|x.len()).sum::<usize>())}
    fn index_bytes(&self)->usize{
        // Only logical contents, not allocator/Vec capacity or shared medium.
        self.plan.lookup.len()*std::mem::size_of::<Loc>()+
        self.plan.groups.iter().map(|(_,r)| (1+r.len())*std::mem::size_of::<usize>()).sum::<usize>()+
        self.rows.iter().flatten().count()*std::mem::size_of::<usize>()
    }
    fn reconstruct(&self,m:&Medium,s:&[usize],r:&[usize],e:&[Event],h:usize)->Result<Vec<f64>,&'static str>{
        if !Arc::ptr_eq(&self.spec,&m.spec)||s!=self.s||r!=self.r||h!=self.h||!valid(m,s,r,e,h){return Err("cache contract changed")}
        let p=r.len();let mut out=vec![0.0;h*p];
        if matches!(self.layout,Layout::TimeMajor){
            for ev in e{
                let i=s.iter().position(|&x|x==ev.source).unwrap();
                // Plan sorts source/receiver IDs. Fall back to explicit lookup if input order differs.
                let row=&self.plan.lookup[i*p..(i+1)*p];let g=row[0].0;
                let field=&self.time[g];
                if row.iter().enumerate().all(|(j,&loc)|loc==(g,j)){
                    for (&v,x) in field[..(h-ev.delay)*p].iter().zip(&mut out[ev.delay*p..]){*x+=v*ev.gain}
                }else{
                    for t in 0..h-ev.delay{for (j,&(gg,c)) in row.iter().enumerate(){out[(t+ev.delay)*p+j]+=self.time[gg][t*p+c]*ev.gain;}}
                }
            }return Ok(out)
        }
        let mut pair_out=vec![0.0;h*p];
        for ev in e{
            let i=s.iter().position(|&x|x==ev.source).unwrap();
            for (j,&(g,c)) in self.plan.lookup[i*p..(i+1)*p].iter().enumerate(){
                let row=&self.rows[g][c];let a=row.start+ev.delay;
                if a>=h{continue}
                for (&v,x) in row.data.iter().zip(&mut pair_out[j*h+a..(j+1)*h]){*x+=v*ev.gain;}
            }
        }
        for tt in (0..h).step_by(16){for rr in (0..p).step_by(32){
            for t in tt..(tt+16).min(h){for j in rr..(rr+32).min(p){out[t*p+j]=pair_out[j*h+t];}}
        }}Ok(out)
    }
    fn audit(&self,m:&Medium,oracle:&Cache)->(f64,usize){
        let mut mx:f64=0.;let mut omitted=0;
        for (i,&s) in self.s.iter().enumerate(){
            let d=distances(m,s);
            for (j,&r) in self.r.iter().enumerate(){
                let (g,c)=self.plan.lookup[i*self.r.len()+j];
                let a=if matches!(self.layout,Layout::Suffix){
                    let a=self.rows[g][c].start;
                    assert_eq!(a,lower(d[r],m.spec.beta,self.h),"quotient/support not invariant");
                    omitted+=a;a
                }else{0};
                for t in 0..self.h{
                    let v=oracle.value(i,j,t);
                    if t<a{assert_eq!(v,0.0,"omitted nonzero");}
                    mx=mx.max((v-self.value(i,j,t)).abs());
                }
            }
        }assert!(mx<1e-9);(mx,omitted)
    }
}
fn allowed_mode(m:&Medium,s:&[usize],r:&[usize])->Mode{
    for mode in [Mode::Both,Mode::Reciprocal,Mode::Mirror,Mode::Legacy]{if gate(m,s,r,mode).is_ok(){return mode}}
    panic!("bad inputs")
}
fn bench(m:&Medium,s:&[usize],r:&[usize],h:usize,case:&str,out:&mut impl Write){
    let mut s=s.to_vec();let mut r=r.to_vec();s.sort_unstable();r.sort_unstable();
    let e=events(&s,h);let baseline=run(m,&e,&r,h);
    let oracle=Cache::build(m,&s,&r,h,Mode::Legacy,Layout::TimeMajor).unwrap();
    let modes=[(Mode::Legacy,Layout::TimeMajor,"legacy"),(Mode::Legacy,Layout::Suffix,"support"),
        (allowed_mode(m,&s,&r),Layout::Pairs,"quotient"),(allowed_mode(m,&s,&r),Layout::Suffix,"composed")];
    for rep in 0..5{
        let t=Instant::now();let d=black_box(run(m,&e,&r,h));let direct=us(t);assert_eq!(error(&baseline,&d).0,0.0);
        for k in 0..modes.len(){
            let (mode,layout,name)=modes[(k+rep)%modes.len()];
            let t=Instant::now();let c=black_box(Cache::build(m,&s,&r,h,mode,layout).unwrap());let prep=us(t);
            let t=Instant::now();let got=black_box(c.reconstruct(m,&s,&r,&e,h).unwrap());let read=us(t);
            let (err,_)=error(&got,&baseline);assert!(err<1e-9);
            let (pairerr,omitted)=c.audit(m,&oracle);
            writeln!(out,"{case}\t{h}\t{}\t{}\t{}\t{name}\t{}\t{}\t{rep}\t{}\t{}\t{}\t{}\t{omitted}\t{direct:.3}\t{prep:.3}\t{read:.3}\t{err:.12e}\t{pairerr:.12e}",
                m.spec.beta,s.len(),r.len(),mode.name(),layout.name(),c.solves,c.plan.pairs,c.payload(),c.index_bytes()).unwrap();
        }
    }println!("PASS {case}");
}
fn run_bench(){
    let mut f=BufWriter::new(File::create("results/bench.tsv").unwrap());
    writeln!(f,"case\thorizon\tbeta\tsources\treceivers\tstrategy\tmode\tlayout\trep\tsolves\tpairs\tpayload_B\tindex_B\tomitted_observations\tdirect_us\tprecompute_us\treconstruct_us\tmax_obs_error\tmax_pair_error").unwrap();
    let m=Medium::new(6,0.0);let d=Medium::new(6,BETA);
    let a=m.altered(Some(idx(40,39)),None);
    let coeff=m.altered(None,Some(idx(25,31)));
    let s=paired_src(32);let r=paired_probe(8);
    bench(&m,&s,&r,180,"symmetric32x8",&mut f);
    bench(&d,&s,&r,180,"dispersive32x8",&mut f);
    bench(&a,&s,&r,180,"asymmetric32x8",&mut f);
    bench(&coeff,&s,&r,180,"nonuniform32x8",&mut f);
    bench(&m,&s,&r,60,"short32x8",&mut f);
    bench(&Medium::new(0,0.0),&s,&r,180,"blocked32x8",&mut f);
    let ss=paired_src(16);bench(&m,&ss,&ss,180,"same16x16",&mut f);
    let full=(0..N).collect::<Vec<_>>();bench(&m,&paired_src(2),&full,180,"full2",&mut f);
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn invariance(){let m=Medium::new(6,0.0);let s=paired_src(32);let r=paired_probe(8);
        let o=Cache::build(&m,&s,&r,60,Mode::Legacy,Layout::TimeMajor).unwrap();
        let c=Cache::build(&m,&s,&r,60,Mode::Both,Layout::Suffix).unwrap();
        assert!(c.audit(&m,&o).1>0);assert!(c.solves<=4);assert!(c.payload()<o.payload());
        let e=events(&s,60);assert!(error(&c.reconstruct(&m,&s,&r,&e,60).unwrap(),&run(&m,&e,&r,60)).0<1e-9);}
    #[test]fn blocked(){for beta in [0.,BETA]{
        let m=Medium::new(0,beta);let s=paired_src(8);let r=paired_probe(8);
        let c=Cache::build(&m,&s,&r,180,Mode::Both,Layout::Suffix).unwrap();
        assert_eq!(c.solves,0);assert_eq!(c.payload(),0);assert!(c.reconstruct(&m,&s,&r,&events(&s,180),180).unwrap().iter().all(|&v|v==0.));}}
    #[test]fn gates(){let m=Medium::new(6,0.0);let s=paired_src(8);let r=paired_probe(8);
        let a=m.altered(Some(idx(40,39)),None);let k=m.altered(None,Some(idx(25,31)));
        assert_eq!(allowed_mode(&a,&s,&r),Mode::Reciprocal);assert_eq!(allowed_mode(&k,&s,&r),Mode::Legacy);
        assert!(Cache::build(&a,&s,&r,60,Mode::Both,Layout::Suffix).is_err());
        assert!(Cache::build(&k,&s,&r,60,Mode::Reciprocal,Layout::Suffix).is_err());
        let c=Cache::build(&m,&s,&r,60,Mode::Both,Layout::Suffix).unwrap();
        let e=events(&s,60);assert!(c.reconstruct(&a,&s,&r,&e,60).is_err());
        assert!(c.reconstruct(&m,&s,&r,&e,61).is_err());assert!(c.reconstruct(&m,&s,&r[..6],&e,60).is_err());}
    #[test]fn radius(){assert_eq!(lower(5,0.,180),5);assert_eq!(lower(5,BETA,180),3);assert_eq!(lower(usize::MAX,BETA,60),60);}
    #[test]fn unsorted(){let m=Medium::new(6,0.0);let s=paired_src(4);let r=paired_probe(4);
        let o=Cache::build(&m,&s,&r,60,Mode::Legacy,Layout::TimeMajor).unwrap();
        let e=events(&s,60);assert!(error(&o.reconstruct(&m,&s,&r,&e,60).unwrap(),&run(&m,&e,&r,60)).0<1e-9);}
}

// Engineering cost model: coefficients calibrated approximately on v0.4's
// M4 Pro benchmark, not proofs of performance. Logical cache budget only.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Strategy {Direct,Zero,Cache(Mode,Layout)}
impl Strategy {
    fn name(self)->String{match self{Self::Direct=>"direct".into(),Self::Zero=>"zero".into(),Self::Cache(m,l)=>format!("{}-{}",m.name(),l.name())}}
}
#[derive(Clone,Debug)]
struct Estimate {
    strategy:Strategy,logical:usize,solves:usize,prep_us:f64,read_us:f64
}
impl Estimate{
    fn total(&self,n:usize)->f64{self.prep_us+self.read_us*n as f64}
}
fn step_us(m:&Medium,h:usize)->f64{
    // Rounded coefficients from prior release logs; no per-case timing inputs.
    (N*h)as f64*if m.spec.beta==0.0{0.00160}else{0.00234}
}
fn estimate(m:&Medium,s:&[usize],r:&[usize],h:usize,e:&[Event],mode:Mode,layout:Layout)->Result<Estimate,&'static str>{
    let p=plan(m,s,r,mode)?;
    let mut starts=Vec::new();let mut live=0;let mut coefficients=0usize;
    for (q,rr) in &p.groups{
        let st:Vec<_>=if layout==Layout::Suffix {
            let dist=distances(m,*q);rr.iter().map(|&v|lower(dist[v],m.spec.beta,h)).collect()
        }else{vec![0;rr.len()]};
        live+=usize::from(st.iter().any(|&a|a<h));
        coefficients+=st.iter().map(|a|h-a).sum::<usize>();
        starts.push(st);
    }
    let index=p.lookup.len()*std::mem::size_of::<Loc>()+
        p.groups.iter().map(|(_,rs)|(1+rs.len())*std::mem::size_of::<usize>()).sum::<usize>()+
        if layout==Layout::TimeMajor{0}else{p.pairs*std::mem::size_of::<usize>()};
    let prep=live as f64*step_us(m,h)+p.lookup.len()as f64*0.035+
        if layout==Layout::Suffix{p.groups.len()as f64*13.0}else{0.0}+
        coefficients as f64*if layout==Layout::TimeMajor{0.0010}else{0.00125};
    let mut multiplies=0usize;
    let mut event_pairs=0usize;
    for ev in e{
        let i=s.iter().position(|&a|a==ev.source).ok_or("bad event")?;
        for &(g,c) in &p.lookup[i*r.len()..(i+1)*r.len()]{
            multiplies+=h.saturating_sub(ev.delay+starts[g][c]);
            event_pairs+=1;
        }
    }
    let read=if layout==Layout::TimeMajor{
        multiplies as f64*0.00011+event_pairs as f64*0.001+8.0
    }else{
        multiplies as f64*0.00011+event_pairs as f64*0.008+(h*r.len())as f64*0.0020+8.0
    };
    Ok(Estimate{strategy:Strategy::Cache(mode,layout),logical:coefficients*8+index,solves:live,prep_us:prep,read_us:read})
}
// A component pass can prove that *all* permitted pairs are disconnected.
fn all_disconnected(m:&Medium,s:&[usize],r:&[usize])->bool{
    if s.iter().any(|x|r.contains(x)){return false}
    let mut seen=vec![false;N];let mut q=VecDeque::new();
    for &x in s{seen[x]=true;q.push_back(x);}
    let mut is_receiver=vec![false;N];for &y in r{is_receiver[y]=true;}
    while let Some(p)=q.pop_front(){
        if is_receiver[p]{return false}
        for &v in &m.neighbors[p]{if !seen[v]{seen[v]=true;q.push_back(v);}}
    }true
}
fn select(m:&Medium,s:&[usize],r:&[usize],e:&[Event],h:usize,n:usize,budget:usize)->Result<Estimate,&'static str>{
    if !valid(m,s,r,e,h)||n==0{return Err("invalid query contract")}
    let mut best=Estimate{strategy:Strategy::Direct,logical:0,solves:0,prep_us:0.,read_us:step_us(m,h)+(h*r.len())as f64*0.001};
    if all_disconnected(m,s,r){return Ok(Estimate{strategy:Strategy::Zero,logical:0,solves:0,prep_us:0.,read_us:(h*r.len())as f64*0.0002+1.0})}
    // Conservative full-output default: no expensive source/receiver
    // quotient planning for dense-field output in this prototype.
    if n==1||r.len()>=N/2||budget<s.len()*r.len()*std::mem::size_of::<Loc>(){return Ok(best)}
    let mode=allowed_mode(m,s,r);
    let mut candidates=vec![(Mode::Legacy,Layout::TimeMajor),(Mode::Legacy,Layout::Suffix)];
    if mode!=Mode::Legacy{candidates.extend([(mode,Layout::Pairs),(mode,Layout::Suffix)]);}
    for (mode,layout) in candidates{
        if let Ok(c)=estimate(m,s,r,h,e,mode,layout){
            if c.logical<=budget&&c.total(n)<best.total(n){best=c;}
        }
    }Ok(best)
}
struct Prepared{spec:Arc<Spec>,s:Vec<usize>,r:Vec<usize>,h:usize,strategy:Strategy,cache:Option<Cache>}
impl Prepared{
    fn new(m:&Medium,s:&[usize],r:&[usize],h:usize,e:&[Event],n:usize,budget:usize)->Result<Self,&'static str>{
        let est=select(m,s,r,e,h,n,budget)?;
        let cache=match est.strategy{
            Strategy::Cache(mode,l)=>{
                let c=Cache::build(m,s,r,h,mode,l)?;
                if c.payload()+c.index_bytes()>budget{return Err("realized cache exceeds logical budget")}
                Some(c)
            },_=>None
        };
        Ok(Self{spec:m.spec.clone(),s:s.to_vec(),r:r.to_vec(),h,strategy:est.strategy,cache})
    }
    fn query(&self,m:&Medium,s:&[usize],r:&[usize],h:usize,e:&[Event])->Result<Vec<f64>,&'static str>{
        if !Arc::ptr_eq(&self.spec,&m.spec)||s!=self.s||r!=self.r||h!=self.h||!valid(m,s,r,e,h){return Err("prepared contract changed")}
        match self.strategy{
            Strategy::Direct=>Ok(run(m,e,r,h)),
            Strategy::Zero=>Ok(vec![0.;h*r.len()]),
            Strategy::Cache(_,_)=>self.cache.as_ref().unwrap().reconstruct(m,s,r,e,h)
        }
    }
}
fn measure_policy(m:&Medium,s:&[usize],r:&[usize],h:usize,name:&str,o:&mut impl Write){
    let mut s=s.to_vec();let mut r=r.to_vec();s.sort_unstable();r.sort_unstable();
    let e=events(&s,h);
    let ref_field=run(m,&e,&r,h);
    let mut results=Vec::<(Strategy,usize,f64,f64,usize)>::new();
    let direct_times:Vec<_>=(0..5).map(|_|{let t=Instant::now();black_box(run(m,&e,&r,h));us(t)}).collect();
    fn med(mut p:Vec<f64>)->f64{p.sort_by(f64::total_cmp);p[p.len()/2]}
    results.push((Strategy::Direct,0,0.,med(direct_times),0));
    let t=Instant::now();let disconnected=all_disconnected(m,&s,&r);let proof=us(t);
    if disconnected{
        assert!(ref_field.iter().all(|&v|v==0.));
        let mut rr=vec![];
        for _ in 0..9 {let t=Instant::now();let v=black_box(vec![0.0;h*r.len()]);rr.push(us(t));assert_eq!(v,ref_field);}
        results.push((Strategy::Zero,0,proof,med(rr),0));
    }

    for mode in [Mode::Legacy,Mode::Mirror,Mode::Reciprocal,Mode::Both]{
        for layout in [Layout::TimeMajor,Layout::Pairs,Layout::Suffix]{
            if layout==Layout::TimeMajor&&mode!=Mode::Legacy{continue}
            if gate(m,&s,&r,mode).is_err(){continue}
            let mut prep=vec![];let mut read=vec![];let mut bytes=0;let mut solves=0;
            for _ in 0..3 {
                let t=Instant::now();let c=Cache::build(m,&s,&r,h,mode,layout).unwrap();prep.push(us(t));
                bytes=c.payload()+c.index_bytes();solves=c.solves;
                for _ in 0..3{let t=Instant::now();let got=black_box(c.reconstruct(m,&s,&r,&e,h).unwrap());read.push(us(t));assert!(error(&got,&ref_field).0<1e-9);}
            }
            let est=estimate(m,&s,&r,h,&e,mode,layout).unwrap();assert_eq!(est.logical,bytes);assert_eq!(est.solves,solves);
            results.push((Strategy::Cache(mode,layout),bytes,med(prep),med(read),solves));
        }
    }
    let prepared=Prepared::new(m,&s,&r,h,&e,20,524288).unwrap();
    assert!(error(&prepared.query(m,&s,&r,h,&e).unwrap(),&ref_field).0<1e-9);
    let alternate:Vec<_>=e.iter().map(|x|Event{gain:-0.5*x.gain,..*x}).collect();
    assert!(error(&prepared.query(m,&s,&r,h,&alternate).unwrap(),&run(m,&alternate,&r,h)).0<1e-9);
    assert!(prepared.query(&m.altered(Some(idx(40,39)),None),&s,&r,h,&e).is_err());
    for n in [1,5,20,100]{
        for budget in [32768,131072,524288,32*1024*1024]{
            let t=Instant::now();let p=select(m,&s,&r,&e,h,n,budget).unwrap();let decision=us(t);
            let chosen=results.iter().find(|x|x.0==p.strategy).unwrap();assert!(chosen.1<=budget);
            let observed=if p.strategy==Strategy::Zero{n as f64*chosen.3}else{chosen.2+n as f64*chosen.3};
            let best=results.iter().filter(|x|x.1<=budget).min_by(|a,b|(a.2+n as f64*a.3).total_cmp(&(b.2+n as f64*b.3))).unwrap();
            let oracle=best.2+n as f64*best.3;
            writeln!(o,"{name}\t{h}\t{}\t{}\t{n}\t{budget}\t{}\t{}\t{}\t{:.3}\t{:.3}\t{:.3}\t{}\t{:.3}\t{:.5}\t{:.5}\t{}",
              s.len(),r.len(),p.strategy.name(),p.logical,p.solves,decision,p.total(n),observed,best.0.name(),oracle,observed/oracle,(observed+decision)/oracle,ref_field.iter().filter(|&&v|v!=0.).count()).unwrap();
        }
    }println!("PASS policy {name}");
}
fn policy_bench(){
    let mut f=BufWriter::new(File::create("results/policy.tsv").unwrap());
    writeln!(f,"case\thorizon\tsources\treceivers\trepeats\tbudget_B\tchosen\tlogical_B\tsolves\tplanning_us\tpred_total_us\tmeasured_total_us\tmeasured_best\tbest_total_us\tratio_no_plan\tratio_with_plan\tnonzero_observations").unwrap();
    // New dimensions/obstacles/horizon, not exact training fixtures.
    let m=Medium::new(12,0.);
    let d=Medium::new(12,BETA);
    let a=m.altered(Some(idx(40,37)),None);
    let k=m.altered(None,Some(idx(25,31)));
    measure_policy(&m,&paired_src(24),&paired_probe(12),120,"wide24x12",&mut f);
    measure_policy(&d,&paired_src(24),&paired_probe(12),120,"wide-disp24x12",&mut f);
    measure_policy(&a,&paired_src(24),&paired_probe(12),120,"asym24x12",&mut f);
    measure_policy(&k,&paired_src(24),&paired_probe(12),120,"nonuniform24x12",&mut f);
    measure_policy(&m,&paired_src(24),&paired_probe(12),75,"short24x12",&mut f);
    measure_policy(&Medium::new(0,0.),&paired_src(24),&paired_probe(12),120,"blocked24x12",&mut f);
    let full=(0..N).collect::<Vec<_>>();
    measure_policy(&m,&paired_src(2),&full,90,"full2-90",&mut f);
}
fn v04_entry(){if std::env::args().any(|x|x=="--policy"){policy_bench()}else{run_bench()}}
#[cfg(test)]
mod policy_tests{
    use super::*;
    #[test]fn zero_contract(){
        let m=Medium::new(0,0.);let s=paired_src(6);let r=paired_probe(6);let h=100;let e=events(&s,h);
        let p=Prepared::new(&m,&s,&r,h,&e,1,0).unwrap();
        assert_eq!(p.strategy,Strategy::Zero);
        assert!(p.query(&m,&s,&r,h,&e).unwrap().iter().all(|&v|v==0.));
        let changed=Medium::new(6,0.);
        assert!(p.query(&changed,&s,&r,h,&e).is_err());
    }
    #[test]fn budget_and_contract(){
        let m=Medium::new(6,0.);let s=paired_src(32);let r=paired_probe(8);let h=60;let e=events(&s,h);
        let p=select(&m,&s,&r,&e,h,1,usize::MAX).unwrap();assert_eq!(p.strategy,Strategy::Direct);
        let p=select(&m,&s,&r,&e,h,100,100).unwrap();assert_eq!(p.strategy,Strategy::Direct);
        let p=select(&m,&s,&r,&e,h,100,10_000).unwrap();
        assert!(p.logical<=10_000);assert_eq!(p.strategy,Strategy::Cache(Mode::Both,Layout::Suffix));
        let c=Cache::build(&m,&s,&r,h,Mode::Both,Layout::Suffix).unwrap();
        assert_eq!(p.logical,c.payload()+c.index_bytes());assert_eq!(p.solves,c.solves);
        assert!(select(&m,&s,&r,&e,h,0,10000).is_err());
    }
}
