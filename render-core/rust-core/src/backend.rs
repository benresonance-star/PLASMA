//! Backend-independent render lifecycle. No GPU execution is implied.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BackendKind { Cpu, WasmCpu, WebGpu, NativeGpu }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Capabilities { pub backend:BackendKind, pub max_pixels:u64, pub hdr:bool, pub guides:bool, pub temporal:bool }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct FrameKey { pub geometry:u64, pub materials:u64, pub lighting:u64, pub camera:u64, pub integrator:u64, pub width:u32, pub height:u32 }
impl FrameKey { pub fn pixels(self)->u64 { u64::from(self.width)*u64::from(self.height) } }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FrameError { InvalidExtent, UnsupportedExtent, StaleFrame, Overflow, InvalidBatch }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Ticket { generation:u64, start:u64, count:u32 }
impl Ticket { pub fn start(self)->u64{self.start} pub fn count(self)->u32{self.count} }
#[derive(Default)]
pub struct Accumulation { key:Option<FrameKey>, generation:u64, samples:u64, pending:Option<Ticket> }
impl Accumulation {
 pub fn configure(&mut self,key:FrameKey,caps:Capabilities)->Result<bool,FrameError>{
  if key.pixels()==0{return Err(FrameError::InvalidExtent)}
  if key.pixels()>caps.max_pixels{return Err(FrameError::UnsupportedExtent)}
  if self.key==Some(key){return Ok(false)}
  self.generation=self.generation.checked_add(1).ok_or(FrameError::Overflow)?;
  self.key=Some(key);self.samples=0;self.pending=None;Ok(true)
 }
 pub fn begin(&mut self,count:u32)->Result<Ticket,FrameError>{
  if self.key.is_none()||count==0||self.pending.is_some(){return Err(FrameError::InvalidBatch)}
  self.samples.checked_add(u64::from(count)).ok_or(FrameError::Overflow)?;
  let t=Ticket{generation:self.generation,start:self.samples,count};self.pending=Some(t);Ok(t)
 }
 pub fn complete(&mut self,t:Ticket)->Result<(),FrameError>{
  if self.pending!=Some(t){return Err(FrameError::StaleFrame)}
  self.samples+=u64::from(t.count);self.pending=None;Ok(())
 }
 pub fn cancel(&mut self,t:Ticket)->Result<(),FrameError>{
  if self.pending!=Some(t){return Err(FrameError::StaleFrame)}
  self.generation=self.generation.checked_add(1).ok_or(FrameError::Overflow)?;
  self.pending=None;Ok(())
 }
 pub fn samples(&self)->u64{self.samples}
}
#[cfg(test)]
mod tests{
 use super::*;
 fn caps()->Capabilities{Capabilities{backend:BackendKind::Cpu,max_pixels:1024,hdr:true,guides:true,temporal:false}}
 fn key()->FrameKey{FrameKey{geometry:1,materials:1,lighting:1,camera:1,integrator:1,width:16,height:16}}
 #[test]fn accumulation_and_stale(){let mut a=Accumulation::default();assert_eq!(a.configure(key(),caps()),Ok(true));let t=a.begin(4).unwrap();a.complete(t).unwrap();assert_eq!(a.samples(),4);assert_eq!(a.configure(key(),caps()),Ok(false));let t=a.begin(8).unwrap();let mut k=key();k.camera+=1;a.configure(k,caps()).unwrap();assert_eq!(a.complete(t),Err(FrameError::StaleFrame));assert_eq!(a.samples(),0);}
 #[test]fn cancelled_ticket_cannot_commit(){let mut a=Accumulation::default();a.configure(key(),caps()).unwrap();let t=a.begin(4).unwrap();a.cancel(t).unwrap();let u=a.begin(4).unwrap();assert_eq!(a.complete(t),Err(FrameError::StaleFrame));a.complete(u).unwrap();}
 #[test]fn invalid_extent(){let mut a=Accumulation::default();let mut k=key();k.width=0;assert_eq!(a.configure(k,caps()),Err(FrameError::InvalidExtent));k.width=1000;assert_eq!(a.configure(k,caps()),Err(FrameError::UnsupportedExtent));}
}
