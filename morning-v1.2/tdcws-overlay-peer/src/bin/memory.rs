// Separate allocator-instrumented process; timings from bench.rs unaffected.
use std::{alloc::{GlobalAlloc,Layout,System},sync::atomic::{AtomicUsize,Ordering::Relaxed},hint::black_box};
use tdcws_overlay::{Schedule,direct,Overlay};
struct Counting;
static LIVE:AtomicUsize=AtomicUsize::new(0);static PEAK:AtomicUsize=AtomicUsize::new(0);
fn grow(n:usize){let live=LIVE.fetch_add(n,Relaxed)+n;PEAK.fetch_max(live,Relaxed);}
fn shrink(n:usize){LIVE.fetch_sub(n,Relaxed);}
unsafe impl GlobalAlloc for Counting{
 unsafe fn alloc(&self,l:Layout)->*mut u8{let p=unsafe{System.alloc(l)};if !p.is_null(){grow(l.size())}p}
 unsafe fn alloc_zeroed(&self,l:Layout)->*mut u8{let p=unsafe{System.alloc_zeroed(l)};if !p.is_null(){grow(l.size())}p}
 unsafe fn dealloc(&self,p:*mut u8,l:Layout){unsafe{System.dealloc(p,l)};shrink(l.size());}
 unsafe fn realloc(&self,p:*mut u8,l:Layout,n:usize)->*mut u8{let q=unsafe{System.realloc(p,l,n)};if !q.is_null(){if n>=l.size(){grow(n-l.size())}else{shrink(l.size()-n)}}q}
}
#[global_allocator]static ALLOC:Counting=Counting;
fn snap()->usize{LIVE.load(Relaxed)}
fn reset(){PEAK.store(snap(),Relaxed)}
fn main(){
 println!("case,method,pre_update_live,peak_live,peak_extra,post_update_both_live,post_drop_old_live");
 for large in [false,true]{for overlay in [false,true]{
  let(n,h)=(192,24);
  let seq=(0..h).map(|q|(0..n).flat_map(|r|[(r,r,5+(q%2)as i64),(r,(r+n-1)%n,1),(r,(r+1)%n,if q%3==0{-1}else{2})]).collect::<Vec<_>>()).collect::<Vec<_>>();
  let mut changed=seq.clone();
  if large{for q in 0..h{for e in &mut changed[q]{if e.0%2==q%2{e.2=if e.2==1{-1}else{e.2-1};if e.2==0{e.2=1}}}}}else{changed[h-3].retain(|e|!(e.0==n/2&&e.1==n/2+1));changed[h-3].iter_mut().find(|e|e.0==n/2&&e.1==n/2).unwrap().2-=1}
  let b=Schedule::new(n,seq).unwrap();let a=Schedule::new(n,changed).unwrap();let keys=(0..32).map(|i|((i*17)%n,i%5)).collect::<Vec<_>>();
  let cache=direct(&b,&keys).unwrap();
  let result=if overlay{
   let old=Overlay::from_cache(cache);let pre=snap();reset();let new=old.update(&b,&a).unwrap().0;black_box(&new);
   let peak=PEAK.load(Relaxed);let post=snap();drop(old);let dropped=snap();black_box(&new);(pre,peak,post,dropped)
  }else{
   let old=cache;let pre=snap();reset();let new=old.update(&b,&a).unwrap().0;black_box(&new);
   let peak=PEAK.load(Relaxed);let post=snap();drop(old);let dropped=snap();black_box(&new);(pre,peak,post,dropped)
  };
  let (pre,peak,post,dropped)=result;
  println!("{},{},{pre},{peak},{},{post},{dropped}",if large{"large"}else{"late"},if overlay{"overlay"}else{"clone"},peak-pre);
 }}
}
