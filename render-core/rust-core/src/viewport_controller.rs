//! Host-driven progressive viewport controller.
use crate::{persistent::{Service,RenderJob},world_changes::{DerivedScene,SceneRevision},scene::V};
use std::{collections::BTreeMap,sync::Arc};
pub type Sampler=Arc<dyn Fn(&DerivedScene,usize,u32)->V+Send+Sync>;
struct Adaptive{full:(usize,usize),full_sampler:Sampler,preview:Option<(u64,Frame)>,promoted:bool}
struct View{width:usize,height:usize,camera:u64,moving:bool,sampler:Sampler,job:Option<RenderJob>,target:u32,batch:u32,adaptive:Option<Adaptive>}
pub struct Frame{pub revision:SceneRevision,pub camera:u64,pub width:usize,pub height:usize,pub samples:u32,pub pixels:Vec<V>}
pub struct Controller{views:BTreeMap<u64,View>,foreground:Option<u64>,cursor:usize}
impl Controller{
 pub fn new()->Self{Self{views:BTreeMap::new(),foreground:None,cursor:0}}
 pub fn configure(&mut self,s:&mut Service,id:u64,w:usize,h:usize,camera:u64,sampler:Sampler)->Result<(),&'static str>{
 s.configure(id,w,h,camera)?;s.pause(id)?;
 let job=self.views.remove(&id).and_then(|v|v.job);
 self.views.insert(id,View{width:w,height:h,camera,moving:false,sampler,job,target:64,batch:4,adaptive:None});Ok(())
 }
 pub fn configure_adaptive(&mut self,s:&mut Service,id:u64,w:usize,h:usize,camera:u64,preview:Sampler,full:Sampler)->Result<(),&'static str>{self.configure(s,id,(w/2).max(1),(h/2).max(1),camera,preview)?;self.views.get_mut(&id).unwrap().adaptive=Some(Adaptive{full:(w,h),full_sampler:full,preview:None,promoted:false});Ok(())}
 pub fn navigating(&mut self,s:&mut Service,id:u64,moving:bool,camera:u64,sampler:Sampler)->Result<(),&'static str>{
 let v=self.views.get_mut(&id).ok_or("unknown viewport")?;
 if v.adaptive.is_some(){return Err("reconfigure adaptive camera with both samplers")}s.configure(id,v.width,v.height,camera)?;if moving&&!v.moving{s.pause(id)?;}v.camera=camera;v.moving=moving;v.sampler=sampler;Ok(())
 }
 pub fn budget(&mut self,id:u64,target:u32,batch:u32)->Result<(),&'static str>{if target==0||batch==0||batch>16{return Err("invalid sample budget")}let v=self.views.get_mut(&id).ok_or("unknown viewport")?;v.target=target;v.batch=batch;Ok(())}
 pub fn focus(&mut self,s:&mut Service,id:u64)->Result<(),&'static str>{if !self.views.contains_key(&id){return Err("unknown viewport")}s.set_foreground(id)?;self.foreground=Some(id);Ok(())}
 pub fn tick(&mut self,s:&mut Service)->Result<(),&'static str>{
 for v in self.views.values_mut(){if v.job.as_mut().is_some_and(|j|j.ready()){let j=v.job.take().unwrap();let _=s.finish_job(j);}}
 let mut ids:Vec<u64>=self.views.keys().copied().filter(|id|Some(*id)!=self.foreground).collect();if !ids.is_empty(){let n=ids.len();ids.rotate_left(self.cursor%n);self.cursor=self.cursor.wrapping_add(1);}if let Some(id)=self.foreground{ids.insert(0,id);}
 for id in ids{let v=self.views.get_mut(&id).unwrap();
 if let Some(a)=v.adaptive.as_mut(){if a.preview.as_ref().is_some_and(|(g,_)|Some(*g)!=s.generation(id)||s.sample_count(id).unwrap_or(0)>0){a.preview=None;}}
 if v.moving||v.job.is_some()||s.active_jobs()>=2{continue}
 let mut samples=s.sample_count(id).ok_or("unknown viewport")?;
 if let Some(a)=v.adaptive.as_mut(){if !a.promoted&&samples>0{let (n,pixels)=s.image(id).unwrap();let frame=Frame{revision:s.scene().revision(),camera:v.camera,width:v.width,height:v.height,samples:n,pixels};s.configure(id,a.full.0,a.full.1,v.camera)?;a.preview=Some((s.generation(id).unwrap(),frame));a.promoted=true;v.width=a.full.0;v.height=a.full.1;v.sampler=a.full_sampler.clone();samples=0;}}
 if samples<v.target{let sample=v.sampler.clone();v.job=Some(s.launch(id,(v.target-samples).min(if samples==0{1}else{v.batch}),move|scene,i,f|sample(scene,i,f))?);}
 }Ok(())
 }
 pub fn frame(&self,s:&Service,id:u64)->Option<Frame>{let v=self.views.get(&id)?;if v.moving{return None}let (samples,pixels)=s.image(id)?;if samples==0{return v.adaptive.as_ref().and_then(|a|a.preview.as_ref()).filter(|(g,_)|Some(*g)==s.generation(id)).map(|(_,f)|Frame{revision:f.revision,camera:f.camera,width:f.width,height:f.height,samples:f.samples,pixels:f.pixels.clone()})}Some(Frame{revision:s.scene().revision(),camera:v.camera,width:v.width,height:v.height,samples,pixels})}
}
#[cfg(test)]mod tests{use super::*;use crate::bvh::Bvh;
 #[test]fn progressive_navigation(){let r=SceneRevision{branch:1,topology:1,geometry:1};let mut s=Service::new(DerivedScene::new(Bvh::with_binned(vec![],false).unwrap(),r));let mut c=Controller::new();let sample:Sampler=Arc::new(|_,_,_|[1.;3]);c.configure(&mut s,1,2,2,1,sample.clone()).unwrap();c.tick(&mut s).unwrap();c.navigating(&mut s,1,true,2,sample.clone()).unwrap();assert!(c.frame(&s,1).is_none());c.navigating(&mut s,1,false,2,sample).unwrap();for _ in 0..1000{c.tick(&mut s).unwrap();if let Some(f)=c.frame(&s,1){assert_eq!(f.camera,2);assert_eq!(f.pixels,vec![[1.;3];4]);return}std::thread::sleep(std::time::Duration::from_millis(1));}panic!("preview timeout");}
 #[test]fn adaptive_transition(){let r=SceneRevision{branch:1,topology:1,geometry:1};let mut s=Service::new(DerivedScene::new(Bvh::with_binned(vec![],false).unwrap(),r));let mut c=Controller::new();c.configure_adaptive(&mut s,1,4,4,1,Arc::new(|_,_,_|[1.;3]),Arc::new(|_,_,_|[2.;3])).unwrap();let mut preview=false;for _ in 0..1000{c.tick(&mut s).unwrap();if let Some(f)=c.frame(&s,1){if f.width==2{preview=true;assert_eq!(f.pixels,vec![[1.;3];4]);}else{assert!(preview);assert_eq!(f.pixels,vec![[2.;3];16]);s.optical_revision(1,0,0);assert!(c.frame(&s,1).is_none());return}}std::thread::sleep(std::time::Duration::from_millis(1));}panic!("transition timeout");}
}
