// Fictional game signal rules, dimensionless; not a physical acoustics model.
use wsg_core::{Event, Model, Strategy};

const W:usize=16;
const H:usize=9;
fn pt(x:usize,y:usize)->usize{y*W+x}
fn graph(door_open:bool)->Result<Model,wsg_core::Error>{
    let mut edges=Vec::new();
    for y in 0..H{for x in 0..W{
        let u=pt(x,y);
        if x+1<W && (x!=7 || (door_open && y==4)){
            edges.push((u,pt(x+1,y),0.12));
        }
        if y+1<H {edges.push((u,pt(x,y+1),0.12));}
    }}
    Model::new(W*H,&edges,0.)
}
fn main()->Result<(),Box<dyn std::error::Error>>{
    let door_open=match std::env::args().nth(1).as_deref(){
        None|Some("open")=>true,Some("closed")=>false,
        _=>{eprintln!("Usage: hide_and_seek [open|closed]");std::process::exit(2)}
    };
    let model=graph(door_open)?;
    let src=[pt(2,4),pt(4,2)];
    let recv=[pt(12,4),pt(12,2),pt(3,5)];
    let horizon=70;
    let mirror=(0..W*H).map(|i|pt(i%W,H-1-i/W)).collect::<Vec<_>>();
    // Valid on either door configuration, even when declared queries are asymmetric.
    let cache=model.prepare(&src,&recv,horizon,&[mirror],Strategy::Composed,100_000,50)?;
    let e=[Event{source:src[0],delay:0,gain:1.},Event{source:src[1],delay:14,gain:0.3}];
    let o=cache.query(&model,&e)?;
    let d=model.direct(&src,&recv,horizon,&e)?;
    assert_eq!(o.len(),d.len());
    let max_error=o.iter().zip(&d).map(|(a,b)|(a-b).abs()).fold(0.0f64,f64::max);
    assert!(max_error<1e-12);
    if !door_open { for t in 0..horizon{assert_eq!(o[t*recv.len()],0.);assert_eq!(o[t*recv.len()+1],0.);} }
    println!("Fictional signal puzzle — {} passage; sparse listener points",if door_open{"open"}else{"closed"});
    println!("listener\tpeak_signal\tfirst_game_detection_tick");
    for (i,r) in recv.iter().enumerate(){
        let peak=(0..horizon).map(|t|o[t*recv.len()+i].abs()).fold(0.0f64,f64::max);
        // An arbitrary gameplay threshold, not the causal support bound or an audibility measurement.
        let first=(0..horizon).find(|&t|o[t*recv.len()+i].abs()>0.005);
        println!("({}, {})\t{peak:.8}\t{}",r%W,r/W,first.map(|t|t.to_string()).unwrap_or_else(||"none".into()));
    }
    // Geometry changes require a new prepared contract; never reuse stale responses.
    assert!(cache.query(&graph(!door_open)?,&e).is_err());
    println!("verified direct comparison and stale-door rejection; max_error={max_error:.4e}");
    Ok(())
}
