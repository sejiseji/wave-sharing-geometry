// A synthetic ring: no physical units or disaster interpretation.
use wsg_core::{Event, Model, Strategy};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let n = 12;
    let edges: Vec<_> = (0..n).map(|i| (i, (i+1)%n, 0.125)).collect();
    let rotation = (0..n).map(|i| (i+1)%n).collect::<Vec<_>>();
    let reflection = (0..n).map(|i| (n-i)%n).collect::<Vec<_>>();
    let automorphisms = vec![rotation,reflection];
    let model = Model::new(n, &edges, 0.0)?;
    let sources = (0..n).collect::<Vec<_>>();
    let receivers = vec![0,3,6,9];
    let h = 48;
    let events = [
        Event { source: 1, delay: 0, gain: 1.0 },
        Event { source: 7, delay: 4, gain: -0.25 },
        Event { source: 3, delay: 13, gain: 0.5 },
    ];
    let direct = model.prepare(&sources, &receivers, h, &automorphisms,
        Strategy::Direct, 0, 1)?;
    let composed = model.prepare(&sources, &receivers, h, &automorphisms,
        Strategy::Composed, 1_000_000, 50)?;
    let a = direct.query(&model, &events)?;
    let b = composed.query(&model, &events)?;
    assert_eq!(a.len(), h*receivers.len());
    assert_eq!(a.len(), b.len());
    let err = a.iter().zip(&b).map(|(a,b)|(a-b).abs()).fold(0.0_f64,f64::max);
    assert!(err < 1e-12);
    let s = composed.stats();
    println!("CQWS fixed synthetic ring: {} vertices, {} sources, {} receivers, {} ticks", n,sources.len(),receivers.len(),h);
    println!("forward solves: {}; representative pairs: {}; logical cache bytes: {}",s.solves,s.representative_pairs,s.logical_bytes);
    println!("max observation error vs direct: {err:.4e}");
    println!("time\treceiver_id\tdirect\tCQWS");
    for t in 0..12 {
        for (j,r) in receivers.iter().enumerate() {
            println!("{t}\t{r}\t{:.12e}\t{:.12e}",a[t*receivers.len()+j],b[t*receivers.len()+j]);
        }
    }
    Ok(())
}
