use std::{fs::File,io::{BufWriter,Write},hint::black_box,time::Instant};
use wsg_core::{Model,Strategy};
use wsg_temporal_factor::*;
const W:usize=48;const H:usize=24;
fn idx(x:usize,y:usize)->usize{y*W+x}
fn make()->Model{
    let mut e=vec![];
    for y in 0..H{for x in 0..W{
        let i=idx(x,y);
        if x+1<W && (x!=23||(9..15).contains(&y)){e.push((i,idx(x+1,y),0.12));}
        if y+1<H{e.push((i,idx(x,y+1),0.12));}
    }}
    Model::new(W*H,&e,0.03).unwrap()
}
fn med(mut a:Vec<f64>)->f64{a.sort_by(f64::total_cmp);a[a.len()/2]}
fn us(t:Instant)->f64{t.elapsed().as_secs_f64()*1e6}
fn err(a:&[f64],b:&[f64])->f64{assert_eq!(a.len(),b.len());a.iter().zip(b).map(|(&x,&y)|{assert!(x.is_finite()&&y.is_finite());(x-y).abs()}).fold(0.,f64::max)}
fn key(id:usize)->Key{Key{id:id as u32,version:1}}
fn pulse(length:usize,prefix:usize,id:usize)->Vec<f64>{
    (0..length).map(|i|if i<prefix || i+1==length {0.}else{
        let t=(i-prefix)as f64;let z=(t-(length-prefix)as f64*0.45)/((length-prefix)as f64*0.2);
        (1.-z*z)*(-0.5*z*z).exp()/(1.+id as f64*0.09)
    }).collect()
}
struct Case{label:&'static str,len:usize,prefix:usize,templates:usize,used_sources:usize,n_uses:usize,queries:usize,with_late:bool}
fn measure(c:&Case,m:&Model,w:&mut impl Write){
    let horizon=160;
    let s=[idx(17,8),idx(17,H-9),idx(19,11),idx(19,H-12),idx(22,7),idx(22,H-8)];
    let r=[idx(26,9),idx(26,H-10),idx(31,11),idx(31,H-12),idx(35,8),idx(35,H-9)];
    let s=&s[..c.used_sources];
    // In this fixture all sources and probes are reflection-closed when source count is even.
    let mirror:Vec<_>=(0..W*H).map(|p|idx(p%W,H-1-p/W)).collect();
    let t=Instant::now();let core=m.prepare(s,&r,horizon,&[mirror],Strategy::Composed,8*1024*1024,20).unwrap();let core_us=us(t);
    let cat=Catalog::new((0..c.templates).map(|id|Template::new(key(id),&pulse(c.len,c.prefix,id)).unwrap()).collect()).unwrap();
    let make_uses=|q:usize|->Vec<Use>{
        (0..c.n_uses).map(|i|{
            // Use all template IDs; choose source by quotient to avoid
            // accidental correlation when template count equals source count.
            let source=s[(i/c.templates)%s.len()];let id=i%c.templates;
            let onset=if c.with_late&&i%5==0{horizon-1}else{(i*7+q*3)%45};
            let gain=(if (i+q)%3==0{-1.}else{1.})*(0.15+(i%11)as f64*0.1)/(1.+q as f64*0.01);
            Use{source,key:key(id),onset,gain}
        }).collect()
    };
    let u0=make_uses(0);
    let mut pairs:Vec<_>=u0.iter().map(|u|Pair{source:u.source,key:u.key}).collect();pairs.sort();pairs.dedup();
    let mut build=vec![];let mut baseline=vec![];let mut core_only=vec![];let mut factor=vec![];let mut totalbase=vec![];let mut totalfactor=vec![];
    let mut max:f64=0.;let mut stats=None;let mut num_events=0;
    for rep in 0..5{
        let uses:Vec<_>=(0..c.queries).map(make_uses).collect();
        let expanded:Vec<_>=uses.iter().map(|u|expand(&core,&cat,u).unwrap()).collect();
        num_events=expanded[0].len();
        let expected:Vec<_>=expanded.iter().map(|e|core.query(m,e).unwrap()).collect();
        // Alternate timing order by repetition. Each baseline query includes
        // event expansion; each factor query includes validation and allocation.
        let mut bu=0.;let mut qu=0.;let mut pu=0.;
        for mode in [rep%2,1-rep%2]{
            if mode==0{
                let t=Instant::now();let mut got=vec![];
                for u in &uses{let es=expand(&core,&cat,u).unwrap();got.push(black_box(core.query(m,&es).unwrap()));}
                bu=us(t);
                for (a,b) in got.iter().zip(&expected){let e=err(a,b);max=max.max(e);assert!(e<1e-12);}
            }else{
                let t=Instant::now();let p=Temporal::new(m,&core,&cat,&pairs,32*1024*1024).unwrap();pu=us(t);
                stats=Some(p.stats().clone());
                let t=Instant::now();let mut got=vec![];
                for u in &uses{got.push(black_box(p.query(u).unwrap()));}
                qu=us(t);
                for (a,b) in got.iter().zip(&expected){let e=err(a,b);max=max.max(e);assert!(e<1e-9,"{e}");}
            }
        }
        let t=Instant::now();
        for e in &expanded{black_box(core.query(m,e).unwrap());}
        core_only.push(us(t)/c.queries as f64);
        baseline.push(bu/c.queries as f64);factor.push(qu/c.queries as f64);build.push(pu);totalbase.push(bu);totalfactor.push(pu+qu);
    }
    let st=stats.unwrap();
    let b=med(baseline);let c0=med(core_only);let f=med(factor);let p=med(build);
    let be=if b>f{((p/(b-f)).ceil() as u64).to_string()}else{"never".into()};
    let be0=if c0>f{((p/(c0-f)).ceil() as u64).to_string()}else{"never".into()};
    writeln!(w,"{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{}\t{}\t{:.14e}",
      c.label,c.len,c.prefix,c.templates,c.used_sources,c.n_uses,c.queries,num_events,st.bundles,core.stats().logical_bytes,st.logical_bytes,st.retained_capacity_bytes,st.omitted_prefix_samples,core_us,p,b,c0,f,med(totalbase),med(totalfactor),be,be0,max).unwrap();
    println!("{} pass, max error {:.3e}",c.label,max);
}
fn main(){
    let m=make();let mut w=BufWriter::new(File::create("results/temporal.tsv").unwrap());
    writeln!(w,"case\tlength\tprefix\ttemplates\tsources\tuses\tqueries\texpanded_events_first\tbundles\tcommon_core_logical_B\ttemporal_logical_B\ttemporal_retained_B\tomitted_prefix_samples\tcommon_core_prep_us\ttemporal_extra_prep_us\tbaseline_expand_and_query_us\tbaseline_preexpanded_query_us\tnew_query_us\tbaseline_total_us\ttemporal_total_us\tbreak_even_with_expand_queries\tbreak_even_preexpanded_queries\tmax_abs_error").unwrap();
    for c in [
      Case{label:"short_once",len:4,prefix:0,templates:1,used_sources:2,n_uses:2,queries:1,with_late:false},
      Case{label:"short_repeat",len:4,prefix:0,templates:1,used_sources:2,n_uses:24,queries:30,with_late:false},
      Case{label:"long_once",len:64,prefix:8,templates:1,used_sources:2,n_uses:2,queries:1,with_late:false},
      Case{label:"long_many_uses_once",len:64,prefix:8,templates:1,used_sources:2,n_uses:24,queries:1,with_late:false},
      Case{label:"long_repeat",len:64,prefix:8,templates:1,used_sources:2,n_uses:24,queries:30,with_late:false},
      Case{label:"mixed_once",len:48,prefix:3,templates:6,used_sources:2,n_uses:12,queries:1,with_late:false},
      Case{label:"mixed_repeat",len:48,prefix:3,templates:6,used_sources:2,n_uses:36,queries:30,with_late:false},
      Case{label:"late_negative_repeat",len:64,prefix:12,templates:2,used_sources:4,n_uses:32,queries:30,with_late:true},
      Case{label:"long_low_reuse",len:64,prefix:3,templates:8,used_sources:2,n_uses:16,queries:2,with_late:false},
    ]{measure(&c,&m,&mut w);}
}
