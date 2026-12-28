//! Artificial finite real scalar wave on a graph. Not Maxwell light, a
//! measured optical intensity, physical wavelength, or propagation speed.
use wsg_core::{Event,Model,Strategy};
pub const W:usize=31;
pub const Y:usize=21;
pub const N:usize=W*Y;
pub const H:usize=110;
pub const WEIGHT:f64=0.125;
pub const WALL_X:usize=14; // edges x=14 to 15, blocked except the aperture
pub const AP_LOW:usize=9;
pub const AP_HIGH:usize=11;
pub const BURST:usize=40;
pub const PERIOD:usize=8;
pub const SOURCES:[usize;2]=[id(6,5),id(6,15)];
pub const RECEIVERS:[usize;7]=[
    id(23,10),id(23,4),id(23,16),id(19,7),id(19,13),id(27,10),id(17,10)
];
pub const RECEIVER_LABELS:[&str;7]=["centre","off-axis top","off-axis bottom","near top","near bottom","far centre","just behind slit"];
pub const fn id(x:usize,y:usize)->usize{y*W+x}
#[derive(Clone,Copy,Debug)]
pub enum Wall{Open,Slit,Closed}
impl Wall{
    pub fn name(self)->&'static str{match self{Self::Open=>"wall-free",Self::Slit=>"slit",Self::Closed=>"closed"}}
}
pub fn model(wall:Wall)->Model{
    let mut edges=Vec::new();
    for y in 0..Y{for x in 0..W{
        if x+1<W{
            let allowed=x!=WALL_X || matches!(wall,Wall::Open)
                || (matches!(wall,Wall::Slit)&&(AP_LOW..=AP_HIGH).contains(&y));
            if allowed{edges.push((id(x,y),id(x+1,y),WEIGHT));}
        }
        if y+1<Y{edges.push((id(x,y),id(x,y+1),WEIGHT));}
    }}
    Model::new(N,&edges,0.).unwrap()
}
pub fn mirror()->Vec<usize>{
    (0..N).map(|v|id(v%W,Y-1-v/W)).collect()
}
#[derive(Clone,Copy,Debug)]
pub enum Scenario{PulseA,PulseB,PulseIn,PulseAnti,BurstA,BurstB,BurstIn,BurstAnti,BurstHalfDelay}
impl Scenario{
    pub fn name(self)->&'static str{match self{
        Self::PulseA=>"pulse-A",Self::PulseB=>"pulse-B",Self::PulseIn=>"pulse-in",Self::PulseAnti=>"pulse-anti",
        Self::BurstA=>"burst-A",Self::BurstB=>"burst-B",Self::BurstIn=>"burst-in",Self::BurstAnti=>"burst-anti",Self::BurstHalfDelay=>"burst-half-delay"
    }}
}
pub const SCENARIOS:[Scenario;9]=[Scenario::PulseA,Scenario::PulseB,Scenario::PulseIn,Scenario::PulseAnti,Scenario::BurstA,Scenario::BurstB,Scenario::BurstIn,Scenario::BurstAnti,Scenario::BurstHalfDelay];
pub fn burst_gain(t:usize)->f64{
    // Exact discrete 8-sample cosine pattern and identical half-period negation.
    let z=std::f64::consts::FRAC_1_SQRT_2;
    [1.,z,0.,-z,-1.,-z,0.,z][t%PERIOD]
}
pub fn events(s:Scenario)->Vec<Event>{
    let (a,b,del,bsize)=match s{
        Scenario::PulseA=>(1.,0.,0,1),Scenario::PulseB=>(0.,1.,0,1),
        Scenario::PulseIn=>(1.,1.,0,1),Scenario::PulseAnti=>(1.,-1.,0,1),
        Scenario::BurstA=>(1.,0.,0,BURST),Scenario::BurstB=>(0.,1.,0,BURST),
        Scenario::BurstIn=>(1.,1.,0,BURST),Scenario::BurstAnti=>(1.,-1.,0,BURST),
        Scenario::BurstHalfDelay=>(1.,1.,PERIOD/2,BURST)
    };
    let mut out=Vec::new();
    for t in 0..bsize {
        let g=burst_gain(t);
        if a!=0.{out.push(Event{source:SOURCES[0],delay:t,gain:a*g});}
        if b!=0.{out.push(Event{source:SOURCES[1],delay:t+del,gain:b*g});}
    }
    out
}
// Independently implemented Cartesian five-point finite-difference stencil.
// Does not inspect the WSG Model, plans, graph edge list, or cached coefficients.
// Edges missing at the wall or box perimeter imply zero crossing coupling.
pub fn reference(wall:Wall,ev:&[Event])->Vec<f64>{
    let mut prev=vec![0.;N];
    let mut u=vec![0.;N];
    let mut next=vec![0.;N];
    // Direct injection array independent of the library event sorting.
    let mut f=vec![0.;N*H];
    for e in ev{f[e.delay*N+e.source]+=e.gain;}
    let mut out=Vec::with_capacity(H*RECEIVERS.len());
    for t in 0..H{
        for yy in 0..Y{for xx in 0..W{
            let k=yy*W+xx;
            let through=match wall{Wall::Open=>true,Wall::Closed=>false,Wall::Slit=>yy>=AP_LOW&&yy<=AP_HIGH};
            let mut lap=0.;
            if yy>0{lap+=u[k-W]-u[k];}
            if xx>0&&(xx-1!=WALL_X||through){lap+=u[k-1]-u[k];}
            if xx+1<W&&(xx!=WALL_X||through){lap+=u[k+1]-u[k];}
            if yy+1<Y{lap+=u[k+W]-u[k];}
            next[k]=2.*u[k]-prev[k]+WEIGHT*lap+f[t*N+k];
        }}
        for &r in &RECEIVERS{out.push(next[r]);}
        std::mem::swap(&mut prev,&mut u);std::mem::swap(&mut u,&mut next);
    }
    out
}
pub fn absmax(v:impl Iterator<Item=f64>)->f64{v.map(f64::abs).fold(0.,f64::max)}
pub fn compare(got:&[f64],want:&[f64])->f64{
    assert_eq!(got.len(),want.len());
    let max=absmax(got.iter().zip(want).map(|(&a,&b)|{
        assert!(a.is_finite()&&b.is_finite());
        assert!((a-b).abs()<=1e-10+1e-10*b.abs(),"{a} != {b}");
        a-b
    }));
    max
}
pub fn series(v:&[f64],r:usize)->impl Iterator<Item=f64>+'_ {v.chunks_exact(RECEIVERS.len()).map(move|a|a[r])}
pub fn peak(v:&[f64],r:usize)->f64{absmax(series(v,r))}
pub fn sample_square_sum(v:&[f64],r:usize)->f64{series(v,r).map(|a|a*a).sum()}
pub fn slit_hops(s:usize,r:usize)->usize{
    let x=s%W;let y=s/W;let a=r%W;let b=r/W;
    // Sources and receivers are on opposite sides; aperture crossing possible
    // at any of the three allowed rows. Exact unweighted shortest-hop distance.
    assert!(x<=WALL_X&&a>WALL_X);
    (AP_LOW..=AP_HIGH).map(|yy|a-x+y.abs_diff(yy)+b.abs_diff(yy)).min().unwrap()
}
pub fn methods()->[Strategy;6]{[Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn reference_and_all_methods(){
        let mut max=0f64;let mut count=0;
        for wall in [Wall::Open,Wall::Slit,Wall::Closed]{
            let m=model(wall);
            for mode in methods(){
                let p=m.prepare(&SOURCES,&RECEIVERS,H,&[mirror()],mode,1<<20,16).unwrap();
                for s in SCENARIOS{
                    max=max.max(compare(&p.query(&m,&events(s)).unwrap(),&reference(wall,&events(s))));
                    count+=1;
                }
            }
        }
        println!("independent stencil comparisons: {count}, max abs error {max:e}");
    }
    #[test]
    fn phase_and_independence(){
        let m=model(Wall::Slit);
        let q=m.prepare(&SOURCES,&RECEIVERS,H,&[mirror()],Strategy::Composed,1<<20,16).unwrap();
        for (a,b,inphase,anti) in [
            (Scenario::PulseA,Scenario::PulseB,Scenario::PulseIn,Scenario::PulseAnti),
            (Scenario::BurstA,Scenario::BurstB,Scenario::BurstIn,Scenario::BurstAnti)]{
            let a=q.query(&m,&events(a)).unwrap();let b=q.query(&m,&events(b)).unwrap();
            let sum=q.query(&m,&events(inphase)).unwrap();let diff=q.query(&m,&events(anti)).unwrap();
            compare(&sum,&a.iter().zip(&b).map(|(&a,&b)|a+b).collect::<Vec<_>>());
            compare(&diff,&a.iter().zip(&b).map(|(&a,&b)|a-b).collect::<Vec<_>>());
            assert!(peak(&a,0)>1e-5);
            assert!((peak(&sum,0)-2.*peak(&a,0)).abs()<1e-12);
            assert!(peak(&diff,0)<1e-12);
            assert!(peak(&diff,1)>1e-5);
            let mirrored=series(&diff,2).map(|v|-v).collect::<Vec<_>>();
            compare(&series(&diff,1).collect::<Vec<_>>(),&mirrored);
            let ia=sample_square_sum(&a,0);let ib=sample_square_sum(&b,0);
            let ip=sample_square_sum(&sum,0);let im=sample_square_sum(&diff,0);
            assert!(ia>0.);
            assert!((ip/ia-4.).abs()<1e-10);
            assert!((ib/ia-1.).abs()<1e-10);
            assert!(im<(ia+ib)*1e-20);
            println!("centre: |a|²={ia:e}, |b|²={ib:e}, |a+b|²={ip:e}, |a-b|²={im:e}");
        }
    }
    #[test]
    fn aperture_support_and_closed_wall(){
        let slit=model(Wall::Slit);let closed=model(Wall::Closed);
        let q=slit.prepare(&SOURCES,&RECEIVERS,H,&[mirror()],Strategy::Composed,1<<20,16).unwrap();
        let z=closed.prepare(&SOURCES,&RECEIVERS,H,&[mirror()],Strategy::Zero,0,1).unwrap();
        let a=q.query(&slit,&events(Scenario::PulseA)).unwrap();
        for (i,&r) in RECEIVERS.iter().enumerate(){
            let d=slit_hops(SOURCES[0],r);
            assert!(series(&a,i).take(d).all(|v|v==0.),"receiver {i} before {d}");
            assert!(peak(&a,i)>1e-5,"receiver {i}");
        }
        for scenario in SCENARIOS{
            let ev=events(scenario);
            assert!(z.query(&closed,&ev).unwrap().iter().all(|&v|v==0.));
            assert!(reference(Wall::Closed,&ev).iter().all(|&v|v==0.));
        }
        println!("opening: off-axis nonzero peaks top {:.6e}, bottom {:.6e}; completely closed exactly zero",peak(&a,1),peak(&a,2));
    }
    #[test]
    fn half_period_delay_is_not_full_packet_negation(){
        for t in PERIOD/2..BURST{assert_eq!(burst_gain(t),-burst_gain(t-PERIOD/2));}
        let m=model(Wall::Slit);
        let q=m.prepare(&SOURCES,&RECEIVERS,H,&[mirror()],Strategy::Composed,1<<20,16).unwrap();
        let delayed=q.query(&m,&events(Scenario::BurstHalfDelay)).unwrap();
        let a=q.query(&m,&events(Scenario::BurstA)).unwrap();
        let b=q.query(&m,&events(Scenario::BurstB)).unwrap();
        let d=PERIOD/2;
        let mut target=a;
        for t in d..H{for j in 0..RECEIVERS.len(){
            target[t*RECEIVERS.len()+j]+=b[(t-d)*RECEIVERS.len()+j];
        }}
        compare(&delayed,&target);
        // Packet onset/tail transients prevent exact pi cancellation for all time.
        assert!(peak(&delayed,0)>1e-5);
    }
}
