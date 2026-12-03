//! Display-only guided filtering, with a single bounded asynchronous job.
use crate::{denoise::{Guide,atrous_ids},scene::V};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Key{pub view:u64,pub generation:u64,pub width:usize,pub height:usize,pub samples:u32}
pub struct Filter{job:Option<std::sync::mpsc::Receiver<(Key,Result<Vec<V>,&'static str>)>>}
impl Filter{
 pub fn new()->Self{Self{job:None}}
 pub fn submit(&mut self,key:Key,pixels:Vec<V>,guides:Vec<Guide>)->Result<(),&'static str>{
 self.submit_ids(key,pixels,guides,None)
 }
 pub fn submit_ids(&mut self,key:Key,pixels:Vec<V>,guides:Vec<Guide>,ids:Option<Vec<Option<(u32,u32)>>>) -> Result<(),&'static str>{
 if self.job.is_some(){return Err("filter busy")}
 if key.samples==0||key.width.checked_mul(key.height)!=Some(pixels.len())||pixels.len()!=guides.len()||pixels.len()>4194304{return Err("invalid filter input")}
 let (tx,rx)=std::sync::mpsc::sync_channel(1);
 std::thread::Builder::new().name("viewport-filter".into()).spawn(move||{let passes=if key.samples<=4{3}else{2};let result=atrous_ids(&pixels,&guides,ids.as_deref(),key.width,key.height,passes);let _=tx.send((key,result));}).map_err(|_|"filter spawn failed")?;
 self.job=Some(rx);Ok(())
 }
 pub fn poll(&mut self,current:Key)->Option<Result<Vec<V>,&'static str>>{
 let result=self.job.as_ref()?.try_recv();match result{Ok((key,result))=>{self.job=None;if key==current{Some(result)}else{None}},Err(std::sync::mpsc::TryRecvError::Disconnected)=>{self.job=None;Some(Err("filter worker failed"))},Err(_)=>None}
 }
 pub fn busy(&self)->bool{self.job.is_some()}
}
#[cfg(test)]mod tests{use super::*;#[test]fn stale_filter(){let mut f=Filter::new();let key=Key{view:1,generation:1,width:2,height:2,samples:1};let guide=Guide{normal:[0.,1.,0.],albedo:[0.5;3],depth:1.,variance:0.1};f.submit(key,vec![[0.4;3];4],vec![guide;4]).unwrap();let next=Key{generation:2,..key};for _ in 0..1000{assert!(f.poll(next).is_none());if !f.busy(){return}std::thread::sleep(std::time::Duration::from_millis(1));}panic!("filter timeout");}}
