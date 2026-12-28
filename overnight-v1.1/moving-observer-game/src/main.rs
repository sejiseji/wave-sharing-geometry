use std::{collections::VecDeque, fmt::Write as _, fs, time::Instant};
use wsg_core::{Model, Strategy, Event};

const W:usize=64;
const L:usize=36;
const N:usize=W*L;
const H:usize=160;
const NPCS:usize=4;
const WEIGHT:f64=0.125;
const FOOT:[(usize,usize);8]=[(9,10),(10,10),(11,10),(12,10),(13,10),(14,10),(15,10),(16,10)];
fn v(x:usize,y:usize)->usize{y*W+x}
fn xy(i:usize)->(usize,usize){(i%W,i/W)}
#[derive(Debug,PartialEq,Eq)]
enum Invalid{Tick,Source,Receiver,Movement,Gain,Stale,Exhausted}
struct Scene{
   model:Model, adj:Vec<Vec<usize>>, edges:Vec<(usize,usize,f64)>, sources:Vec<usize>,
   routes:Vec<Vec<usize>>, slots:Vec<usize>
}
fn make_scene(closed:bool)->Scene {
   let mut edges=vec![];
   let mut adj=vec![vec![];N];
   // Wall between columns 31/32, openings at rows 8..=10 and 26..=28.
   // A closed side room at x>=48,y<14, no external connection.
   let inside=|x:usize,y:usize|x>=48 && y<14;
   for y in 0..L {for x in 0..W {
      let a=v(x,y);
      for (nx,ny) in [(x+1,y),(x,y+1)] {
         if nx>=W||ny>=L {continue}
         if nx==32 && x==31 && (closed|| !((8..=10).contains(&y)||(26..=28).contains(&y))){continue}
         if inside(x,y)!=inside(nx,ny){continue}
         let b=v(nx,ny); edges.push((a,b,WEIGHT));adj[a].push(b);adj[b].push(a);
      }
   }}
   for a in &mut adj{a.sort_unstable();}
   let model=Model::new(N,&edges,0.).unwrap();
   let mut sources=FOOT.iter().map(|&(x,y)|v(x,y)).collect::<Vec<_>>();
   sources.extend([v(22,20),v(39,26)]);sources.sort();
   let routes=vec![rect(8,8,20,13),rect(26,8,38,10),rect(35,23,46,30),rect(51,4,60,11)];
   let mut slots=routes.iter().flatten().copied().collect::<Vec<_>>();
   slots.sort_unstable(); slots.dedup();
   for r in &routes{for (&a,&b) in r.iter().zip(r.iter().cycle().skip(1)){assert!(adj[a].contains(&b)||closed);}}
   Scene{model,adj,edges,sources,routes,slots}
}
fn rect(x:usize,y:usize,x1:usize,y1:usize)->Vec<usize>{
   let mut a=vec![];
   for xx in x..x1 {a.push(v(xx,y));}
   for yy in y..y1 {a.push(v(x1,yy));}
   for xx in (x+1..=x1).rev(){a.push(v(xx,y1));}
   for yy in (y+1..=y1).rev(){a.push(v(x,yy));}
   a
}
fn bfs(g:&Scene, s:usize)->Vec<usize>{
   let mut d=vec![usize::MAX;N];let mut q=VecDeque::new();d[s]=0;q.push_back(s);
   while let Some(a)=q.pop_front(){for &b in &g.adj[a]{if d[b]==usize::MAX{d[b]=d[a]+1;q.push_back(b);}}} d
}
struct Row{start:usize,offset:usize}
struct Bank<'a>{
   g:&'a Scene, rows:Vec<Row>, vals:Vec<f64>, direct_lut:Vec<usize>, source_lut:Vec<usize>, omitted:usize, core_bytes:usize,
}
impl<'a> Bank<'a>{
   fn prepare(g:&'a Scene)->Self {
      let p=g.model.prepare(&g.sources,&g.slots,H,&[],Strategy::Composed,64*1024*1024,16).unwrap();
      let core_bytes=p.stats().logical_bytes;
      let mut rows=vec![];let mut vals=vec![];let mut omitted=0;
      let mut source_lut=vec![usize::MAX;N];let mut direct_lut=vec![usize::MAX;N];
      for (i,&s) in g.sources.iter().enumerate(){source_lut[s]=i;}
      for (i,&r) in g.slots.iter().enumerate(){direct_lut[r]=i;}
      for &s in &g.sources{
         let d=bfs(g,s);
         let response=p.query(&g.model,&[Event{source:s,delay:0,gain:1.}]).unwrap();
         for (ri,&r) in g.slots.iter().enumerate(){
            let start=d[r].min(H); omitted+=start;
            for t in 0..start{assert_eq!(response[t*g.slots.len()+ri],0.);}
            rows.push(Row{start,offset:vals.len()});
            for t in start..H{vals.push(response[t*g.slots.len()+ri]);}
         }
      }
      Self{g,rows,vals,direct_lut,source_lut,omitted,core_bytes}
   }
   fn logical(&self)->usize{
      self.vals.len()*8+self.rows.len()*std::mem::size_of::<Row>()+(self.direct_lut.len()+self.source_lut.len())*std::mem::size_of::<usize>()
   }
   fn value(&self,s:usize,r:usize,age:usize)->f64{
      let row=&self.rows[self.source_lut[s]*self.g.slots.len()+self.direct_lut[r]];
      if age<row.start{0.}else{self.vals[row.offset+age-row.start]}
   }
}
fn input(g:&Scene, t:usize,scenario:usize,dense:bool)->(Vec<usize>,Vec<Event>){
   let pos=g.routes.iter().enumerate().map(|(i,r)|r[(t+i*3+scenario*2)%r.len()]).collect();
   let mut events=vec![];
   if dense {
      for (i,&s) in g.sources.iter().enumerate(){events.push(Event{source:s,delay:t,gain:if (t+i)%2==0 {0.125}else{-0.125}});}
   } else {
      if t%8==0 {let i=(t/8+scenario)%14;let j=if i<8{i}else{14-i};let (x,y)=FOOT[j];events.push(Event{source:v(x,y),delay:t,gain:0.7});}
      if t==5+scenario%3 || t==62 {events.push(Event{source:v(22,20),delay:t,gain:1.});}
      if t==53||t==109{events.push(Event{source:v(39,26),delay:t,gain:-0.5});}
   }
   (pos,events)
}
fn validate(g:&Scene,t:usize,now:usize,prior:&[usize],pos:&[usize],ev:&[Event],check_slots:bool)->Result<(),Invalid>{
   if now>=H{return Err(Invalid::Exhausted)}
   if now!=t{return Err(Invalid::Tick)}
   if pos.len()!=NPCS{return Err(Invalid::Receiver)}
   for (i,&x) in pos.iter().enumerate(){
      if x>=N || (check_slots&&g.slots.binary_search(&x).is_err()){return Err(Invalid::Receiver)}
      if t>0 && prior[i]!=x && !g.adj[prior[i]].contains(&x){return Err(Invalid::Movement)}
   }
   for e in ev{
      if e.delay!=t{return Err(Invalid::Tick)}
      if !e.gain.is_finite(){return Err(Invalid::Gain)}
      if g.sources.binary_search(&e.source).is_err(){return Err(Invalid::Source)}
   } Ok(())
}
struct Shared<'a>{bank:&'a Bank<'a>,next:usize,prior:Vec<usize>,history:Vec<Event>}
impl<'a> Shared<'a>{
   fn new(bank:&'a Bank)->Self{Self{bank,next:0,prior:vec![],history:vec![]}}
   fn tick(&mut self,g:&Scene,t:usize,pos:&[usize],ev:&[Event])->Result<[f64;NPCS],Invalid>{
      if !std::ptr::eq(g,self.bank.g){return Err(Invalid::Stale)}
      validate(g,t,self.next,&self.prior,pos,ev,true)?;
      // Finite, local fixtures only; no arbitrary network input guarantees.
      let mut a=[0.;NPCS];
      for e in self.history.iter().chain(ev){for (i,&r) in pos.iter().enumerate(){a[i]+=e.gain*self.bank.value(e.source,r,t-e.delay);}}
      if a.iter().any(|x|!x.is_finite()){return Err(Invalid::Gain)}
      self.history.extend_from_slice(ev);self.next+=1;self.prior=pos.to_vec();Ok(a)
   }
}
struct Direct<'a>{g:&'a Scene,next:usize,prior:Vec<usize>,old:Vec<f64>,curr:Vec<f64>,nxt:Vec<f64>}
impl<'a> Direct<'a>{
   fn new(g:&'a Scene)->Self{Self{g,next:0,prior:vec![],old:vec![0.;N],curr:vec![0.;N],nxt:vec![0.;N]}}
   fn tick(&mut self,t:usize,pos:&[usize],ev:&[Event])->Result<[f64;NPCS],Invalid>{
      validate(self.g,t,self.next,&self.prior,pos,ev,false)?;
      if t>0 {
         for (i,ns) in self.g.adj.iter().enumerate(){
            let u=self.curr[i];
            let lap=ns.iter().fold(0.,|acc,&j|acc+WEIGHT*(self.curr[j]-u));
            self.nxt[i]=2.*u-self.old[i]+lap;assert!(self.nxt[i].is_finite());
         }
         std::mem::swap(&mut self.old,&mut self.curr);
         std::mem::swap(&mut self.curr,&mut self.nxt);
      }
      for e in ev{self.curr[e.source]+=e.gain;assert!(self.curr[e.source].is_finite());}
      let a=std::array::from_fn(|i|self.curr[pos[i]]);
      self.next+=1;self.prior=pos.to_vec();Ok(a)
   }
}
type Inputs=Vec<(Vec<usize>,Vec<Event>)>;
fn session(g:&Scene,b:&Bank,data:&Inputs,reverse:bool)->(f64,f64,f64,f64,f64,Vec<[f64;NPCS]>,Vec<[f64;NPCS]>){
   fn direct(g:&Scene,data:&Inputs)->(f64,f64,Vec<[f64;NPCS]>){
      let begin=Instant::now();let mut d=Direct::new(g);let mut hist=Vec::with_capacity(H);let mut peak=0f64;
      for (t,(pos,ev)) in data.iter().enumerate(){let start=Instant::now();hist.push(d.tick(t,pos,ev).unwrap());peak=peak.max(start.elapsed().as_secs_f64()*1e6);}
      (begin.elapsed().as_secs_f64()*1e6,peak,hist)
   }
   fn shared(g:&Scene,b:&Bank,data:&Inputs)->(f64,f64,Vec<[f64;NPCS]>){
      let begin=Instant::now();let mut s=Shared::new(b);let mut hist=Vec::with_capacity(H);let mut peak=0f64;
      for (t,(pos,ev)) in data.iter().enumerate(){let start=Instant::now();hist.push(s.tick(g,t,pos,ev).unwrap());peak=peak.max(start.elapsed().as_secs_f64()*1e6);}
      (begin.elapsed().as_secs_f64()*1e6,peak,hist)
   }
   let (d,s)=if reverse{let s=shared(g,b,data);let d=direct(g,data);(d,s)}else{(direct(g,data),shared(g,b,data))};
   let err=d.2.iter().zip(&s.2).flat_map(|(a,b)|a.iter().zip(b)).fold(0f64,|m,(x,y)|{
      assert!(x.is_finite()&&y.is_finite());let e=(x-y).abs();assert!(e.is_finite());m.max(e)
   });
   assert!(err<1e-10);
   (d.0,s.0,d.1,s.1,err,d.2,s.2)
}
fn negatives(g:&Scene,b:&Bank){
   let mut s=Shared::new(b);let mut d=Direct::new(g);
   let (pos,ev)=input(g,0,0,false);
   let stale=make_scene(true);
   assert_eq!(s.tick(&stale,0,&pos,&ev),Err(Invalid::Stale));
   let mut outside=pos.clone();outside[0]=v(3,3);
   assert_eq!(s.tick(g,0,&outside,&ev),Err(Invalid::Receiver));assert!(d.tick(0,&outside,&ev).is_ok());
   let mut bad=ev.clone();bad[0].source=v(0,0);assert_eq!(s.tick(g,0,&pos,&bad),Err(Invalid::Source));
   let mut bad_gain=ev.clone();bad_gain[0].gain=f64::NAN;assert_eq!(s.tick(g,0,&pos,&bad_gain),Err(Invalid::Gain));
   let mut bad_tick=ev.clone();bad_tick[0].delay=1;assert_eq!(s.tick(g,0,&pos,&bad_tick),Err(Invalid::Tick));
   assert_eq!(s.tick(g,1,&pos,&ev),Err(Invalid::Tick));
   // Same fixture input validation also applies to the independent direct path.
   let mut direct_guard=Direct::new(g);
   assert_eq!(direct_guard.tick(0,&pos,&bad_gain),Err(Invalid::Gain));
   assert_eq!(direct_guard.tick(0,&pos,&bad_tick),Err(Invalid::Tick));
   assert_eq!(direct_guard.tick(1,&pos,&ev),Err(Invalid::Tick));
   assert!(direct_guard.tick(0,&pos,&ev).is_ok());
   assert!(s.tick(g,0,&pos,&ev).is_ok()); // rejected calls leave tick unchanged
   let (mut pos2,ev2)=input(g,1,0,false);pos2[0]=pos[0]; // within envelope and physically valid
   let mut jump=pos2.clone();jump[0]=v(20,8);
   assert_eq!(s.tick(g,1,&jump,&ev2),Err(Invalid::Movement));
   assert_eq!(direct_guard.tick(1,&jump,&ev2),Err(Invalid::Movement));
   assert!(s.tick(g,1,&pos2,&ev2).is_ok());
   assert!(direct_guard.tick(1,&pos2,&ev2).is_ok());
   println!("CONTRACT,bad_tick=reject,bad_event_tick=reject,nonfinite_gain=reject,nonadjacent_jump=reject,both_paths=true");
   // One fixed source emits at t=0; observer at a moving tile samples an
   // Eulerian field, not a past sample attached to the observer.
   let source=v(9,10);let current=v(8,11);let previous=v(8,10);
   assert!(g.slots.contains(&current)&&g.slots.contains(&previous));
   let age=1;let prev_response=b.value(source,previous,age);
   let current_response=b.value(source,current,age);
   assert_ne!(prev_response,current_response);assert_eq!(current_response,0.);
   let source_now=v(16,10);
   let moved_source_wrong=b.value(source_now,previous,age);
   assert_ne!(prev_response,moved_source_wrong);
   println!("NEGATIVE,historical_receiver_attached,correct_current={current_response:e},wrong_previous={prev_response:e}");
   println!("NEGATIVE,historical_source_relocated,correct={prev_response:e},wrong_current_source={moved_source_wrong:e}");
   println!("CONTRACT,unknown_source=reject,outside_receiver_envelope=reject,stale_model=reject,inside_route_change=accept");
   // A full re-route staying in the admitted envelope requires no new bank.
   // Reverse the first NPC after tick 40, leaving all emitted events unchanged.
   let mut alternative=(0..H).map(|t|input(g,t,0,false)).collect::<Inputs>();
   let r=&g.routes[0];for t in 41..H{alternative[t].0[0]=r[(80+r.len()*H-t)%r.len()];}
   let (_,_,_,_,error,_,_)=session(g,b,&alternative,false);
   println!("CONTRACT,reroute_full_history_max_error={error:e}");

}
fn visual(g:&Scene,data:&Inputs,d:&[[f64;NPCS]],s:&[[f64;NPCS]]) {
   // SVG generated solely from actual numerical inputs/results; no synthetic art.
   let mut svg=String::from(r##"<svg xmlns="http://www.w3.org/2000/svg" width="900" height="630" viewBox="0 0 900 630"><rect width="900" height="630" fill="#f8fafb"/><g font-family="system-ui, sans-serif" fill="#243341"><text x="30" y="28" font-size="20" font-weight="bold">Moving observers · fixed wave field</text><text x="30" y="48" font-size="13">Artificial game map, discrete response: four NPC routes (no actual acoustic units)</text>"##);
   let p=|i:usize|{let(x,y)=xy(i);(30.+x as f64*7.,65.+y as f64*7.)};
   write!(svg,r##"<rect x="26" y="61" width="449" height="253" fill="#e5efed" stroke="#80948c"/><rect x="362.5" y="61" width="112.5" height="98" fill="#dfe5eb"/>"##).unwrap();
   for y in 0..L{for x in 0..W{
      let a=v(x,y);let (px,py)=p(a);
      if x<W-1&&!g.adj[a].contains(&v(x+1,y)){write!(svg,r##"<path d="M {} {} v7" stroke="#263840" stroke-width="2"/>"##,px+3.5,py-3.5).unwrap();}
      if y<L-1&&!g.adj[a].contains(&v(x,y+1)){write!(svg,r##"<path d="M {} {} h7" stroke="#263840" stroke-width="2"/>"##,px-3.5,py+3.5).unwrap();}
   }}
   let colors=["#bd5837","#356eae","#087c5c","#805eac"];
   for (i,r) in g.routes.iter().enumerate(){
      let line=r.iter().chain(r.first()).map(|&a|{let(x,y)=p(a);format!("{x},{y}")}).collect::<Vec<_>>().join(" ");
      write!(svg,r#"<polyline points="{line}" stroke="{}" stroke-width="2" fill="none"/>"#,colors[i]).unwrap();
      let(x,y)=p(data[48].0[i]);write!(svg,r#"<circle cx="{x}" cy="{y}" r="5" fill="{}" stroke="white" stroke-width="1"/>"#,colors[i]).unwrap();
   }
   for &src in &g.sources{let(x,y)=p(src);write!(svg,r##"<circle cx="{x}" cy="{y}" r="3" stroke="#263840" fill="#f6ba42" stroke-width="1"/>"##).unwrap();}
   write!(svg,r##"<circle cx="502" cy="78" r="4" fill="#f6ba42" stroke="#263840"/><text x="516" y="83" font-size="13">Wave source (footsteps / bells)</text><text x="500" y="106" font-size="13">Circles: NPC positions at tick 48</text><text x="500" y="126" font-size="13">Lines: allowed moving routes</text><text x="500" y="146" font-size="13">Dark barriers: no lattice connection</text><text x="500" y="166" font-size="13">NPC 4 remains in isolated room</text><text x="30" y="337" font-size="15" font-weight="bold">Observed amplitude by tick · direct vs. shared</text><text x="30" y="356" font-size="12">Solid: direct. Dotted: shared, overlapping. Shared vertical scale per panel.</text>"##).unwrap();
   let maxv=d.iter().flatten().fold(0f64,|m,x|m.max(x.abs())).max(1e-8);
   for i in 0..NPCS{
      let y0=386.+i as f64*54.;
      write!(svg,r##"<text x="30" y="{}" font-size="12" fill="{}">NPC {}</text><line x1="90" y1="{y0}" x2="860" y2="{y0}" stroke="#d1d8db"/>"##,y0+4.,colors[i],i+1).unwrap();
      for (n,series) in [d,s].iter().enumerate(){
         let line=series.iter().enumerate().map(|(t,a)|format!("{:.2},{:.3}",90.+770.*t as f64/(H-1) as f64,y0-25.*a[i]/maxv)).collect::<Vec<_>>().join(" ");
         write!(svg,r#"<polyline points="{line}" stroke="{}" stroke-width="{}" fill="none" {} />"#,if n==0{colors[i]}else{"#193039"},if n==0{"2"}else{"0.8"},if n==1{"stroke-dasharray=\"3 2\""}else{""}).unwrap();
      }
   }
   svg.push_str(r#"<text x="90" y="610" font-size="12">0</text><text x="835" y="610" font-size="12">159</text></g></svg>"#);
   fs::write("results/map-observations.svg",svg).unwrap();
   let mut csv=String::from("tick,npc,x,y,direct,shared\n");
   for t in 0..H{for i in 0..NPCS{let(x,y)=xy(data[t].0[i]);writeln!(csv,"{t},{},{x},{y},{:.17e},{:.17e}",i+1,d[t][i],s[t][i]).unwrap();}}
   fs::write("results/observations.csv",csv).unwrap();
}
fn main(){
   let g=make_scene(false);
   let warm=Bank::prepare(&g);negatives(&g,&warm);
   let source_slots=g.sources.len();let recv_slots=g.slots.len();
   println!("model,N={N},edges={},sources={source_slots},receivers={recv_slots},NPCs={NPCS},H={H},bank_logical_B={},core_temporary_logical_B={},omitted={},dense_values_B={},direct_state_B={}",g.edges.len(),warm.logical(),warm.core_bytes,warm.omitted,source_slots*recv_slots*H*8,N*3*8);
   let data=(0..H).map(|t|input(&g,t,0,false)).collect::<Inputs>();
   let (_,_,_,_,_,d,s)=session(&g,&warm,&data,false);
   assert!(d.iter().all(|x|x[3]==0.));assert!(s.iter().all(|x|x[3]==0.));
   // All observed samples must include genuine values in reachable NPC routes.
   for i in 0..3{assert!(d.iter().any(|a|a[i].abs()>1e-6));}
   visual(&g,&data,&d,&s);
   println!("case,rep,events,sessions,prep_us,direct_total_us,shared_total_us,shared_including_prep_us,direct_peak_tick_us,shared_peak_tick_us,max_error,history_B");
   for rep in 0..5{
      let begin=Instant::now();let b=Bank::prepare(&g);let prep=begin.elapsed().as_secs_f64()*1e6;
      for dense in [false,true]{
         let mut ds=0.;let mut ss=0.;let mut dp:f64=0.;let mut sp:f64=0.;let mut e:f64=0.;
         let mut count=0;let k=if dense{4}else{8};
         for i in 0..k{
            let data=(0..H).map(|t|input(&g,t,i,dense)).collect::<Inputs>();
            let evn=data.iter().map(|(_,ev)|ev.len()).sum::<usize>(); count=evn;
            let (a,c,ap,cp,err,_,_)=session(&g,&b,&data,(i+rep)%2==1);
            ds+=a;ss+=c;dp=dp.max(ap);sp=sp.max(cp);e=e.max(err);
         }
         println!("{},{rep},{count},{k},{prep:.4},{ds:.4},{ss:.4},{:.4},{dp:.4},{sp:.4},{e:.8e},{}",if dense{"many"}else{"few"},prep+ss,count*std::mem::size_of::<Event>());
      }
   }
}
