//! Synthetic manufactured-solution verification (not a tsunami forecast).
//! All coordinates, water depths, amplitudes and forcing are artificial.
use std::f64::consts::PI;
use wsg_core::{Event,Model};

const LENGTH:f64=100.;
const G:f64=9.81;
const DEPTH0:f64=4.;
const AMP:f64=0.01;
const COURANT:f64=0.35;

struct Field{
    n:usize, dx:f64,dt:f64,omega1:f64,omega2:f64,
    depth:Vec<f64>,p1:Vec<f64>,p2:Vec<f64>,f1:Vec<f64>,f2:Vec<f64>,
    edges:Vec<(usize,usize,f64)>, max_bound:f64,
}
fn wave_speed()->f64{(G*DEPTH0).sqrt()}
impl Field{
    fn new(n:usize)->Self{
        assert!(n>=4);
        let dx=LENGTH/n as f64;
        let dt=COURANT*dx/wave_speed();
        let k=2.*PI/LENGTH;
        let k2=k*k;
        let omega1=0.9*wave_speed()*k;
        let omega2=1.7*wave_speed()*k;
        let mut depth=vec![0.;n*n];
        let mut p1=vec![0.;n*n];let mut p2=p1.clone();let mut f1=p1.clone();let mut f2=p1.clone();
        for j in 0..n{for i in 0..n{
            let p=j*n+i;
            let x=(i as f64+0.5)*dx;let y=(j as f64+0.5)*dx;
            let (sx,cx)=(k*x).sin_cos();let (sy,cy)=(k*y).sin_cos();let (sx2,cx2)=(2.*k*x).sin_cos();
            let h=DEPTH0+0.6*sx*cy+0.3*cx2*sy;
            let hx=0.6*k*cx*cy-0.6*k*sx2*sy;
            let hy=-0.6*k*sx*sy+0.3*k*cx2*cy;
            depth[p]=h; assert!(h>0. && h.is_finite());
            p1[p]=sx*cy;
            p2[p]=cx2*sy;
            // div(h grad φ)=h Δφ + h_x φ_x + h_y φ_y, analytic derivatives.
            let div1=h*(-2.*k2*p1[p])+hx*(k*cx*cy)+hy*(-k*sx*sy);
            let div2=h*(-5.*k2*p2[p])+hx*(-2.*k*sx2*sy)+hy*(k*cx2*cy);
            f1[p]=-omega1*omega1*p1[p]-G*div1;
            f2[p]=-omega2*omega2*p2[p]-G*div2;
        }}
        let mut degree=vec![0.;n*n];let mut edges=vec![];
        for j in 0..n{for i in 0..n{
            let p=j*n+i;
            // positive-direction edges, including the periodic wrap
            for q in [j*n+(i+1)%n,((j+1)%n)*n+i]{
                let h=2.*depth[p]*depth[q]/(depth[p]+depth[q]);
                let w=(dt/dx).powi(2)*G*h;
                assert!(w>0.&&w.is_finite());
                edges.push((p,q,w));degree[p]+=w;degree[q]+=w;
            }
        }}
        let max_bound=2.*degree.into_iter().fold(0.,f64::max);
        assert!(max_bound<4.);
        Self{n,dx,dt,omega1,omega2,depth,p1,p2,f1,f2,edges,max_bound}
    }
    fn len(&self)->usize{self.n*self.n}
    // Independent edge-flux reference: calculate once per undirected edge,
    // add equal/opposite contributions. Core performs a per-vertex graph sum.
    fn lap(&self,u:&[f64],l:&mut[f64]){
        l.fill(0.);
        for &(p,q,w) in &self.edges {
            let flux=w*(u[q]-u[p]); l[p]+=flux;l[q]-=flux;
        }
    }
    fn exact(&self,t:f64)->Vec<f64>{
        let a=AMP*(self.omega1*t).cos();let b=0.3*AMP*(self.omega2*t).sin();
        self.p1.iter().zip(&self.p2).map(|(&p,&q)|a*p+b*q).collect()
    }
    fn speed0(&self,p:usize)->f64{0.3*AMP*self.omega2*self.p2[p]}
    fn load_coeffs(&self,t:f64)->(f64,f64){
        // Already scaled by Δt² for the leapfrog additive increment.
        let scale=self.dt*self.dt*AMP;
        (scale*(self.omega1*t).cos(),0.3*scale*(self.omega2*t).sin())
    }
    fn initial(&self,with_force:bool)->(Vec<f64>,Vec<f64>){
        let u=self.exact(0.);let mut old=vec![0.;self.len()];
        let mut l=vec![0.;self.len()];self.lap(&u,&mut l);
        let (a,b)=self.load_coeffs(0.);
        for p in 0..self.len(){
            let f=if with_force{a*self.f1[p]+b*self.f2[p]}else{0.};
            old[p]=u[p]-self.dt*self.speed0(p)+0.5*(l[p]+f);
        } (u,old)
    }
    fn solve(&self,steps:usize,with_force:bool,record_all:bool)->(Vec<f64>,Vec<f64>,f64){
        let (mut u,mut old)=self.initial(with_force);
        let mut next=vec![0.;self.len()];let mut l=next.clone();
        let mut all=if record_all{u.clone()}else{vec![]};
        let mut max_flux_residual=0_f64;
        for k in 0..steps{
            self.lap(&u,&mut l);
            max_flux_residual=max_flux_residual.max(l.iter().sum::<f64>().abs());
            let(a,b)=self.load_coeffs(k as f64*self.dt);
            for p in 0..self.len(){
                let f=if with_force{a*self.f1[p]+b*self.f2[p]}else{0.};
                next[p]=2.*u[p]-old[p]+l[p]+f;
                assert!(next[p].is_finite());
            }
            if record_all{all.extend(&next);}
            std::mem::swap(&mut old,&mut u);
            std::mem::swap(&mut u,&mut next);
        }
        (u,all,max_flux_residual)
    }
    fn error(&self,u:&[f64],t:f64)->(f64,f64){
        let ref_=self.exact(t);
        let mut ss=0.;let mut max=0_f64;
        for (&a,b) in u.iter().zip(ref_){let e=a-b;assert!(e.is_finite());ss+=e*e;max=max.max(e.abs());}
        // Area-normalized L2-RMS. Domain length remains exactly fixed.
        ((ss/(self.len()as f64)).sqrt(),max)
    }
    // Independent spatial forcing verification: compare -omega²φ - F/g to
    // discrete L_w / dt² using the spatial field at t=0, and the analytic
    // identity η_tt = g div(h gradη) + F. Normalized L2 residual expectation O(dx²).
    fn spatial_residual(&self)->f64{
        let u=self.exact(0.);let mut l=vec![0.;self.len()];
        self.lap(&u,&mut l);
        let mut ss=0.;
        for i in 0..self.len(){
            let exact=-self.omega1*self.omega1*u[i]-AMP*self.f1[i];
            let discrete=l[i]/(self.dt*self.dt);
            ss+=(discrete-exact).powi(2);
        }
        (ss/self.len()as f64).sqrt()
    }
    // Adapt arbitrary manufactured initialization and additive load to core's
    // zero-state t=0-injection contract. This is discrete algebra, not a change
    // in physical forcing: set event t=0 to η^0; t=1 to -η^-1 + Δt²F(0);
    // subsequent tick n+1 adds Δt² F(nΔt).
    fn core_comparison(&self,steps:usize)->f64{
        let m=Model::new(self.len(),&self.edges,0.).expect("CFL");
        let all:Vec<_>=(0..self.len()).collect();
        let (u,old)=self.initial(true);
        let mut events=Vec::<Event>::new();
        for p in 0..self.len(){events.push(Event{source:p,delay:0,gain:u[p]});}
        for k in 0..steps{
            let (a,b)=self.load_coeffs(k as f64*self.dt);
            for p in 0..self.len(){
                let mut gain=a*self.f1[p]+b*self.f2[p];
                if k==0{gain-=old[p];}
                events.push(Event{source:p,delay:k+1,gain});
            }
        }
        let reference=self.solve(steps,true,true).1;
        let pred=m.direct(&all,&all,steps+1,&events).expect("core direct manufactured case");
        assert_eq!(pred.len(),reference.len());
        let error=pred.iter().zip(reference).map(|(&a,b)|(a-b).abs()).fold(0.,f64::max);
        assert!(error<1e-12);
        error
    }
}
fn order(prev:f64,cur:f64)->f64{(prev/cur).log2()}
fn main(){
    println!("n,dx_m,dt_s,steps,T_s,depth_min_m,depth_max_m,CFL_upper,L2_rms_m,Linf_m,p_L2,p_Linf,spatial_residual_rms_m_s2,p_residual,flux_sum_max_m");
    let mut prev:Option<(f64,f64,f64)>=None;
    for n in [16,32,64,128]{
        let f=Field::new(n);let steps=n;let t=steps as f64*f.dt;
        let (u,_,residual_flux)=f.solve(steps,true,false);
        let (l2,inf)=f.error(&u,t);let sr=f.spatial_residual();
        let (p2,pi,ps)=prev.map(|(a,b,c)|(order(a,l2),order(b,inf),order(c,sr))).unwrap_or((f64::NAN,f64::NAN,f64::NAN));
        // Coarse-grid values are printed regardless of being pre-asymptotic.
        if n>=64{
            assert!((1.8..2.2).contains(&p2),"L2={p2}");
            assert!((1.8..2.2).contains(&pi),"Linf={pi}");
            assert!((1.8..2.2).contains(&ps),"spatial residual order={ps}");
        }
        assert!(residual_flux<1e-12);
        println!("{},{:.12e},{:.12e},{},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.8},{:.8},{:.12e},{:.8},{:.12e}",
                 n,f.dx,f.dt,steps,t,f.depth.iter().copied().fold(f64::INFINITY,f64::min),f.depth.iter().copied().fold(0.,f64::max),f.max_bound,l2,inf,p2,pi,sr,ps,residual_flux);
        prev=Some((l2,inf,sr));
    }
    // Wrong-PDE negative: dropping the manufactured force changes the physical
    // equations; refinement should not yield the same manufactured solution.
    let mut wrong=vec![];
    for n in [32,64,128]{
        let f=Field::new(n);let (u,_,_)=f.solve(n,false,false);let (e,ei)=f.error(&u,n as f64*f.dt);
        wrong.push(e);println!("negative_omit_force,{n},{e:.12e},{ei:.12e}");
    }
    assert!(wrong.iter().all(|&e|e>1e-4));
    assert!((wrong[2]/wrong[1]-1.).abs()<0.1);
    let f=Field::new(16);let error=f.core_comparison(16);
    println!("core_direct_all_samples,N=16,{:.12e}",error);
    // Reject CFL violation with exactly the same topology but weight scaling.
    let bad:Vec<_>=f.edges.iter().map(|&(p,q,w)|(p,q,10.*w)).collect();
    assert!(Model::new(f.len(),&bad,0.).is_err());
    println!("negative_CFL,10x_weights,rejected");
}
