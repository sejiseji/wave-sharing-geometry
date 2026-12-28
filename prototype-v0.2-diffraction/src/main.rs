use std::{time::Instant,fs::File,io::{BufWriter,Write},hint::black_box};
const W:usize=104;
const H:usize=80;
const N:usize=W*H;
const T:usize=180;
const C2:f64=0.16; // c² dt²/h²
const BETA:f64=0.025; // beta dt²/h⁴, arbitrary linear regularizing dispersion
const P:usize=24;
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
#[derive(Clone)]
struct Cache {slit:usize,beta:f64,sources:Vec<usize>,probes:Vec<usize>,fields:Vec<Vec<f64>>}
impl Cache{
    fn check(&self,m:&Medium,sources:&[usize],probes:&[usize])->bool{
        self.slit==m.slit && self.beta==m.beta && self.sources==sources && self.probes==probes
    }
}
fn run(m:&Medium,events:&[Event],record:&[usize])->Vec<f64>{
    let mut old=vec![0.0;N];
    let mut u=vec![0.0;N];
    let mut next=vec![0.0;N];
    let mut lap=vec![0.0;N];
    let mut lap2=vec![0.0;N];
    let mut bytime=vec![Vec::<(usize,f64)>::new();T];
    for e in events{assert!(m.open[e.source] && e.delay<T);bytime[e.delay].push((e.source,e.gain));}
    let mut out=Vec::with_capacity(T*record.len());
    for t in 0..T{
        m.lap(&u,&mut lap);
        if m.beta!=0.0{m.lap(&lap,&mut lap2);}
        for p in 0..N {next[p]=2.0*u[p]-old[p]+C2*lap[p]-m.beta*lap2[p];}
        for &(p,g) in &bytime[t]{next[p]+=g;}
        for &p in record{out.push(next[p]);}
        std::mem::swap(&mut old,&mut u);std::mem::swap(&mut u,&mut next);
    }
    out
}
fn precompute(m:&Medium,sources:&[usize],record:&[usize])->Cache{
    Cache{slit:m.slit,beta:m.beta,sources:sources.to_vec(),probes:record.to_vec(),fields:sources.iter().map(|&source|run(m,&[Event{source,delay:0,gain:1.0}],record)).collect()}
}
fn reconstruct_unchecked(c:&Cache,events:&[Event])->Vec<f64>{
    let p=c.probes.len();let mut out=vec![0.0;T*p];
    for e in events{
        let i=c.sources.iter().position(|&x|x==e.source).expect("new source invalidates/extends cache");
        let n=(T-e.delay)*p;let off=e.delay*p;
        for (&v,x) in c.fields[i][..n].iter().zip(&mut out[off..]){*x+=v*e.gain;}
    }
    out
}
fn reconstruct_checked(c:&Cache,m:&Medium,sources:&[usize],record:&[usize],events:&[Event])->Result<Vec<f64>, &'static str>{
    if !c.check(m,sources,record){return Err("cache key mismatch");}
    if events.iter().any(|e| e.delay>=T || !sources.contains(&e.source) || !e.gain.is_finite()){
        return Err("event outside cache contract");
    }
    Ok(reconstruct_unchecked(c,events))
}
fn pulse(s:usize,offset:usize,scale:f64)->Vec<Event>{
    // Discrete Ricker-like excitation, compactly cut to 21 nonzero taps.
    (0..21).map(|i|{
        let z=(i as f64-10.0)/3.5;
        Event{source:s,delay:offset+i,gain:scale*(1.0-z*z)*(-0.5*z*z).exp()}
    }).collect()
}
fn events(sources:&[usize])->Vec<Event>{
    sources.iter().enumerate().flat_map(|(i,&s)|pulse(s,(8+i*7)%100,1.0/(1+i) as f64)).collect()
}
fn error(a:&[f64],b:&[f64])->(f64,f64,f64){
    assert_eq!(a.len(),b.len());let mut max:f64=0.0;let mut ss=0.0;let mut amp:f64=0.0;
    for (&a,&b) in a.iter().zip(b){assert!(a.is_finite()&&b.is_finite());max=max.max((a-b).abs());ss+=(a-b).powi(2);amp=amp.max(a.abs());}
    (max,(ss/a.len()as f64).sqrt(),amp)
}
fn probes()->Vec<usize>{
    [52,60,68,76].into_iter().flat_map(|x|[18,26,34,40,46,54].into_iter().map(move|y|idx(x,y))).collect()
}
fn med(mut v:Vec<f64>)->f64{v.sort_by(f64::total_cmp);v[v.len()/2]}
fn us(t:Instant)->f64 {t.elapsed().as_secs_f64()*1e6}
fn bench(m:&Medium,k:usize,record:&[usize],kind:&str,out:&mut impl Write){
    let mut source_pool=vec![idx(14,40),idx(17,30),idx(14,50),idx(22,45)];
    for y in (12..69).step_by(7){for x in [8,12,16,20,24,28]{let q=idx(x,y);if !source_pool.contains(&q){source_pool.push(q);}}}
    let sources=source_pool[..k].to_vec();
    let ev=if kind=="full-impulse"{vec![Event{source:sources[0],delay:8,gain:1.0}]}else{events(&sources)};
    let mut direct_v=Vec::new();let mut pre_v=Vec::new();let mut read_v=Vec::new();
    let mut mx:f64=0.0;let mut rms:f64=0.0;let mut peak:f64=0.0;
    for rep in 0..3{
        // Alternate order to limit warm/cold bias; elapsed excludes
        // numerical comparison, includes allocations + output.
        let (c,baseline,shared,dt,pt,rt);
        if rep%2==0 {
            let z=Instant::now();baseline=black_box(run(m,&ev,record));dt=us(z);
            let z=Instant::now();c=black_box(precompute(m,&sources,record));pt=us(z);
            let z=Instant::now();shared=black_box(reconstruct_checked(&c,m,&sources,record,&ev).unwrap());rt=us(z);
        }else{
            let z=Instant::now();c=black_box(precompute(m,&sources,record));pt=us(z);
            let z=Instant::now();shared=black_box(reconstruct_checked(&c,m,&sources,record,&ev).unwrap());rt=us(z);
            let z=Instant::now();baseline=black_box(run(m,&ev,record));dt=us(z);
        }
        assert!(c.check(m,&sources,record));let (a,b,c)=error(&baseline,&shared);
        assert!(a<1e-9, "comparison failed {a}");
        mx=mx.max(a);rms=rms.max(b);peak=peak.max(c);
        direct_v.push(dt);pre_v.push(pt);read_v.push(rt);
        writeln!(out,"raw\t{}\t{:.3}\t{}\t{}\t{}\t{}\t{:.3}\t{:.3}\t{:.3}\t{:.12e}\t{:.12e}\t{:.12e}",m.slit,m.beta,k,kind,record.len(),rep,dt,pt,rt,a,b,c).unwrap();
    }
    let dt=med(direct_v);let pt=med(pre_v);let rt=med(read_v);
    // Numeric f64 payload only; solver needs 5 arrays and output
    // (medium, input events, Vec metadata excluded consistently).
    let cache_bytes=k*T*record.len()*8;
    let solver_bytes=5*N*8+T*record.len()*8;
    let pre_peak_bytes=cache_bytes+5*N*8;
    let shared_peak_bytes=cache_bytes+T*record.len()*8;
    let break_even=if dt>rt{format!("{}", (pt/(dt-rt)).floor()as usize+1)}else{"never".into()};
    writeln!(out,"summary\t{}\t{:.3}\t{}\t{}\t{}\t{}\t{:.3}\t{:.3}\t{:.3}\t{:.12e}\t{:.12e}\t{:.12e}\t{}\t{}\t{}\t{}\t{}",m.slit,m.beta,k,kind,record.len(),T*record.len(),dt,pt,rt,mx,rms,peak,cache_bytes,solver_bytes,pre_peak_bytes,shared_peak_bytes,break_even).unwrap();
    println!("slit={} beta={} sources={} {} direct {:.1}us pre {:.1}us shared {:.1}us max {:.2e} cache {} B break_even {}",m.slit,m.beta,k,kind,dt,pt,rt,mx,cache_bytes,break_even);
}
fn amp(s:&[f64],x:usize,y:usize,t0:usize,t1:usize)->f64{
    (t0..=t1).map(|t|s[t*N+idx(x,y)].abs()).fold(0.0,f64::max)
}
fn rms(s:&[f64],x:usize,y:usize,t0:usize,t1:usize)->f64 {
    ((t0..=t1).map(|t|s[t*N+idx(x,y)].powi(2)).sum::<f64>()/((t1-t0+1) as f64)).sqrt()
}
fn visualization(filename:&str,rows:&[(Medium,Vec<f64>)],frames:&[usize],scale:f64){
    let mag=3;let gap=4;let ww=(W*mag+gap)*frames.len()-gap;let hh=(H*mag+gap)*rows.len()-gap;
    let mut px=vec![240u8;ww*hh*3];
    for (j,(m,all)) in rows.iter().enumerate(){
        for (i,&t)in frames.iter().enumerate(){
            for y in 0..H {for x in 0..W {
                let p=idx(x,y);let v=(all[t*N+p]/scale).clamp(-1.0,1.0);
                let c=if !m.open[p]{[30,35,43]}else if v>=0.0{[(248.0-50.0*v)as u8,(248.0-210.0*v)as u8,(248.0-220.0*v)as u8]}else{let a=-v;[(248.0-220.0*a)as u8,(248.0-150.0*a)as u8,(248.0-20.0*a)as u8]};
                for dy in 0..mag{ for dx in 0..mag{
                    let xx=i*(W*mag+gap)+x*mag+dx;let yy=j*(H*mag+gap)+y*mag+dy;
                    px[3*(yy*ww+xx)..3*(yy*ww+xx)+3].copy_from_slice(&c);
                }}
            }}
        }
    }
    let mut f=BufWriter::new(File::create(filename).unwrap());write!(f,"P6\n{} {}\n255\n",ww,hh).unwrap();f.write_all(&px).unwrap();
}
fn main(){
    let p=probes();assert_eq!(p.len(),P);
    let all:Vec<_>=(0..N).collect();
    let mut out=BufWriter::new(File::create("results/bench.tsv").unwrap());
    writeln!(out,"kind\tslit\tbeta\tsources\toutput\tpoints\trep_or_count\tdirect_us\tprecompute_us\treconstruct_us\tmax_abs_error\trmse\tpeak_abs\tcache_numeric_B\tdirect_numeric_B\tprecompute_peak_numeric_B\treconstruct_peak_numeric_B\tbreak_even_runs").unwrap();
    let narrow=Medium::new(5,0.0);let wide=Medium::new(21,0.0);let disp=Medium::new(5,BETA);
    for m in [&narrow,&wide,&disp]{bench(m,1,&all,"full",&mut out);bench(m,1,&p,"probe",&mut out);}
    for k in [2,4,8,16,32]{bench(&narrow,k,&p,"probe",&mut out);}
    bench(&narrow,1,&all,"full-impulse",&mut out);
    // A separate physical-observation experiment: no arbitrary normalization
    // between geometries; fixed source / fixed readouts / same time window.
    let e=events(&[idx(14,40)]);
    let n=run(&narrow,&e,&all);let w=run(&wide,&e,&all);let d=run(&disp,&e,&all);
    let blocked=Medium::new(0,0.0);let b=run(&blocked,&e,&all);
    let open=Medium::new(H,0.0);let no_wall=run(&open,&e,&all);
    let right_peak=(0..T).flat_map(|t|(41..W).flat_map(move |x|(0..H).map(move |y|t*N+idx(x,y)))).map(|i|b[i].abs()).fold(0.0,f64::max);
    assert_eq!(right_peak,0.0);
    let reflected_delta=(100..T).map(|t|(b[t*N+idx(30,40)]-no_wall[t*N+idx(30,40)]).abs()).fold(0.0,f64::max);
    assert!(reflected_delta>0.01);
    let mut phys=File::create("results/physical-diagnostics.tsv").unwrap();
    writeln!(phys,"metric\tvalue\nclosed_wall_all_right_max\t{right_peak:.12e}\nreflection_closed_minus_open_x30_y40_t100_179_max\t{reflected_delta:.12e}").unwrap();
    // Lattice modal dispersion for plane waves on an unbounded homogeneous
    // region: lambda=4 sin²(kx/2)+4 sin²(ky/2), cos(omega_dt)=1-(a*lambda+b*lambda²)/2.
    for kx in [0.2f64,0.7,1.2,2.1]{
        let l=4.0*(0.5*kx).sin().powi(2);
        let om=|beta:f64|(1.0-0.5*(C2*l+beta*l*l)).acos();
        writeln!(phys,"omega_dt_kx_{kx}_beta0\t{:.12e}\nomega_dt_kx_{kx}_beta025\t{:.12e}",om(0.0),om(BETA)).unwrap();
    }
    let mut df=BufWriter::new(File::create("results/diffraction.tsv").unwrap());
    writeln!(df,"slit\tbeta\tx\ty\twindow_start\twindow_end\tmax_abs\trms\taxis_ratio_max").unwrap();
    for (m,s) in [(&blocked,&b),(&narrow,&n),(&wide,&w),(&disp,&d)]{
        let ax=amp(s,65,40,120,179);
        for (x,y) in [(65,40),(65,28),(65,20),(65,60),(65,52),(65,12),(65,68)]{let a=amp(s,x,y,120,179);
            writeln!(df,"{}\t{}\t{}\t{}\t120\t179\t{:.12e}\t{:.12e}\t{:.12e}",m.slit,m.beta,x,y,a,rms(s,x,y,120,179),if ax>0.0{a/ax}else{0.0}).unwrap();}
    }
    // Stale cache checks: changed slit or beta or source/probe set rejected.
    let src=[idx(14,40)];let old=precompute(&narrow,&src,&p);
    assert!(old.check(&narrow,&src,&p));
    assert!(!old.check(&wide,&src,&p));
    assert!(!old.check(&disp,&src,&p));
    assert!(!old.check(&narrow,&[idx(17,30)],&p));
    assert!(!old.check(&narrow,&src,&p[..12]));
    assert!(reconstruct_checked(&old,&wide,&src,&p,&e).is_err());
    assert!(reconstruct_checked(&old,&disp,&src,&p,&e).is_err());
    assert!(reconstruct_checked(&old,&narrow,&[idx(17,30)],&p,&e).is_err());
    assert!(reconstruct_checked(&old,&narrow,&src,&p[..12],&e).is_err());
    assert!(reconstruct_checked(&old,&narrow,&src,&p,&[Event{source:idx(17,30),delay:0,gain:1.0}]).is_err());
    let stale=reconstruct_unchecked(&old,&e);let correct=run(&wide,&e,&p);
    let (stale_err,stale_rms,_)=error(&correct,&stale);
    assert!(stale_err>1e-4);
    println!("REJECT cache key changed (slit/beta/source/probe); ignoring changed wall gives max error {:.6e}, rms {:.6e}",stale_err,stale_rms);
    println!("closed wall right peak {:.3e}; narrow-shadow {:.3e}; wide-shadow {:.3e}",amp(&b,65,20,120,179),amp(&n,65,20,120,179),amp(&w,65,20,120,179));
    let mut check=File::create("results/stale.tsv").unwrap();writeln!(check,"case\tmax_abs_error\trmse\nchanged_slit_5_to_21\t{stale_err:.12e}\t{stale_rms:.12e}").unwrap();
    // Same amplitude colour scale, red positive and blue negative.
    visualization("results/diffraction.ppm",&[(narrow,n),(wide,w),(disp,d)],&[80,125,179],0.15);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn zero_and_causal() {
        let m=Medium::new(5,0.025);let p=probes();
        let z=run(&m,&[],&p);assert!(z.iter().all(|&x|x==0.0));
        let src=[idx(14,40)];let c=precompute(&m,&src,&p);
        let ev=[Event{source:src[0],delay:42,gain:2.0}];
        let q=reconstruct_checked(&c,&m,&src,&p,&ev).unwrap();
        assert!(q[..42*p.len()].iter().all(|&x|x==0.0));
        assert!(error(&q,&run(&m,&ev,&p)).0<1e-9);
    }
    #[test] fn closed_wall_no_flux() {
        let m=Medium::new(0,0.025);let ev=events(&[idx(14,40)]);
        let q=run(&m,&ev,&[idx(41,40),idx(60,10),idx(80,50)]);
        assert!(q.iter().all(|&x|x==0.0));
    }
    #[test] fn stale_rejected() {
        let src=[idx(14,40)];let p=probes();
        let a=Medium::new(5,0.0);let b=Medium::new(21,0.0);
        let c=precompute(&a,&src,&p);
        assert!(reconstruct_checked(&c,&b,&src,&p,&events(&src)).is_err());
        assert!(reconstruct_checked(&c,&a,&src,&p,&[Event{source:src[0],delay:T,gain:1.0}]).is_err());
    }
    #[test] fn symmetric_laplacian_constant() {
        let m=Medium::new(5,0.025);let mut lap=vec![0.0;N];
        m.lap(&vec![3.5;N],&mut lap);assert!(lap.iter().all(|&x|x==0.0));
    }
}
