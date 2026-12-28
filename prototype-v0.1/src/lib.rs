//! Exact, finite, causal delayed sharing. No claim about general physical waves.
use std::collections::{BTreeSet, BTreeMap};
pub type Result<T> = std::result::Result<T, &'static str>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Factor {
    pub onset: i64,
    /// All alternative histories for one explicitly shared label.
    pub traces: Vec<Vec<i32>>,
    pub selected: usize,
}
impl Factor {
    fn check(&self) -> Result<()> {
        if self.onset < 0 || self.traces.is_empty() || self.selected >= self.traces.len() ||
            self.traces[0].is_empty() || self.traces.iter().any(|s|s.len()!=self.traces[0].len()) {
            return Err("invalid finite factor");
        }
        Ok(())
    }
    fn at(&self, t: i64) -> i64 {
        t.checked_sub(self.onset).and_then(|i|usize::try_from(i).ok())
            .and_then(|i|self.traces[self.selected].get(i)).copied().unwrap_or(0) as i64
    }
    fn bits(&self) -> u32 { usize::BITS - (self.traces.len()-1).leading_zeros() }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Path {
    pub delay: u32, // time ticks, never negative
    pub gain: i32, // signed amplitude in integer units
}
impl Path {
    pub fn serial(self, after: Path) -> Result<Path> {
        Ok(Path {delay:self.delay.checked_add(after.delay).ok_or("delay overflow")?,
                 gain:self.gain.checked_mul(after.gain).ok_or("gain overflow")?})
    }
    fn read(self, f: &Factor, t: i64) -> Result<i64> {
        let v=t.checked_sub(self.delay as i64).map(|v|f.at(v)).unwrap_or(0);
        v.checked_mul(self.gain as i64).ok_or("amplitude overflow")
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Branch {
    pub id: u32, // stable provenance, distinct paths can have equal delay and gain
    pub site: usize,
    pub factor: usize,
    pub path: Path,
}
#[derive(Clone, Debug)]
pub struct Model {
    pos: Vec<i32>, // fixed 1-D site coordinates
    factors: Vec<Factor>,
    branches: Vec<Branch>,
    by_site: Vec<Vec<usize>>,
}
impl Model {
    pub fn new(pos:Vec<i32>, factors:Vec<Factor>, branches:Vec<Branch>) -> Result<Self> {
        if pos.is_empty() {return Err("empty site set")}
        for f in &factors { f.check()?; }
        let mut ids=BTreeSet::new(); let mut by_site=vec![Vec::new();pos.len()];
        for (i,b) in branches.iter().enumerate(){
            if b.site>=pos.len()||b.factor>=factors.len()||b.path.gain==0||!ids.insert(b.id) {
                return Err("invalid/duplicate branch");
            }
            by_site[b.site].push(i);
        }
        Ok(Self{pos,factors,branches,by_site})
    }
    pub fn positions(&self)->&[i32]{&self.pos}
    pub fn factors(&self)->&[Factor]{&self.factors}
    pub fn branches(&self)->&[Branch]{&self.branches}
    pub fn set_label(&mut self, id:usize, label:usize)->Result<()> {
        let f=self.factors.get_mut(id).ok_or("unknown factor")?;
        if label>=f.traces.len(){return Err("unknown label")} f.selected=label; Ok(())
    }
    pub fn observe(&self,site:usize,t:i64)->Result<i64>{
        self.by_site.get(site).ok_or("unknown site")?.iter().try_fold(0i64,|sum,&i|{
            let b=self.branches[i];sum.checked_add(b.path.read(&self.factors[b.factor],t)?).ok_or("sum overflow")
        })
    }
    /// Spatial restriction retains factor identities and all source histories;
    /// it does not alter the propagation rule of surviving bindings.
    pub fn restrict(&self,keep:&BTreeSet<usize>)->Result<Self>{
        if keep.iter().any(|s|*s>=self.pos.len()){return Err("unknown site")}
        Self::new(self.pos.clone(),self.factors.clone(),self.branches.iter().copied().filter(|b|keep.contains(&b.site)).collect())
    }
    /// Independent split: same current state initially, future labels differ.
    /// Branch identifiers, delays, and gains are invariant.
    pub fn split(&self,id:usize,selected_branches:&BTreeSet<u32>)->Result<(Self,usize)>{
        let f=self.factors.get(id).ok_or("unknown factor")?;
        let eligible:BTreeSet<_>=self.branches.iter().filter(|b| b.factor==id).map(|b|b.id).collect();
        if selected_branches.is_empty()||!selected_branches.is_subset(&eligible)||selected_branches.len()==eligible.len(){return Err("not a proper branch partition")}
        let mut factors=self.factors.clone(); let new_id=factors.len();factors.push(f.clone());
        let mut branches=self.branches.clone();for b in &mut branches{if selected_branches.contains(&b.id){b.factor=new_id}}
        Ok((Self::new(self.pos.clone(),factors,branches)?,new_id))
    }
    /// Explicit diagonal synchronization. Same finite codebook and selected
    /// label are required; no automatic equivalence from matching samples.
    /// Independent future label pairs are intentionally no longer permitted.
    pub fn synchronize(&self,keep:usize,remove:usize)->Result<Self>{
        if keep==remove || self.factors.get(keep)!=self.factors.get(remove) || keep>=self.factors.len() || remove>=self.factors.len(){return Err("incompatible or unknown factors")}
        let mut factors=self.factors.clone();factors.remove(remove);
        let mut branches=self.branches.clone();for b in &mut branches{
            if b.factor==remove{b.factor=keep} if b.factor>remove{b.factor-=1}
        }
        Self::new(self.pos.clone(),factors,branches)
    }
    /// Geometry is a declared cost, not elapsed time, energy, or entropy.
    /// x width: 1D convex-hull extent, exact integer distance x storage bits.
    /// xt diameter: L1 metric on (x,delay), reference speed = v_ref units/tick.
    pub fn costs(&self,v_ref:u32)->(u128,u128){
        let mut groups:BTreeMap<usize,Vec<&Branch>>=BTreeMap::new();
        for b in &self.branches {groups.entry(b.factor).or_default().push(b);}
        let mut gx=0u128;let mut gxt=0u128;
        for (id, bs) in groups{
            let bit=self.factors[id].bits() as u128;
            let (mut lo,mut hi)=(i64::MAX,i64::MIN);
            let (mut pmin,mut pmax,mut mmin,mut mmax)=(i128::MAX,i128::MIN,i128::MAX,i128::MIN);
            for b in bs{
                let x=self.pos[b.site] as i64;lo=lo.min(x);hi=hi.max(x);
                let t=b.path.delay as i128 * v_ref as i128;
                let p=x as i128+t;let m=x as i128-t;
                pmin=pmin.min(p);pmax=pmax.max(p);mmin=mmin.min(m);mmax=mmax.max(m);
            }
            gx+=(hi-lo) as u128*bit;gxt+=(pmax-pmin).max(mmax-mmin) as u128*bit;
        }
        (gx,gxt)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn two()->Model{Model::new(vec![0,3],vec![Factor{onset:0,traces:vec![vec![0,1,2,3],vec![0,-1,-2,-3]],selected:0}],vec![
        Branch{id:0,site:0,factor:0,path:Path{delay:0,gain:1}},Branch{id:1,site:1,factor:0,path:Path{delay:3,gain:1}}]).unwrap()}
    #[test]fn causal(){let m=two();for t in -100..3{assert_eq!(m.observe(1,t).unwrap(),0)}assert_eq!(m.observe(1,5).unwrap(),2);}
    #[test]fn phase_shift(){let m=two();for t in -4..12{assert_eq!(m.observe(0,t).unwrap(),m.observe(1,t+3).unwrap());}}
    #[test]fn serial(){let a=Path{delay:2,gain:-2};let b=Path{delay:4,gain:3};let c=Path{delay:1,gain:-1};assert_eq!(a.serial(b).unwrap().serial(c).unwrap(),a.serial(b.serial(c).unwrap()).unwrap());assert_eq!(a.serial(b).unwrap(),Path{delay:6,gain:-6});}
    #[test]fn restrict_cost(){let m=two();let r=m.restrict(&BTreeSet::from([1])).unwrap();for t in -4..12{assert_eq!(m.observe(1,t),r.observe(1,t))}assert_eq!(m.costs(1),(3,6));assert_eq!(r.costs(1),(0,0))}
    #[test]fn split_and_sync(){let m=two();let (mut s,j)=m.split(0,&BTreeSet::from([1])).unwrap();for x in 0..2{for t in -4..12{assert_eq!(m.observe(x,t),s.observe(x,t));}}assert_eq!(s.costs(1),(0,0));assert_eq!(s.synchronize(0,j).unwrap().branches(),m.branches());s.set_label(j,1).unwrap();assert_eq!(s.observe(0,2).unwrap(),2);assert_eq!(s.observe(1,5).unwrap(),-2);assert!(s.synchronize(0,j).is_err());}
    #[test]fn interference(){let m=Model::new(vec![0],vec![Factor{onset:2,traces:vec![vec![4,5,6]],selected:0}],vec![Branch{id:0,site:0,factor:0,path:Path{delay:1,gain:1}},Branch{id:1,site:0,factor:0,path:Path{delay:2,gain:-1}}]).unwrap();assert_eq!((0..8).map(|t|m.observe(0,t).unwrap()).collect::<Vec<_>>(),vec![0,0,0,4,1,1,-6,0]);}
    #[test]fn invalid(){let m=two();let mut b=m.branches().to_vec();b[1].id=0;assert!(Model::new(m.positions().to_vec(),m.factors().to_vec(),b).is_err());assert!(m.split(0,&BTreeSet::from([0,1])).is_err());assert!(Path{delay:u32::MAX,gain:1}.serial(Path{delay:1,gain:1}).is_err());}
    #[test]fn causal_zero_extreme(){let m=two();assert_eq!(m.observe(1,i64::MIN).unwrap(),0);assert_eq!(m.observe(0,i64::MAX).unwrap(),0);}
    #[test]fn exact_discrete_wave(){
        // Two traveling waves on an infinite, uniform 1D lattice, c = dx/dt.
        // Temporarily consider a finite observed region; no reflect BC imposed.
        let n=32usize;let factors=vec![Factor{onset:0,traces:vec![(0..80).map(|i|(i*i%13)-6).collect()],selected:0},Factor{onset:0,traces:vec![(0..80).map(|i|(i*3%11)-5).collect()],selected:0}];
        let branches=(0..n).flat_map(|x|[Branch{id:2*x as u32,site:x,factor:0,path:Path{delay:x as u32,gain:1}},Branch{id:2*x as u32+1,site:x,factor:1,path:Path{delay:(n-1-x) as u32,gain:1}}]).collect();
        let m=Model::new((0..n as i32).collect(),factors,branches).unwrap();
        for x in 1..n-1{for t in -4..95{assert_eq!(m.observe(x,t+1).unwrap()+m.observe(x,t-1).unwrap(),m.observe(x-1,t).unwrap()+m.observe(x+1,t).unwrap())}}
    }
}
