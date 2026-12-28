use std::{fs::File,io::{BufWriter,Write},time::Instant,hint::black_box};
use wsg_core::Event;
use wsg_sparse_pair_selection::*;
const W:usize=48;const H:usize=24;
fn idx(x:usize,y:usize)->usize{y*W+x}
fn graph()->Graph{
    let mut e=vec![];
    for y in 0..H{for x in 0..W{
        if x+1<W&&(x!=23||(9..15).contains(&y)){e.push((idx(x,y),idx(x+1,y),0.12));}
        if y+1<H{e.push((idx(x,y),idx(x,y+1),0.12));}
    }}
    Graph::new(W*H,&e,0.025).unwrap()
}
fn points(n:usize,west:bool)->Vec<usize>{
    let mut a=vec![];for y in 8..16{for x in 0..6{
        a.push(idx(if west{17+x}else{24+x},y));
    }}a.truncate(n);a
}
fn star(s:&[usize],r:&[usize])->Vec<Pair>{
    let mut p:Vec<_>=r.iter().map(|&x|Pair{source:s[0],receiver:x}).collect();
    p.extend(s.iter().skip(1).map(|&x|Pair{source:x,receiver:r[0]}));p
}
fn all(s:&[usize],r:&[usize])->Vec<Pair>{s.iter().flat_map(|&a|r.iter().map(move|&b|Pair{source:a,receiver:b})).collect()}
fn matching(s:&[usize],r:&[usize])->Vec<Pair>{s.iter().zip(r).map(|(&a,&b)|Pair{source:a,receiver:b}).collect()}
fn err(a:&[f64],b:&[f64])->f64{assert_eq!(a.len(),b.len());a.iter().zip(b).map(|(&x,&y)|{assert!(x.is_finite()&&y.is_finite());(x-y).abs()}).fold(0.,f64::max)}
fn med(mut a:Vec<f64>)->f64{a.sort_by(f64::total_cmp);a[a.len()/2]}
fn us(t:Instant)->f64{t.elapsed().as_secs_f64()*1e6}
fn reference(g:&Graph,p:&[Pair],h:usize,e:&[Event])->Vec<f64>{
    let mut sources=p.iter().map(|x|x.source).collect::<Vec<_>>();sources.sort_unstable();sources.dedup();
    let mut out=vec![0.;p.len()*h];
    for s in sources{
        let target=p.iter().enumerate().filter(|(_,p)|p.source==s).map(|(i,p)|(i,p.receiver)).collect::<Vec<_>>();
        let receiver=target.iter().map(|x|x.1).collect::<Vec<_>>();
        let e=e.iter().filter(|x|x.source==s).copied().collect::<Vec<_>>();
        let a=g.model().direct(&[s],&receiver,h,&e).unwrap();
        for (j,&(i,_)) in target.iter().enumerate(){for t in 0..h{out[t*p.len()+i]=a[t*receiver.len()+j];}}
    }out
}
fn measure(g:&Graph,p:&[Pair],h:usize,label:&str,w:&mut impl Write){
    let mut s=p.iter().map(|x|x.source).collect::<Vec<_>>();s.sort_unstable();s.dedup();
    let e=s.iter().enumerate().flat_map(|(i,&x)|[Event{source:x,delay:(i*3)%h,gain:0.5},Event{source:x,delay:(i*7+3)%h,gain:-0.13}]).collect::<Vec<_>>();
    let ref_out=reference(g,p,h,&e);
    let mut prep=[vec![],vec![]];let mut query=[vec![],vec![]];let mut capacities=[0;2];let mut stats=[None,None];let mut max:f64=0.;
    for rep in 0..5{
        for k in 0..2{
            let v=(rep+k)%2;let policy=if v==0{Policy::Conventional}else{Policy::Auto};
            let t=Instant::now();let b=Bank::prepare(g,p,h,policy,64*1024*1024).unwrap();prep[v].push(us(t));
            stats[v]=Some(b.stats().clone());capacities[v]=b.stats().retained_capacity_bytes;
            let t=Instant::now();let out=black_box(b.query(g,&e).unwrap());query[v].push(us(t));
            let d=err(&out,&ref_out);assert!(d<1e-9);max=max.max(d);
            // All physical requested unit responses compared, independently of
            // the event superposition. Once per mode, outside timings.
            if rep==0{
                for (i,a) in p.iter().enumerate(){
                    let z=g.model().direct(&[a.source],&[a.receiver],h,&[Event{source:a.source,delay:0,gain:1.}]).unwrap();
                    for t in 0..h{let d=(z[t]-b.unit_value(i,t).unwrap()).abs();assert!(d<1e-9);max=max.max(d);}
                }
            }
        }
    }
    let a=stats[0].as_ref().unwrap();let b=stats[1].as_ref().unwrap();
    for (i,t) in [a,b].into_iter().enumerate(){
        writeln!(w,"{label}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.3}\t{:.3}\t{:.12e}",
         h,p.len(),t.active_pairs,t.active_sources,t.active_receivers,t.min_role_count,t.method,t.endpoint_optimal,t.anchors.len(),t.matching.len(),t.solves,t.response_rows,t.logical_bytes,capacities[i],t.omitted_requested_samples,med(prep[i].clone()),med(query[i].clone()),max).unwrap();
    }
    println!("{label}: conventional {} solves -> Auto {} solves, max error {max:e}",a.solves,b.solves);
}
fn main(){
    let mut w=BufWriter::new(File::create("results/pairs.tsv").unwrap());
    writeln!(w,"case\thorizon\trequested_pairs\tactive_pairs\tactive_sources\tactive_receivers\tmin_role_count\tmethod\texact_endpoint_optimal\tcover_vertices\tmatching_size\tsolves\tresponse_rows\tlogical_B\tretained_B\tomitted_requested_samples\tprepare_us\tquery_us\tmax_abs_error").unwrap();
    let g=graph();let s=points(16,true);let r=points(16,false);
    measure(&g,&star(&s,&r),160,"sparse_double_star_16x16",&mut w);
    measure(&g,&all(&s,&r),160,"full_product_16x16",&mut w);
    measure(&g,&matching(&s,&r),160,"sparse_matching_16x16",&mut w);
    let s=points(24,true);let r=points(12,false);
    measure(&g,&star(&s,&r),160,"sparse_double_star_24x12",&mut w);
    let mut p=star(&s,&r);
    let a=s[0];let b=s[1];let c=s[2];
    p.extend([Pair{source:a,receiver:b},Pair{source:b,receiver:c},Pair{source:c,receiver:a},Pair{source:c,receiver:c}]);
    measure(&g,&p,160,"overlap_triangle_fallback",&mut w);
}
