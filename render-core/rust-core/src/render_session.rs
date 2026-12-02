//! Persistent scene lifecycle. Caller supplies authoritative revision and scene construction.
use crate::invalidation::{Revision,GeometryUpdate,Invalidation,classify};
pub struct RenderSession<T>{scene:Option<T>,revision:Option<Revision>,generation:u64}
impl<T> RenderSession<T>{
 pub fn new()->Self{Self{scene:None,revision:None,generation:0}}
 pub fn scene(&self)->Option<&T>{self.scene.as_ref()}
 pub fn generation(&self)->u64{self.generation}
 pub fn update<E>(&mut self,next:Revision,build:impl FnOnce()->Result<T,E>)->Result<Invalidation,E>{
 let mut plan=self.revision.map_or(Invalidation{geometry:GeometryUpdate::Rebuild,reset_accumulation:true,invalidate_radiance_cache:true,redraw:true},|old|classify(old,next));
 // Until transactional refit is wired, rebuild on any geometry change.
 // Optical material changes also rebuild this generic scene payload.
 if self.revision.is_some_and(|old|old.materials!=next.materials){plan.geometry=GeometryUpdate::Rebuild;}
 if plan.geometry!=GeometryUpdate::Reuse{let scene=build()?;self.scene=Some(scene);plan.geometry=GeometryUpdate::Rebuild;}
 if plan.reset_accumulation{self.generation=self.generation.wrapping_add(1);}
 self.revision=Some(next);Ok(plan)
 }
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn lifecycle(){let mut s=RenderSession::new();let a=Revision{geometry:1,topology:1,materials:1,lighting:1,camera:1,integrator:1,display:1,branch:1};
 s.update(a,||Ok::<_,()>(42)).unwrap();let g=s.generation();
 s.update(Revision{display:2,..a},||->Result<i32,()>{panic!("display rebuild")}).unwrap();assert_eq!(s.generation(),g);
 s.update(Revision{camera:2,..a},||->Result<i32,()>{panic!("camera rebuild")}).unwrap();assert_eq!(s.generation(),g+1);
 assert!(s.update(Revision{geometry:2,..a},||Err(())).is_err());assert_eq!(s.scene(),Some(&42));assert_eq!(s.generation(),g+1);
 s.update(Revision{geometry:2,..a},||Ok::<_,()>(43)).unwrap();assert_eq!(s.scene(),Some(&43));}
}
