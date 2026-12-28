use std::{f64::consts::TAU,time::Instant,fs::File,io::{Write,BufWriter}};
#[derive(Clone,Copy,Default,Debug)]
struct C{r:f64,i:f64}
impl C{
 fn add(self,b:Self)->Self{Self{r:self.r+b.r,i:self.i+b.i}}
 fn sub(self,b:Self)->Self{Self{r:self.r-b.r,i:self.i-b.i}}
 fn mul(self,b:Self)->Self{Self{r:self.r*b.r-self.i*b.i,i:self.r*b.i+self.i*b.r}}
 fn scale(self,s:f64)->Self{Self{r:self.r*s,i:self.i*s}}
 fn cis(x:f64)->Self{Self{r:x.cos(),i:x.sin()}}
 fn conj(self)->Self{Self{r:self.r,i:-self.i}}
 fn abs2(self)->f64{self.r*self.r+self.i*self.i}
 fn abs(self)->f64{self.abs2().sqrt()}
 fn arg(self)->f64{self.i.atan2(self.r)}
}
struct Plan{n:usize,rev:Vec<usize>,tw:Vec<C>}
impl Plan{
 fn new(n:usize)->Self{
   assert!(n>=2&&n.is_power_of_two());
   let b=n.trailing_zeros();Self{n,rev:(0..n).map(|i|i.reverse_bits()>>(usize::BITS-b)).collect(),tw:(0..n/2).map(|i|C::cis(-TAU*i as f64/n as f64)).collect()}
 }
 fn fft(&self,a:&mut[C],inv:bool){
   for i in 0..self.n{if self.rev[i]>i{a.swap(i,self.rev[i]);}}
   let n=self.n;let mut len=2;while len<=n{
    for i in (0..n).step_by(len){for j in 0..len/2{
     let mut w=self.tw[j*n/len];if inv{w=w.conj();}
     let x=a[i+j];let y=a[i+j+len/2].mul(w);a[i+j]=x.add(y);a[i+j+len/2]=x.sub(y);
    }}len*=2;
   }if inv {for x in a{*x=x.scale(1./n as f64);}}
 }
 fn fft2(&self,a:&mut[C],inv:bool){let n=self.n;assert_eq!(a.len(),n*n);for row in a.chunks_exact_mut(n){self.fft(row,inv);}
  let mut col=vec![C::default();n];for x in 0..n{for y in 0..n{col[y]=a[y*n+x];}self.fft(&mut col,inv);for y in 0..n{a[y*n+x]=col[y];}}
 }
}
fn modes(n:usize,dx:f64,z:f64)->Vec<C>{
 assert!(dx>0.&&z>=0.);
 let freq=|k:usize|{let j=if k<n/2{k as isize}else{k as isize-n as isize};j as f64/(n as f64*dx)};
 (0..n*n).map(|i|{let x=freq(i%n);let y=freq(i/n);let q=1.-x*x-y*y; // lambda=1
 if q>=0.{C::cis(TAU*z*q.sqrt())}else{C{r:(-TAU*z*(-q).sqrt()).exp(),i:0.}}
 }).collect()
}
#[derive(Clone,Copy)]struct Source{p:usize,d:usize,g:C}
fn kernel_oracle(n:usize,h:&[C],dx:usize,dy:usize)->C{
 let mut y=C::default();
 for (k,a) in h.iter().enumerate(){y=y.add(a.mul(C::cis(TAU*((k%n)*dx+(k/n)*dy)as f64/n as f64)));}
 y.scale(1./(n*n) as f64)
}
fn displacement(n:usize,s:usize,r:usize)->usize{
 ((r/n+n-s/n)%n)*n+(r%n+n-s%n)%n
}
fn psf_query(n:usize,psf:&[Vec<C>],src:&[Source],rec:&[usize])->Vec<C>{
 rec.iter().map(|&r|src.iter().fold(C::default(),|y,s|y.add(psf[s.d][displacement(n,s.p,r)].mul(s.g)))).collect()
}
fn fft_query(plan:&Plan,h:&[Vec<C>],src:&[Source],rec:&[usize])->Vec<C>{
 let p=plan.n*plan.n;let mut rows=vec![vec![C::default();p];h.len()];let mut sum=vec![C::default();p];
 for s in src{rows[s.d][s.p]=rows[s.d][s.p].add(s.g);}
 for (row,mul) in rows.iter_mut().zip(h){
  plan.fft2(row,false);for i in 0..p{sum[i]=sum[i].add(row[i].mul(mul[i]));}
 }
 plan.fft2(&mut sum,true);rec.iter().map(|&r|sum[r]).collect()
}
fn independent(n:usize,h:&[Vec<C>],src:&[Source],r:usize)->C{
 src.iter().fold(C::default(),|y,s|{let d=displacement(n,s.p,r);y.add(kernel_oracle(n,&h[s.d],d%n,d/n).mul(s.g))})
}
fn metrics(a:&[C],b:&[C])->(f64,f64,f64){
 let(mut e,mut p,mut i)=(0f64,0f64,0f64);
 for (&x,&y) in a.iter().zip(b){e=e.max(x.sub(y).abs());i=i.max((x.abs2()-y.abs2()).abs());
  if x.abs()>1e-8&&y.abs()>1e-8{p=p.max(x.mul(y.conj()).arg().abs());}
 }(e,p,i)
}
fn mk_src(n:usize,k:usize)->Vec<Source>{
 (0..k).map(|i|Source{p:(i*79+5)%(n*n),d:i%3,g:C::cis(i as f64*0.79).scale(1./(1.+i as f64%7.))}).collect()
}
fn mk_rec(n:usize,r:usize)->Vec<usize>{(0..r).map(|i|(i*37+11)%(n*n)).collect()}
fn prepare_psf(plan:&Plan,h:&[Vec<C>])->Vec<Vec<C>>{h.iter().map(|v|{let mut u=v.clone();plan.fft2(&mut u,true);u}).collect()}
fn validate(){
 let mut max=(0f64,0f64,0f64);let mut count=0;
 for n in [4,8,16]{for dx in [0.4,0.75]{
 let plan=Plan::new(n);let h=[3.1,7.2,19.3].iter().map(|&z|modes(n,dx,z)).collect::<Vec<_>>();
 let psf=prepare_psf(&plan,&h);let src=mk_src(n,7);let rec=mk_rec(n,n*n);
 let a=psf_query(n,&psf,&src,&rec);let b=fft_query(&plan,&h,&src,&rec);let c=rec.iter().map(|&r|independent(n,&h,&src,r)).collect::<Vec<_>>();
 for z in [metrics(&a,&c),metrics(&b,&c)]{max.0=max.0.max(z.0);max.1=max.1.max(z.1);max.2=max.2.max(z.2);}count+=rec.len();
 }}
 assert!(max.0<1e-10&&max.1<1e-8&&max.2<1e-10);
 println!("# independent direct spectral sum: {count} observations, max complex={:.9e} phase_rad={:.9e} intensity={:.9e}",max.0,max.1,max.2);
 // n=2, dx=z=1/sqrt(2). H00=e^(i sqrt(2) pi), H10=H01=-1, H11=1.
 // h11=(H00+3)/4 and |h11|>=1/2 by triangle inequality. Periodic lattice not real-time support.
 let h=modes(2,1./2f64.sqrt(),1./2f64.sqrt());let k=kernel_oracle(2,&h,1,1);
 assert!(k.abs()>=0.5-1e-12);println!("# two-hop plane transfer coefficient |h11|={:.9e} (analytic lower bound 0.5)",k.abs());
 // I is measured after coherent field summation, not before.
 let a=C::cis(0.);let b=a.scale(-1.);assert_eq!(a.add(b).abs2(),0.);assert_eq!(a.abs2()+b.abs2(),2.);
 println!("# coherent opposite phases: intensity sum=2, field sum intensity=0");
}
fn us(t:Instant)->f64{t.elapsed().as_secs_f64()*1e6}
fn med(v:&mut[f64])->f64{v.sort_by(f64::total_cmp);v[v.len()/2]}
fn bench(n:usize,s:usize,r:usize,q:usize){
 let src=mk_src(n,s);let rec=mk_rec(n,r);let mut fft_p=vec![];let mut psf_p=vec![];let mut fft_q=vec![];let mut psf_q=vec![];let mut fft_t=vec![];let mut psf_t=vec![];let mut errs=(0f64,0f64,0f64);
 // Same input, phase/amplitude output; q variants with complex gains, time includes preparation.
 let variants=(0..q).map(|k|src.iter().enumerate().map(|(i,&v)|Source{g:v.g.mul(C::cis((i+k)as f64*0.37)),..v}).collect::<Vec<_>>()).collect::<Vec<_>>();
 for rep in 0..5{
   let f=||{let t=Instant::now();let plan=Plan::new(n);let h=[3.1,7.2,19.3].iter().map(|&z|modes(n,0.75,z)).collect::<Vec<_>>();let p=us(t);
       let t=Instant::now();let y=variants.iter().map(|v|fft_query(&plan,&h,v,&rec)).collect::<Vec<_>>();(p,us(t),y)};
   let g=||{let t=Instant::now();let plan=Plan::new(n);let h=[3.1,7.2,19.3].iter().map(|&z|modes(n,0.75,z)).collect::<Vec<_>>();let psf=prepare_psf(&plan,&h);let p=us(t);
       let t=Instant::now();let y=variants.iter().map(|v|psf_query(n,&psf,v,&rec)).collect::<Vec<_>>();(p,us(t),y)};
   let ((fp,fq,a),(gp,gq,b))=if rep%2==0{let a=f();let b=g();(a,b)}else{let b=g();let a=f();(a,b)};
   fft_p.push(fp);fft_q.push(fq);fft_t.push(fp+fq);psf_p.push(gp);psf_q.push(gq);psf_t.push(gp+gq);
   for (x,y) in a.iter().zip(&b){let e=metrics(x,y);errs.0=errs.0.max(e.0);errs.1=errs.1.max(e.1);errs.2=errs.2.max(e.2);}
 }
 assert!(errs.0<1e-10&&errs.1<1e-7&&errs.2<1e-9);
 println!("{n},{s},{r},{q},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{},{},{:.9e},{:.9e},{:.9e}",
          med(&mut fft_p),med(&mut fft_q),med(&mut fft_t),med(&mut psf_p),med(&mut psf_q),med(&mut psf_t),
          3*n*n*16+n*16,3*n*n*16,errs.0,errs.1,errs.2);
}
fn field_prop(plan:&Plan,h:&[C],u:&[C],adjoint:bool)->Vec<C>{
 let mut v=u.to_vec();plan.fft2(&mut v,false);for (a,b) in v.iter_mut().zip(h){*a=a.mul(if adjoint{b.conj()}else{*b});}plan.fft2(&mut v,true);v
}
fn dump(n:usize,path:&str,v:&[C])->std::io::Result<()>{
 let mut w=BufWriter::new(File::create(path)?);writeln!(w,"{n}")?;
 for c in v{writeln!(w,"{:.16e},{:.16e}",c.r,c.i)?;}Ok(())
}
fn render()->std::io::Result<()>{
 // Synthetic two depth targets; full complex amplitude, NOT a hardware SLM.
 let n=128;let plan=Plan::new(n);let h=[15.,55.].map(|z|modes(n,0.75,z));
 let glyph=|i:usize,k:usize|{let x=(i%n) as i32;let y=(i/n) as i32;let (cx,cy)=(if k==0{43}else{85},64i32);
    let (a,b)=(x-cx,y-cy);let inside=if k==0{a*a+b*b<=18*18&&a*a+b*b>=15*15}else{a.abs()+b.abs()>=17&&a.abs()+b.abs()<=20};
    C{r:if inside{1.}else{0.},i:0.}};
 let target=[(0..n*n).map(|i|glyph(i,0)).collect::<Vec<_>>(),(0..n*n).map(|i|glyph(i,1)).collect::<Vec<_>>()];
 let b=[field_prop(&plan,&h[0],&target[0],true),field_prop(&plan,&h[1],&target[1],true)];
 let u=b[0].iter().zip(&b[1]).map(|(&a,&b)|a.add(b)).collect::<Vec<_>>();
 let unit=u.iter().map(|c|C::cis(c.arg())).collect::<Vec<_>>();
 dump(n,"results/hologram.csv",&u)?;
 for j in 0..2{
   let exact=field_prop(&plan,&h[j],&b[j],false);
   assert!(metrics(&exact,&target[j]).0<1e-10);
   let focus=field_prop(&plan,&h[j],&u,false);let phase=field_prop(&plan,&h[j],&unit,false);
   dump(n,&format!("results/target-{j}.csv"),&target[j])?;dump(n,&format!("results/focus-{j}.csv"),&focus)?;dump(n,&format!("results/phase-{j}.csv"),&phase)?;
   let alpha=focus.iter().map(|v|v.abs2()).sum::<f64>()/phase.iter().map(|v|v.abs2()).sum::<f64>(); // energy normalize intensity for comparison
   let r=(focus.iter().zip(&phase).map(|(a,b)|(a.abs2()-alpha*b.abs2()).powi(2)).sum::<f64>()/focus.iter().map(|a|a.abs2().powi(2)).sum::<f64>()).sqrt();
   println!("# focus layer{j}: own roundtrip max={:.9e}, naive phase-only normalized intensity relative L2={r:.6}",metrics(&exact,&target[j]).0);
 }Ok(())
}
fn main()->std::io::Result<()>{
 validate();
 println!("n,sources,receivers,queries,fft_prep_us,fft_query_us,fft_total_us,psf_prep_us,psf_query_us,psf_total_us,fft_logical_B,psf_logical_B,max_complex,max_phase_rad,max_intensity");
 for (n,s,r,q) in [(32,4,8,1),(32,4,8,32),(64,16,8,32),(64,16,4096,1),(64,512,4096,1),(128,800,16384,1)]{bench(n,s,r,q);}
 render()
}
