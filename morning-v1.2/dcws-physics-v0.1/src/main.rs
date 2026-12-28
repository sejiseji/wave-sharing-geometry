// Independent, artificial fixed-geometry scalar wave experiment.
// Not an acoustic/device/real water predictor.
#![forbid(unsafe_code)]
use std::{collections::VecDeque,time::Instant,fs,fmt::Write as _};
const W:usize=96; const L:usize=64; const N:usize=W*L;
const INF:usize=usize::MAX/4;
const C2:f64=0.125;
fn v(x:usize,y:usize)->usize{y*W+x}
type Edge=(usize,usize);
#[derive(Clone,Copy)]
struct Event {source:usize,delay:usize,gain:f64}
#[derive(Clone)]
struct Graph {adj:Vec<Vec<usize>>,changes:Vec<Edge>}
fn graph(changes:&[Edge])->Graph {
    let mut adj=vec![vec![];N];
    let base_open=|x:usize,y:usize,nx:usize| x!=47||nx!=48||((10..=14).contains(&y)||(49..=53).contains(&y));
    for y in 0..L{for x in 0..W{
        let a=v(x,y);
        for (nx,ny) in [(x+1,y),(x,y+1)]{
            if nx>=W||ny>=L{continue}
            let b=v(nx,ny);
            // Toggled edges represent artificial small wall panels.
            let open=base_open(x,y,nx)^changes.contains(&(a,b));
            if open {adj[a].push(b);adj[b].push(a);}
        }
    }}
    for a in &mut adj{a.sort_unstable();assert!(a.len()<=4);}
    Graph{adj,changes:changes.to_vec()}
}
fn endpoints()->(Vec<usize>,Vec<usize>) {
    // Four regional clusters, nearby S/R pairs ensure actual nonzero outputs.
    let mut s=vec![];let mut r=vec![];
    for (x,y) in [(12,12),(37,9),(50,9),(78,45)] {
        for (dx,dy) in [(0,0),(2,5),(6,1),(7,7)] {s.push(v(x+dx,y+dy));}
        for (dx,dy) in [(1,2),(5,4),(8,6)] {r.push(v(x+dx,y+dy));}
    }
    (s,r)
}
fn variants()->Vec<Vec<Edge>>{
    // Six one-panel modifications and two wider panels; fixed in each trial.
    vec![vec![(v(47,12),v(48,12))],vec![(v(47,28),v(48,28))],vec![(v(47,51),v(48,51))],
         vec![(v(47,2),v(48,2))],vec![(v(47,61),v(48,61))],vec![(v(47,39),v(48,39))],
         (26..=29).map(|y|(v(47,y),v(48,y))).collect(),
         (49..=53).map(|y|(v(47,y),v(48,y))).collect()]
}
fn bfs(g:&Graph,source:usize,h:usize)->Vec<usize> {
    let mut d=vec![INF;N];let mut q=VecDeque::new();d[source]=0;q.push_back(source);
    while let Some(a)=q.pop_front(){if d[a]+1>=h{continue}for &b in &g.adj[a]{if d[b]==INF{d[b]=d[a]+1;q.push_back(b);}}}
    d
}
struct Dist {s:Vec<Vec<usize>>,r:Vec<Vec<usize>>}
fn distances(g:&Graph,s:&[usize],r:&[usize],h:usize)->Dist{
    Dist{s:s.iter().map(|&x|bfs(g,x,h)).collect(),r:r.iter().map(|&x|bfs(g,x,h)).collect()}
}
// Event-delay-aware multi-source distance, only to finite horizon.
// Buckets give O(vertices+edges+events) work for reachable subgraph.
fn multi(g:&Graph,seeds:&[(usize,usize)],h:usize)->Vec<usize>{
    let mut dist=vec![INF;N];let mut buckets=vec![vec![];h];
    for &(x,t) in seeds{if t<h&&t<dist[x]{dist[x]=t;buckets[t].push(x);}}
    for t in 0..h{
        let nodes=std::mem::take(&mut buckets[t]);
        if t+1>=h{continue}
        for x in nodes{if dist[x]!=t{continue}for &y in &g.adj[x]{
            if t+1<dist[y]{dist[y]=t+1;buckets[t+1].push(y);}
        }}
    }dist
}
fn dmin(dst:&mut [usize],src:&[usize],shift:usize){
    for (a,b) in dst.iter_mut().zip(src){*a=(*a).min(b.saturating_add(shift).min(INF));}
}
// Build active schedule: a cell can matter at time t only if it is reached
// and can still reach some requested observation before the horizon.
fn schedule(early:&[usize],late_dist:&[usize],h:usize)->Vec<Vec<usize>> {
    let mut ticks=vec![vec![];h];
    for (i,(&a,&b)) in early.iter().zip(late_dist).enumerate(){
        if a+b>=h {continue}
        for tick in &mut ticks[a..h-b] {tick.push(i);}
    }
    ticks
}
// Finite-domain direct calculation. It uses independent event forcing, not
// cached responses. If a state outside the reverse cone is no longer updated,
// an active neighbour can never need it at the next step (triangle inequality).
fn run(g:&Graph,early:&[usize],late:&[usize],h:usize,events:&[(usize,usize,f64)],targets:&[usize])->(Vec<f64>,usize){
    let ticks=schedule(early,late,h);
    let mut old=vec![0.;N];let mut curr=vec![0.;N];let mut next=vec![0.;N];
    let mut out=vec![0.;h*targets.len()];
    let mut updates=0usize;
    for t in 0..h{
        if t==0{
            for &(x,d,a) in events{if d==0&&early[x]<=t&&t+late[x]<h {curr[x]+=a;assert!(curr[x].is_finite());}}
        }else{
            for &i in &ticks[t] {
                let u=curr[i];
                // Outside-start values are zero by exact structural support.
                let lap=g.adj[i].iter().fold(0.,|acc,&j|acc+C2*(curr[j]-u));
                next[i]=2.*u-old[i]+lap; assert!(next[i].is_finite());
            }
            updates+=ticks[t].len();
            for &(x,d,a) in events{if d==t&&early[x]<=t&&t+late[x]<h {next[x]+=a;assert!(next[x].is_finite());}}
            std::mem::swap(&mut old,&mut curr);std::mem::swap(&mut curr,&mut next);
        }
        for (j,&r) in targets.iter().enumerate(){
            if early[r]<=t && t+late[r]<h {out[t*targets.len()+j]=curr[r];}
        }
    }
    (out,updates)
}
fn check(a:&[f64],b:&[f64])->f64{
    assert_eq!(a.len(),b.len());
    let mut er:f64=0.;
    for (&x,&y) in a.iter().zip(b) {assert!(x.is_finite()&&y.is_finite());let e=(x-y).abs();assert!(e.is_finite());er=er.max(e);}
    assert!(er<2e-10,"mismatch {er}");
    er
}
// Independent dense direct oracle: no distance/cone pruning; 3-state recurrence.
fn dense(g:&Graph,h:usize,ev:&[(usize,usize,f64)],r:&[usize])->Vec<f64>{
    let mut old=vec![0.;N];let mut cur=vec![0.;N];let mut next=vec![0.;N];
    let mut out=vec![];
    for t in 0..h{
        if t>0{
            for i in 0..N{
                let u=cur[i];let mut lap=0.;
                for &j in &g.adj[i]{lap+=C2*(cur[j]-u);}
                next[i]=2.*u-old[i]+lap;assert!(next[i].is_finite());
            }
            std::mem::swap(&mut old,&mut cur);std::mem::swap(&mut cur,&mut next);
        }
        for &(x,d,a) in ev{if d==t{cur[x]+=a;assert!(cur[x].is_finite());}}
        out.extend(r.iter().map(|&x|cur[x]));
    }out
}
#[derive(Clone,Default)]
struct Row { start:usize, values:Vec<f64> }
impl Row {fn value(&self,t:usize)->f64 {if t<self.start||self.values.is_empty(){0.}else{self.values[t-self.start]}}}
struct Bank {rows:Vec<Row>,nr:usize,h:usize,solves:usize,updates:usize}
impl Bank{
    fn bytes(&self)->usize {self.rows.len()*std::mem::size_of::<Row>()+self.rows.iter().map(|x|x.values.len()*8).sum::<usize>()}
    fn coeff(&self,is:usize,ir:usize,t:usize)->f64 {self.rows[is*self.nr+ir].value(t)}
    fn query(&self,ev:&[Event],base:Option<&Bank>)->Vec<f64>{
        let mut ans=vec![0.;self.h*self.nr];
        for t in 0..self.h{for r in 0..self.nr{
            for e in ev{if e.delay<=t{
                let age=t-e.delay;let row=&self.rows[e.source*self.nr+r];
                let z=if age<row.start {base.map_or(0.,|b|b.coeff(e.source,r,age))}else{row.value(age)};
                ans[t*self.nr+r]+=e.gain*z;
            }}
            assert!(ans[t*self.nr+r].is_finite());
        }}ans
    }
}
// Minimum cardinality vertex cover of bipartite affected-pair graph:
// augmenting paths -> alternating reachability -> cover via Konig theorem.
// A source or reciprocal receiver solve covers every incident requested pair.
fn cover(ns:usize,nr:usize,need:&[bool])->(Vec<usize>,Vec<usize>){
    fn augment(s:usize,nr:usize,need:&[bool],mr:&mut [Option<usize>],seen:&mut [bool])->bool{
        for r in 0..nr{
            if !need[s*nr+r]||seen[r]{continue}
            seen[r]=true;
            if mr[r].is_none()||augment(mr[r].unwrap(),nr,need,mr,seen){mr[r]=Some(s);return true;}
        }false
    }
    let mut mr=vec![None;nr];
    for s in 0..ns{augment(s,nr,need,&mut mr,&mut vec![false;nr]);}
    let mut ms=vec![None;ns];for (r,s) in mr.iter().enumerate(){if let Some(s)=s{ms[*s]=Some(r);}}
    let mut ls=vec![false;ns];let mut lr=vec![false;nr];let mut q=VecDeque::new();
    for s in 0..ns{if ms[s].is_none(){ls[s]=true;q.push_back(s);}}
    while let Some(s)=q.pop_front(){
        for r in 0..nr{
            if !need[s*nr+r]||ms[s]==Some(r)||lr[r]{continue}
            lr[r]=true;if let Some(j)=mr[r]{if !ls[j]{ls[j]=true;q.push_back(j);}}
        }
    }
    let sc=(0..ns).filter(|&i|!ls[i]).collect::<Vec<_>>();
    let rc=(0..nr).filter(|&i|lr[i]).collect::<Vec<_>>();
    assert_eq!(sc.len()+rc.len(),mr.iter().filter(|x|x.is_some()).count());
    for i in 0..ns{for j in 0..nr{assert!(!need[i*nr+j]||sc.contains(&i)||rc.contains(&j));}}
    (sc,rc)
}
fn build_bank(g:&Graph,d:&Dist,s:&[usize],r:&[usize],h:usize,starts:&[usize])->Bank {
    let ns=s.len();let nr=r.len();
    let mut rows:Vec<Row>=starts.iter().map(|&start|Row{start,values:vec![]}).collect();
    let mut need=vec![false;ns*nr];
    for i in 0..ns{for j in 0..nr{
        let k=i*nr+j;
        // No solve is needed for all-zero true responses, even if patch must
        // override nonzero base at some age. The empty suffix means exact 0.
        need[k]=starts[k]<h&&d.s[i][r[j]]<h;
    }}
    let (sc,rc)=cover(ns,nr,&need);let mut updates=0;let mut solves=0;
    for i in sc{
        let ids=(0..nr).filter(|&j|need[i*nr+j]).collect::<Vec<_>>();
        if ids.is_empty(){continue}
        let mut late=vec![INF;N];for &j in &ids{dmin(&mut late,&d.r[j],0);}
        let targets=ids.iter().map(|&j|r[j]).collect::<Vec<_>>();
        let (resp,work)=run(g,&d.s[i],&late,h,&[(s[i],0,1.)],&targets);updates+=work;solves+=1;
        for (loc,&j) in ids.iter().enumerate(){let k=i*nr+j;
            rows[k].values=(starts[k]..h).map(|t|resp[t*ids.len()+loc]).collect();need[k]=false;
        }
    }
    for j in rc{
        let ids=(0..ns).filter(|&i|need[i*nr+j]).collect::<Vec<_>>();
        if ids.is_empty(){continue}
        let mut late=vec![INF;N];for &i in &ids{dmin(&mut late,&d.s[i],0);}
        let targets=ids.iter().map(|&i|s[i]).collect::<Vec<_>>();
        let (resp,work)=run(g,&d.r[j],&late,h,&[(r[j],0,1.)],&targets);updates+=work;solves+=1;
        for (loc,&i) in ids.iter().enumerate(){let k=i*nr+j;
            rows[k].values=(starts[k]..h).map(|t|resp[t*ids.len()+loc]).collect();need[k]=false;
        }
    }
    assert!(need.iter().all(|&x|!x));
    Bank{rows,nr,h,solves,updates}
}
fn base_starts(d:&Dist,r:&[usize],h:usize)->Vec<usize>{
    d.s.iter().flat_map(|ds|r.iter().map(move |&x|ds[x].min(h))).collect()
}
fn delta_starts(da:&Dist,db:&Dist,s:&[usize],r:&[usize],changes:&[Edge],h:usize)->Vec<usize>{
    let mut out=vec![];
    for i in 0..s.len(){for j in 0..r.len(){
        let mut lo=h;
        for &(u,v) in changes{
            for (x,y) in [(u,u),(u,v),(v,u),(v,v)]{
                lo=lo.min(db.s[i][y].saturating_add(1).saturating_add(da.r[j][x]));
            }
        }
        // Both true and base responses are identically zero before their
        // respective ordinary support; no need to store such a difference.
        lo=lo.max(da.s[i][r[j]].min(db.s[i][r[j]]).min(h));
        out.push(lo);
    }}out
}
fn events(ns:usize,h:usize,q:usize)->Vec<Event>{
    let mut e=vec![];
    for k in 0..4{
        // Three-step signed pulse is artificial, not music. A zero-sum temporal
        // drive reduces the DC mode; delay and gain vary by input sequence.
        let source=(q*3+k*5)%ns;let delay=(q+k*7)%(h/3);
        let gain=if (q+k)%2==0 {0.75} else {-0.5};
        for j in 0..3{
            e.push(Event{source,delay:delay+j,gain:gain*[1.,-1.5,0.5][j]});
        }
    }e.sort_by_key(|e|e.delay);e
}
fn optimized_query(g:&Graph,d:&Dist,s:&[usize],r:&[usize],h:usize,events:&[Event])->(Vec<f64>,usize){
    let mut early=vec![INF;N];let mut late=vec![INF;N];
    for e in events{dmin(&mut early,&d.s[e.source],e.delay);}
    for dr in &d.r{dmin(&mut late,dr,0);}
    let ev=events.iter().map(|e|(s[e.source],e.delay,e.gain)).collect::<Vec<_>>();
    run(g,&early,&late,h,&ev,r)
}
fn multi_query(g:&Graph,s:&[usize],r:&[usize],h:usize,events:&[Event],late:&[usize])->(Vec<f64>,usize){
    let ev=events.iter().map(|e|(s[e.source],e.delay,e.gain)).collect::<Vec<_>>();
    let seeds=ev.iter().map(|&(x,d,_)|(x,d)).collect::<Vec<_>>();
    let early=multi(g,&seeds,h);
    run(g,&early,late,h,&ev,r)
}
fn time<T>(f:impl FnOnce()->T)->(T,f64){let t=Instant::now();let out=f();std::hint::black_box(&out);(out,t.elapsed().as_secs_f64()*1e3)}
fn run_case(h:usize,q_count:usize,nvar:usize,rep:usize)->String {
    let (s,r)=endpoints();let nb=s.len()*r.len();
    let gv=variants();let g0=graph(&[]);let gs=gv[..nvar].iter().map(|v|graph(v)).collect::<Vec<_>>();
    let queries=(0..q_count).map(|q|events(s.len(),h,q)).collect::<Vec<_>>();
    // Distances are common to optimized direct and bank. Count their time once
    // per variant for each standalone workflow. No hidden graph build in one
    // route only: graph definitions excluded identically in all modes.
    let (ds,dist_ms)=time(||gs.iter().map(|g|distances(g,&s,&r,h)).collect::<Vec<_>>());
    let ((d0,b0),base_ms)=time(||{let d=distances(&g0,&s,&r,h);let b=build_bank(&g0,&d,&s,&r,h,&base_starts(&d,&r,h));(d,b)});
    let build_patch=||{
        let starts=gs.iter().zip(&ds).map(|(g,d)|delta_starts(d,&d0,&s,&r,&g.changes,h)).collect::<Vec<_>>();
        let banks=gs.iter().zip(&ds).zip(&starts).map(|((g,d),a)|build_bank(g,d,&s,&r,h,a)).collect::<Vec<_>>();
        (banks,starts)
    };
    let build_actual=||gs.iter().zip(&ds).map(|(g,d)|build_bank(g,d,&s,&r,h,&base_starts(d,&r,h))).collect::<Vec<_>>();
    let (((patches,starts),patch_ms),(actual,actual_prep))=if rep%2==0{let a=time(build_actual);let b=time(build_patch);(b,a)}else{let b=time(build_patch);let a=time(build_actual);(b,a)};

    let run_direct=||gs.iter().zip(&ds).flat_map(|(g,d)|queries.iter().map(|ev|optimized_query(g,d,&s,&r,h,ev)).collect::<Vec<_>>()).collect::<Vec<_>>();
    let run_actual=||actual.iter().flat_map(|b|queries.iter().map(|e|b.query(e,None)).collect::<Vec<_>>()).collect::<Vec<_>>();
    let run_patch=||patches.iter().flat_map(|b|queries.iter().map(|e|b.query(e,Some(&b0))).collect::<Vec<_>>()).collect::<Vec<_>>();
    let run_multi=||gs.iter().flat_map(|g|{
        let late=multi(g,&r.iter().map(|&x|(x,0)).collect::<Vec<_>>(),h);
        queries.iter().map(|ev|multi_query(g,&s,&r,h,ev,&late)).collect::<Vec<_>>()
    }).collect::<Vec<_>>();
    let run_dense=||gs.iter().flat_map(|g|queries.iter().map(|ev|{
        let ev=ev.iter().map(|e|(s[e.source],e.delay,e.gain)).collect::<Vec<_>>();
        dense(g,h,&ev,&r)
    }).collect::<Vec<_>>()).collect::<Vec<_>>();
    let ((dir,td),(act,ta),(pat,tp),(mul,tm),(den,tden))=match rep%3 {
        0=>{let a=time(run_direct);let b=time(run_actual);let c=time(run_patch);let d=time(run_multi);let e=time(run_dense);(a,b,c,d,e)},
        1=>{let c=time(run_patch);let d=time(run_multi);let e=time(run_dense);let a=time(run_direct);let b=time(run_actual);(a,b,c,d,e)},
        _=>{let e=time(run_dense);let b=time(run_actual);let c=time(run_patch);let a=time(run_direct);let d=time(run_multi);(a,b,c,d,e)}
    };
    let mut maxerr:f64=0.;let mut nonzero=0;let mut changed=0;let mut early_reused=0;let mut nonzero_reused=0;
    for (vi,g) in gs.iter().enumerate(){
        // Independently verify every impulse coefficient against baseline bank
        // (with a dense-oracle pulse subset as a second reference).
        for k in 0..nb{for t in 0..h{
            let got=if t<starts[vi][k]{b0.rows[k].value(t)}else{patches[vi].rows[k].value(t)};
            let actual_v=actual[vi].rows[k].value(t);
            maxerr=maxerr.max(check(&[got],&[actual_v]));
            if t<starts[vi][k]{early_reused+=1;if actual_v.abs()>1e-10{nonzero_reused+=1;}assert!((b0.rows[k].value(t)-actual_v).abs()<2e-10);}
            if (actual_v-b0.rows[k].value(t)).abs()>1e-12{changed+=1;}
        }}
        let ev=queries[0].iter().map(|e|(s[e.source],e.delay,e.gain)).collect::<Vec<_>>();
        let oracle=dense(g,h,&ev,&r);maxerr=maxerr.max(check(&oracle,&dir[vi*q_count].0));
    }
    for (i,((a,b),c)) in dir.iter().zip(&act).zip(&pat).enumerate(){
        maxerr=maxerr.max(check(&a.0,b)).max(check(&a.0,c)).max(check(&a.0,&mul[i].0)).max(check(&a.0,&den[i]));
        nonzero+=a.0.iter().filter(|&&x|x.abs()>1e-10).count();
    }
    assert!(nonzero>0);
    if h>=64 {assert!(changed>0);}
    let ac_s=actual.iter().map(|x|x.solves).sum::<usize>();let pa_s=patches.iter().map(|x|x.solves).sum::<usize>();
    let ac_u=actual.iter().map(|x|x.updates).sum::<usize>();let pa_u=patches.iter().map(|x|x.updates).sum::<usize>();
    let ac_b=actual.iter().map(|x|x.bytes()).sum::<usize>();let pa_b=patches.iter().map(|x|x.bytes()).sum::<usize>()+b0.bytes();
    let di_u=dir.iter().map(|x|x.1).sum::<usize>();
    format!("{h},{q_count},{nvar},{rep},{tm:.6},{tden:.6},{dist_ms:.6},{base_ms:.6},{actual_prep:.6},{patch_ms:.6},{td:.6},{ta:.6},{tp:.6},{:.6},{:.6},{:.6},{ac_s},{},{pa_s},{ac_u},{},{pa_u},{di_u},{ac_b},{pa_b},{},{early_reused},{nonzero_reused},{changed},{nonzero},{maxerr:e}",
     dist_ms+td,dist_ms+actual_prep+ta,dist_ms+base_ms+patch_ms+tp,b0.solves,b0.updates,nvar*nb*h)
}
fn main(){
    // modest measured scenarios; no extensive compute or external network.
    let mut output=String::from("h,queries,variants,rep,multi_total_ms,dense_total_ms,distance_ms,base_ms,actual_prep_ms,patch_ms,direct_query_ms,actual_query_ms,patch_query_ms,direct_total_ms,actual_total_ms,patch_total_ms,actual_solves,base_solves,patch_solves,actual_updates,base_updates,patch_updates,direct_updates,actual_B,base_patch_B,total_coeffs,reused_coeffs,reused_nonzero_coeffs,changed_coeffs,nonzero_output,max_error\n");
    for h in [32,64,96] {for (q,nv) in [(1,1),(4,8),(16,8)]{for rep in 0..4{
        let line=run_case(h,q,nv,rep);println!("{line}");writeln!(output,"{line}").unwrap();
    }}}
    fs::write(std::env::args().nth(1).unwrap_or("results/run1.csv".to_owned()),output).unwrap();
}
