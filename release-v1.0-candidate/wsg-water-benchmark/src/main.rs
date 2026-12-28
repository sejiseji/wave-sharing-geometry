use wsg_water_benchmark::*;
fn main(){
    println!("terrain,cfl_bound,mirror,sources,receivers,scenarios,peak_synthetic_height_m");
    for terrain in [Terrain::Flat,Terrain::Bay,Terrain::Asymmetric,Terrain::Closed]{
        let m=Fixture::new(56,36,terrain);let s=m.sources();let r=m.receivers();
        let p=scenarios(&s,8).iter().map(|e|peak(&m.direct(e,&r,HORIZON))).fold(0.,f64::max);
        println!("{:?},{:.9},{},{},{},{},{:.12e}",terrain,m.cfl_bound(),m.mirror_valid(),s.len(),r.len(),8,p);
    }
}
