#![no_std]
#![forbid(unsafe_code)]
pub const H:usize=64;
pub const S:usize=8;
pub const MAX_EVENTS:usize=16;
pub const K_FRAC:u8=13;
pub const G_FRAC:u8=8;
pub const MAX_GAIN:i16=2048;
pub const MAX_ACC:i32=(MAX_EVENTS as i32)*(MAX_GAIN as i32)*32768;
const HEADER:usize=18;
// Max abs(gain)*max abs(coeff)*MAX_EVENTS = 2^30 < i32::MAX.
const _:() = assert!(MAX_ACC<i32::MAX);
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error{Packet,Contract,Finished,TooManyEvents,InvalidEvent}
#[derive(Clone,Copy,Default,Debug)]
pub struct Input{pub source:u8,pub gain:i16}
#[derive(Clone,Copy,Default)]
struct Stored{source:u8,when:u8,gain:i16}
pub struct Bank<'a,const R:usize>{data:&'a[u8],maps:usize,rows:usize,samples:usize,id:u64}
fn u16_at(s:&[u8],i:usize)->u16{u16::from_le_bytes([s[i],s[i+1]])}
impl<'a,const R:usize> Bank<'a,R>{
 /// Input is a trusted, host-prepared packet; ID is a contract tag, not authentication.
 pub fn parse(data:&'a[u8],expected:u64)->Result<Self,Error>{
  if R==0||R>256||data.len()<HEADER||&data[..4]!=b"WSI1"{return Err(Error::Packet)}
  let id=u64::from_le_bytes(data[4..12].try_into().map_err(|_|Error::Packet)?);
  if id!=expected{return Err(Error::Contract)}
  if data[12]!=S as u8||u16_at(data,13)as usize!=R||data[15]!=H as u8||data[16]!=K_FRAC{return Err(Error::Packet)}
  let count=data[17]as usize; if count>H{return Err(Error::Packet)}
  let maps=HEADER;let rows=maps+S*R;let samples=rows+3*count;
  if data.len()<samples{return Err(Error::Packet)}
  if data[maps..rows].iter().any(|&i|i!=255&&i as usize>=count){return Err(Error::Packet)}
  let mut total=0usize;
  for j in 0..count{
   let p=rows+3*j;let a=data[p]as usize;
   if a>=H||u16_at(data,p+1)as usize!=total{return Err(Error::Packet)}
   total+=H-a;
  }
  if data.len()!=samples+2*total{return Err(Error::Packet)}
  Ok(Self{data,maps,rows,samples,id})
 }
 pub fn packet_bytes(&self)->usize{self.data.len()}
 pub fn coefficient(&self,s:usize,r:usize,t:usize)->Option<i16>{
  if s>=S||r>=R||t>=H{return None}
  let row=self.data[self.maps+s*R+r];if row==255{return None}
  let p=self.rows+3*row as usize;let a=self.data[p] as usize;if t<a{return None}
  let offset=u16_at(self.data,p+1)as usize;
  let at=self.samples+2*(offset+t-a);
  Some(i16::from_le_bytes([self.data[at],self.data[at+1]]))
 }
}
pub struct Session<'a,const R:usize>{bank:&'a Bank<'a,R>,stored:[Stored;MAX_EVENTS],len:u8,next:u8}
pub struct Observation<const R:usize>{pub values:[i32;R],pub visits:u16,pub macs:u16}
impl<'a,const R:usize>Session<'a,R>{
 pub fn new(bank:&'a Bank<'a,R>,expected:u64)->Result<Self,Error>{
  if bank.id!=expected{return Err(Error::Contract)}
  Ok(Self{bank,stored:[Stored::default();MAX_EVENTS],len:0,next:0})
 }
 pub fn tick(&self)->usize{self.next as usize}
 /// Atomic rejection of invalid input; no historic insertion, no wraparound.
 pub fn step(&mut self,batch:&[Input])->Result<Observation<R>,Error>{
  if self.next as usize>=H{return Err(Error::Finished)}
  if batch.len()>MAX_EVENTS-self.len as usize{return Err(Error::TooManyEvents)}
  if batch.iter().any(|e|e.source as usize>=S||e.gain< -MAX_GAIN||e.gain>MAX_GAIN){return Err(Error::InvalidEvent)}
  for e in batch{self.stored[self.len as usize]=Stored{source:e.source,when:self.next,gain:e.gain};self.len+=1;}
  let mut values=[0i32;R];let mut macs=0u16;let visits=self.len as u16*R as u16;
  for e in &self.stored[..self.len as usize]{
   let t=(self.next-e.when)as usize;
   for (r,v) in values.iter_mut().enumerate(){
    if let Some(c)=self.bank.coefficient(e.source as usize,r,t){*v+=e.gain as i32*c as i32;macs+=1;}
   }
  }
  self.next+=1;
  Ok(Observation{values,visits,macs})
 }
}
