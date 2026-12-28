//! Numerical research only. Artificial rigid closed 2D scalar pressure domain.
//! No acoustic playback, real venue estimate, SPL, hearing or PA recommendation.
use std::{f64::consts::PI,time::Instant,hint::black_box};
use wsg_core::{Model,Event,Strategy};
const C:f64=343.0; // illustrative sound speed, m/s
const NU:f64=0.45; // c dt / dx ; square graph 8 NU² < 4
const H:usize=720;
fn id(x:usize,y:usize,nx:usize)->usize{y*nx+x}
fn edges(nx:usize,ny:usize,barrier:bool)->Vec<(usize,usize,f64)>{
    let mut e=Vec::new();
    for y in 0..ny{for x in 0..nx{
        // Removed faces are rigid/no-flux, not absorbing material.
        if x+1<nx&&!(barrier&&x==nx/2-1&&y>=ny/4&&y<3*ny/4){e.push((id(x,y,nx),id(x+1,y,nx),NU*NU));}
        if y+1<ny{e.push((id(x,y,nx),id(x,y+1,nx),NU*NU));}
    }}e
}
fn model(nx:usize,ny:usize,barrier:bool)->Model{Model::new(nx*ny,&edges(nx,ny,barrier),0.).unwrap()}
fn mirror_y(nx:usize,ny:usize)->Vec<usize>{(0..nx*ny).map(|p|id(p%nx,ny-1-p/nx,nx)).collect()}
fn dot(a:&[f64],b:&[f64])->f64{a.iter().zip(b).map(|(a,b)|a*b).sum()}
fn rel_err(a:f64,b:f64)->f64{(a-b).abs()/b.abs().max(1e-30)}
// Independent continuum Neumann and cell-centred discrete eigenvalue formulas.
fn expected_mode(nx:usize,ny:usize,dx:f64,m:usize,n:usize)->(f64,f64){
    let dt=NU*dx/C;
    let continuum=C*0.5*((m as f64/(nx as f64*dx)).powi(2)+(n as f64/(ny as f64*dx)).powi(2)).sqrt();
    let sx=(PI*m as f64/(2.*nx as f64)).sin();let sy=(PI*n as f64/(2.*ny as f64)).sin();
    let discrete=(1.-2.*NU*NU*(sx*sx+sy*sy)).acos()/(2.*PI*dt);
    (continuum,discrete)
}
fn measured_mode(nx:usize,ny:usize,dx:f64,m:usize,n:usize)->(f64,f64){
    let mdl=model(nx,ny,false);assert!(mdl.cfl_bound()<4.);
    let phi:Vec<_>=(0..nx*ny).map(|i| (PI*m as f64*((i%nx)as f64+0.5)/nx as f64).cos()*(PI*n as f64*((i/nx)as f64+0.5)/ny as f64).cos()).collect();
    let ids:Vec<_>=(0..nx*ny).collect();
    // At t=0 p=phi, t=-1=0. Excitation is a mathematical initial state,
    // not a speaker source calibration. For eigenmode p1=2cos(w dt)phi.
    let ev:Vec<_>=phi.iter().enumerate().map(|(source,&gain)|Event{source,delay:0,gain}).collect();
    let out=mdl.direct(&ids,&ids,3,&ev).unwrap();let v=nx*ny;
    let norm=dot(&phi,&phi);let q=dot(&phi,&out[v..2*v])/norm;
    let measured=(0.5*q).acos()/(2.*PI*(NU*dx/C));
    let residual=phi.iter().zip(&out[v..2*v]).map(|(&a,&b)|(b-q*a).abs()).fold(0.,f64::max);
    assert!(residual<1e-12);
    // Check t=0 and t=2 as well (not only the projection).
    for i in 0..v{assert!((out[i]-phi[i]).abs()<1e-14);assert!((out[2*v+i]-(q*q-1.)*phi[i]).abs()<1e-12);}
    (measured,residual)
}
#[derive(Clone)]struct Scenario{label:&'static str,events:Vec<Event>}
fn emit_pulse(ev:&mut Vec<Event>,source:usize,delay:usize,gain:f64){
    // antisymmetric finite, exactly zero-sum pulse (dyadic amplitudes), numerical forcing only.
    let p=[0.125,0.375,0.75,1.,0.5,0.,-0.5,-1.,-0.75,-0.375,-0.125];
    for (k,a) in p.into_iter().enumerate(){ev.push(Event{source,delay:delay+k,gain:a*gain});}
}
fn emit_signal(ev:&mut Vec<Event>,source:usize,delay:usize,gain:f64,dt:f64){
    // Smooth finite sinusoidal test-burst followed by compensation; not music or an audio file.
    let len=96;let mut p:Vec<_>=(0..len).map(|i|{let t=i as f64;let win=0.5-0.5*(2.*PI*t/(len-1)as f64).cos();win*(2.*PI*250.*t*dt).sin()}).collect();
    let sum:f64=p.iter().sum();
    // Remove DC by subtracting the same window weighted to equal sum, preserving endpoints.
    let ws:f64=(0..len).map(|i|0.5-0.5*(2.*PI*i as f64/(len-1)as f64).cos()).sum();
    for (i,a) in p.iter_mut().enumerate(){let w=0.5-0.5*(2.*PI*i as f64/(len-1)as f64).cos();*a-=sum*w/ws;}
    for (k,a) in p.into_iter().enumerate(){ev.push(Event{source,delay:delay+k,gain:a*gain});}
}
fn scenarios(s:&[usize],dt:f64)->Vec<Scenario>{
    let mut all=vec![];
    for i in 0..12 {
        let mut e=vec![];
        if i%2==0 {
            emit_pulse(&mut e,s[i%s.len()],5+i,1.0);emit_pulse(&mut e,s[(i+3)%s.len()],35+i,-0.5);
            all.push(Scenario{label:"two_pulses",events:e});
        }else{
            emit_signal(&mut e,s[i%s.len()],4+i,0.25,dt);emit_pulse(&mut e,s[(i+2)%s.len()],120+i,0.75);
            all.push(Scenario{label:"burst_plus_pulse",events:e});
        }
    }
    // Symmetric source excitation check; 8 sources arranged in mirrored pairs.
    let mut e=vec![];emit_pulse(&mut e,s[0],8,1.);emit_pulse(&mut e,s[1],8,1.);
    all.push(Scenario{label:"mirror_pair",events:e});all
}
fn compare(a:&[f64],b:&[f64])->(f64,f64){assert_eq!(a.len(),b.len());let mx=a.iter().zip(b).map(|(&a,&b)|(a-b).abs()).fold(0.,f64::max);let peak=b.iter().map(|x|x.abs()).fold(0.,f64::max);assert!(mx<=1e-10+1e-10*peak);(mx,peak)}
fn rms(v:&[f64],count:usize,j:usize)->f64{(v.chunks_exact(count).map(|row|row[j]*row[j]).sum::<f64>()/(v.len()/count)as f64).sqrt()}
fn centered_rms(v:&[f64],count:usize,j:usize)->f64{let n=(v.len()/count) as f64;let mean=v.chunks_exact(count).map(|row|row[j]).sum::<f64>()/n;(v.chunks_exact(count).map(|row|(row[j]-mean).powi(2)).sum::<f64>()/n).sqrt()}
fn elapsed(t:Instant)->f64{t.elapsed().as_secs_f64()*1e3}
fn bench(barrier:bool){
    let (nx,ny,dx)=(32,24,0.25);let dt=NU*dx/C;let mdl=model(nx,ny,barrier);
    let label=if barrier{"barrier"}else{"rectangle"};
    let mut s=vec![];for x in [3,5,7,9]{s.push(id(x,3,nx));s.push(id(x,ny-4,nx));}
    let mut r=vec![];for x in [20,24,28]{r.push(id(x,4,nx));r.push(id(x,ny-5,nx));}
    let gen=[mirror_y(nx,ny)];let ev=scenarios(&s,dt);let budget=1<<24;
    let baseline:Vec<_>=ev.iter().map(|e|mdl.direct(&s,&r,H,&e.events).unwrap()).collect();
    println!("fixture\t{label}\tgrid\t{nx}x{ny}\tdx_m\t{dx}\tdt_s\t{dt:.12}\tCFL_bound\t{:.8}\tH\t{H}\tqueries\t{}",mdl.cfl_bound(),ev.len());
    for (i,q) in ev.iter().enumerate(){let values=&baseline[i];let v:Vec<_>=(0..r.len()).map(|j|rms(values,r.len(),j)).collect();let vmax=v.iter().copied().fold(0.,f64::max);
        let ratios:Vec<_>=v.iter().map(|a|a/vmax.max(1e-30)).collect();
        println!("seat-rms-ratio\t{label}\t{i}\t{}\t{}\t{:?}",q.label,q.events.len(),ratios);
        let ac:Vec<_>=(0..r.len()).map(|j|centered_rms(values,r.len(),j)).collect();let acmax=ac.iter().copied().fold(0.,f64::max);
        let acr:Vec<_>=ac.iter().map(|a|a/acmax.max(1e-30)).collect();
        println!("seat-centered-rms-ratio\t{label}\t{i}\t{}\t{}\t{:?}",q.label,q.events.len(),acr);
        if q.label=="mirror_pair"{for j in (0..r.len()).step_by(2){for t in 0..H{assert!((values[t*r.len()+j]-values[t*r.len()+j+1]).abs()<1e-10);}}}
    }
    // Single-query negative control: identical first scenario, fresh preparation.
    for rep in 0..3{for strat in [Strategy::Direct,Strategy::Composed]{
        let t=Instant::now();let p=mdl.prepare(&s,&r,H,&gen,strat,budget,1).unwrap();let v=black_box(p.query(&mdl,&ev[0].events).unwrap());let ms=elapsed(t);compare(&v,&baseline[0]);
        println!("one-query\t{label}\t{strat:?}\t{rep}\t{ms:.6}");
    }}
    println!("case\tstrategy\tchosen\trep\tprep_ms\tall_queries_ms\ttotal_ms\tlogical_B\tcapacity_B\tsolves\trepresentatives\tomitted\tmax_error\tmax_reference_peak");
    let strategies=[Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto];
    for rep in 0..3 {for k in 0..strategies.len(){let strat=strategies[(k+rep)%strategies.len()];
        let t=Instant::now();let p=black_box(mdl.prepare(&s,&r,H,&gen,strat,budget,ev.len()).unwrap());let prep=elapsed(t);
        let t=Instant::now();let out:Vec<_>=ev.iter().map(|q|black_box(p.query(&mdl,&q.events).unwrap())).collect();let qms=elapsed(t);
        let mut err=0f64;let mut peak=0f64;for (a,b) in out.iter().zip(&baseline){let (e,v)=compare(a,b);err=err.max(e);peak=peak.max(v);}
        let f=p.stats();println!("{label}\t{strat:?}\t{:?}\t{rep}\t{prep:.6}\t{qms:.6}\t{:.6}\t{}\t{}\t{}\t{}\t{}\t{err:.12e}\t{peak:.12e}",f.strategy,prep+qms,f.logical_bytes,f.retained_capacity_bytes,f.solves,f.representative_pairs,f.omitted_samples);
    }}
}
fn main(){
    println!("mode\tm\tn\tdx_m\tcontinuum_hz\tdiscrete_formula_hz\tmeasured_hz\trel_continuum_error\tmax_eigen_residual");
    for (m,n) in [(2,1),(5,4),(8,5)]{let mut prev=1.;for dx in [0.5,0.25,0.125]{let nx=(12./dx)as usize;let ny=(8./dx)as usize;
        let (fc,fd)=expected_mode(nx,ny,dx,m,n);let (fm,res)=measured_mode(nx,ny,dx,m,n);let err=rel_err(fm,fc);assert!(rel_err(fm,fd)<1e-11);assert!(err<prev);prev=err;
        println!("mode\t{m}\t{n}\t{dx}\t{fc:.12}\t{fd:.12}\t{fm:.12}\t{err:.12e}\t{res:.12e}");
    }}
    bench(false);bench(true);
}
#[cfg(test)]mod tests {use super::*;
    #[test]fn analytic_modes_converge(){for (m,n) in [(2,1),(5,4),(8,5)]{let mut prev=1.;for dx in [0.5,0.25,0.125]{let nx=(12./dx)as usize;let ny=(8./dx)as usize;let (fc,fd)=expected_mode(nx,ny,dx,m,n);let (fm,_)=measured_mode(nx,ny,dx,m,n);assert!(rel_err(fm,fd)<1e-11);assert!(rel_err(fm,fc)<prev);prev=rel_err(fm,fc);}}}
    #[test]fn mirrored_room_and_obstacle(){for b in [false,true]{let (nx,ny)=(12,8);let m=model(nx,ny,b);let s=[id(2,1,nx),id(2,ny-2,nx)];let r=[id(9,2,nx),id(9,ny-3,nx)];let sym=[mirror_y(nx,ny)];let p=m.prepare(&s,&r,48,&sym,Strategy::Composed,1<<20,3).unwrap();let mut e=vec![];emit_pulse(&mut e,s[0],0,1.);emit_pulse(&mut e,s[1],0,1.);let a=p.query(&m,&e).unwrap();let d=m.direct(&s,&r,48,&e).unwrap();compare(&a,&d);for row in a.chunks_exact(2){assert!((row[0]-row[1]).abs()<1e-12);}}}
    #[test]fn zero_mean_test_signals(){let mut e=vec![];emit_pulse(&mut e,0,0,1.);assert_eq!(e.iter().map(|x|x.gain).sum::<f64>(),0.);e.clear();emit_signal(&mut e,0,0,1.,NU*0.25/C);assert!(e.iter().map(|x|x.gain).sum::<f64>().abs()<1e-12);}
}
