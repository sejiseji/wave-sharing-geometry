// Minimal independent consistency/convergence test. No physical claims outside
// a smooth 1-D continuum wave equation with fixed homogeneous medium.
#[derive(Clone,Copy)]
enum Boundary { Neumann, Periodic }
impl Boundary {
    fn label(self)->&'static str { match self { Self::Neumann=>"neumann",Self::Periodic=>"periodic" } }
    fn x(self,i:usize,n:usize)->f64 {
        (i as f64 + match self{Self::Neumann=>0.5, Self::Periodic=>0.})/n as f64
    }
    fn neighbors(self,i:usize,n:usize)->[usize;2] {
        match self {
            Self::Neumann=>[i.saturating_sub(1),(i+1).min(n-1)],
            Self::Periodic=>[(i+n-1)%n,(i+1)%n]
        }
    }
    fn wave_number(self,k:usize)->f64 {
        std::f64::consts::PI * k as f64 * match self {Self::Neumann=>1.,Self::Periodic=>2.}
    }
}
// Same positive symmetric weighted-edge Laplacian (dt² absorbed in weights)
// and time recurrence as the v0.5 weighted model with gamma=0.
fn lap(u:&[f64],out:&mut[f64],w:f64,b:Boundary) {
    let n=u.len();
    for p in 0..n {
        let [a,c]=b.neighbors(p,n);
        out[p]=w*(u[a]-u[p])+w*(u[c]-u[p]);
    }
}
// A smooth superposition satisfies both the exact continuum PDE and the
// respective boundary condition. The second component has nonzero initial speed.
fn solution(b:Boundary,x:f64,t:f64,c:f64)->f64 {
    let k1=b.wave_number(1);
    let k2=b.wave_number(3);
    (k1*x).cos()*(c*k1*t).cos()
       +0.2*(k2*x).cos()*(c*k2*t).sin()
}
fn initial_speed(b:Boundary,x:f64,c:f64)->f64{
    let k2=b.wave_number(3);
    0.2*c*k2*(k2*x).cos()
}
fn solve(b:Boundary,n:usize)->(f64,f64,f64,f64){
    let dx=1./n as f64;let c=1.;let dt=0.4*dx/c;
    let ratio=c*dt/dx;
    let w=ratio*ratio;
    // λmax <= 2*max_i(sum_j w_ij)=4w <= 4; strict inequality here.
    assert!(4.*w<4.);
    let steps=n;let t=steps as f64*dt;
    assert!((t-0.4).abs()<1e-14);
    let mut u:Vec<_>=(0..n).map(|i|solution(b,b.x(i,n),0.,c)).collect();
    let mut old=vec![0.;n];let mut nxt=old.clone();let mut l=old.clone();
    // Second-order Taylor initialization u^{-1}=u^0-dt*v^0+(L_w*u^0)/2.
    lap(&u,&mut l,w,b);
    for i in 0..n{old[i]=u[i]-dt*initial_speed(b,b.x(i,n),c)+0.5*l[i];}
    for _ in 0..steps{
        lap(&u,&mut l,w,b);
        for i in 0..n { nxt[i]=2.*u[i]-old[i]+l[i]; }
        std::mem::swap(&mut old,&mut u);
        std::mem::swap(&mut u,&mut nxt);
    }
    let mut max_e=0_f64;let mut l2=0_f64;
    for i in 0..n {
        let e=u[i]-solution(b,b.x(i,n),t,c);
        assert!(e.is_finite());
        max_e=max_e.max(e.abs());l2+=e*e*dx;
    }
    (l2.sqrt(),max_e,dx,dt)
}
fn main(){
    println!("boundary,n,dx,dt,steps,T,L2_error,Linf_error,order_L2,order_Linf");
    for b in [Boundary::Neumann,Boundary::Periodic]{
        let mut prev:Option<(f64,f64)>=None;
        for n in [32,64,128,256]{
            let (l2,li,dx,dt)=solve(b,n);
            let (p2,pi)=if let Some((a,z))=prev {
                ((a/l2).log2(),(z/li).log2())
            }else{(f64::NAN,f64::NAN)};
            if n>=128{
                assert!(p2>1.8&&p2<2.2,"L2 order not approximately two");
                assert!(pi>1.8&&pi<2.2,"Linf order not approximately two");
            }
            println!("{},{},{:.10e},{:.10e},{},{:.10e},{:.10e},{:.10e},{:.7},{:.7}",b.label(),n,dx,dt,n,n as f64*dt,l2,li,p2,pi);
            prev=Some((l2,li));
        }
    }
}
