use std::{time::Instant,fs::File,io::{BufWriter,Write},hint::black_box};
const W:usize=104;
const H:usize=80;
const N:usize=W*H;
const T:usize=180;
const C2:f64=0.16; // c² dt²/h²
const BETA:f64=0.025; // beta dt²/h⁴, arbitrary linear regularizing dispersion
fn idx(x:usize,y:usize)->usize {y*W+x}
#[derive(Clone)]
struct Medium{
    open:Vec<bool>,
    neighbors:Vec<[usize;4]>,
    beta:f64,
    slit:usize,
}
impl Medium{
    fn new(slit:usize,beta:f64)->Self {
        assert!(C2>0.0 && beta>=0.0 && 8.0*C2+64.0*beta<4.0);
        let mut open=vec![true;N];
        for y in 0..H {
            if y < H/2-slit/2 || y >= H/2-slit/2+slit {open[idx(40,y)]=false;}
        }
        Self::from_open(open,slit,beta)
    }
    fn from_open(open:Vec<bool>,slit:usize,beta:f64)->Self{
        assert_eq!(open.len(),N);
        let mut neighbors=vec![[0;4];N];
        for y in 0..H { for x in 0..W {
            let p=idx(x,y);
            let ar=[(x.saturating_sub(1),y),((x+1).min(W-1),y),(x,y.saturating_sub(1)),(x,(y+1).min(H-1))];
            neighbors[p]=ar.map(|(xx,yy)|{let q=idx(xx,yy); if open[p]&&open[q]{q}else{p}});
        }}
        // Graph Laplacian symmetry validates reflection closures.
        for p in 0..N { for &q in &neighbors[p] { if q!=p{assert!(neighbors[q].contains(&p));}}}
        Self{open,neighbors,beta,slit}
    }
    fn lap(&self,u:&[f64],r:&mut[f64]){
        for p in 0..N{
            let [a,b,c,d]=self.neighbors[p];
            r[p]=u[a]+u[b]+u[c]+u[d]-4.0*u[p];
        }
    }
}
#[derive(Clone,Copy)]
struct Event {source:usize, delay:usize,gain:f64}
fn solve(m:&Medium,events:&[Event],horizon:usize, mut record: impl FnMut(usize,&[f64])) {
    let mut old=vec![0.0;N];
    let mut u=vec![0.0;N];
    let mut next=vec![0.0;N];
    let mut lap=vec![0.0;N];
    let mut lap2=vec![0.0;N];
    let mut bytime=vec![Vec::<(usize,f64)>::new();horizon];
    for e in events{assert!(m.open[e.source] && e.delay<horizon);bytime[e.delay].push((e.source,e.gain));}
    for t in 0..horizon{
        m.lap(&u,&mut lap);
        if m.beta!=0.0{m.lap(&lap,&mut lap2);}
        for p in 0..N {next[p]=2.0*u[p]-old[p]+C2*lap[p]-m.beta*lap2[p];}
        for &(p,g) in &bytime[t]{next[p]+=g;}
        record(t,&next);
        std::mem::swap(&mut old,&mut u);std::mem::swap(&mut u,&mut next);
    }
}
use std::collections::VecDeque;
fn dense_field(m:&Medium,events:&[Event],points:&[usize],horizon:usize)->Vec<f64>{
    let mut out=Vec::with_capacity(horizon*points.len());
    solve(m,events,horizon,|_,u|for &p in points{out.push(u[p])});out
}
/// Graph distance, not physical travel time. L² extends the stencil two edges.
fn distances(m:&Medium,s:usize)->Vec<usize>{
    let mut ds=vec![usize::MAX;N];
    if s>=N||!m.open[s]{return ds}
    let mut queue=VecDeque::new();ds[s]=0;queue.push_back(s);
    while let Some(p)=queue.pop_front(){for &q in &m.neighbors[p]{
        if ds[q]==usize::MAX {ds[q]=ds[p]+1;queue.push_back(q);}
    }}
    ds
}
fn onset(d:usize,m:&Medium,horizon:usize)->usize{
    if d==usize::MAX{return horizon}
    d.div_ceil(if m.beta==0.0{1}else{2}).min(horizon)
}
struct Dense<'a>{medium:&'a Medium, sources:Vec<usize>,points:Vec<usize>,horizon:usize,fields:Vec<Vec<f64>>}
struct Prefix<'a>{medium:&'a Medium,sources:Vec<usize>,points:Vec<usize>,horizon:usize,fields:Vec<(usize,Vec<f64>)>,solves:usize}
struct Split<'a>{medium:&'a Medium,sources:Vec<usize>,points:Vec<usize>,horizon:usize,fields:Vec<Vec<(usize,Vec<f64>)>>,solves:usize}
fn check(m:&Medium,s:&[usize],p:&[usize],h:usize,e:&[Event])->Result<(),&'static str>{
    if h==0||p.is_empty()||s.is_empty()||s.iter().any(|&v|v>=N||!m.open[v])||p.iter().any(|&v|v>=N)
        ||e.iter().any(|v|v.delay>=h||!s.contains(&v.source)||!v.gain.is_finite()){Err("invalid cache/event contract")}else{Ok(())}
}
fn pre_dense<'a>(m:&'a Medium,s:&[usize],p:&[usize],h:usize)->Dense<'a>{
    check(m,s,p,h,&[]).unwrap();
    Dense{medium:m,sources:s.to_vec(),points:p.to_vec(),horizon:h,fields:s.iter().map(|&source|dense_field(m,&[Event{source,delay:0,gain:1.}],p,h)).collect()}
}
fn pre_prefix<'a>(m:&'a Medium,s:&[usize],p:&[usize],h:usize)->Prefix<'a>{
    check(m,s,p,h,&[]).unwrap();let mut solves=0;
    let fields=s.iter().map(|&source|{
        let ds=distances(m,source);let first=p.iter().map(|&x|onset(ds[x],m,h)).min().unwrap();
        let mut out=Vec::with_capacity((h-first)*p.len());
        if first<h{solves+=1;solve(m,&[Event{source,delay:0,gain:1.}],h,|t,u|{
            if t>=first{for &x in p{out.push(u[x]);}}
            // Causality is validated independently by dense comparison.
        });}
        (first,out)
    }).collect();
    Prefix{medium:m,sources:s.to_vec(),points:p.to_vec(),horizon:h,fields,solves}
}
fn pre_split<'a>(m:&'a Medium,s:&[usize],p:&[usize],h:usize)->Split<'a>{
    check(m,s,p,h,&[]).unwrap();let mut solves=0;
    let fields=s.iter().map(|&source|{
        let ds=distances(m,source);
        let mut out:Vec<_>=p.iter().map(|&x|{let a=onset(ds[x],m,h);(a,Vec::with_capacity(h-a))}).collect();
        if out.iter().any(|(a,_)|*a<h){solves+=1;
            solve(m,&[Event{source,delay:0,gain:1.}],h,|t,u|{
                for (j,(a,values)) in out.iter_mut().enumerate(){if t>=*a{values.push(u[p[j]]);}}
            });
        }
        out
    }).collect();
    Split{medium:m,sources:s.to_vec(),points:p.to_vec(),horizon:h,fields,solves}
}
fn key_ok(a:&Medium,b:&Medium,s:&[usize],p:&[usize],h:usize,e:&[Event])->Result<(),&'static str>{
    if !std::ptr::eq(a,b){return Err("medium identity changed (conservative invalidation)")}
    check(a,s,p,h,e)
}
impl Dense<'_>{
 fn read(&self,m:&Medium,e:&[Event])->Result<Vec<f64>,&'static str>{
    key_ok(m,self.medium,&self.sources,&self.points,self.horizon,e)?;
    let p=self.points.len();let h=self.horizon;let mut out=vec![0.;p*h];
    for ev in e{let i=self.sources.iter().position(|&x|x==ev.source).unwrap();
        for (&v,x) in self.fields[i][..(h-ev.delay)*p].iter().zip(&mut out[ev.delay*p..]){*x+=v*ev.gain;}
    }Ok(out)
 }
 fn bytes(&self)->usize{self.fields.iter().map(|f|f.capacity()*8).sum()}
}
impl Prefix<'_>{
 fn read(&self,m:&Medium,e:&[Event])->Result<Vec<f64>,&'static str>{
    key_ok(m,self.medium,&self.sources,&self.points,self.horizon,e)?;
    let p=self.points.len();let h=self.horizon;let mut out=vec![0.;p*h];
    for ev in e{let i=self.sources.iter().position(|&x|x==ev.source).unwrap();let (first,values)=&self.fields[i];
        let off=first+ev.delay;if off>=h{continue}
        for (&v,x) in values[..(h-off)*p].iter().zip(&mut out[off*p..]){*x+=v*ev.gain;}
    }Ok(out)
 }
 fn bytes(&self)->usize{self.fields.iter().map(|(a,f)|f.capacity()*8+std::mem::size_of_val(a)).sum()}
}
impl Split<'_>{
 fn read(&self,m:&Medium,e:&[Event])->Result<Vec<f64>,&'static str>{
    key_ok(m,self.medium,&self.sources,&self.points,self.horizon,e)?;
    let p=self.points.len();let h=self.horizon;
    // Probe-major accumulation makes per-probe suffixes contiguous.
    // Transposition is included, so every method returns identical time-major format.
    let mut work=vec![0.;p*h];
    for ev in e{let i=self.sources.iter().position(|&x|x==ev.source).unwrap();
        for (j,(a,f)) in self.fields[i].iter().enumerate(){
            let off=a+ev.delay;if off>=h{continue}
            for (&v,x) in f[..h-off].iter().zip(&mut work[j*h+off..(j+1)*h]){*x+=v*ev.gain;}
        }
    }
    let mut out=vec![0.;p*h];for j in 0..p{for t in 0..h{out[t*p+j]=work[j*h+t]}}Ok(out)
 }
 fn bytes(&self)->usize{self.fields.iter().flat_map(|p|p.iter()).map(|(a,f)|f.capacity()*8+std::mem::size_of_val(a)).sum()}
}
fn events(s:&[usize],h:usize)->Vec<Event>{
    s.iter().enumerate().flat_map(|(i,&source)|(0..21).filter_map(move|j|{
        let delay=(8+i*7)%100+j;if delay>=h{return None}
        let z=(j as f64-10.)/3.5;Some(Event{source,delay,gain:(1.-z*z)*(-0.5*z*z).exp()/(1+i)as f64})
    })).collect()
}
fn err(a:&[f64],b:&[f64])->f64{assert_eq!(a.len(),b.len());a.iter().zip(b).map(|(&a,&b)|{assert!(a.is_finite()&&b.is_finite());(a-b).abs()}).fold(0.,f64::max)}
fn med(mut v:Vec<f64>)->f64{v.sort_by(f64::total_cmp);v[v.len()/2]}
fn us(t:Instant)->f64{t.elapsed().as_secs_f64()*1e6}
fn bench(label:&str,m:&Medium,s:&[usize],p:&[usize],h:usize,out:&mut impl Write){
    let ev=events(s,h);let mut dt=Vec::new();let mut dr=Vec::new();let mut dp=Vec::new();let mut pr=Vec::new();let mut pp=Vec::new();let mut sp=Vec::new();let mut sr=Vec::new();let mut max:f64=0.;let(mut db,mut pb,mut sb,mut pn,mut sn)=(0,0,0,0,0);
    for rep in 0..5{
        let baseline;let d;let a;let b;
        // Rotate construction order; measured methods all include allocations.
        if rep%2==0{
            let start=Instant::now();baseline=black_box(dense_field(m,&ev,p,h));dt.push(us(start));
            let start=Instant::now();d=black_box(pre_dense(m,s,p,h));dp.push(us(start));
            let start=Instant::now();a=black_box(pre_prefix(m,s,p,h));pp.push(us(start));
            let start=Instant::now();b=black_box(pre_split(m,s,p,h));sp.push(us(start));
        }else{
            let start=Instant::now();b=black_box(pre_split(m,s,p,h));sp.push(us(start));
            let start=Instant::now();a=black_box(pre_prefix(m,s,p,h));pp.push(us(start));
            let start=Instant::now();d=black_box(pre_dense(m,s,p,h));dp.push(us(start));
            let start=Instant::now();baseline=black_box(dense_field(m,&ev,p,h));dt.push(us(start));
        }
        let start=Instant::now();let v=black_box(d.read(m,&ev).unwrap());dr.push(us(start));
        let start=Instant::now();let w=black_box(a.read(m,&ev).unwrap());pr.push(us(start));
        let start=Instant::now();let z=black_box(b.read(m,&ev).unwrap());sr.push(us(start));
        // Every omitted coefficient tested exactly, including the unreachable case.
        for i in 0..s.len(){for j in 0..p.len(){let start=b.fields[i][j].0;
            for t in 0..start{assert_eq!(d.fields[i][t*p.len()+j],0.0);}
            for t in start..h{assert_eq!(d.fields[i][t*p.len()+j],b.fields[i][j].1[t-start]);}
        }}
        max=max.max(err(&baseline,&v)).max(err(&baseline,&w)).max(err(&baseline,&z));assert!(max<1e-9);
        // Bit-identical to dense cached convolution: same event accumulation order.
        assert_eq!(v,w);assert_eq!(v,z);
        db=d.bytes();pb=a.bytes();sb=b.bytes();pn=a.solves;sn=b.solves;
    }
    let row=format!("{label}\t{}\t{}\t{}\t{}\t{}\t{db}\t{pb}\t{sb}\t{}\t{pn}\t{sn}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.3e}",m.slit,m.beta,s.len(),p.len(),h,s.len(),med(dt),med(dp),med(dr),med(pp),med(pr),med(sp),med(sr),max);
    writeln!(out,"{row}").unwrap();println!("{row}");
}
fn main(){
    let mut out=BufWriter::new(File::create("results/benchmark.tsv").unwrap());
    writeln!(out,"case\tslit\tbeta\tsources\tpoints\thorizon\tdense_payload_B\tprefix_payload_meta_B\tsplit_payload_meta_B\tdense_solves\tprefix_solves\tsplit_solves\tdirect_us\tdense_pre_us\tdense_read_us\tprefix_pre_us\tprefix_read_us\tsplit_pre_us\tsplit_read_us\tmax_abs_error").unwrap();
    let far:Vec<_>=[52,60,68,76].into_iter().flat_map(|x|[18,26,34,40,46,54].into_iter().map(move|y|idx(x,y))).collect();
    let mut mixed=far.clone();mixed.extend([idx(18,40),idx(15,35),idx(28,40),idx(35,45)]);
    let mut s=vec![idx(14,40),idx(17,30),idx(14,50),idx(22,45)];
    for y in (12..69).step_by(7){for x in [8,12,16,20,24,28]{let q=idx(x,y);if !s.contains(&q){s.push(q);}}}
    let narrow=Medium::new(5,0.);let disp=Medium::new(5,BETA);let closed=Medium::new(0,0.);
    let mut mask=narrow.open.clone();
    for x in 46..50{for y in 10..33{mask[idx(x,y)]=false}}
    for y in 0..61{mask[idx(50,y)]=false}
    for y in 53..71{mask[idx(25,y)]=false}
    let asymmetric=Medium::from_open(mask,5,0.);
    bench("narrow_1src",&narrow,&s[..1],&far,T,&mut out);
    bench("narrow_32src",&narrow,&s[..32],&far,T,&mut out);
    bench("mixed_32src",&narrow,&s[..32],&mixed,T,&mut out);
    bench("dispersive_32src",&disp,&s[..32],&far,T,&mut out);
    bench("short_horizon",&narrow,&s[..32],&far,60,&mut out);
    bench("closed_wall",&closed,&s[..32],&far,T,&mut out);
    bench("asymmetric_obstacles",&asymmetric,&s[..32],&far,T,&mut out);
    let c=pre_prefix(&narrow,&s[..1],&far,T);assert!(c.read(&closed,&events(&s[..1],T)).is_err());
    assert!(c.read(&narrow,&[Event{source:s[1],delay:0,gain:1.}]).is_err());
    let mut cert=BufWriter::new(File::create("results/support-certificate.tsv").unwrap());
    writeln!(cert,"N {} {} {}",W,H,s[0]).unwrap();
    let ds=distances(&asymmetric,s[0]);
    for i in 0..N{
      let d=if ds[i]==usize::MAX{-1}else{ds[i] as i64};
      let [a,b,c,dn]=asymmetric.neighbors[i];
      writeln!(cert,"C {} {} {} {} {} {} {}",i,u8::from(asymmetric.open[i]),d,a,b,c,dn).unwrap();
    }
    println!("PASS stale medium and source rejected, all omitted kernel coefficients exactly zero");
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn asymmetric_mask(){let m=Medium::new(5,0.);let mut mask=m.open.clone();for y in 15..30{mask[idx(48,y)]=false};let m=Medium::from_open(mask,5,0.);let s=[idx(14,40)];let p=[s[0],idx(63,22)];let d=pre_dense(&m,&s,&p,T);let a=pre_prefix(&m,&s,&p,T);let b=pre_split(&m,&s,&p,T);assert_eq!(b.fields[0][0].0,0);let ev=events(&s,T);assert_eq!(d.read(&m,&ev),a.read(&m,&ev));assert_eq!(d.read(&m,&ev),b.read(&m,&ev));}
 #[test]fn bound_beta(){let m=Medium::new(5,0.);let b=Medium::new(5,BETA);let d=distances(&m,idx(14,40));assert_eq!(onset(d[idx(15,40)],&m,T),1);assert_eq!(onset(d[idx(16,40)],&b,T),1);}
 #[test]fn closed(){let m=Medium::new(0,0.);let p=[idx(62,40)];let s=[idx(14,40)];let c=pre_prefix(&m,&s,&p,T);assert_eq!(c.solves,0);assert_eq!(c.fields[0].0,T);assert_eq!(c.read(&m,&events(&s,T)).unwrap(),vec![0.;T]);}
 #[test]fn equal_and_causal(){for m in [Medium::new(5,0.),Medium::new(5,BETA)]{
  let p=[idx(14,40),idx(24,40),idx(63,22),idx(65,62)];let s=[idx(14,40),idx(17,30)];let d=pre_dense(&m,&s,&p,T);let a=pre_prefix(&m,&s,&p,T);let b=pre_split(&m,&s,&p,T);
  let ev=events(&s,T);assert_eq!(d.read(&m,&ev),a.read(&m,&ev));assert_eq!(d.read(&m,&ev),b.read(&m,&ev));
  for i in 0..s.len(){for j in 0..p.len(){for t in 0..b.fields[i][j].0{assert_eq!(d.fields[i][t*p.len()+j],0.);}}}
 }}
 #[test]fn reject_mutant(){let m=Medium::new(5,0.);let changed=Medium::new(6,0.);let s=[idx(14,40)];let p=[idx(63,22)];let c=pre_split(&m,&s,&p,T);assert!(c.read(&changed,&events(&s,T)).is_err());assert!(c.read(&m,&[Event{source:s[0],delay:T,gain:1.}]).is_err());}
}
