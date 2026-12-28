use wsg_edge::*;
use wsg_core::{Event,Model};
use std::{time::Instant,mem::size_of,collections::BTreeMap,fs};
const N:usize=256;
const SRC:[usize;S]=[0,8,64,72,128,136,192,200];
const ID:u64=0x20261229_00006404;
const SCALE:f64=(1u32<<(K_FRAC+G_FRAC))as f64;
fn dist(a:usize,b:usize)->usize{let d=a.abs_diff(b);d.min(N-d)}
fn prep<const R:usize>(m:&Model,rec:&[usize;R],id:u64)->Vec<u8>{
 // Host: one representative solve for all ring displacement classes, as all source kernels are translations.
 let targets=(0..H).collect::<Vec<_>>();
 let response=m.direct(&[0],&targets,H,&[Event{source:0,gain:1.,delay:0}]).unwrap();
 let mut mapping=vec![];let mut rows=BTreeMap::<usize,u8>::new();let mut starts=vec![];
 for s in SRC{for r in rec{let d=dist(s,*r);if d>=H{mapping.push(255);}else{
  let j=match rows.get(&d){Some(&j)=>j,None=>{let j=rows.len()as u8;rows.insert(d,j);starts.push(d);j}};
  mapping.push(j);
 }}}
 let mut buf=b"WSI1".to_vec();buf.extend_from_slice(&id.to_le_bytes());
 buf.push(S as u8);buf.extend_from_slice(&(R as u16).to_le_bytes());buf.push(H as u8);buf.push(K_FRAC);buf.push(starts.len()as u8);
 buf.extend_from_slice(&mapping);
 let mut samples=vec![];for d in starts{
  buf.push(d as u8);buf.extend_from_slice(&(samples.len()as u16).to_le_bytes());
  for t in 0..H{let v=response[t*H+d];if t<d{assert_eq!(v,0.);continue;}
   let q=(v*(1u32<<K_FRAC)as f64).round();assert!(q>=i16::MIN as f64&&q<=i16::MAX as f64);
   samples.push(q as i16);
  }
 }
 for v in samples {buf.extend_from_slice(&v.to_le_bytes());}
 buf
}
struct Direct{old:[i32;N],u:[i32;N]}
impl Direct{
 fn new()->Self{Self{old:[0;N],u:[0;N]}}
 fn tick<const R:usize>(&mut self,batch:&[Input],rec:&[usize;R])->[i32;R]{
  // Same w=1/8 graph, Q21 states. i64 for intermediate checked narrowing.
  for i in 0..N{let v=self.u[i]as i64;let old=self.old[i]as i64;
   let diff=self.u[(i+N-1)%N]as i64+self.u[(i+1)%N]as i64-2*v;
   self.old[i]=i32::try_from(2*v-old+diff/8).unwrap();
  }
  for e in batch{let i=SRC[e.source as usize];self.old[i]=self.old[i].checked_add((e.gain as i32)<<K_FRAC).unwrap();}
  std::mem::swap(&mut self.old,&mut self.u);
  std::array::from_fn(|i|self.u[rec[i]])
 }
}
fn events(k:usize,burst:bool)->Vec<Vec<Input>>{
 let mut ev=vec![vec![];H];
 for i in 0..k{let t=if burst{0}else{(i*7)%H};ev[t].push(Input{source:(i%S)as u8,gain:if i%3==0{-256}else{384}});}
 ev
}
fn reference<const R:usize>(m:&Model,rec:&[usize;R],ev:&[Vec<Input>])->Vec<f64>{
 let e=ev.iter().enumerate().flat_map(|(t,v)|v.iter().map(move|x|Event{source:SRC[x.source as usize],gain:x.gain as f64/256.,delay:t})).collect::<Vec<_>>();
 m.direct(&SRC,rec,H,&e).unwrap()
}
fn validate<const R:usize>(m:&Model,rec:&[usize;R],packet:&[u8]){
 let bank=Bank::<R>::parse(packet,ID).unwrap();
 // Cross-check all S*R*H unit responses in original direction via frozen core; exact support zero.
 let mut max=0f64;let mut omitted=0usize;
 for (s,&src) in SRC.iter().enumerate(){
   let a=m.direct(&[src],rec,H,&[Event{source:src,gain:1.,delay:0}]).unwrap();
   for r in 0..R{for t in 0..H{
    let v=a[t*R+r];let y=bank.coefficient(s,r,t);
    if t<dist(src,rec[r]) {assert_eq!(v,0.);assert!(y.is_none());omitted+=1;}
    let d=y.unwrap_or(0)as f64/(1u32<<K_FRAC)as f64;
    max=max.max((d-v).abs());
   }}
 }
 assert!(max<=0.5/(1u32<<K_FRAC)as f64+1e-12);
 println!("# unit R={R} {} samples omitted={omitted} max quantization {:.9e}",S*R*H,max);
}
fn invalid<const R:usize>(packet:&[u8]){
 assert!(matches!(Bank::<R>::parse(packet,ID+1),Err(Error::Contract)));
 for n in [0,17,packet.len()-1]{assert!(Bank::<R>::parse(&packet[..n],ID).is_err());}
 let mut p=packet.to_vec();p[18]=254;assert!(matches!(Bank::<R>::parse(&p,ID),Err(Error::Packet)));
 let mut p=packet.to_vec();p[18+S*R]=64;assert!(matches!(Bank::<R>::parse(&p,ID),Err(Error::Packet)));
 let b=Bank::<R>::parse(packet,ID).unwrap();let mut s=Session::new(&b,ID).unwrap();
 let bad=[Input{source:0,gain:1},Input{source:8,gain:1}];assert!(matches!(s.step(&bad),Err(Error::InvalidEvent)));assert_eq!(s.tick(),0);
 assert!(matches!(s.step(&[Input{source:0,gain:i16::MIN}]),Err(Error::InvalidEvent)));assert_eq!(s.tick(),0);
 assert!(matches!(s.step(&[Input{source:0,gain:0};17]),Err(Error::TooManyEvents)));assert_eq!(s.tick(),0);
 let x=s.step(&[Input{source:0,gain:MAX_GAIN};16]).unwrap();assert!(x.values.iter().all(|x|x.abs()<=MAX_ACC));
 assert!(matches!(s.step(&[Input{source:0,gain:1}]),Err(Error::TooManyEvents)));assert_eq!(s.tick(),1);
 for _ in 1..H{let x=s.step(&[]).unwrap();assert!(x.values.iter().all(|x|x.abs()<=MAX_ACC));}
 assert!(matches!(s.step(&[]),Err(Error::Finished)));
}
fn med(v:&mut[f64])->f64{v.sort_by(f64::total_cmp);v[v.len()/2]}
fn us(t:Instant)->f64{t.elapsed().as_secs_f64()*1e6}
fn bench<const R:usize>(name:&str,m:&Model,rec:&[usize;R],ev:&[Vec<Input>],packet:&[u8]){
 let oracle=reference(m,rec,ev);let bank=Bank::<R>::parse(packet,ID).unwrap();
 let mut a=vec![];let mut b=vec![];let mut err=0f64;let mut direct_err=0f64;let mut vmax=0;let mut max_macs=0;let mut visits=0usize;let mut macs=0usize;
 // identical session time window; output all requested t/r in caller arrays for both.
 for k in 0..7{
  let f=||{let t=Instant::now();let mut d=Direct::new();let y=ev.iter().map(|v|d.tick(v,rec)).collect::<Vec<_>>();(us(t),y)};
  let g=||{let t=Instant::now();let mut d=Session::new(&bank,ID).unwrap();let y=ev.iter().map(|v|d.step(v).unwrap().values).collect::<Vec<_>>();(us(t),y)};
  let ((dt,x),(st,y))=if k%2==0{let x=f();let y=g();(x,y)}else{let y=g();let x=f();(x,y)};
  a.push(dt);b.push(st);
  for t in 0..H{for r in 0..R{let z=oracle[t*R+r];err=err.max((y[t][r]as f64/SCALE-z).abs());direct_err=direct_err.max((x[t][r]as f64/SCALE-z).abs());}}
 }
 let mut s=Session::new(&bank,ID).unwrap();
 for e in ev{let y=s.step(e).unwrap();vmax=vmax.max(y.visits);max_macs=max_macs.max(y.macs);visits+=y.visits as usize;macs+=y.macs as usize;}
 let k=ev.iter().map(|x|x.len()).sum::<usize>();
 let bound=ev.iter().flatten().map(|x|x.gain.abs()as f64/256.).sum::<f64>()*0.5/(1u32<<K_FRAC)as f64;
 assert!(err<=bound+1e-12);assert!(direct_err<=0.01);
 println!("{name},{R},{k},{},{},{},{},{},{},{},{:.3},{:.3},{:.9e},{:.9e},{:.9e}",packet.len(),size_of::<Bank<R>>(),size_of::<Session<R>>(),visits,macs,vmax,max_macs,med(&mut a),med(&mut b),err,direct_err,bound);
}
fn main(){
 let edges=(0..N).map(|i|(i,(i+1)%N,0.125)).collect::<Vec<_>>();
 let m=Model::new(N,&edges,0.).unwrap();
 let rs=[0,64,128,192];let ra=std::array::from_fn::<_,N,_>(|i|i);
 let mut t=vec![];let mut full=vec![];let mut packet=vec![];let mut all=vec![];
 for _ in 0..7{let now=Instant::now();packet=prep(&m,&rs,ID);t.push(us(now));let now=Instant::now();all=prep(&m,&ra,ID);full.push(us(now));}
 println!("# upper-device prep us: 4rx={:.3}, full={:.3}",med(&mut t),med(&mut full));
 let mut p4=vec![];let mut pa=vec![];for _ in 0..7{let t=Instant::now();std::hint::black_box(Bank::<4>::parse(&packet,ID).unwrap());p4.push(us(t));let t=Instant::now();std::hint::black_box(Bank::<N>::parse(&all,ID).unwrap());pa.push(us(t));}
 println!("# contract packet parse us: 4rx={:.3}, full={:.3}; direct state={} bytes, output4=16, outputfull=1024",med(&mut p4),med(&mut pa),size_of::<Direct>());
 validate(&m,&rs,&packet);validate(&m,&ra,&all);invalid::<4>(&packet);invalid::<N>(&all);
 fs::write("results/edge4.bin",&packet).unwrap();fs::write("results/edge-full.bin",&all).unwrap();
 println!("case,receivers,events,packet_B,bank_struct_B,session_struct_B,pair_visits,macs,peak_visits,peak_macs,direct_us,cached_us,cached_error,direct_error,quant_bound");
 for n in [4,16]{bench("distributed",&m,&rs,&events(n,false),&packet);}
 bench("burst16",&m,&rs,&events(16,true),&packet);
 bench("full_burst16",&m,&ra,&events(16,true),&all);
 // Extreme valid input: all 16 at same source and same tick, +MAX_GAIN, compare full output.
 let mut ev=vec![vec![];H];ev[0]=vec![Input{source:0,gain:MAX_GAIN};16];bench("max_gain16",&m,&rs,&ev,&packet);
}
