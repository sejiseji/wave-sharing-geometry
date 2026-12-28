use wsg_core::{Model, Event, Strategy};

// Independent exact dyadic-matrix oracle: Q numerator over 512 when
// edge weights are integers / 8 and beta is either 0 or 1/8.
// G_t numerator is over 512^t. Tiny fixtures/horizons fit i128.
const DEN: i128 = 512;
type Edges = Vec<(usize,usize,f64)>;
fn mul(a: &[Vec<i128>], b: &[Vec<i128>]) -> Vec<Vec<i128>> {
    let n = a.len();
    (0..n).map(|i|(0..n).map(|j|(0..n).map(|k|a[i][k]*b[k][j]).sum()).collect()).collect()
}
fn exact_impulses(n:usize, edges:&[(usize,usize,f64)], beta:f64, h:usize) -> Vec<Vec<Vec<i128>>> {
    let mut a=vec![vec![0i128;n];n];
    for &(i,j,w) in edges {let x=(w*8.) as i128;assert_eq!(x as f64,w*8.);a[i][j]+=x;a[j][i]+=x;a[i][i]-=x;a[j][j]-=x;}
    let a2=mul(&a,&a);
    let id:Vec<Vec<i128>>=(0..n).map(|i|(0..n).map(|j|i128::from(i==j)).collect()).collect();
    assert!(beta==0. || beta==0.125);
    let q:Vec<Vec<i128>>=(0..n).map(|i|(0..n).map(|j|2*DEN*id[i][j]+64*a[i][j]-(if beta==0. {0}else{a2[i][j]})).collect()).collect();
    let mut g=vec![id]; if h>1 {g.push(q.clone());}
    for t in 2..h {let p=mul(&q,&g[t-1]); g.push((0..n).map(|i|(0..n).map(|j|p[i][j]-DEN*DEN*g[t-2][i][j]).collect()).collect());}
    g
}
fn exact_query(g:&[Vec<Vec<i128>>],r:&[usize],events:&[Event]) -> Vec<f64> {
    let mut out=vec![];
    for t in 0..g.len(){for &j in r {
        let mut p=0i128;
        for e in events {if e.delay<=t {
            let gn=(8.*e.gain) as i128;assert_eq!(gn as f64,8.*e.gain);
            p+=g[t-e.delay][j][e.source]*DEN.pow(e.delay as u32)*gn;
        }} out.push(p as f64/(DEN.pow(t as u32)*8) as f64);
    }} out
}
fn independent_distance(n:usize,edges:&[(usize,usize,f64)])->Vec<Vec<usize>> {
    let mut d=vec![vec![n+1;n];n];for i in 0..n{d[i][i]=0;}
    for &(i,j,w) in edges{if w>0.{d[i][j]=1;d[j][i]=1;}}
    for k in 0..n{for i in 0..n{for j in 0..n{d[i][j]=d[i][j].min(d[i][k]+d[k][j]);}}}d
}
fn assert_close(got:&[f64],want:&[f64]) {
    assert_eq!(got.len(),want.len());
    for (i,(&a,&b)) in got.iter().zip(want).enumerate(){assert!(a.is_finite()&&(a-b).abs()<=1e-12+1e-12*b.abs(),"row {i}: {a} != {b}");}
}
fn ring(n:usize)->Edges{(0..n).map(|i|(i,(i+1)%n,0.125)).collect()}
fn asym()->Edges{vec![(0,1,0.125),(1,2,0.25),(2,3,0.125),(1,4,0.125),(4,5,0.25)]}
fn methods()->[Strategy;6]{[Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]}

#[test]
fn exact_rational_multi_strategy() {
    let e=[Event{source:0,delay:0,gain:0.5},Event{source:4,delay:3,gain:-0.75},Event{source:6,delay:1,gain:1.0},Event{source:0,delay:2,gain:0.25}];
    let (s,r)=([6,4,0],[4,0,6,2,5,1,3]);
    for beta in [0.0,0.125]{
        let edges=asym();let h=9;let model=Model::new(7,&edges,beta).unwrap();
        let g=exact_impulses(7,&edges,beta,h);let d=independent_distance(7,&edges);let radius=if beta>0.{2}else{1};let expected=exact_query(&g,&r,&e);
        for strategy in methods(){
            let p=model.prepare(&s,&r,h,&[],strategy,1<<20,10).unwrap();
            assert_close(&p.query(&model,&e).unwrap(),&expected);
            assert_eq!(p.query(&model,&[]).unwrap(),vec![0.;h*r.len()]);
        }
        // Independently calculated all pair impulse responses, including diagonal t=0.
        let all:Vec<_>=(0..7).collect();
        let p=model.prepare(&all,&all,h,&[],Strategy::Composed,1<<20,10).unwrap();
        for i in 0..7 {let event=[Event{source:i,delay:0,gain:1.0}];
            let got=p.query(&model,&event).unwrap();assert_close(&got,&exact_query(&g,&all,&event));
            for j in 0..7 {assert_eq!(got[j],if i==j{1.}else{0.});for t in 0..h {if d[i][j]>7||radius*t<d[i][j]{assert_eq!(got[t*7+j],0.);}}}
        }
    }
}

#[test]
fn cyclic_generator_closure() {
    let n=8; let e=ring(n);let m=Model::new(n,&e,0.).unwrap();
    let all:Vec<_>=(0..n).collect();let gen:Vec<_>=(0..n).map(|i|(i+1)%n).collect();
    let p=m.prepare(&all,&all,9,&[gen],Strategy::Composed,1<<20,20).unwrap();
    let stats=p.stats();
    // Orbit closure by rotation + reciprocity: 5 circular distances (0..4).
    assert_eq!(stats.representative_pairs,5);assert_eq!(stats.solves,1);
    // Neither rotation by 2 nor by 3 alone is declared the 1-step
    // generator. Their generated group nevertheless contains rotation by 1.
    let combined=[(0..n).map(|i|(i+2)%n).collect(),(0..n).map(|i|(i+3)%n).collect()];
    let p2=m.prepare(&all,&all,9,&combined,Strategy::Composed,1<<20,20).unwrap();
    assert_eq!(p2.stats().representative_pairs,5);assert_eq!(p2.stats().solves,1);
    let g=exact_impulses(n,&e,0.,9);
    for i in 0..n{let ev=[Event{source:i,delay:0,gain:1.}];assert_close(&p.query(&m,&ev).unwrap(),&exact_query(&g,&all,&ev));assert_close(&p2.query(&m,&ev).unwrap(),&exact_query(&g,&all,&ev));}
}

#[test]
fn invalid_graph_and_automorphism() {
    let e=asym();let m=Model::new(7,&e,0.).unwrap();
    let bad:Vec<_>=vec![1,0,2,3,4,5,6];
    assert!(m.prepare(&[0,1],&[2,3],5,&[bad],Strategy::Composed,1<<20,2).is_err());
    assert!(m.prepare(&[0],&[1],5,&[vec![0;7]],Strategy::Composed,1<<20,2).is_err());
    assert!(m.prepare(&[0],&[1],5,&[vec![0,1]],Strategy::Composed,1<<20,2).is_err());
    assert!(Model::new(2,&[(0,2,0.125)],0.).is_err());
    assert!(Model::new(2,&[(0,1,-0.125)],0.).is_err());
    assert!(Model::new(2,&[(0,1,f64::NAN)],0.).is_err());
    assert!(Model::new(2,&[(0,1,1.0)],-0.125).is_err());
    assert!(Model::new(2,&[(0,1,4.0)],0.).is_err());
    assert!(Model::new(0,&[],0.).is_err());
    assert!(Model::new(2,&[(0,1,0.125),(1,0,0.125)],0.).is_err());
    let mut ring_weighted=ring(8);ring_weighted[0].2=0.25;
    let mw=Model::new(8,&ring_weighted,0.).unwrap();
    let rot:Vec<_>=(0..8).map(|i|(i+1)%8).collect();
    assert!(mw.prepare(&[0],&[1],5,&[rot],Strategy::Composed,1<<20,2).is_err());
}

#[test]
fn zero_strategy_and_exact_support() {
    let m=Model::new(7,&asym(),0.125).unwrap();
    for mode in [Strategy::Direct,Strategy::Zero,Strategy::Auto,Strategy::Composed]{
        let budget=if matches!(mode,Strategy::Composed){1<<20}else{0};
        let p=m.prepare(&[6],&[0,1,3],7,&[],mode,budget,3).unwrap();
        assert_eq!(p.query(&m,&[Event{source:6,delay:0,gain:1.}]).unwrap(),vec![0.;21]);
        if !matches!(mode,Strategy::Direct){assert_eq!(p.stats().solves,0);}
    }
    assert!(m.prepare(&[0],&[0],7,&[],Strategy::Zero,0,3).is_err());
    let p=m.prepare(&[0],&[5],1,&[],Strategy::Zero,0,3).unwrap();
    assert_eq!(p.query(&m,&[Event{source:0,delay:0,gain:1.}]).unwrap(),vec![0.]);
}

#[test]
fn invalid_inputs_and_stale_contract() {
    let m=Model::new(7,&asym(),0.).unwrap();
    let prep=|s:&[usize],r:&[usize],h|m.prepare(s,r,h,&[],Strategy::Composed,1<<20,4);
    for (s,r,h) in [(vec![],vec![1],2),(vec![0],vec![],2),(vec![0,0],vec![1],2),(vec![0],vec![1,1],2),(vec![7],vec![1],2),(vec![0],vec![7],2),(vec![0],vec![1],0)]{assert!(prep(&s,&r,h).is_err());}
    let p=prep(&[0,2],&[3,1],9).unwrap();
    let ev=[Event{source:0,delay:0,gain:1.}];
    let mut e=asym();e.push((0,4,0.125));let m2=Model::new(7,&e,0.).unwrap();
    assert!(p.query(&m2,&ev).is_err());
    assert!(p.query(&Model::new(7,&asym(),0.).unwrap(),&ev).is_err());
    assert_eq!(p.query(&m.clone(),&ev).unwrap(),p.query(&m,&ev).unwrap());
    assert!(p.query(&Model::new(7,&asym(),0.125).unwrap(),&ev).is_err());
    for invalid in [Event{source:1,delay:0,gain:1.},Event{source:0,delay:9,gain:1.},Event{source:0,delay:0,gain:f64::INFINITY},Event{source:0,delay:0,gain:f64::NAN}]{assert!(p.query(&m,&[invalid]).is_err());}
    // Deliberately reversed observer ordering; result is time-major in this order.
    assert_close(&p.query(&m,&ev).unwrap(),&exact_query(&exact_impulses(7,&asym(),0.,9),&[3,1],&ev));
    assert!(m.prepare(&[0],&[1],usize::MAX,&[],Strategy::Direct,0,1).is_err());
    assert!(m.prepare(&[0],&[1],2,&[],Strategy::Auto,0,0).is_err());
}

#[test]
fn extreme_finite_gains_are_rejected() {
    let m=Model::new(7,&asym(),0.).unwrap();
    for mode in methods(){let p=m.prepare(&[0],&[0],5,&[],mode,1<<20,4).unwrap();
        let e=[Event{source:0,delay:0,gain:f64::MAX},Event{source:0,delay:0,gain:f64::MAX}];
        assert!(p.query(&m,&e).is_err(),"accepted nonfinite result");
        assert_eq!(p.query(&m,&[Event{source:0,delay:0,gain:1.}]).unwrap()[0],1.);
    }
}

#[test]
fn logical_budget_boundary() {
    let m=Model::new(7,&asym(),0.).unwrap();let h=9;let s=[0,2,4];let r=[3,1,5];
    let p=m.prepare(&s,&r,h,&[],Strategy::Composed,1<<20,20).unwrap();let b=p.stats().logical_bytes;
    assert!(b>0);assert!(p.stats().retained_capacity_bytes>=b);
    assert!(p.stats().working_bytes_upper_bound>0);
    assert!(m.prepare(&s,&r,h,&[],Strategy::Composed,b,20).is_ok());
    assert!(m.prepare(&s,&r,h,&[],Strategy::Composed,b-1,20).is_err());
    let direct=m.prepare(&s,&r,h,&[],Strategy::Direct,0,1).unwrap();assert_eq!(direct.stats().logical_bytes,0);
    let auto=m.prepare(&s,&r,h,&[],Strategy::Auto,0,20).unwrap();assert_eq!(auto.stats().logical_bytes,0);
}

#[test]
fn resource_contract_and_group_limits() {
    let m=Model::new(7,&asym(),0.).unwrap();let r=[3,1,5];let h=9;let output=h*r.len()*std::mem::size_of::<f64>();
    let direct=m.prepare(&[0,2,4],&r,h,&[],Strategy::Direct,0,1).unwrap();
    let e_count=4;
    assert_eq!(direct.query_workspace_bytes(e_count).unwrap(), output+5*7*std::mem::size_of::<f64>()+e_count*std::mem::size_of::<usize>());
    assert!(direct.query_workspace_bytes(usize::MAX).is_err());
    assert!(direct.stats().working_bytes_upper_bound>=direct.query_workspace_bytes(e_count).unwrap());
    let cache=m.prepare(&[0,2,4],&r,h,&[],Strategy::Composed,1<<20,20).unwrap();
    assert_eq!(cache.query_workspace_bytes(e_count).unwrap(),2*output);
    assert_eq!(cache.stats().cache_build_workspace_bytes_upper_bound,5*7*std::mem::size_of::<f64>());
    let n=wsg_core::MAX_GROUP_SIZE+1;let ring=Model::new(n,&ring(n),0.).unwrap();
    let gen:Vec<_>=(0..n).map(|i|(i+1)%n).collect();
    assert!(ring.prepare(&[0],&[1],2,&[gen],Strategy::Composed,1<<20,2).is_err());
}

#[test]
fn seeded_small_graph_differential() {
    // Independent deterministic graph generation. Include isolated vertices,
    // nonuniform weights and multiple disconnected components; no oracle code
    // from the production implementation is used.
    let n=6;let h=8;let mut seed=0x7265_6c65_6173_6531_u64;
    let mut rand=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);seed>>32};
    let sources=[5,2,0];let receivers=[3,0,4,1,5];let mut comparisons=0;
    for _ in 0..16 {
        let mut es=vec![];
        for i in 0..n{for j in i+1..n{if rand()%3==0{es.push((i,j,if rand()%4==0{0.25}else{0.125}));}}}
        for beta in [0.,0.125] {
            let Ok(m)=Model::new(n,&es,beta) else {continue};
            let g=exact_impulses(n,&es,beta,h);
            let e=[Event{source:0,delay:0,gain:0.125},Event{source:5,delay:3,gain:0.5},Event{source:2,delay:1,gain:-0.25},Event{source:2,delay:1,gain:0.125},Event{source:0,delay:7,gain:0.25}];
            let expect=exact_query(&g,&receivers,&e);
            for mode in methods(){let p=m.prepare(&sources,&receivers,h,&[],mode,1<<20,10).unwrap();
                assert_close(&p.query(&m,&e).unwrap(),&expect);comparisons+=expect.len();
            }
        }
    }
    assert!(comparisons>=16*6*40);println!("{comparisons} seeded differential observations");
}
