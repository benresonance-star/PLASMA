//! Renderer-side committed-event consumer. Does not create Ledger events or own history.
use crate::{persistent::Service,surface_map::{Element,SurfaceMap},world_adapter::{Adapter,ElementUpdate},world_changes::SceneRevision};
pub struct Snapshot{pub revision:SceneRevision,pub elements:Vec<Element>,pub materials:Vec<String>,pub optical:[u64;3]}
pub enum Event{Geometry{base:SceneRevision,next:SceneRevision,updates:Vec<ElementUpdate>},Replace{base:SceneRevision,snapshot:Snapshot}}
pub struct Consumer{adapter:Adapter,surfaces:SurfaceMap,service:Service}
impl Consumer{
 pub fn new(s:Snapshot)->Result<Self,&'static str>{let (surfaces,adapter,scene)=SurfaceMap::snapshot(s.revision,s.elements,s.materials)?;let mut service=Service::new(scene);service.optical_revision(s.optical[0],s.optical[1],s.optical[2]);Ok(Self{adapter,surfaces,service})}
 pub fn service(&self)->&Service{&self.service}
 pub fn configure(&mut self,id:u64,w:usize,h:usize,camera:u64)->Result<(),&'static str>{self.service.configure(id,w,h,camera)}
 pub fn surfaces(&self)->&SurfaceMap{&self.surfaces}
 pub fn consume(&mut self,event:Event)->Result<(),&'static str>{
 match event{
 Event::Geometry{base,next,updates}=>{if base!=self.service.scene().revision(){return Err("event gap: authoritative resync required")}let c=self.adapter.transaction(base,next,updates)?;self.service.apply(c)?;self.surfaces.revision=next;},
 Event::Replace{base,snapshot:s}=>{if base!=self.service.scene().revision(){return Err("event gap: authoritative resync required")}let (surfaces,adapter,scene)=SurfaceMap::snapshot(s.revision,s.elements,s.materials)?;self.service.replace_scene(scene);self.service.optical_revision(s.optical[0],s.optical[1],s.optical[2]);self.adapter=adapter;self.surfaces=surfaces;}
 }Ok(())
 }
}
#[cfg(test)]mod tests{use super::*;use crate::surface_map::Surface;
 fn snap(r:SceneRevision,z:f32)->Snapshot{Snapshot{revision:r,elements:vec![Element{id:"wall".into(),surfaces:vec![Surface{id:"face".into(),assembly:None,material:"paint".into(),triangles:vec![[[0.,0.,z],[1.,0.,z],[0.,1.,z]]]}]}],materials:vec!["paint".into()],optical:[0;3]}}
 #[test]fn committed_event_sequence(){let a=SceneRevision{branch:1,topology:1,geometry:1};let b=SceneRevision{geometry:2,..a};let c=SceneRevision{geometry:3,..a};let d=SceneRevision{branch:2,..a};
 let mut consumer=Consumer::new(snap(a,0.)).unwrap();consumer.configure(1,1,1,1).unwrap();
 let event=|base,next,z|Event::Geometry{base,next,updates:vec![ElementUpdate{id:"wall".into(),vertices:vec![[[0.,0.,z],[1.,0.,z],[0.,1.,z]]]}]};
 consumer.consume(event(a,b,2.)).unwrap();assert!(consumer.consume(event(a,b,2.)).is_err());consumer.consume(event(b,c,0.)).unwrap();consumer.consume(Event::Replace{base:c,snapshot:snap(d,1.)}).unwrap();assert_eq!(consumer.service().scene().revision(),d);assert!(consumer.consume(event(c,b,2.)).is_err());assert_eq!(consumer.surfaces().revision,d);
 }}
