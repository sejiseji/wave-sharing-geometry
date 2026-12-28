// Artificial scalar hearing gameplay mechanics. No audio playback, game import,
// real acoustic/safety claims. Exact finite dyadic recurrence.
#![forbid(unsafe_code)]
use std::{collections::VecDeque,time::Instant,fs,fmt::Write,sync::Arc};
use tdcws_overlay::{Schedule,Cache,Overlay,Stats};
const W:usize=24;const L:usize=16;const N:usize=W*L;
const H:usize=28; // H transitions, H+1 samples
const NPC:usize=4;const PHASE:usize=4;
const ROUTES:usize=NPC*PHASE;
const SCOUNT:usize=6;const TIMES:[usize;6]=[0,4,8,12,18,22];
type Edge=(usize,usize,i64);
type Graph=Vec<Vec<usize>>;
fn v(x:usize,y:usize)->usize{y*W+x}
fn coord(a:usize)->(usize,usize){(a%W,a/W)}
fn sources()->[usize;SCOUNT]{[v(10,4),v(13,4),v(10,11),v(13,11),v(3,3),v(20,13)]}
fn keys()->Vec<(usize,usize)>{sources().into_iter().flat_map(|s|TIMES.into_iter().map(move|d|(s,d))).collect()}
fn pow4(t:usize)->i128{1i128.checked_shl((2*t)as u32).unwrap()}
#[derive(Clone,Copy,Debug)]
struct Ev{src:usize,delay:usize,gain:i128}
#[derive(Clone)]
struct Layout{graphs:Vec<Graph>}
fn door(name:&str,q:usize,y:usize)->bool{
    let mut open=match y{4=>(8..18).contains(&q),11=>(15..25).contains(&q),_=>false};
    match name{
        "base"=>{},
        // One late unexpected latch change: known prefix q<18 unchanged.
        "late"=>{if y==4&&(18..24).contains(&q){open=true}},
        // Door opens earlier; q<4 unchanged.
        "early"=>{if y==4&&(4..8).contains(&q){open=true}},
        // Both doors and a local panel change, q<12 unchanged.
        "mixed"=>{if y==4&&(12..18).contains(&q){open=false}if y==11&&(12..20).contains(&q){open=true}if y==5&&(15..23).contains(&q){open=true}},
        _=>panic!()
    }
    open
}
fn make(name:&'static str)->Layout{
    let mut graphs=vec![];
    for q in 0..H{
        let mut adj=vec![vec![];N];
        for y in 0..L{for x in 0..W{
            let a=v(x,y);
            for (nx,ny) in [(x+1,y),(x,y+1)]{
                if nx>=W||ny>=L{continue}
                if x==11&&nx==12&&!door(name,q,y){continue}
                // Horizontal fixed wall with two corridor openings.
                if y==7&&ny==8&&!([4,5,18,19].contains(&x)){continue}
                let b=v(nx,ny);adj[a].push(b);adj[b].push(a);
            }
        }}
        for ns in &mut adj{ns.sort_unstable();assert!(ns.len()<=4);}
        graphs.push(adj);
    }
    Layout{graphs}
}
fn schedule(layout:&Layout)->Arc<Schedule>{
    let steps=layout.graphs.iter().map(|g|{
        g.iter().enumerate().flat_map(|(i,ns)|std::iter::once((i,i,8-ns.len()as i64)).chain(ns.iter().map(move|&j|(i,j,1)))).collect::<Vec<Edge>>()
    }).collect::<Vec<_>>();
    Schedule::new(N,steps).unwrap()
}
fn next_to(g:&Graph,x:usize,target:usize)->usize{
    if x==target{return x}
    let mut d=vec![usize::MAX;N];let mut q=VecDeque::new();d[target]=0;q.push_back(target);
    while let Some(i)=q.pop_front(){for &j in &g[i]{if d[j]==usize::MAX {d[j]=d[i]+1;q.push_back(j);}}}
    g[x].iter().copied().filter(|&j|d[j]<d[x]).min_by_key(|&j|d[j]).unwrap_or(x)
}
fn routes(layout:&Layout)->Vec<Vec<usize>>{
    let mut all=vec![vec![0;H+1];ROUTES];
    let starts=[v(8,4),v(15,4),v(8,11),v(15,11)];
    let goals=[(v(16,4),v(8,4)),(v(8,4),v(15,4)),(v(16,11),v(8,11)),(v(8,11),v(15,11))];
    for p in 0..PHASE{for i in 0..NPC{
        let idx=p*NPC+i;all[idx][0]=starts[i];
        for t in 0..H{
            let x=all[idx][t];let target=if (t+p*3)%24<16{goals[i].0}else{goals[i].1};
            let y=next_to(&layout.graphs[t],x,target);
            assert!(x==y||layout.graphs[t][x].contains(&y));all[idx][t+1]=y;
        }
    }}all
}
fn events(q:usize)->Vec<Ev>{
    let ks=keys();
    let mut ev=vec![];
    for k in 0..6{
        let sid=(q*3+k*5)%SCOUNT;
        let d_index=(q*2+k)%TIMES.len();
        let (src,delay)=ks[sid*TIMES.len()+d_index];
        let gain=if (q+k)%3==0{-2}else{4};
        ev.push(Ev{src,delay,gain});
    }
    ev.sort_by_key(|e|e.delay);ev
}
fn add(a:i128,b:i128)->i128{a.checked_add(b).unwrap()}
fn sub(a:i128,b:i128)->i128{a.checked_sub(b).unwrap()}
fn mul(a:i128,b:i128)->i128{a.checked_mul(b).unwrap()}
fn hearing(x:i128,t:usize)->bool{
    // |field| >= 1/64 game units, exact comparison; not a real sound threshold.
    mul(x.checked_abs().unwrap(),64)>=pow4(t+1)
}
fn observe_positions(r:&[Vec<usize>],p:usize,t:usize)->[usize;NPC]{
    std::array::from_fn(|i|r[(p%PHASE)*NPC+i][t])
}
fn reverse_cone(layout:&Layout,r:&[Vec<usize>],phase:usize)->Vec<Vec<bool>>{
    let mut mask=vec![vec![false;N];H+1];
    for t in (0..=H).rev(){
        for i in observe_positions(r,phase,t){mask[t][i]=true;}
        if t<H{
            for i in 0..N{if mask[t+1][i]{
                mask[t][i]=true;
                for &j in &layout.graphs[t][i]{mask[t][j]=true;}
            }}
        }
        // two-step memory edge to same vertex.
        if t+2<=H{for i in 0..N{mask[t][i]|=mask[t+2][i];}}
    }mask
}
fn direct_fn(layout:&Layout,r:&[Vec<usize>],phase:usize,ev:&[Ev],mask:Option<&[Vec<bool>]>,tick_clock:bool)->(Vec<i128>,usize,f64){
    let allowed=|t:usize,x:usize|mask.as_ref().map_or(true,|m|m[t][x]);
    let mut old=vec![0i128;N];let mut cur=vec![0i128;N];let mut next=vec![0i128;N];
    let mut old_active=vec![];let mut active=vec![];let mut touched=vec![];let mut marked=vec![false;N];
    for e in ev {if e.delay==0&&allowed(0,e.src){cur[e.src]=add(cur[e.src],e.gain);}}
    active.extend((0..N).filter(|&x|cur[x]!=0));let mut out=vec![];let mut work=0;let mut peak:f64=0.;
    for t in 0..=H{
        let now=if tick_clock{Some(Instant::now())}else{None};
        for i in observe_positions(r,phase,t){out.push(cur[i]);}
        if t==H{break}
        let g=&layout.graphs[t];
        let mut add_to=|x:usize,y:i128|{
            if allowed(t+1,x){if !marked[x]{marked[x]=true;touched.push(x);}next[x]=add(next[x],y);work+=1;}
        };
        for &i in &active{
            add_to(i,mul(cur[i],8-g[i].len()as i128));
            for &j in &g[i]{add_to(j,cur[i]);}
        }
        for &i in &old_active{add_to(i,mul(-16,old[i]));}
        for e in ev{if e.delay==t+1{add_to(e.src,mul(e.gain,pow4(t+1)));}}
        for &i in &old_active{old[i]=0;}
        std::mem::swap(&mut old,&mut cur);std::mem::swap(&mut cur,&mut next);
        std::mem::swap(&mut old_active,&mut active);active.clear();
        for i in touched.drain(..){marked[i]=false;if cur[i]!=0{active.push(i);}}
        if let Some(now)=now{peak=peak.max(now.elapsed().as_secs_f64()*1e6);}
    }
    (out,work,peak)
}
fn dense_oracle(layout:&Layout,r:&[Vec<usize>],phase:usize,ev:&[Ev])->Vec<i128>{
    let mut old=vec![0i128;N];let mut cur=vec![0i128;N];let mut next=vec![0i128;N];let mut out=vec![];
    for t in 0..=H{
        if t>0{
            for i in 0..N{
                let g=&layout.graphs[t-1][i];
                let mut x=mul(cur[i],8-g.len()as i128);
                for &j in g{x=add(x,cur[j]);}
                next[i]=sub(x,mul(old[i],16));
            }
            std::mem::swap(&mut old,&mut cur);std::mem::swap(&mut cur,&mut next);
        }
        for e in ev{if e.delay==t{cur[e.src]=add(cur[e.src],mul(e.gain,pow4(t)));}}
        for i in observe_positions(r,phase,t){out.push(cur[i]);}
    }out
}
fn sum_bank(r:&[Vec<usize>],phase:usize,ev:&[Ev],lookup:impl Fn(usize,usize,usize,usize)->Option<i128>)->Option<Vec<i128>>{
    let mut out=vec![];
    for t in 0..=H{for x in observe_positions(r,phase,t){
        let mut y=0;
        for e in ev{if e.delay<=t{
            let k=lookup(e.src,e.delay,x,t)?;
            y=add(y,mul(mul(e.gain,pow4(e.delay)),k));
        }}out.push(y);
    }}
    Some(out)
}
struct ProjectedBank{samples:Vec<i128>,ks:Vec<(usize,usize)>,origin:Arc<Schedule>,routes:Vec<Vec<usize>>}
impl ProjectedBank{
    fn new(a:&Arc<Schedule>,r:&[Vec<usize>],ks:&[(usize,usize)])->Self{
        // Known schedule and four declared trajectory variants only. Exact
        // per-launch direct observer solves only the requested positions.
        let mut queries=vec![];let mut slots=vec![];
        for (i,&(s,d)) in ks.iter().enumerate(){
            for t in d..=H{for (j,route) in r.iter().enumerate(){
                queries.push((s,d,route[t],t));slots.push((i*(H+1)+t)*ROUTES+j);
            }}
        }
        let observed=tdcws_overlay::observe(a,&queries).unwrap();
        let mut samples=vec![0i128;ks.len()*(H+1)*ROUTES];
        for (&i,&val) in slots.iter().zip(&observed){samples[i]=val;}
        Self{samples,ks:ks.to_vec(),origin:a.clone(),routes:r.to_vec()}
    }
    fn query(&self,model:&Arc<Schedule>,r:&[Vec<usize>],phase:usize,ev:&[Ev])->Option<Vec<i128>>{
        if phase>=PHASE||!Arc::ptr_eq(&self.origin,model)||r.len()!=ROUTES{return None}
        if (0..NPC).any(|i|r[phase*NPC+i]!=self.routes[phase*NPC+i]){return None}
        // Resolve source keys and time/gain scale once, not for every tick.
        let idx=ev.iter().map(|e|self.ks.iter().position(|&(s,d)|s==e.src&&d==e.delay).map(|k|(k,e.delay,mul(e.gain,pow4(e.delay))))).collect::<Option<Vec<_>>>()?;
        let mut out=vec![];
        for t in 0..=H{for i in 0..NPC{
            let mut y=0;
            for &(key,delay,gain) in &idx{if delay<=t{
                let x=self.samples[(key*(H+1)+t)*ROUTES+phase*NPC+i];
                y=add(y,mul(gain,x));
            }}out.push(y);
        }}Some(out)
    }
    fn bytes(&self)->usize{self.samples.len()*16+self.ks.len()*16+self.routes.iter().map(|r|r.len()*8).sum::<usize>()}
}
fn time<T>(f:impl FnOnce()->T)->(T,f64){let t=Instant::now();let a=f();std::hint::black_box(&a);(a,t.elapsed().as_secs_f64()*1e3)}
fn numer(x:i128,t:usize)->f64{x as f64/pow4(t+1)as f64}
fn benchmark(names:&[&'static str],qc:usize,rep:usize)->String {
    let (layouts,layout_ms)=time(||names.iter().map(|&n|make(n)).collect::<Vec<_>>());
    let (plan,base_layout_ms)=time(||make("base"));let ks=keys();let queries=(0..qc).map(events).collect::<Vec<_>>();
    // Gameplay fixtures are timed separately, not hidden in a solver. Direct
    // needs current graph/current positions only; future route prediction is
    // offline work for the projected bank. Schedule serialization is separate.
    let (rr,route_ms)=time(||layouts.iter().map(routes).collect::<Vec<_>>());
    let (models,schedule_ms)=time(||layouts.iter().map(schedule).collect::<Vec<_>>());
    let ((old,base),base_ms)=time(||{let a=schedule(&plan);let c=Overlay::from_cache(tdcws_overlay::direct(&a,&ks).unwrap());(a,c)});
    let build_fresh=||models.iter().map(|a|tdcws_overlay::direct(a,&ks).unwrap()).collect::<Vec<_>>();
    let build_proj=||models.iter().zip(&rr).map(|(a,r)|ProjectedBank::new(a,r,&ks)).collect::<Vec<_>>();
    let build_overlay=||models.iter().map(|a|base.update(&old,a).unwrap()).collect::<Vec<_>>();
    let ((fresh,fresh_ms),(proj,proj_ms),(overlay,overlay_ms))=match rep%3{
        0=>{let a=time(build_fresh);let b=time(build_proj);let c=time(build_overlay);(a,b,c)},
        1=>{let c=time(build_overlay);let a=time(build_fresh);let b=time(build_proj);(a,b,c)},
        _=>{let b=time(build_proj);let c=time(build_overlay);let a=time(build_fresh);(a,b,c)}
    };
    let run_direct=||layouts.iter().zip(&rr).flat_map(|(m,r)|queries.iter().enumerate().map(|(q,e)|direct_fn(m,r,q,e,None,false)).collect::<Vec<_>>()).collect::<Vec<_>>();
    let run_cone=||layouts.iter().zip(&rr).flat_map(|(m,r)|{
        // Known future schedule and trajectory variants: precompute only the
        // phases used in these queries once per layout, then reuse.
        let n=qc.min(PHASE);let masks=(0..n).map(|p|reverse_cone(m,r,p)).collect::<Vec<_>>();
        queries.iter().enumerate().map(|(q,e)|direct_fn(m,r,q,e,Some(&masks[q%n]),false)).collect::<Vec<_>>()
    }).collect::<Vec<_>>();
    let run_fresh=||fresh.iter().zip(&rr).flat_map(|(b,r)|queries.iter().enumerate().map(|(q,e)|sum_bank(r,q,e,|s,d,x,t|b.get(s,d,x,t)).unwrap()).collect::<Vec<_>>()).collect::<Vec<_>>();
    let run_proj=||proj.iter().zip(&models).zip(&rr).flat_map(|((b,m),r)|queries.iter().enumerate().map(|(q,e)|b.query(m,r,q%PHASE,e).unwrap()).collect::<Vec<_>>()).collect::<Vec<_>>();
    let run_overlay=||overlay.iter().zip(&rr).flat_map(|((b,_),r)|queries.iter().enumerate().map(|(q,e)|sum_bank(r,q,e,|s,d,x,t|b.get(s,d,x,t)).unwrap()).collect::<Vec<_>>()).collect::<Vec<_>>();
    let ((direct,td),(cone,tc),(fr,tf),(pr,tp),(ov,to))=match rep%3{
        0=>{let a=time(run_direct);let b=time(run_cone);let c=time(run_fresh);let d=time(run_proj);let e=time(run_overlay);(a,b,c,d,e)},
        1=>{let e=time(run_overlay);let d=time(run_proj);let c=time(run_fresh);let b=time(run_cone);let a=time(run_direct);(a,b,c,d,e)},
        _=>{let c=time(run_fresh);let a=time(run_direct);let e=time(run_overlay);let b=time(run_cone);let d=time(run_proj);(a,b,c,d,e)}
    };
    let mut nonzero=0;let mut positive=0;let mut changed=0;let mut stale_flip=0;
    for (i,a) in direct.iter().enumerate(){
        assert_eq!(a.0,cone[i].0);assert_eq!(a.0,fr[i]);assert_eq!(a.0,pr[i]);assert_eq!(a.0,ov[i]);
        nonzero+=a.0.iter().filter(|&&x|x!=0).count();
        positive+=a.0.iter().enumerate().filter(|&(j,&x)|hearing(x,j/NPC)).count();
        let variant=i/qc;let q=i%qc;
        if q==0{assert_eq!(a.0,dense_oracle(&layouts[variant],&rr[variant],q,&queries[q]));}
        // Deliberately wrong old-future bank at the *actual* route and inputs.
        // This is an explicit negative fixture, never a returned result.
        let stale=sum_bank(&rr[variant],q,&queries[q],|s,d,x,t|base.get(s,d,x,t)).unwrap();
        for (j,(&x,&y)) in a.0.iter().zip(&stale).enumerate(){
            changed+=usize::from(x!=y);stale_flip+=usize::from(hearing(x,j/NPC)!=hearing(y,j/NPC));
        }
    }
    assert!(nonzero>0);
    // Per-tick timing is a separate untimed diagnostic, not extra overhead on
    // either direct baseline during total-workload measurement.
    let mut max_tick:f64=0.;let mut max_cone:f64=0.;
    for (m,r) in layouts.iter().zip(&rr){
        let masks=(0..qc.min(PHASE)).map(|p|reverse_cone(m,r,p)).collect::<Vec<_>>();
        for (q,e) in queries.iter().enumerate(){
            max_tick=max_tick.max(direct_fn(m,r,q,e,None,true).2);
            max_cone=max_cone.max(direct_fn(m,r,q,e,Some(&masks[q%masks.len()]),true).2);
        }
    }
    let fr_b=fresh.iter().map(Cache::logical_value_bytes).sum::<usize>();let pr_b=proj.iter().map(ProjectedBank::bytes).sum::<usize>();
    let base_b=base.memory().base_value_bytes;let patch_b=overlay.iter().map(|(a,_)|a.memory().chain_patch_payload_bytes).sum::<usize>();
    let stat=|f:fn(&Stats)->usize| overlay.iter().map(|(_,s)|f(s)).sum::<usize>();
    let schedule_bytes=|m:&Layout|{
        let entries=m.graphs.iter().map(|g|N+g.iter().map(Vec::len).sum::<usize>()).sum::<usize>();
        // Numeric edge payloads and incoming/outgoing Vec headers in the
        // existing library. Step/Arc metadata & excess capacity not included.
        entries*(std::mem::size_of::<Edge>()+2*std::mem::size_of::<(usize,i64)>())
            +H*2*N*std::mem::size_of::<Vec<(usize,i64)>>()
    };
    let new_sched_b=layouts.iter().map(schedule_bytes).sum::<usize>();let base_sched_b=schedule_bytes(&plan);
    let graph_bytes=|m:&Layout|m.graphs.iter().map(|g|N*std::mem::size_of::<Vec<usize>>()+g.iter().map(|a|a.len()*8).sum::<usize>()).sum::<usize>();
    let raw_graph_b=layouts.iter().map(graph_bytes).sum::<usize>();
    format!("{},{qc},{rep},{layout_ms:.6},{base_layout_ms:.6},{route_ms:.6},{raw_graph_b},{new_sched_b},{base_sched_b},{schedule_ms:.6},{base_ms:.6},{fresh_ms:.6},{proj_ms:.6},{overlay_ms:.6},{td:.6},{tc:.6},{tf:.6},{tp:.6},{to:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{fr_b},{pr_b},{},{},{},{},{},{nonzero},{positive},{changed},{stale_flip},{max_tick:.6},{max_cone:.6}",names.join("+"),schedule_ms+fresh_ms+tf,schedule_ms+proj_ms+tp,schedule_ms+base_ms+overlay_ms+to,schedule_ms+overlay_ms+to,overlay_ms+to,base_b+patch_b,base_b,stat(|s|s.recomputed_rows),stat(|s|s.changed),stat(|s|s.reused_nonzero))
}
fn negative(){
    let b=make("base");let a=make("late");let br=routes(&b);let ar=routes(&a);let ks=keys();
    let old=schedule(&b);let new=schedule(&a);let base=Overlay::from_cache(tdcws_overlay::direct(&old,&ks).unwrap());
    let (revised,stats)=base.update(&old,&new).unwrap();
    // Surprise at transition 18: future changed; earlier field/positions cannot.
    let ev=events(2);let oldobs=dense_oracle(&b,&br,2,&ev);let newobs=dense_oracle(&a,&ar,2,&ev);
    assert_eq!(&oldobs[..19*NPC],&newobs[..19*NPC]);assert_eq!(newobs,sum_bank(&ar,2,&ev,|s,d,x,t|revised.get(s,d,x,t)).unwrap());
    // Identity checks must reject even same-value different Arc.
    let same_value=schedule(&b);assert!(base.update(&same_value,&new).is_err());
    // Unknown source/time key triggers direct fallback, not invented zero.
    let extra=[Ev{src:v(6,6),delay:3,gain:4}];
    assert!(sum_bank(&ar,0,&extra,|s,d,x,t|revised.get(s,d,x,t)).is_none());
    let fallback=direct_fn(&a,&ar,0,&extra,None,false).0;assert_eq!(fallback,dense_oracle(&a,&ar,0,&extra));
    // Projected bank is valid only for explicitly declared route id+schedule.
    let proj=ProjectedBank::new(&new,&ar,&ks);
    assert!(proj.query(&same_value,&ar,0,&ev).is_none());
    let mut edited_route=ar.clone();edited_route[0][1]=edited_route[0][0];
    if edited_route[0]==ar[0]{edited_route[0][1]=v(7,4);}
    assert!(proj.query(&new,&edited_route,0,&ev).is_none());
    assert!(proj.query(&new,&ar,0,&extra).is_none());
    assert!(proj.query(&new,&ar,PHASE,&ev).is_none());
    // Same age does not imply equal response under a time-dependent schedule;
    // nor does symmetric instantaneous adjacency guarantee time-shifted
    // recurrence reciprocity.
    let ss=sources();
    let mut time_counter=None;let mut recip_counter=None;
    for &s in &ss{for &r in &ss{for age in 1..=H-4{
        let a=base.get(s,0,r,age).unwrap();let b=base.get(s,4,r,4+age).unwrap();
        if a!=b&&time_counter.is_none(){time_counter=Some((s,r,age,a,b));}
        let c=base.get(r,0,s,age).unwrap();
        if a!=c&&recip_counter.is_none(){recip_counter=Some((s,r,age,a,c));}
    }}}
    let (s,r,age,a,b)=time_counter.expect("time schedule must matter");
    println!("NEGATIVE,same_age,source={s},receiver={r},age={age},launch0_num={a},launch4_num={b}");
    let (s,r,age,a,b)=recip_counter.expect("time-varying reciprocity fails");
    println!("NEGATIVE,time_reciprocity,source={s},receiver={r},age={age},forward_num={a},reversed_num={b}");
    println!("NEGATIVE,unknown_key=direct_fallback,wrong_revision=rejected,past_before_edit_unchanged=true,projected_wrong_route_and_version_reject=true,recompute_rows={},actual_changed={}",stats.recomputed_rows,stats.changed);
}
fn visual(){
    let l=make("mixed");let r=routes(&l);let ev=events(0);let val=dense_oracle(&l,&r,0,&ev);
    let mut csv=String::from("tick,npc,x,y,field,hear\n");
    for t in 0..=H{for j in 0..NPC{let pos=r[j][t];let (x,y)=coord(pos);let a=val[t*NPC+j];
        writeln!(csv,"{t},{},{x},{y},{:.12e},{}",j+1,numer(a,t),hearing(a,t)).unwrap();
    }}
    fs::write("results/example-observations.csv",csv).unwrap();
}
fn main(){
    negative();visual();
    let mut csv=String::from("variants,queries,rep,layout_ms,base_layout_ms,route_ms,raw_graph_B,schedules_B,base_schedule_B,schedule_ms,base_ms,fresh_prep_ms,projected_prep_ms,overlay_update_ms,direct_ms,cone_ms,fresh_query_ms,projected_query_ms,overlay_query_ms,fresh_cold_ms,projected_cold_ms,overlay_cold_ms,overlay_warm_with_schedule_ms,overlay_warm_ms,fresh_B,projected_B,overlay_B,base_B,recomputed_rows,changed_rows,reused_nonzero_rows,nonzero_outputs,hearing_true,stale_changed_outputs,stale_threshold_flips,direct_peak_tick_us,cone_peak_tick_us\n");
    for names in [&["late"][..], &["early"][..], &["late","early","mixed"][..]]{
        for qc in [1,8,32]{for rep in 0..4{
            let line=benchmark(names,qc,rep);println!("{line}");writeln!(csv,"{line}").unwrap();
        }}
    }
    fs::write(std::env::args().nth(1).unwrap_or("results/run1.csv".to_owned()),csv).unwrap();
}
