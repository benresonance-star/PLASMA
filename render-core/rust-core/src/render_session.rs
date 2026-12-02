//! Persistent scene lifecycle. Caller supplies authoritative revision and scene construction.
use crate::invalidation::{Revision,GeometryUpdate,Invalidation,classify};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct RenderTicket{generation:u64,serial:u64}
pub struct RenderSession<T>{scene:Option<T>,revision:Option<Revision>,generation:u64,serial:u64,pending:Option<RenderTicket>}
impl<T> RenderSession<T>{
 pub fn new()->Self{Self{scene:None,revision:None,generation:0,serial:0,pending:None}}
 pub fn scene(&self)->Option<&T>{self.scene.as_ref()}
 pub fn generation(&self)->u64{self.generation}
 pub fn begin(&mut self)->Option<RenderTicket>{
 self.scene.as_ref()?;if self.pending.is_some(){return None}
 self.serial=self.serial.checked_add(1).expect("render ticket exhausted");
 let ticket=RenderTicket{generation:self.generation,serial:self.serial};self.pending=Some(ticket);Some(ticket)
 }
 pub fn complete(&mut self,ticket:RenderTicket)->bool{
 if self.pending!=Some(ticket)||ticket.generation!=self.generation{return false}
 self.pending=None;true
 }
 pub fn cancel(&mut self,ticket:RenderTicket)->bool{self.complete(ticket)}
 pub fn update<E>(&mut self,next:Revision,build:impl FnOnce()->Result<T,E>)->Result<Invalidation,E>{
 let mut plan=self.revision.map_or(Invalidation{geometry:GeometryUpdate::Rebuild,reset_accumulation:true,invalidate_radiance_cache:true,redraw:true},|old|classify(old,next));
 // Until transactional refit is wired, rebuild on any geometry change.
 // Optical material changes also rebuild this generic scene payload.
 if self.revision.is_some_and(|old|old.materials!=next.materials){plan.geometry=GeometryUpdate::Rebuild;}
 if plan.geometry!=GeometryUpdate::Reuse{let scene=build()?;self.scene=Some(scene);plan.geometry=GeometryUpdate::Rebuild;}
 if plan.reset_accumulation{self.generation=self.generation.checked_add(1).expect("render generation exhausted");self.pending=None;}
 self.revision=Some(next);Ok(plan)
 }
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn stale_completion(){let mut s=RenderSession::new();let a=Revision{geometry:1,topology:1,materials:1,lighting:1,camera:1,integrator:1,display:1,branch:1};s.update(a,||Ok::<_,()>(42)).unwrap();let old=s.begin().unwrap();s.update(Revision{lighting:2,..a},||Ok::<_,()>(42)).unwrap();let fresh=s.begin().unwrap();assert!(!s.complete(old));assert!(s.complete(fresh));assert!(!s.complete(fresh));}
 #[test]fn lifecycle(){let mut s=RenderSession::new();let a=Revision{geometry:1,topology:1,materials:1,lighting:1,camera:1,integrator:1,display:1,branch:1};
 s.update(a,||Ok::<_,()>(42)).unwrap();let g=s.generation();
 s.update(Revision{display:2,..a},||->Result<i32,()>{panic!("display rebuild")}).unwrap();assert_eq!(s.generation(),g);
 s.update(Revision{camera:2,..a},||->Result<i32,()>{panic!("camera rebuild")}).unwrap();assert_eq!(s.generation(),g+1);
 assert!(s.update(Revision{geometry:2,..a},||Err(())).is_err());assert_eq!(s.scene(),Some(&42));assert_eq!(s.generation(),g+1);
 s.update(Revision{geometry:2,..a},||Ok::<_,()>(43)).unwrap();assert_eq!(s.scene(),Some(&43));}
}
