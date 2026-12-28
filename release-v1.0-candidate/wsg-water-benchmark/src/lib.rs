//! Synthetic linear shallow-water model. Not a tsunami prediction tool.
//! No real bathymetry, source histories, geographical coordinates or observations.

use std::collections::VecDeque;

pub const G: f64 = 9.81;
pub const DX: f64 = 10.0;   // metres, synthetic coordinates
pub const DT: f64 = 0.35;   // seconds, synthetic timescale
pub const HORIZON: usize = 180;

#[derive(Clone, Copy, Debug)]
pub struct Event {
    pub source: usize,
    pub delay: usize,
    pub gain: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Terrain { Flat, Bay, Asymmetric, Closed }
#[derive(Clone)]
pub struct Fixture {
    pub width: usize,
    pub height: usize,
    pub depths: Vec<f64>,
    pub open: Vec<bool>,
    pub edges: Vec<(usize,usize,f64)>,
    pub adj: Vec<Vec<(usize,f64)>>,
    pub mirror: Vec<usize>,
}
impl Fixture {
    pub fn new(width:usize,height:usize,terrain:Terrain)->Self{
        assert!(width>=48&&height>=24&&height%2==0);
        let n=width*height;
        let mut open=vec![true;n];let mut depths=vec![8.0;n];
        for y in 0..height{for x in 0..width{
            let p=y*width+x;
            if terrain!=Terrain::Flat{
                depths[p]=if x<26{8.0}else if x<34{5.0}else{3.0};
                // An artificial reflecting breakwater with a centered aperture.
                let inside=y>=height/2-4&&y<height/2+4;
                if x==26&&(!inside||terrain==Terrain::Closed){open[p]=false;}
                // A symmetric rectangular island; arbitrary artificial geometry.
                if (36..39).contains(&x)&&y>=height/2-2&&y<height/2+2{open[p]=false;}
                if terrain==Terrain::Asymmetric&&(30..34).contains(&x)&&(5..10).contains(&y){
                    // No changed topology required: a shallow, non-mirror material patch.
                    depths[p]=1.5;
                }
            }
            if !open[p]{depths[p]=0.;}
        }}
        let mut edges=vec![]; let mut adj=vec![vec![];n];
        for y in 0..height{for x in 0..width{
            let p=y*width+x;if !open[p]{continue}
            for q in [if x+1<width{Some(y*width+x+1)}else{None},
                      if y+1<height{Some((y+1)*width+x)}else{None}].into_iter().flatten(){
                if !open[q]{continue}
                let d=2.*depths[p]*depths[q]/(depths[p]+depths[q]);
                let w=(DT/DX).powi(2)*G*d;
                edges.push((p,q,w));
                adj[p].push((q,w));adj[q].push((p,w));
            }
        }}
        let mirror=(0..n).map(|p|(height-1-p/width)*width+p%width).collect();
        let f=Self{width,height,depths,open,edges,adj,mirror};
        assert!(f.cfl_bound()<4.0);
        f
    }
    pub fn n(&self)->usize{self.width*self.height}
    pub fn p(&self,x:usize,y:usize)->usize{y*self.width+x}
    pub fn cfl_bound(&self)->f64{2.*self.adj.iter().map(|e|e.iter().map(|x|x.1).sum::<f64>()).fold(0.,f64::max)}
    pub fn mirror_valid(&self)->bool{
        self.adj.iter().enumerate().all(|(p,es)|self.open[p]==self.open[self.mirror[p]]&&
            self.adj[self.mirror[p]].len()==es.len()&&
            es.iter().all(|&(q,w)|self.adj[self.mirror[p]].iter().any(|&(r,v)|r==self.mirror[q]&&v.to_bits()==w.to_bits())))
    }
    pub fn sources(&self)->Vec<usize>{
        let mut s=vec![];
        for y in [5,10,self.height/2-3,self.height/2-1]{
            for x in [10,18]{let p=self.p(x,y);s.push(p);s.push(self.mirror[p]);}
        }
        s
    }
    pub fn receivers(&self)->Vec<usize>{
        let mut r=vec![];for y in [self.height/2-4,self.height/2-1]{
            let p=self.p(43,y);r.push(p);r.push(self.mirror[p]);
        }r
    }
    pub fn lap(&self,u:&[f64],out:&mut[f64]){
        for (p,edges) in self.adj.iter().enumerate(){
            out[p]=edges.iter().map(|&(q,w)|w*(u[q]-u[p])).sum();
        }
    }
    pub fn distance(&self,start:usize)->Vec<usize>{
        let mut d=vec![usize::MAX;self.n()];d[start]=0;
        let mut q=VecDeque::from([start]);
        while let Some(p)=q.pop_front(){
            for &(v,_) in &self.adj[p]{if d[v]==usize::MAX{d[v]=d[p]+1;q.push_back(v);}}
        }d
    }
    /// Independent direct reference. First observation at t=0 immediately
    /// follows the first source injection; observations are t-major.
    pub fn direct(&self,e:&[Event],r:&[usize],h:usize)->Vec<f64>{
        assert!(e.iter().all(|v|v.source<self.n()&&self.open[v.source]&&v.delay<h&&v.gain.is_finite()));
        assert!(r.iter().all(|&v|v<self.n()&&self.open[v]));
        let mut by=vec![vec![];h];for &v in e{by[v.delay].push(v);}
        let mut old=vec![0.;self.n()];let mut u=old.clone();let mut next=old.clone();let mut l=old.clone();
        let mut out=Vec::with_capacity(h*r.len());
        for row in by{
            self.lap(&u,&mut l);
            for p in 0..self.n(){next[p]=2.*u[p]-old[p]+l[p];}
            for x in row{next[x.source]+=x.gain;}
            for &p in r{assert!(next[p].is_finite());out.push(next[p]);}
            std::mem::swap(&mut old,&mut u);std::mem::swap(&mut u,&mut next);
        }out
    }
    /// Boundary and uniform-depth discrete analytic mode check. The field
    /// is constant in y, with cell-centered x mode. No real observations.
    pub fn analytic_mode(&self,k:usize,steps:usize)->f64{
        assert!(self.open.iter().all(|&x|x)&&self.depths.iter().all(|&x|x==8.));
        let w=(DT/DX).powi(2)*G*8.0;
        let theta=std::f64::consts::PI*k as f64/self.width as f64;
        let lambda=2.*w*(1.-theta.cos());
        let om=(1.-lambda/2.).acos();
        let mode:Vec<_>=(0..self.n()).map(|p|(theta*((p%self.width)as f64+0.5)).cos()).collect();
        let mut u=mode.clone();let mut old:Vec<_>=mode.iter().map(|&v|v*om.cos()).collect();
        let mut next=vec![0.;self.n()];let mut l=next.clone();
        let mut err=0_f64;
        for t in 1..=steps{
            self.lap(&u,&mut l);
            for p in 0..self.n(){
                next[p]=2.*u[p]-old[p]+l[p];
                err=err.max((next[p]-mode[p]*(om*t as f64).cos()).abs());
            }
            std::mem::swap(&mut old,&mut u);std::mem::swap(&mut u,&mut next);
        }err
    }
}
/// Each scenario has independently varied impulses (source, delay, gain).
/// Gain values are synthetic metres injected per step; not a fitted earthquake
/// source history or dimensional energy source. No observed data are used.
pub fn scenarios(s:&[usize],count:usize)->Vec<Vec<Event>>{
    assert!(!s.is_empty());
    let mut out=vec![];
    for k in 0..count{
        let mut e=vec![];
        for i in 0..(2+k%3){
            let p=s[(k*7+i*3)%s.len()];
            let sign=if (k+i)%3==0{-1.}else{1.};
            let a=sign*(0.001+0.0002*((k+i)%7)as f64);
            let d=(k*3+i*11)%30;
            for j in 0..9{
                let z=(j as f64-4.)/1.8;
                let gain=a*(1.-z*z)*(-0.5*z*z).exp();
                e.push(Event{source:p,delay:d+j,gain});
            }
        }
        out.push(e);
    }
    out
}
pub fn max_error(a:&[f64],b:&[f64])->f64{
    assert_eq!(a.len(),b.len());
    a.iter().zip(b).map(|(&x,&y)|{assert!(x.is_finite()&&y.is_finite());(x-y).abs()}).fold(0.,f64::max)
}
pub fn peak(a:&[f64])->f64{a.iter().map(|x|x.abs()).fold(0.,f64::max)}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn flat_analytic_modes(){
        let m=Fixture::new(56,36,Terrain::Flat);
        for k in [2,7,19]{assert!(m.analytic_mode(k,100)<1e-11)}
    }
    #[test]fn source_response_support(){
        let m=Fixture::new(56,36,Terrain::Bay);
        let p=m.sources()[0];let r=m.receivers();
        let a=m.direct(&[Event{source:p,delay:0,gain:1.}],&r,HORIZON);
        let d=m.distance(p);
        for (i,&q) in r.iter().enumerate(){for t in 0..d[q].min(HORIZON){assert_eq!(a[t*r.len()+i],0.)}}
        assert!(peak(&a)>0.);
    }
    #[test]fn obstructed_and_nonsymmetric(){
        let closed=Fixture::new(56,36,Terrain::Closed);
        let s=closed.sources();let r=closed.receivers();
        let a=closed.direct(&scenarios(&s,1)[0],&r,HORIZON);
        assert!(a.iter().all(|&x|x==0.));
        assert!(!Fixture::new(56,36,Terrain::Asymmetric).mirror_valid());
        assert!(Fixture::new(56,36,Terrain::Bay).mirror_valid());
    }
    #[test]fn superposition(){
        let m=Fixture::new(56,36,Terrain::Bay);
        let s=m.sources();let r=m.receivers();let e=scenarios(&s,2);
        let a=m.direct(&e[0],&r,HORIZON);let b=m.direct(&e[1],&r,HORIZON);
        let c:Vec<_>=e[0].iter().chain(&e[1]).copied().collect();
        let expected:Vec<_>=a.iter().zip(&b).map(|(&x,&y)|x+y).collect();
        assert!(max_error(&m.direct(&c,&r,HORIZON),&expected)<1e-12);
    }
}
