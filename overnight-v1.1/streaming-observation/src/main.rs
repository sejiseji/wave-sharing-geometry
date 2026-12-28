use std::{time::Instant,hint::black_box,fs::File,io::{BufWriter,Write}};
use wsg_core::Event;
use wsg_streaming_observation::*;
const W:usize=48;const H:usize=24;
fn idx(x:usize,y:usize)->usize{y*W+x}
fn scenario()->Scenario{
    let mut e=Vec::new();
    for y in 0..H{for x in 0..W{
        if x+1<W&&(x!=23||(9..15).contains(&y)){e.push((idx(x,y),idx(x+1,y),0.12));}
        if y+1<H{e.push((idx(x,y),idx(x,y+1),0.12));}
    }}
    Scenario::new(W*H,&e,0.03).unwrap()
}
fn med(mut a:Vec<f64>)->f64{a.sort_by(f64::total_cmp);a[a.len()/2]}
fn us(t:Instant)->f64{t.elapsed().as_secs_f64()*1e6}
fn err(a:&[f64],b:&[f64])->f64{assert_eq!(a.len(),b.len());a.iter().zip(b).map(|(&x,&y)|{assert!(x.is_finite()&&y.is_finite());(x-y).abs()}).fold(0.,f64::max)}
fn receivers(n:usize)->Vec<usize>{
    let mut a=vec![idx(26,9),idx(26,H-10),idx(31,11),idx(31,H-12),idx(35,8),idx(35,H-9)];
    for y in 0..H/2{for x in 24..W{
        let p=idx(x,y);let q=idx(x,H-1-y);
        if !a.contains(&p)&&!a.contains(&q){a.push(p);a.push(q);}
    }}
    a.truncate(n);a
}
struct Case{label:&'static str,horizon:usize,probes:usize,events:usize,burst:bool}
fn measure(c:&Case,g:&Scenario,w:&mut impl Write){
    let s=[idx(17,8),idx(17,H-9),idx(19,11),idx(19,H-12)];
    let r=receivers(c.probes);let h=c.horizon;
    let mirror:Vec<_>=(0..W*H).map(|p|idx(p%W,H-1-p/W)).collect();
    let mut tick=vec![vec![];h];
    for i in 0..c.events{
        let t=if c.burst{1}else{(37*i+3)%h};let gain=(if i%3==0{-1.}else{1.})*(0.02+(i%11)as f64*0.01);
        tick[t].push(Event{source:s[(i+i/4)%s.len()],delay:t,gain});
    }
    let all:Vec<_>=tick.iter().flatten().copied().collect();
    let oracle=g.model().direct(&s,&r,h,&all).unwrap();
    let mut prep=vec![];let mut di=vec![];let mut si=vec![];let mut dt=vec![];let mut st=vec![];let mut dst=vec![];let mut sst=vec![];
    let mut max_d:f64=0.;let mut max_s:f64=0.;let mut max_ds:f64=0.;let mut stat=None;let mut dm=0;let mut sm=0;let mut terms=0;
    for rep in 0..5{
        let t=Instant::now();let bank=ResponseBank::prepare(g,&s,&r,h,&[mirror.clone()],64*1024*1024,64*1024*1024).unwrap();let pre=us(t);
        prep.push(pre);stat=Some(bank.stats().clone());
        let mut d_out=Vec::new();let mut s_out=Vec::new();
        // Both output histories are only benchmark capture, never returned by
        // the session. Reserve the same capture size outside the measured loops.
        d_out.reserve_exact(h*r.len());s_out.reserve_exact(h*r.len());
        for method in [rep%2,1-rep%2]{
            if method==0{
                let t=Instant::now();let mut d=Direct::new(g,&s,&r,h).unwrap();let init=us(t);
                let t=Instant::now();for (i,e) in tick.iter().enumerate(){d_out.extend(black_box(d.tick(g,i,e).unwrap()));}let elapsed=us(t);
                dm=d.retained_capacity_bytes().unwrap();assert_eq!(d.next_tick(),h);
                di.push(init);dt.push(elapsed);dst.push(init+elapsed);
            }else{
                let t=Instant::now();let mut q=bank.session().unwrap();let init=us(t);
                let t=Instant::now();for (i,e) in tick.iter().enumerate(){s_out.extend(black_box(q.tick(g,i,e).unwrap()));}let elapsed=us(t);
                sm=q.retained_capacity_bytes().unwrap();terms=q.accumulated_terms();assert_eq!(q.next_tick(),h);
                si.push(init);st.push(elapsed);sst.push(init+elapsed);
            }
        }
        max_d=max_d.max(err(&d_out,&oracle));max_s=max_s.max(err(&s_out,&oracle));max_ds=max_ds.max(err(&s_out,&d_out));
        assert!(max_d<1e-9&&max_s<1e-9&&max_ds<1e-9);
    }
    let p=med(prep);let di=med(di);let si=med(si);let dt=med(dt);let st=med(st);let dd=med(dst);let ss=med(sst);
    let b=stat.unwrap();let be=if dd>ss{(p/(dd-ss)).ceil().to_string()}else{"never".into()};
    let nz=oracle.iter().filter(|&&x|x!=0.).count();assert!(nz>0);
    // Independent instrumented pass: tick latency includes Instant overhead,
    // separated from the uninstrumented whole-session timing. This exposes
    // event bursts that a mean tick can conceal.
    let max_events_tick=tick.iter().map(Vec::len).max().unwrap();
    let bank=ResponseBank::prepare(g,&s,&r,h,&[mirror],64*1024*1024,64*1024*1024).unwrap();
    let mut direct=Direct::new(g,&s,&r,h).unwrap();let mut stream=bank.session().unwrap();
    let mut dd_ticks=vec![];let mut ss_ticks=vec![];
    for (i,e) in tick.iter().enumerate(){
        if i%2==0{
            let t=Instant::now();let a=black_box(direct.tick(g,i,e).unwrap());dd_ticks.push(us(t));
            let t=Instant::now();let b=black_box(stream.tick(g,i,e).unwrap());ss_ticks.push(us(t));
            assert!(err(&a,&b)<1e-9);
        }else{
            let t=Instant::now();let b=black_box(stream.tick(g,i,e).unwrap());ss_ticks.push(us(t));
            let t=Instant::now();let a=black_box(direct.tick(g,i,e).unwrap());dd_ticks.push(us(t));
            assert!(err(&a,&b)<1e-9);
        }
    }
    let pct=|mut v:Vec<f64>|{v.sort_by(f64::total_cmp);(v[(v.len()*95).div_ceil(100).saturating_sub(1)],v[v.len()-1])};
    let (dp,dmx)=pct(dd_ticks);let(sp,smx)=pct(ss_ticks);
    writeln!(w,"{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{}\t{:.12e}\t{:.12e}\t{:.12e}\t{}\t{:.3}\t{:.3}\t{:.3}\t{:.3}",
      c.label,h,s.len(),r.len(),c.events,nz,b.logical_bytes,b.retained_capacity_bytes,dm,sm,b.future_array_bytes,b.core_logical_bytes,b.core_solves,terms,p,di,si,dt,st,dd,ss,dt/h as f64,st/h as f64,be,max_d,max_s,max_ds,max_events_tick,dp,dmx,sp,smx).unwrap();
    println!("{} pass; direct tick {:.3}us, streaming tick {:.3}us",c.label,dt/h as f64,st/h as f64);
}
fn main(){
    let g=scenario();let mut w=BufWriter::new(File::create("results/stream.tsv").unwrap());
    writeln!(w,"case\thorizon\tsources\treceivers\tevents\tnonzero_reference\tbank_logical_B\tbank_retained_B\tdirect_session_retained_B\tstream_session_retained_B\tfuture_array_B\ttemporary_core_logical_B\tcore_solves\tstream_terms\tbank_prepare_us\tdirect_init_us\tstream_init_us\tdirect_ticks_us\tstream_ticks_us\tdirect_session_us\tstream_session_us\tdirect_mean_tick_us\tstream_mean_tick_us\tbreak_even_sessions\tmax_direct_vs_core\tmax_stream_vs_core\tmax_stream_vs_direct\tmax_events_in_tick\tinstrumented_direct_p95_tick_us\tinstrumented_direct_max_tick_us\tinstrumented_stream_p95_tick_us\tinstrumented_stream_max_tick_us").unwrap();
    for c in [
      Case{label:"short_sparse",horizon:60,probes:6,events:4,burst:false},
      Case{label:"long_sparse",horizon:320,probes:6,events:8,burst:false},
      Case{label:"long_mid",horizon:320,probes:6,events:64,burst:false},
      Case{label:"long_dense",horizon:320,probes:6,events:2048,burst:false},
      Case{label:"very_dense",horizon:160,probes:6,events:8192,burst:false},
      Case{label:"probes64_sparse",horizon:160,probes:64,events:16,burst:false},
      Case{label:"probes256_mid",horizon:160,probes:256,events:64,burst:false},
      Case{label:"probes512_dense",horizon:160,probes:512,events:256,burst:false},
      Case{label:"burst64",horizon:320,probes:6,events:64,burst:true},
      Case{label:"burst_probes64",horizon:160,probes:64,events:256,burst:true},
    ]{measure(&c,&g,&mut w);}
}
