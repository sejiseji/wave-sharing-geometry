//! Two-mode artificial height field on a fixed periodic graph.
//! No use of existing game/shader assets; no actual water physics claim.
use std::{f64::consts::PI,fs::File,io::{Write,BufWriter}};
use wsg_core::{Model,Event};
const NX:usize=64;const NY:usize=32;const H:usize=40;const N:usize=NX*NY;
const W:f64=0.125;const BIG:f64=0.02;const SMALL:f64=0.0001;
const fn id(x:usize,y:usize)->usize{y*NX+x}
fn omega(kx:usize,ky:usize)->f64{
    let a=4.*W*((PI*kx as f64/NX as f64).sin().powi(2)+(PI*ky as f64/NY as f64).sin().powi(2));
    2.*(a.sqrt()/2.).asin()
}
fn field(x:usize,y:usize)->(f64,f64){
    let a=2.*PI*x as f64/NX as f64;let b=2.*PI*y as f64/NY as f64;
    (BIG*a.sin()*b.cos(),SMALL*(16.*a+5.*b).sin())
}
fn main(){
    let mut edges=Vec::new();let mut events=Vec::new();let om_a=omega(1,1);let om_b=omega(16,5);
    for y in 0..NY{for x in 0..NX{
        let i=id(x,y);
        edges.push((i,id((x+1)%NX,y),W));
        edges.push((i,id(x,(y+1)%NY),W));
        let (a,b)=field(x,y);
        // u[0] injected after zero initialization; choose u[1]
        // to match two standing Fourier oscillations. Remaining f=0.
        events.push(Event{source:i,delay:0,gain:a+b});
        events.push(Event{source:i,delay:1,gain:-(a*om_a.cos()+b*om_b.cos())});
    }}
    let m=Model::new(N,&edges,0.).unwrap();let all=(0..N).collect::<Vec<_>>();
    let u=m.direct(&all,&all,H,&events).unwrap();
    let mut table=BufWriter::new(File::create("results/field.tsv").unwrap());
    writeln!(table,"t\tx\ty\texact_core\trank1\tanalytic_full").unwrap();
    let mut error=0f64;
    for t in 0..H{for y in 0..NY{for x in 0..NX{
        let i=t*N+id(x,y);
        let (a,b)=field(x,y);
        let rank1=a*(om_a*t as f64).cos();
        let full=rank1+b*(om_b*t as f64).cos();
        error=error.max((u[i]-full).abs());
        assert!((u[i]-full).abs()<1e-12);
        writeln!(table,"{t}\t{x}\t{y}\t{:.17e}\t{rank1:.17e}\t{full:.17e}",u[i]).unwrap();
    }}}
    println!("{}x{}, {} frames, {} field samples, {} independent source impulses, max analytic/core |error|={error:e}",NX,NY,H,H*N,events.len());
    println!("omega_a={om_a:.17e}, omega_b={om_b:.17e}, conservative CFL={:.17e}",m.cfl_bound());
}
