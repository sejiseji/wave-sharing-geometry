#[allow(dead_code)]
mod numerical {
    include!("../../review-v0.5-physics/src/main.rs");
    pub fn export(){
        // Small graph embedded in the weighted numerical implementation.
        // Two connected shapes (six vertices plus an isolated vertex).
        for (case,edges) in [
          ("cycle",vec![(0,1,1./8.),(1,2,1./4.),(2,3,1./8.),(3,4,1./8.),(4,5,1./4.),(5,0,1./8.)]),
          ("asym",vec![(0,1,1./8.),(1,2,1./4.),(1,3,1./16.),(3,4,1./8.),(4,5,1./4.)])
        ]{
          for gamma in [0.,1./8.]{
            let mut m=Graph{open:vec![false;N],adj:vec![vec![];N],gamma};
            for p in 0..7 {m.open[p]=true;}
            for &(a,b,w) in &edges {m.adj[a].push((b,w));m.adj[b].push((a,w));}
            assert!(m.certify().is_ok());
            let rr=(0..7).collect::<Vec<_>>();
            for s in 0..7{
              let d=m.distances(s);
              let f=impulse(&m,s,&rr,12);
              for t in 0..12{for r in 0..7{
                 println!("{case}\t{gamma}\t{s}\t{r}\t{t}\t{}\t{:.17e}",m.lower(d[r],12),f[t*7+r]);
              }}
            }
            let out=run(&m,&[Event{source:0,time:2,gain:0.5},Event{source:4,time:5,gain:-0.75},Event{source:6,time:0,gain:1.0}],&rr,12);
            for t in 0..12{for r in 0..7{
               println!("{case}\t{gamma}\t7\t{r}\t{t}\t0\t{:.17e}",out[t*7+r]);
            }}
          }
        }
    }
}
fn main(){
    println!("case\tgamma\tsource\treceiver\ttime\tstart\tvalue");
    numerical::export();
}
