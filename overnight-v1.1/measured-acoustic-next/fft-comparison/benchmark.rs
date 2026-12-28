// Exact input/output reference uses the same measured IRs and synthetic
// pulse scheduling as ../benchmark.rs. FFT path uses Apple's double vDSP.
use std::{collections::BTreeMap,fs,time::Instant,hint::black_box,ffi::c_void};
fn u16le(b:&[u8])->u16{u16::from_le_bytes(b.try_into().unwrap())}
fn u32le(b:&[u8])->u32{u32::from_le_bytes(b.try_into().unwrap())}
fn read_ir(p:&str)->Vec<i64>{
 let b=fs::read(p).unwrap();assert_eq!(&b[..4],b"RIFF");assert_eq!(&b[8..12],b"WAVE");
 let mut i=12;let mut fmt=None;let mut data=None;
 while i+8<=b.len(){let n=u32le(&b[i+4..i+8]) as usize;let c=&b[i+8..i+8+n];
  if &b[i..i+4]==b"fmt "{fmt=Some((u16le(&c[..2]),u16le(&c[2..4]),u32le(&c[4..8]),u16le(&c[14..16])));}
  if &b[i..i+4]==b"data"{data=Some(c);}i+=8+n+n%2;}
 assert_eq!(fmt,Some((1,1,96000,24)));let d=data.unwrap();assert_eq!(d.len()%3,0);
 d.chunks_exact(3).map(|c|(i32::from_le_bytes([0,c[0],c[1],c[2]])>>8) as i64).collect()
}
#[derive(Clone)]
struct Event{d:usize,g:i64,h:Vec<i64>}
fn make_events(n:usize,m:usize,hetero:bool)->Vec<Event>{
 (0..n).map(|i|{
  let d=if i==1{0}else{i*3079};
  let mut h=(0..m).map(|j|((j as i64*19+11)%17)-8).collect::<Vec<_>>();
  if hetero{h[0]+=i as i64;}
  Event{d,g:[-2,3,1,-1][i%4],h}
 }).collect()
}
fn f_len(es:&[Event])->usize{es.iter().map(|e|e.d+e.h.len()).max().unwrap()}
fn accumulate(y:&mut[i64],d:usize,g:i64,k:&[i64]){
 if g!=0{for (a,b) in y[d..d+k.len()].iter_mut().zip(k){*a+=g* *b;}}
}
fn force(es:&[Event])->Vec<i64>{
 let mut f=vec![0;f_len(es)];
 for e in es{accumulate(&mut f,e.d,e.g,&e.h);}f
}
fn direct(k:&[i64],es:&[Event])->Vec<i64>{
 let f=force(es);let mut y=vec![0;k.len()+f.len()-1];
 for (d,g) in f.into_iter().enumerate(){accumulate(&mut y,d,g,k);}y
}
fn raw(k:&[i64],es:&[Event])->Vec<i64>{
 let mut y=vec![0;k.len()+f_len(es)-1];
 for e in es{for (t,&x) in e.h.iter().enumerate(){accumulate(&mut y,e.d+t,e.g*x,k);}}y
}
struct Group{template:Vec<i64>,placements:Vec<(usize,i64)>}
fn groups(es:&[Event])->Vec<Group>{
 let mut b=BTreeMap::<Vec<i64>,Vec<(usize,i64)>>::new();
 for e in es{b.entry(e.h.clone()).or_default().push((e.d,e.g));}
 b.into_iter().map(|(template,placements)|Group{template,placements}).collect()
}
fn prep(k:&[i64],h:&[i64])->Vec<i64>{
 let mut t=vec![0;k.len()+h.len()-1];for (i,&g) in h.iter().enumerate(){accumulate(&mut t,i,g,k);}t
}
fn share_cold(k:&[i64],es:&[Event])->Vec<i64>{
 let mut y=vec![0;k.len()+f_len(es)-1];
 // Stream groups one at a time to avoid unnecessarily large cold cache.
 for g in groups(es){let t=prep(k,&g.template);for (d,a) in g.placements{accumulate(&mut y,d,a,&t);}}y
}
fn share_prepare(k:&[i64],es:&[Event])->Vec<(Vec<i64>,Vec<(usize,i64)>)>{
 groups(es).into_iter().map(|g|(prep(k,&g.template),g.placements)).collect()
}
fn share_warm(outlen:usize,p:&[(Vec<i64>,Vec<(usize,i64)>)])->Vec<i64>{
 let mut y=vec![0;outlen];for (t,es) in p{for &(d,a) in es{accumulate(&mut y,d,a,t);}}y
}
#[repr(C)]
struct Split{re:*mut f64,im:*mut f64}
#[link(name="Accelerate",kind="framework")]
extern "C"{
 fn vDSP_create_fftsetupD(log2n:usize,radix:i32)->*mut c_void;
 fn vDSP_destroy_fftsetupD(s:*mut c_void);
 fn vDSP_fft_zipD(s:*mut c_void,c:*const Split,stride:isize,log2n:usize,dir:i32);
 fn vDSP_fft_zripD(s:*mut c_void,c:*const Split,stride:isize,log2n:usize,dir:i32);
}
struct FFT{n:usize,log:usize,p:*mut c_void}
impl FFT{
 fn new(n:usize)->Self{assert!(n.is_power_of_two());let log=n.trailing_zeros() as usize;
  let p=unsafe{vDSP_create_fftsetupD(log,0)};assert!(!p.is_null());Self{n,log,p}}
 fn transform(&self,re:&mut[f64],im:&mut[f64],forward:bool){
  assert_eq!(re.len(),self.n);assert_eq!(im.len(),self.n);
  let c=Split{re:re.as_mut_ptr(),im:im.as_mut_ptr()};
  unsafe{vDSP_fft_zipD(self.p,&c,1,self.log,if forward{1}else{-1});}
 }
 fn transform_real(&self,re:&mut[f64],im:&mut[f64],forward:bool){
  assert_eq!(re.len(),self.n/2);assert_eq!(im.len(),self.n/2);
  let c=Split{re:re.as_mut_ptr(),im:im.as_mut_ptr()};
  unsafe{vDSP_fft_zripD(self.p,&c,1,self.log,if forward{1}else{-1});}
 }
}
impl Drop for FFT{fn drop(&mut self){unsafe{vDSP_destroy_fftsetupD(self.p)}}}
struct FFTCache{plan:FFT,kr:Vec<f64>,ki:Vec<f64>}
impl FFTCache{
 fn new(k:&[i64],n:usize)->Self{let plan=FFT::new(n);let mut kr=vec![0.;n];let mut ki=vec![0.;n];for (y,&x) in kr.iter_mut().zip(k){*y=x as f64;}
  plan.transform(&mut kr,&mut ki,true);Self{plan,kr,ki}}
 fn apply(&self,es:&[Event],outlen:usize)->(Vec<f64>,f64){
  let n=self.plan.n;let f=force(es);
  let mut r=vec![0.;n];let mut i=vec![0.;n];
  for (y,&x) in r.iter_mut().zip(&f){*y=x as f64;}
  self.plan.transform(&mut r,&mut i,true);
  for j in 0..n{let a=r[j];let b=i[j];r[j]=a*self.kr[j]-b*self.ki[j];i[j]=a*self.ki[j]+b*self.kr[j];}
  self.plan.transform(&mut r,&mut i,false);
  let mut max_im:f64=0.;
  let norm=1./n as f64;
  for x in &mut r{*x*=norm;}
  for &x in &i{max_im=max_im.max(x.abs()*norm);}
  r.truncate(outlen);(r,max_im)
 }
}
struct RealFFTCache{plan:FFT,kr:Vec<f64>,ki:Vec<f64>,r:Vec<f64>,i:Vec<f64>}
impl RealFFTCache{
 fn new(k:&[i64],n:usize)->Self{
  let plan=FFT::new(n);let mut kr=vec![0.;n/2];let mut ki=vec![0.;n/2];
  for (j,&x) in k.iter().enumerate(){if j%2==0{kr[j/2]=x as f64;}else{ki[j/2]=x as f64;}}
  plan.transform_real(&mut kr,&mut ki,true);Self{plan,kr,ki,r:vec![0.;n/2],i:vec![0.;n/2]}
 }
 fn apply(&mut self,es:&[Event],outlen:usize)->Vec<f64>{
  let n=self.plan.n;let r=&mut self.r;let i=&mut self.i;
  // Reusable scratch. Fill the packed excitation directly (no full input
  // Vec or repeated allocation). The exact i64/f64 count bound is <2^53.
  r.fill(0.);i.fill(0.);
  for e in es{for (j,&x) in e.h.iter().enumerate(){let t=e.d+j;let v=(e.g*x) as f64;if t%2==0{r[t/2]+=v;}else{i[t/2]+=v;}}}
  self.plan.transform_real(r,i,true);
  r[0]*=self.kr[0];i[0]*=self.ki[0];
  for j in 1..n/2{let a=r[j];let b=i[j];r[j]=a*self.kr[j]-b*self.ki[j];i[j]=a*self.ki[j]+b*self.kr[j];}
  self.plan.transform_real(r,i,false);
  let norm=1./(4.*n as f64);
  (0..outlen).map(|j|if j%2==0{r[j/2]*norm}else{i[j/2]*norm}).collect()
 }
}
fn check_fft(v:&[f64],exact:&[i64])->(f64,usize){
 assert_eq!(v.len(),exact.len());let mut max:f64=0.;let mut bad=0;
 for (&a,&b) in v.iter().zip(exact){assert!(a.is_finite());max=max.max((a-b as f64).abs());if a.round() as i64!=b{bad+=1;}}
 (max,bad)
}
fn ms(t:Instant)->f64{t.elapsed().as_secs_f64()*1e3}
fn med(v:&mut[f64])->f64{v.sort_by(f64::total_cmp);v[v.len()/2]}
fn main(){
 let ks=[read_ir("../data-local/x06y06.wav"),read_ir("../data-local/x06y07.wav")];
 println!("ir\tcase\tm\tevents\tgroups\toutlen\tfft_len\tdirect_ms\tshare_cold_ms\tshare_prep_ms\tshare_warm_ms\tfft_cold_ms\tfft_prep_ms\tfft_warm_ms\tfft_max_abs_error\tfft_max_imag\trounded_mismatch\tshared_payload_bytes\trfft_cold_ms\trfft_prep_ms\trfft_warm_ms\trfft_max_abs_error\trfft_rounded_mismatch");
 for (idx,k) in ks.iter().enumerate(){for (name,m,n,hetero) in [("short_single",1,1,false),("same_single",64,1,false),("same_12",64,12,false),("same_48",64,48,false),("distinct_48",64,48,true)]{
  let es=make_events(n,m,hetero);let outlen=k.len()+f_len(&es)-1;let nf=outlen.next_power_of_two();let count=groups(&es).len();
  assert_eq!(count,if hetero{n}else{1});
  let bound=k.iter().map(|x|x.abs() as i128).max().unwrap()
   *es.iter().map(|e|e.g.abs() as i128*e.h.iter().map(|x|x.abs() as i128).sum::<i128>()).sum::<i128>();
  assert!(bound<(1i128<<53)); // exact integer->f64 input and reference values
  let expected=raw(k,&es);assert_eq!(direct(k,&es),expected);
  let mut d=vec![];let mut s=vec![];let mut sp=vec![];let mut sw=vec![];let mut f=vec![];let mut fp=vec![];let mut fw=vec![];
  let mut max_abs:f64=0.;let mut max_im:f64=0.;let mut rounded_bad=0;let mut payload=0;
  let mut rf=vec![];let mut rfp=vec![];let mut rfw=vec![];let mut rf_max:f64=0.;let mut rf_bad=0;
  for _ in 0..5{
   let t=Instant::now();let a=black_box(direct(k,&es));d.push(ms(t));assert_eq!(a,expected);
   let t=Instant::now();let a=black_box(share_cold(k,&es));s.push(ms(t));assert_eq!(a,expected);
   let t=Instant::now();let cache=black_box(share_prepare(k,&es));sp.push(ms(t));
   payload=cache.iter().map(|(x,_)|x.len()*8).sum();
   let t=Instant::now();let a=black_box(share_warm(outlen,&cache));sw.push(ms(t));assert_eq!(a,expected);drop(cache);
   let t=Instant::now();let cold=FFTCache::new(k,nf);let (v,im)=black_box(cold.apply(&es,outlen));drop(cold);f.push(ms(t));
   let (err,bad)=check_fft(&v,&expected);max_abs=max_abs.max(err);max_im=max_im.max(im);rounded_bad=rounded_bad.max(bad);
   let t=Instant::now();let warm=black_box(FFTCache::new(k,nf));fp.push(ms(t));
   let t=Instant::now();let (v,im)=black_box(warm.apply(&es,outlen));fw.push(ms(t));
   let (err,bad)=check_fft(&v,&expected);max_abs=max_abs.max(err);max_im=max_im.max(im);rounded_bad=rounded_bad.max(bad);
   let t=Instant::now();let mut cold=RealFFTCache::new(k,nf);let v=black_box(cold.apply(&es,outlen));drop(cold);rf.push(ms(t));
   let (err,bad)=check_fft(&v,&expected);rf_max=rf_max.max(err);rf_bad=rf_bad.max(bad);
   let t=Instant::now();let mut warm=black_box(RealFFTCache::new(k,nf));rfp.push(ms(t));
   black_box(warm.apply(&es,outlen));
   let t=Instant::now();let v=black_box(warm.apply(&es,outlen));rfw.push(ms(t));
   let (err,bad)=check_fft(&v,&expected);rf_max=rf_max.max(err);rf_bad=rf_bad.max(bad);
  }
  println!("{idx}\t{name}\t{m}\t{n}\t{count}\t{outlen}\t{nf}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{:.9e}\t{:.9e}\t{}\t{}\t{:.6}\t{:.6}\t{:.6}\t{:.9e}\t{}",med(&mut d),med(&mut s),med(&mut sp),med(&mut sw),med(&mut f),med(&mut fp),med(&mut fw),max_abs,max_im,rounded_bad,payload,med(&mut rf),med(&mut rfp),med(&mut rfw),rf_max,rf_bad);
 }}
}
