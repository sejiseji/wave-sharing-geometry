mod fixture {
    #![allow(dead_code)]
    include!("../../modal-factor/src/main.rs");
    #[derive(Clone)]
    struct Checkpoint { next_t:usize, old:Vec<f64>, u:Vec<f64> }
    // Initial state t=-1 implicit: first step injects f[0].
    fn checkpoints(n:usize,w:f64,ev:&[Event],end:usize,stride:usize)->Vec<Checkpoint> {
        let mut d=Direct::new(n,w,ev);
        let mut out=Vec::new();
        for _ in 0..=end {
            d.tick();
            if d.t%stride==0 {
                out.push(Checkpoint{next_t:d.t,old:d.old.clone(),u:d.u.clone()});
            }
        }
        out
    }
    fn from_checkpoint(n:usize,w:f64,ev:&[Event],t:usize,c:&[Checkpoint])->Vec<f64> {
        let i=c.partition_point(|x| x.next_t<=t+1);
        let mut d=Direct::new(n,w,ev);
        if i>0 {let p=&c[i-1];d.t=p.next_t;d.old.copy_from_slice(&p.old);d.u.copy_from_slice(&p.u);}
        while d.t<=t {d.tick();}
        d.u
    }
    fn peer_median(v:&mut Vec<f64>)->f64 {v.sort_by(f64::total_cmp);v[v.len()/2]}
    fn run(n:usize,times:&[usize],stride:usize) {
        let w=0.125; let ev=events(n);
        let max=*times.iter().max().unwrap();
        let ref_y=sorted_direct(n,w,&ev,times);
        let mut ms_p=vec![];let mut ms_q=vec![];let mut ms_t=vec![];
        let mut cp_p=vec![];let mut cp_q=vec![];let mut cp_t=vec![];
        let mut bytes_s=0;let mut bytes_c=0;let mut err_s=0f64;
        for i in 0..5 {
            let mut mys=|| {let t=Instant::now();let p=Spectral::new(n,w,&ev);let prep=ms(t);
                let t=Instant::now();let y=times.iter().map(|&t|p.seek(t)).collect::<Vec<_>>();let q=ms(t);
                ms_p.push(prep);ms_q.push(q);ms_t.push(prep+q);bytes_s=p.logical_bytes();
                for (a,b) in ref_y.iter().zip(&y) {err_s=err_s.max(compare(a,b));}
            };
            let mut myc=|| {let t=Instant::now();let end=((max+1)/stride)*stride;
                let c=checkpoints(n,w,&ev,end.saturating_sub(1),stride);let prep=ms(t);
                let t=Instant::now();let y=times.iter().map(|&t|from_checkpoint(n,w,&ev,t,&c)).collect::<Vec<_>>();let q=ms(t);
                cp_p.push(prep);cp_q.push(q);cp_t.push(prep+q);bytes_c=c.len()*(2*n*n*8+8);
                for (a,b) in ref_y.iter().zip(&y) {assert_eq!(a,b);}
            };
            if i%2==0{myc();mys();}else{mys();myc();}
        }
        assert!(err_s<1e-8);
        println!("{n},{stride},{},{max},{:.6},{:.6},{:.6},{bytes_c},{:.6},{:.6},{:.6},{bytes_s},{err_s:.9e}",times.len(),
          peer_median(&mut cp_p),peer_median(&mut cp_q),peer_median(&mut cp_t),
          peer_median(&mut ms_p),peer_median(&mut ms_q),peer_median(&mut ms_t));
    }
    pub fn peer() {
        // Independent edge cases: n=2 represents a repeated-neighbor stencil;
        // cannot compare to a simple graph with unmodified weight in this case.
        let mut maxerr=0f64;let mut total=0usize;
        for n in [2,4,8,32] {
            for w in [0., 2f64.powi(-60),0.001,0.125,0.49,0.5-2f64.powi(-53),0.5] {
                let ev=[Event{source:0,delay:0,gain:1.},Event{source:n*n-1,delay:7,gain:-0.375},Event{source:0,delay:7,gain:0.25},Event{source:0,delay:7,gain:-0.125}];
                let p=Spectral::new(n,w,&ev);
                for t in [0,1,6,7,8,31,127,255] {
                    let a=p.seek(t);let b=Direct::seek(n,w,&ev,t);
                    let e=compare(&a,&b);assert!(e<1e-8,"{n} {w} {t} {e}");
                    maxerr=maxerr.max(e);total+=a.len();
                }
            }
        }
        println!("# extra endpoint/delay/compound gain cases: 224 frames, {total} values, max {maxerr:.9e}");
        println!("n,stride,queries,max_tick,checkpoint_prep_ms,checkpoint_seek_ms,checkpoint_total_ms,checkpoint_logical_B,spectral_prep_ms,spectral_seek_ms,spectral_total_ms,spectral_logical_B,spectral_abs_error");
        let random=[837,129,761,259,387,643,895,65];
        for n in [64,128] {for stride in [16,64,256] {run(n,&random,stride);}}
    }
}
fn main(){fixture::peer();}
