//! Numerical experiment based on Isobe (2024), DOI 10.2208/jscejj.24-17001, Sec. 3.
//! Synthetic wet, fixed, linear depth step. No shoreline, disaster forecasts,
//! source inversion, run-up, or physical observations. No external crates.
use wsg_core::{Model,Event};
use std::f64::consts::PI;
const G:f64=9.81;
const A:f64=0.001;
fn profile(s:f64)->f64 {if s.abs()>=30.0 {0.0} else {A*(0.5*PI*s/30.0).cos().powi(4)}}
fn analytic(x:f64,t:f64,c1:f64,c2:f64)->f64 {let r=(c1-c2)/(c1+c2); if x<0. {profile(x-c1*t+100.)+r*profile(-x-c1*t+100.)} else {(1.+r)*profile((c1/c2)*x-c1*t+100.)}}
fn reference_ratio(out:&[f64],dt:f64,x: f64,c1:f64,c2:f64,j:usize)->(f64,f64) {
    // Project onto exact incident/reflected/transmitted pulse templates; fit signed amplitudes.
    let mut sum=0.; let mut norm=0.; let mut e2=0.; let mut s2=0.;
    for t in 0..out.len()/2 {let tm=t as f64*dt; let pred=analytic(x,tm,c1,c2); let v=out[t*2+j];e2+=(v-pred).powi(2);s2+=pred*pred;
        let basis=if j==0 {profile(-x-c1*tm+100.)} else {profile((c1/c2)*x-c1*tm+100.)};sum+=v*basis;norm+=basis*basis;
    } (sum/norm,(e2/s2).sqrt())
}
fn run(d1:f64,d2:f64,dx:f64){
    let c1=(G*d1).sqrt(); let c2=(G*d2).sqrt(); let dt=0.30*dx/c1.max(c2);
    let n=(320./dx).round() as usize;let x=(0..n).map(|i|-200.+(i as f64+0.5)*dx).collect::<Vec<_>>();
    let depth:Vec<_>=x.iter().map(|&x| if x<0. {d1} else {d2}).collect();
    let weights=(0..n-1).map(|i|2.*depth[i]*depth[i+1]/(depth[i]+depth[i+1])*G*(dt/dx).powi(2)).collect::<Vec<_>>();
    let edges=(0..n-1).map(|i|(i,i+1,weights[i])).collect::<Vec<_>>();
    let model=Model::new(n,&edges,0.).unwrap();
    let init0=x.iter().map(|&x|analytic(x,0.,c1,c2)).collect::<Vec<_>>();let init1=x.iter().map(|&x|analytic(x,dt,c1,c2)).collect::<Vec<_>>();
    let mut events=Vec::new();let mut sources=Vec::new();
    for i in 0..n {let y=init0[i];let mut q=2.*y;if i>0 {q+=weights[i-1]*(init0[i-1]-y)} if i+1<n{q+=weights[i]*(init0[i+1]-y)}
        let d=init1[i]-q;
        if y!=0.||d!=0. {sources.push(i); if y!=0. {events.push(Event{source:i,delay:0,gain:y});} if d!=0. {events.push(Event{source:i,delay:1,gain:d});}}
    }
    // Closed numerical ends remain outside the wave observation domain before stop time.
    let l=(160./dx).round() as usize;let r=(230./dx).round() as usize;let rec=[l-1,l,r-1,r];let tmax=if d1>d2 {34.} else {53.};let h=(tmax/dt).floor() as usize+1;
    let raw=model.direct(&sources,&rec,h,&events).unwrap();
    let out=raw.chunks_exact(4).flat_map(|v|[(v[0]+v[1])*0.5,(v[2]+v[3])*0.5]).collect::<Vec<_>>();
    let (kr,el)=reference_ratio(&out,dt,-40.,c1,c2,0);let (kt,er)=reference_ratio(&out,dt,30.,c1,c2,1);let rr=(c1-c2)/(c1+c2);let tr=1.+rr;let flux=kr*kr+(c2/c1)*kt*kt;
    println!("{d1},{d2},{dx},{dt:.12e},{n},{h},{:.6},{:.6},{rr:.12e},{tr:.12e},{kr:.12e},{kt:.12e},{el:.12e},{er:.12e},{flux:.12e}",-40.,30.);
}
fn main(){println!("depth_left_m,depth_right_m,dx_m,dt_s,vertices,horizon,x_left,x_right,analytic_R,analytic_T,fit_R,fit_T,relative_l2_left,relative_l2_right,fitted_flux_fraction");for (d1,d2) in [(4.,1.),(1.,4.)] {for dx in [2.,1.,0.5,0.25] {run(d1,d2,dx);}}}
