//! Synthetic non-language, non-music linear synthesis stage.
//! No actual TTS model, weights, speaker, codec, or generated audio.
use std::{f64::consts::TAU,hint::black_box,time::Instant};
#[derive(Clone,Copy,Debug)]
struct Case{label:&'static str,frames:usize,ch:usize,up:usize,p:usize,h:usize,kind:u8,queries:usize}
const CASES:[Case;7]=[
 Case{label:"single-short-once",frames:1,ch:1,up:8,p:7,h:31,kind:0,queries:1},
 Case{label:"one-stage-dense",frames:512,ch:4,up:8,p:1,h:15,kind:0,queries:8},
 Case{label:"two-stage-short-once",frames:512,ch:4,up:8,p:7,h:31,kind:0,queries:1},
 Case{label:"two-stage-short-repeated",frames:512,ch:4,up:8,p:7,h:31,kind:0,queries:8},
 Case{label:"two-stage-sparse",frames:512,ch:4,up:8,p:7,h:31,kind:1,queries:8},
 Case{label:"two-stage-burst",frames:512,ch:4,up:8,p:7,h:31,kind:2,queries:8},
 Case{label:"long-dense",frames:1024,ch:2,up:2,p:128,h:4096,kind:0,queries:1},
];
fn sec(t:Instant)->f64{t.elapsed().as_secs_f64()*1e6}
fn med(mut v:Vec<f64>)->f64{v.sort_by(f64::total_cmp);v[v.len()/2]}
fn coeff(i:usize,j:usize,d:usize)->f64{(((i*37+j*13)%17) as f64-8.)/d as f64}
fn pulses(c:Case)->Vec<Vec<f64>>{(0..c.ch).map(|k|if c.p==1{vec![1.]}
 else{(0..c.p).map(|i|coeff(i,k,128)).collect()}).collect()}
fn filters(c:Case)->Vec<Vec<f64>>{(0..c.ch).map(|k|(0..c.h).map(|i|coeff(i,k+5,256)).collect()).collect()}
fn controls(c:Case,var:usize)->Vec<Vec<f64>>{
 (0..c.ch).map(|j|(0..c.frames).map(|i|{
  let active=match c.kind{0=>true,1=>i%8==0,2=>i>=64&&i<128,_=>false};
  let x=if active{coeff(i+var*11,j,16)}else{0.};x
 }).collect()).collect()
}
fn add_scaled(dst:&mut[f64],k:&[f64],a:f64){for (u,&v)in dst.iter_mut().zip(k){*u+=a*v;}}
fn conv(a:&[f64],b:&[f64])->Vec<f64>{
 let mut y=vec![0.;a.len()+b.len()-1];
 for(i,&v)in a.iter().enumerate(){if v!=0.{add_scaled(&mut y[i..i+b.len()],b,v);}}
 y
}
fn outlen(c:Case)->usize{(c.frames-1)*c.up+c.p+c.h-1}
fn direct_stages(c:Case,x:&[Vec<f64>],p:&[Vec<f64>],h:&[Vec<f64>])->Vec<f64>{
 if c.p==1&&p.iter().all(|v|v[0]==1.){return prepared_scatter(c,x,h);}
 let mut y=vec![0.;outlen(c)];
 for j in 0..c.ch{
  if c.p==1{
   // Existing zero-aware transposed convolution: no inserted zeros processed.
   for(i,&v)in x[j].iter().enumerate(){if v!=0.{let k=i*c.up;add_scaled(&mut y[k..k+c.h],&h[j],v*p[j][0]);}}
   continue
  }
  let mut a=vec![0.;(c.frames-1)*c.up+c.p];
  for(i,&v)in x[j].iter().enumerate(){if v!=0.{let k=i*c.up;add_scaled(&mut a[k..k+c.p],&p[j],v);}}
  // Optimized direct FIR: avoid multiplying known zero samples; no zero insertion loop.
  for(i,&v)in a.iter().enumerate(){if v!=0.{add_scaled(&mut y[i..i+c.h],&h[j],v);}}
 }
 y
}
fn prepare(p:&[Vec<f64>],h:&[Vec<f64>])->Vec<Vec<f64>>{
 p.iter().zip(h).map(|(a,b)|if a.len()==1&&a[0]==1.{b.clone()}else{conv(a,b)}).collect()
}
// Exactly an existing direct scatter form of a zero-aware ConvTranspose-like
// operation with fixed kernels, no bias, no cropping, stride=up.
fn prepared_scatter(c:Case,x:&[Vec<f64>],k:&[Vec<f64>])->Vec<f64>{
 let mut y=vec![0.;outlen(c)];
 for j in 0..c.ch{let len=k[j].len();for (i,&v)in x[j].iter().enumerate(){
 if v!=0.{let at=i*c.up;add_scaled(&mut y[at..at+len],&k[j],v);}
 }}
 y
}
#[derive(Clone,Copy,Default)]struct Z{r:f64,i:f64}
impl Z{
 fn add(self,b:Self)->Self{Self{r:self.r+b.r,i:self.i+b.i}}
 fn sub(self,b:Self)->Self{Self{r:self.r-b.r,i:self.i-b.i}}
 fn mul(self,b:Self)->Self{Self{r:self.r*b.r-self.i*b.i,i:self.r*b.i+self.i*b.r}}
 fn conj(self)->Self{Self{r:self.r,i:-self.i}}
 fn cis(x:f64)->Self{Self{r:x.cos(),i:x.sin()}}
}
struct Plan{n:usize,rev:Vec<usize>,tw:Vec<Z>}
impl Plan{
 fn new(n:usize)->Self{assert!(n.is_power_of_two());let b=n.trailing_zeros();Self{n,rev:(0..n).map(|i|i.reverse_bits()>>(usize::BITS-b)).collect(),tw:(0..n/2).map(|i|Z::cis(-TAU*i as f64/n as f64)).collect()}}
 fn fft(&self,a:&mut[Z],inv:bool){
  assert_eq!(a.len(),self.n);
  for i in 0..self.n{if self.rev[i]>i{a.swap(i,self.rev[i]);}}
  let mut l=2;while l<=self.n{for i in (0..self.n).step_by(l){for j in 0..l/2{
   let mut w=self.tw[j*self.n/l];if inv{w=w.conj();}
   let x=a[i+j];let y=a[i+j+l/2].mul(w);a[i+j]=x.add(y);a[i+j+l/2]=x.sub(y);
  }}l*=2;}
  if inv{for a in a{a.r/=self.n as f64;a.i/=self.n as f64;}}
 }
}
struct Ola{block:usize,plan:Plan,spectra:Vec<Vec<Z>>}
fn prepare_ola(c:Case,k:&[Vec<f64>])->Ola{
 let len=k[0].len();let input=(c.frames-1)*c.up+1;
 // Chosen deterministic output-rate block size; not a platform-specific tuning.
 let block=256usize.max(len.next_power_of_two()/2).min(input);
 let plan=Plan::new((block+len-1).next_power_of_two());
 let spectra=k.iter().map(|a|{let mut f=vec![Z::default();plan.n];for (p,&v)in f.iter_mut().zip(a){p.r=v;}plan.fft(&mut f,false);f}).collect();
 Ola{block,plan,spectra}
}
fn overlap_add(c:Case,x:&[Vec<f64>],o:&Ola)->Vec<f64>{
 let mut y=vec![0.;outlen(c)];let input=(c.frames-1)*c.up+1;
 let len=c.p+c.h-1;let mut a=vec![Z::default();o.plan.n];
 for j in 0..c.ch{for at in (0..input).step_by(o.block){
  let valid=o.block.min(input-at);a.fill(Z::default());let mut any=false;
  let first=at.div_ceil(c.up);let end=(at+valid-1)/c.up+1;
  for i in first..end{let v=x[j][i];if v!=0.{a[i*c.up-at].r=v;any=true;}}
  if !any{continue}
  o.plan.fft(&mut a,false);
  for (v,&h)in a.iter_mut().zip(&o.spectra[j]){*v=v.mul(h);}
  o.plan.fft(&mut a,true);
  for (v,f)in y[at..at+valid+len-1].iter_mut().zip(&a){*v+=f.r;}
 }}
 y
}
fn eq(x:&[f64],y:&[f64])->f64{
 assert_eq!(x.len(),y.len());let mut e=0f64;
 for(&a,&b)in x.iter().zip(y){assert!(a.is_finite()&&b.is_finite()&&(a-b).abs()<1e-9+1e-9*b.abs());e=e.max((a-b).abs());}e
}
// Streaming fixed-support scatter. Emit block samples and retain exact tail.
// The benchmark collects emitted values solely for correctness comparison.
fn stream_scatter(c:Case,x:&[Vec<f64>],k:&[Vec<f64>],block:usize)->(Vec<f64>,usize,usize,f64,f64,f64,f64){
 let start_total=Instant::now();
 let len=k[0].len();let mut tail=vec![0.;len-1];let mut emitted=Vec::with_capacity(outlen(c));
 let mut max_active=0;let mut max_terms=0;let mut max_us=0f64;let setup_us=sec(start_total);
 for start in (0..c.frames).step_by(block){
  let b=block.min(c.frames-start);let at=Instant::now();
  let mut work=vec![0.;b*c.up+len-1];work[..tail.len()].copy_from_slice(&tail);
  let mut active=0;
  for j in 0..c.ch{for local in 0..b{let v=x[j][start+local];
    if v!=0.{active+=1;let p=local*c.up;add_scaled(&mut work[p..p+len],&k[j],v);}
  }}
  // Output can be emitted immediately. At end trim to finite declared horizon.
  let take=(b*c.up).min(outlen(c)-emitted.len());
  emitted.extend_from_slice(&work[..take]);
  tail.copy_from_slice(&work[b*c.up..]);
  let elapsed=sec(at);max_us=max_us.max(elapsed);
  max_active=max_active.max(active);max_terms=max_terms.max(active*len);
 }
 let flush_start=Instant::now();let left=outlen(c)-emitted.len();
 emitted.extend_from_slice(&tail[..left]);
 let flush_us=sec(flush_start);let total_us=sec(start_total);
 (emitted,max_active,max_terms,max_us,total_us,setup_us,flush_us)
}
// Existing causal blocked two-stage interpolation+FIR. Each stage holds
// its pending tail; output values are emitted sequentially. Not an offline
// direct-history rerun. Identity first stage delegates to same one-stage path.
fn stream_stages(c:Case,x:&[Vec<f64>],p:&[Vec<f64>],h:&[Vec<f64>],block:usize)->(Vec<f64>,f64,f64,f64,f64){
 if c.p==1&&p.iter().all(|v|v[0]==1.){let (a,_,_,b,t,s,f)=stream_scatter(c,x,h,block);return(a,b,t,s,f)}
 let start_total=Instant::now();
 let mut pt=vec![vec![0.;c.p-1];c.ch];
 let mut ht=vec![vec![0.;c.h-1];c.ch];
 let mut emitted=Vec::with_capacity(outlen(c));let mut max_us=0f64;let setup_us=sec(start_total);
 for start in (0..c.frames).step_by(block){
   let b=block.min(c.frames-start);let samples=b*c.up;let at=Instant::now();
   let mut out=vec![0.;samples];
   for j in 0..c.ch{
     let mut a=vec![0.;samples+c.p-1];a[..pt[j].len()].copy_from_slice(&pt[j]);
     for local in 0..b{let v=x[j][start+local];if v!=0.{let i=local*c.up;add_scaled(&mut a[i..i+c.p],&p[j],v);}}
     pt[j].copy_from_slice(&a[samples..]);
     let mut v=vec![0.;samples+c.h-1];v[..ht[j].len()].copy_from_slice(&ht[j]);
     for (i,&u)in a[..samples].iter().enumerate(){if u!=0.{add_scaled(&mut v[i..i+c.h],&h[j],u);}}
     ht[j].copy_from_slice(&v[samples..]);
     add_scaled(&mut out,&v[..samples],1.);
   }
   let n=samples.min(outlen(c)-emitted.len());emitted.extend_from_slice(&out[..n]);
   let el=sec(at);max_us=max_us.max(el);
 }
 // Remaining past-stage wave and past FIR tail; flush only declared output.
 let flush_start=Instant::now();let remainder=outlen(c)-emitted.len();
 if remainder>0{
   let mut fin=vec![0.;c.p+c.h-2];
   for j in 0..c.ch{
      let v=conv(&pt[j],&h[j]);add_scaled(&mut fin,&v,1.);
      add_scaled(&mut fin,&ht[j],1.);
   }
   emitted.extend_from_slice(&fin[..remainder]);
 }
 let flush_us=sec(flush_start);let total_us=sec(start_total);
 (emitted,max_us,total_us,setup_us,flush_us)
}
fn main(){
 println!("case,frames,channels,up,p,h,queries,active_first,out_samples,direct_total_us,shared_prep_us,shared_query_total_us,shared_total_us,ola_prep_us,ola_query_total_us,ola_total_us,original_kernels_B,composite_kernels_B,ola_plan_plus_spectra_B,ola_block,ola_fft_len,max_direct_shared_error,max_direct_ola_error,stream_64_work_plus_tail_B,stream_64_max_active,stream_64_max_terms,stream_64_max_observed_us,stream_total_observed_us,stream_error,stream_setup_max_observed_us,stream_flush_max_observed_us,stage_stream_64_work_plus_tails_B,stage_stream_64_max_observed_us,stage_stream_total_observed_us,stage_stream_error,stage_stream_setup_max_observed_us,stage_stream_flush_max_observed_us");
 for c in CASES{
  let p=pulses(c);let h=filters(c);let xs=(0..c.queries).map(|v|controls(c,v)).collect::<Vec<_>>();
  let test=xs.iter().map(|x|direct_stages(c,x,&p,&h)).collect::<Vec<_>>();
  let mut durs=vec![];let mut prep=vec![];let mut reads=vec![];let mut totals=vec![];
  let mut oprep=vec![];let mut oreads=vec![];let mut ototals=vec![];
  let mut err=0f64;let mut ferr=0f64;
  for rep in 0..5{
   for q0 in 0..3{let q=(q0+rep)%3;
    if q==0{
      let t=Instant::now();let y=xs.iter().map(|x|black_box(direct_stages(c,black_box(x),&p,&h))).collect::<Vec<_>>();
      durs.push(sec(t));for (a,b)in y.iter().zip(&test){eq(a,b);}
    }else if q==1{
      let t=Instant::now();let k=prepare(&p,&h);let a=sec(t);
      let t=Instant::now();let y=xs.iter().map(|x|black_box(prepared_scatter(c,black_box(x),&k))).collect::<Vec<_>>();let b=sec(t);
      prep.push(a);reads.push(b);totals.push(a+b);for (a,b)in y.iter().zip(&test){err=err.max(eq(a,b));}
    }else{
      let t=Instant::now();let k=prepare(&p,&h);let o=prepare_ola(c,&k);let a=sec(t);
      let t=Instant::now();let y=xs.iter().map(|x|black_box(overlap_add(c,black_box(x),&o))).collect::<Vec<_>>();let b=sec(t);
      oprep.push(a);oreads.push(b);ototals.push(a+b);for (a,b)in y.iter().zip(&test){ferr=ferr.max(eq(a,b));}
    }
   }
  }
  let k=prepare(&p,&h);let o=prepare_ola(c,&k);let len=k[0].len();
  let mut sm=0f64;let mut st=0f64;let mut se=0f64;let mut ma=0;let mut mt=0;let mut dm=0f64;let mut dt=0f64;let mut de=0f64;let mut ss=0f64;let mut sf=0f64;let mut ds=0f64;let mut df=0f64;
  for _ in 0..3{
   let (z,a,b,m,t,s,f)=stream_scatter(c,&xs[0],&k,64);sm=sm.max(m);st=st.max(t);ss=ss.max(s);sf=sf.max(f);se=se.max(eq(&z,&test[0]));ma=ma.max(a);mt=mt.max(b);
   let (z,m,t,s,f)=stream_stages(c,&xs[0],&p,&h,64);dm=dm.max(m);dt=dt.max(t);ds=ds.max(s);df=df.max(f);de=de.max(eq(&z,&test[0]));
  }
  let active=xs[0].iter().flatten().filter(|&&a|a!=0.).count();
  let stream_work=(64.min(c.frames)*c.up+2*(len-1))*8;
  let stage_stream_work=if c.p==1{stream_work}else{(3*64.min(c.frames)*c.up+(c.ch+1)*(c.p+c.h-2)).max((c.ch+2)*(c.p+c.h-2))*8};
  // Logical requested storage only; actual persistent and transient Vecs can coexist.
  println!("{},{},{},{},{},{},{},{},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{},{},{},{},{},{:.9e},{:.9e},{},{},{},{:.3},{:.3},{:.9e},{:.3},{:.3},{},{:.3},{:.3},{:.9e},{:.3},{:.3}",
   c.label,c.frames,c.ch,c.up,c.p,c.h,c.queries,active,outlen(c),med(durs),med(prep),med(reads),med(totals),med(oprep),med(oreads),med(ototals),
   c.ch*(c.p+c.h)*8,c.ch*len*8,(c.ch+1)*o.plan.n*16,o.block,o.plan.n,err,ferr,stream_work,ma,mt,sm,st,se,ss,sf,stage_stream_work,dm,dt,de,ds,df);
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn exact_scatter_ola_stream_all_cases(){
  for c in CASES{let p=pulses(c);let h=filters(c);let k=prepare(&p,&h);let o=prepare_ola(c,&k);
    for v in 0..3{let x=controls(c,v);let a=direct_stages(c,&x,&p,&h);
      eq(&a,&prepared_scatter(c,&x,&k));eq(&a,&overlap_add(c,&x,&o));eq(&a,&stream_scatter(c,&x,&k,37).0);eq(&a,&stream_stages(c,&x,&p,&h,37).0);
    }
  }
 }
 #[test]fn hand_calculated_stride_and_tail(){
  let c=Case{label:"exact-toy",frames:2,ch:1,up:3,p:2,h:3,kind:0,queries:1};
  let x=vec![vec![2.,-1.]];let p=vec![vec![1.,-0.5]];let h=vec![vec![2.,1.,-1.]];
  // Hand expansion: k=[2,0,-1.5,.5], two uses at output indices 0 and 3.
  let want=[4.,0.,-3.,-1.,0.,1.5,-0.5];
  let k=prepare(&p,&h);assert_eq!(k[0],vec![2.,0.,-1.5,0.5]);
  assert_eq!(direct_stages(c,&x,&p,&h),want);
  assert_eq!(prepared_scatter(c,&x,&k),want);
  assert_eq!(stream_scatter(c,&x,&k,1).0,want);
  assert_eq!(stream_stages(c,&x,&p,&h,1).0,want);
  eq(&overlap_add(c,&x,&prepare_ola(c,&k)),&want);
 }
 #[test]fn nonlinear_between_stages_is_not_linear_fusion(){
  // p=[1,1], h=[1,-1], g=[1, -1] with stride1:
  // linear combined kernel [1,0,-1], intermediate clip at 0.5 changes result.
  let p=vec![1.,1.];let h=vec![1.,-1.];let x=vec![1.,-1.];
  let a=conv(&x,&p);let lin=conv(&a,&h);let fused=conv(&x,&conv(&p,&h));
  assert_eq!(lin,fused);
  let nonlin=conv(&a.iter().map(|a|a.clamp(-0.5,0.5)).collect::<Vec<_>>(),&h);
  assert_ne!(nonlin,fused);
 }
 #[test]fn concentrated_sparse_block_can_have_dense_work(){
  let a=CASES[4];let b=CASES[5];let p=pulses(a);let h=filters(a);let k=prepare(&p,&h);
  let xa=controls(a,0);let xb=controls(b,0);
  let sa=stream_scatter(a,&xa,&k,64);let sb=stream_scatter(b,&xb,&k,64);
  let aa=xa.iter().flatten().filter(|&&a|a!=0.).count();let ab=xb.iter().flatten().filter(|&&a|a!=0.).count();
  assert!((aa as isize-ab as isize).abs()<4);
  assert!(sb.2>=7*sa.2);
 }
}
